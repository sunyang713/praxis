//! The delegate protocol's process half (PD41): a subprocess reads its whole
//! context on stdin and writes its answer on stdout and its trace on stderr;
//! its exit code says whether it answered (PD12: no context files). The
//! delegate leads its own process group, so a signal to the group reaches
//! everything it started.

use std::io::{ErrorKind, Read, Write};
use std::num::NonZeroI32;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// Whether a delegate answered (PD41).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Exit 0: its stdout is its answer.
    Answered,
    /// Anything else.
    Unanswered(Abort),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abort {
    Exit(NonZeroI32),
    /// The signal's number.
    Signal(i32),
    /// The time limit, and how the process ended after the group's signals.
    Timeout(Status),
}

/// How a process ended, as wait(2) reports it: its exit code, or the number
/// of the signal that ended it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Exit(i32),
    Signal(i32),
}

#[derive(Debug)]
pub struct Exit {
    pub end: End,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// SIGTERM's grace before SIGKILL (complete-spec `:169`). `run` returns
/// within `limit + GRACE`, then as soon as the kernel ends the leader.
pub const GRACE: Duration = Duration::from_secs(2);

/// Runs `command` in a new process group with `input` on its stdin, for at
/// most `limit`. At the limit the group gets SIGTERM, then SIGKILL after the
/// grace. When the leader exits by itself, whatever it left running in its
/// group is killed, since a delegate has no side channels.
pub fn run(mut command: Command, input: Vec<u8>, limit: Duration) -> std::io::Result<Exit> {
    let mut child = command
        .process_group(0)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let group = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
    let mut sink = child
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("spawned without a stdin pipe"))?;
    let out = child
        .stdout
        .take()
        .ok_or_else(|| std::io::Error::other("spawned without a stdout pipe"))?;
    let err = child
        .stderr
        .take()
        .ok_or_else(|| std::io::Error::other("spawned without a stderr pipe"))?;
    // Every pipe moves on a thread, so no full pipe can stall the wait.
    // Dropping `sink` closes stdin: the input's end. A delegate may exit
    // before reading all of it; its exit is the result, so the broken pipe is
    // not.
    let writer = std::thread::spawn(move || match sink.write_all(&input) {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        written => written,
    });
    let readers = [
        std::thread::spawn(move || drain(out)),
        std::thread::spawn(move || drain(err)),
    ];
    let (sent, status) = mpsc::channel();
    std::thread::spawn(move || sent.send(child.wait()));
    let (exited, timed_out) = match status.recv_timeout(limit) {
        Ok(exited) => (exited, false),
        Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
            signal(group, libc::SIGTERM)?;
            let exited = match status.recv_timeout(GRACE) {
                Ok(exited) => exited,
                // SIGKILL cannot be caught or ignored: the kernel ends a leader
                // the runner may signal, so the wait has no bound. complete-spec
                // `:169` ends at SIGKILL; a leader the runner may not signal is
                // not a delegate, and no bound would end it.
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                    signal(group, libc::SIGKILL)?;
                    status.recv().map_err(|e| {
                        std::io::Error::other(format!("leader {group} left no status: {e}"))
                    })?
                }
            };
            (exited, true)
        }
    };
    signal(group, libc::SIGKILL)?;
    let [stdout, stderr] = readers.map(|reader| {
        reader
            .join()
            .map_err(|panic| std::io::Error::other(format!("pipe reader panicked: {panic:?}")))?
    });
    writer
        .join()
        .map_err(|panic| std::io::Error::other(format!("stdin writer panicked: {panic:?}")))??;
    let status = exited?;
    let ended = status
        .code()
        .map(Status::Exit)
        .or_else(|| status.signal().map(Status::Signal))
        .ok_or_else(|| std::io::Error::other(format!("{status}: neither an exit nor a signal")))?;
    let end = match (timed_out, ended) {
        (true, ended) => End::Unanswered(Abort::Timeout(ended)),
        (false, Status::Exit(code)) => {
            NonZeroI32::new(code).map_or(End::Answered, |code| End::Unanswered(Abort::Exit(code)))
        }
        (false, Status::Signal(signal)) => End::Unanswered(Abort::Signal(signal)),
    };
    Ok(Exit {
        end,
        stdout: stdout?,
        stderr: stderr?,
    })
}

fn drain(mut pipe: impl Read) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    pipe.read_to_end(&mut bytes).map(|_| bytes)
}

// Signals every process in the group. ESRCH means the group has no process
// left, which is the state the signal was sent to reach. On macOS a group
// whose remaining members are all zombies answers EPERM instead: seen as
// "killpg(11058, 9): Operation not permitted" after a timed-out leader was
// reaped while its killed `sleep` waited for init. EPERM could also mean a
// live member that changed user, which the runner cannot end at all.
fn signal(group: libc::pid_t, sig: libc::c_int) -> std::io::Result<()> {
    // SAFETY: killpg reads two integers and touches no memory.
    (unsafe { libc::killpg(group, sig) } == 0)
        .then_some(())
        .map_or_else(
            || {
                let e = std::io::Error::last_os_error();
                matches!(e.raw_os_error(), Some(libc::ESRCH | libc::EPERM))
                    .then_some(())
                    .ok_or_else(|| {
                        std::io::Error::new(e.kind(), format!("killpg({group}, {sig}): {e}"))
                    })
            },
            Ok,
        )
}
