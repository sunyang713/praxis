//! The delegate protocol's process half (PD41): a subprocess reads its whole
//! context on stdin and writes its answer on stdout and its trace on stderr;
//! its exit code says whether it answered (PD12: no context files). The
//! delegate leads its own process group, so a signal to the group reaches
//! everything it started. Its trace is handed on as it arrives (PD55), each
//! piece to the caller on the caller's own thread, and whole in the exit.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::num::NonZeroI32;
use std::ops::ControlFlow;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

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

// What reaches the waiting thread: a piece of the trace, or how the leader
// ended.
enum Arrival {
    Trace(Vec<u8>),
    Exited(std::io::Result<ExitStatus>),
}

// How a wait ended: the leader's status; the deadline, the leader still
// running; or a piece of the trace the caller refused, the leader running
// or not.
enum Waited {
    Exited(std::io::Result<ExitStatus>),
    Deadline,
    Refused(std::io::Error),
}

/// Runs `command` in a new process group with `input` on its stdin, for at
/// most `limit`. At the limit the group gets SIGTERM, then SIGKILL after the
/// grace. When the leader exits by itself, whatever it left running in its
/// group is killed, since a delegate has no side channels. Each piece of
/// stderr goes to `trace` as it arrives, on this thread; a piece `trace`
/// refuses kills the group, and the run is that refusal.
pub fn run(
    mut command: Command,
    input: Vec<u8>,
    limit: Duration,
    mut trace: impl FnMut(&[u8]) -> std::io::Result<()>,
) -> std::io::Result<Exit> {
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
    // The channel's senders are the trace's reader and the leader's waiter
    // only, so it closes when both are done. The trace's reader takes stderr
    // to its end, sends each piece on as it arrives, as much as one read of
    // `BufReader`'s own buffer takes, and returns the whole. A piece sent
    // with no one waiting ends the read: the run has returned, and the
    // machine meets a closed pipe.
    let (arrive, arrivals) = mpsc::channel();
    let readers = [
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            BufReader::new(out).read_to_end(&mut bytes).map(|_| bytes)
        }),
        {
            let arrive = arrive.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(err);
                std::iter::from_fn(|| {
                    reader
                        .fill_buf()
                        .map(|piece| (!piece.is_empty()).then(|| piece.to_vec()))
                        .transpose()
                        .map(|piece| {
                            piece.and_then(|piece| {
                                reader.consume(piece.len());
                                arrive
                                    .send(Arrival::Trace(piece.clone()))
                                    .map(|()| piece)
                                    .map_err(|e| {
                                        std::io::Error::other(format!("the trace's reader: {e}"))
                                    })
                            })
                        })
                })
                .collect::<std::io::Result<Vec<Vec<u8>>>>()
                .map(|pieces| pieces.concat())
            })
        },
    ];
    std::thread::spawn(move || arrive.send(Arrival::Exited(child.wait())));
    let ended = wait(&arrivals, Some(Instant::now() + limit), &mut trace).and_then(|waited| {
        match waited {
            Waited::Deadline => signal(group, libc::SIGTERM)
                .and_then(|()| wait(&arrivals, Some(Instant::now() + GRACE), &mut trace))
                .and_then(|waited| match waited {
                    // SIGKILL cannot be caught or ignored: the kernel ends a
                    // leader the runner may signal, so the wait has no bound.
                    // complete-spec `:169` ends at SIGKILL; a leader the
                    // runner may not signal is not a delegate, and no bound
                    // would end it.
                    Waited::Deadline => signal(group, libc::SIGKILL)
                        .and_then(|()| wait(&arrivals, None, &mut trace)),
                    Waited::Exited(_) | Waited::Refused(_) => Ok(waited),
                })
                .map(|waited| (waited, true)),
            Waited::Exited(_) | Waited::Refused(_) => Ok((waited, false)),
        }
    });
    // However the wait ended, the group goes: whatever the leader left, and
    // the machine whose trace `trace` refused.
    signal(group, libc::SIGKILL)?;
    let (waited, timed_out) = ended?;
    let exited = match waited {
        Waited::Exited(status) => status,
        // A refusal can come while the leader forks, and a child forked
        // under its group's kill can miss it: the kill comes again once the
        // leader's status is in, as the one kill does after a leader that
        // ended by itself.
        Waited::Refused(refused) => Err(
            match wait(&arrivals, None, &mut |_: &[u8]| Ok(()))
                .and_then(|_| signal(group, libc::SIGKILL))
            {
                Ok(()) => refused,
                Err(e) => std::io::Error::other(format!("{refused}; then ending the group: {e}")),
            },
        ),
        Waited::Deadline => Err(std::io::Error::other(format!(
            "leader {group} left no status"
        ))),
    };
    // The pieces written before the group ended, up to the end of stderr.
    arrivals.iter().try_for_each(|arrival| match arrival {
        Arrival::Trace(piece) => trace(&piece),
        Arrival::Exited(_) => Ok(()),
    })?;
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

// What arrives until the leader's status, `deadline`, or a refused piece,
// each piece of the trace handed to `trace` as it comes. With no deadline
// the wait has no bound.
fn wait(
    arrivals: &Receiver<Arrival>,
    deadline: Option<Instant>,
    trace: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
) -> std::io::Result<Waited> {
    let left = || std::io::Error::other("the delegate's leader left no status");
    match std::iter::repeat(()).try_for_each(|()| {
        match deadline.map_or_else(
            || arrivals.recv().map_err(RecvTimeoutError::from),
            |deadline| arrivals.recv_timeout(deadline.saturating_duration_since(Instant::now())),
        ) {
            Ok(Arrival::Trace(piece)) => trace(&piece).map_or_else(
                |e| ControlFlow::Break(Ok(Waited::Refused(e))),
                ControlFlow::Continue,
            ),
            Ok(Arrival::Exited(status)) => ControlFlow::Break(Ok(Waited::Exited(status))),
            Err(RecvTimeoutError::Timeout) => ControlFlow::Break(Ok(Waited::Deadline)),
            Err(RecvTimeoutError::Disconnected) => ControlFlow::Break(Err(left())),
        }
    }) {
        ControlFlow::Break(waited) => waited,
        // An endless iterator ends only by a break; no status came.
        ControlFlow::Continue(()) => Err(left()),
    }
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
