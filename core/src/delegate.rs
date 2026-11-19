use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::num::NonZeroI32;
use std::ops::ControlFlow;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Answered,
    Unanswered(Abort),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abort {
    Exit(NonZeroI32),
    Signal(i32),
    Timeout(Status),
}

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

pub const GRACE: Duration = Duration::from_secs(2);

enum Arrival {
    Trace(Vec<u8>),
    Exited(std::io::Result<ExitStatus>),
}

enum Waited {
    Exited(std::io::Result<ExitStatus>),
    Deadline,
    Refused(std::io::Error),
}

pub fn run(
    mut command: Command,
    input: Vec<u8>,
    limit: Duration,
    now: impl Fn() -> Instant,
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
    let writer = std::thread::spawn(move || match sink.write_all(&input) {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        written => written,
    });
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
    let ended =
        wait(&arrivals, Some(now() + limit), &now, &mut trace).and_then(|waited| match waited {
            Waited::Deadline => signal(group, libc::SIGTERM)
                .and_then(|()| wait(&arrivals, Some(now() + GRACE), &now, &mut trace))
                .and_then(|waited| match waited {
                    Waited::Deadline => signal(group, libc::SIGKILL)
                        .and_then(|()| wait(&arrivals, None, &now, &mut trace)),
                    Waited::Exited(_) | Waited::Refused(_) => Ok(waited),
                })
                .map(|waited| (waited, true)),
            Waited::Exited(_) | Waited::Refused(_) => Ok((waited, false)),
        });
    signal(group, libc::SIGKILL)?;
    let (waited, timed_out) = ended?;
    let exited = match waited {
        Waited::Exited(status) => status,
        Waited::Refused(refused) => Err(
            match wait(&arrivals, None, &now, &mut |_: &[u8]| Ok(()))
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
    arrivals
        .iter()
        .map(|arrival| match arrival {
            Arrival::Trace(piece) => trace(&piece),
            Arrival::Exited(_) => Ok(()),
        })
        .collect::<Result<Vec<()>, _>>()?;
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

fn wait(
    arrivals: &Receiver<Arrival>,
    deadline: Option<Instant>,
    now: &impl Fn() -> Instant,
    trace: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
) -> std::io::Result<Waited> {
    let left = || std::io::Error::other("the delegate's leader left no status");
    match std::iter::repeat(()).try_for_each(|()| {
        match deadline.map_or_else(
            || arrivals.recv().map_err(RecvTimeoutError::from),
            |deadline| arrivals.recv_timeout(deadline.saturating_duration_since(now())),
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
        ControlFlow::Continue(()) => Err(left()),
    }
}

fn signal(group: libc::pid_t, sig: libc::c_int) -> std::io::Result<()> {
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
