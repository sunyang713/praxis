//! The delegate protocol's process half (complete-spec `:159-169`,
//! `:232-241`): a subprocess runs, Praxis keeps its stdout and turns its exit
//! into a transition event. The delegate leads its own process group, so a
//! signal to the group reaches everything it started.

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// What a delegate's exit means to the machine (complete-spec `:236-241`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Exit 0.
    Done,
    /// Exit 1: a substantive rejection.
    Fail,
    /// Anything else: no transition fires and the machine stops.
    Error(Abort),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abort {
    Exit(i32),
    Signaled(ExitStatus),
    Timeout,
}

#[derive(Debug)]
pub struct Exit {
    pub event: Event,
    pub stdout: Vec<u8>,
}

// SIGTERM's grace before SIGKILL (complete-spec `:169`).
const GRACE: Duration = Duration::from_secs(2);

/// Runs `command` with no stdin, in a new process group, for at most `limit`.
/// At the limit the group gets SIGTERM, then SIGKILL after the grace. When
/// the leader exits by itself, whatever it left running in its group is
/// killed, since a delegate has no side channels.
pub fn run(mut command: Command, limit: Duration) -> std::io::Result<Exit> {
    let mut child = command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let group = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
    let mut out = child
        .stdout
        .take()
        .ok_or_else(|| std::io::Error::other("spawned without a stdout pipe"))?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        out.read_to_end(&mut bytes).map(|_| bytes)
    });
    let (sent, status) = mpsc::channel();
    std::thread::spawn(move || sent.send(child.wait()));
    let (exited, timed_out) = match status.recv_timeout(limit) {
        Ok(exited) => (exited, false),
        Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
            signal(group, libc::SIGTERM)?;
            let exited = match status.recv_timeout(GRACE) {
                Ok(exited) => exited,
                // SIGKILL cannot be caught, so only a member `signal` may not
                // reach (see below) outlives the second grace.
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                    signal(group, libc::SIGKILL)?;
                    status.recv_timeout(GRACE).map_err(|e| {
                        std::io::Error::other(format!("group {group} outlived SIGKILL: {e}"))
                    })?
                }
            };
            (exited, true)
        }
    };
    signal(group, libc::SIGKILL)?;
    let stdout = reader
        .join()
        .map_err(|panic| std::io::Error::other(format!("stdout reader panicked: {panic:?}")))??;
    let status = exited?;
    let event = match (timed_out, status.code()) {
        (true, _) => Event::Error(Abort::Timeout),
        (false, Some(0)) => Event::Done,
        (false, Some(1)) => Event::Fail,
        (false, Some(code)) => Event::Error(Abort::Exit(code)),
        (false, None) => Event::Error(Abort::Signaled(status)),
    };
    Ok(Exit { event, stdout })
}

// Signals every process in the group. ESRCH means the group has no process
// left, which is the state the signal was sent to reach. On macOS a group
// whose remaining members are all zombies answers EPERM instead: seen as
// "killpg(11058, 9): Operation not permitted" after a timed-out leader was
// reaped while its killed `sleep` waited for init. EPERM could also mean a
// live member that changed user; `run`'s bounded wait turns that into an
// error, not a hang.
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
