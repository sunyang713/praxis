use super::{Conn, Store, cas, log};
use crate::entry::Event;
use crate::graph::{self, Graph, unique};
use crate::query::{Term, query};
use crate::{Error, Result};
use rusqlite::{OptionalExtension, params};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::num::NonZeroI32;
use std::ops::ControlFlow;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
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

impl End {
    pub fn code(self) -> Option<i32> {
        match self {
            Self::Answered => Some(0),
            Self::Unanswered(Abort::Exit(code)) => Some(code.get()),
            Self::Unanswered(Abort::Signal(_) | Abort::Timeout(_)) => None,
        }
    }
}

pub const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Live,
    Ended,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Lease {
    claim: String,
    machine: String,
    token: i64,
    held: Held,
}

fn leases(conn: Conn<'_>) -> Result<Vec<Lease>> {
    conn.0
        .prepare(
            "SELECT claim, machine, token, expires > unixepoch('subsec') FROM lease
             ORDER BY started, machine",
        )?
        .query_map([], |r| {
            Ok(Lease {
                claim: r.get(0)?,
                machine: r.get(1)?,
                token: r.get(2)?,
                held: if r.get::<_, bool>(3)? {
                    Held::Live
                } else {
                    Held::Ended
                },
            })
        })?
        .collect::<rusqlite::Result<_>>()
        .map_err(Error::from)
}

fn live(leases: Vec<Lease>) -> BTreeSet<(String, String)> {
    leases
        .into_iter()
        .filter(|lease| lease.held == Held::Live)
        .map(|lease| (lease.claim, lease.machine))
        .collect()
}

pub fn at(store: &Store, event: Option<&str>, environment: Option<&str>) -> Result<Graph> {
    let (log, leases) = store.read(|conn| Ok((log::read(conn)?, leases(conn)?)))?;
    graph::read(&log, event, environment, live(leases))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    pub claim: String,
    pub machine: String,
    pub end: End,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reconciled {
    pub event: Option<String>,
    pub ended: Vec<Ended>,
}

pub struct Worker<'a> {
    pub name: &'a str,
    pub limit: Duration,
    pub now: fn() -> Instant,
}

struct Exit {
    end: End,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

enum Arrival {
    Trace(Vec<u8>),
    Exited(std::io::Result<ExitStatus>),
}

enum Waited {
    Exited(std::io::Result<ExitStatus>),
    Deadline,
    Refused(std::io::Error),
}

enum Limit {
    Within,
    Reached,
}

enum Pass {
    Again(Reconciled),
    Stopped(Reconciled),
}

fn wait(
    arrivals: &Receiver<Arrival>,
    deadline: Option<Instant>,
    now: &impl Fn() -> Instant,
    trace: &mut impl FnMut(&[u8]) -> std::io::Result<()>,
) -> std::io::Result<Waited> {
    let left = || std::io::Error::other("the machine's leader left no status");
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

pub fn reconcile(
    store: &mut Store,
    event: Option<&str>,
    environment: &str,
    term: &Term,
    worker: &Worker<'_>,
) -> Result<Reconciled> {
    let start = Reconciled {
        event: event.map(str::to_owned),
        ended: Vec::new(),
    };
    match std::iter::repeat(()).try_fold(start, |done, ()| {
        let passed = (|| -> Result<Pass> {
            let (log, held) = store.read(|conn| Ok((log::read(conn)?, leases(conn)?)))?;
            let graph = graph::read(&log, done.event.as_deref(), Some(environment), live(held))?;
            let named = query(&graph, term).map_err(|unknown| Error::Query(unknown.to_string()))?;
            let next = graph
                .pending
                .iter()
                .filter(|(claim, machine)| {
                    named.contains(claim)
                        && !graph.leases.contains(&(claim.clone(), machine.clone()))
                        && !done
                            .ended
                            .iter()
                            .any(|ended| ended.claim == *claim && ended.machine == *machine)
                })
                .map(|(claim, machine)| {
                    cas::get(store.conn(), machine)
                        .map(|bytes| bytes.map(|bytes| (claim.clone(), machine.clone(), bytes)))
                })
                .find_map(Result::transpose)
                .transpose()?;
            let Some((claim, machine, bytes)) = next else {
                return Ok(Pass::Stopped(done));
            };
            let input = crate::context::context(&graph.claims, &claim)
                .ok_or_else(|| Error::NoClaim(claim.clone()))?;
            let context = cas::put(store.conn(), &input)?;
            let token: Option<i64> = store
                .conn()
                .0
                .query_row(
                    "INSERT INTO lease (claim, machine, holder, token, expires, started)
                     VALUES (?1, ?2, ?3, 1, unixepoch('subsec') + ?4,
                             strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
                     ON CONFLICT (claim, machine) DO UPDATE
                       SET holder = excluded.holder, token = lease.token + 1,
                           expires = excluded.expires, started = excluded.started
                       WHERE lease.expires <= unixepoch('subsec')
                     RETURNING token",
                    params![
                        claim,
                        machine,
                        worker.name,
                        (worker.limit + GRACE).as_secs_f64()
                    ],
                    |r| r.get(0),
                )
                .optional()?;
            let Some(token) = token else {
                return Ok(Pass::Again(done));
            };
            let path = store.dir.join(format!("{claim}.{machine}.{token}"));
            let now = worker.now;
            let mut piece = |piece: &[u8]| {
                store
                    .conn()
                    .0
                    .execute(
                        "INSERT INTO trace (claim, machine, token, bytes) VALUES (?1, ?2, ?3, ?4)",
                        params![claim, machine, token, piece],
                    )
                    .map(drop)
                    .map_err(std::io::Error::other)
            };
            let ran = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o700)
                .open(&path)
                .and_then(|mut file| file.write_all(&bytes))
                .and_then(|()| {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))
                })
                .and_then(|()| {
                    let mut child = Command::new(&path)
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
                                                        std::io::Error::other(format!(
                                                            "the trace's reader: {e}"
                                                        ))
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
                    let ended = wait(&arrivals, Some(now() + worker.limit), &now, &mut piece)
                        .and_then(|waited| match waited {
                            Waited::Deadline => signal(group, libc::SIGTERM)
                                .and_then(|()| {
                                    wait(&arrivals, Some(now() + GRACE), &now, &mut piece)
                                })
                                .and_then(|waited| match waited {
                                    Waited::Deadline => signal(group, libc::SIGKILL)
                                        .and_then(|()| wait(&arrivals, None, &now, &mut piece)),
                                    Waited::Exited(_) | Waited::Refused(_) => Ok(waited),
                                })
                                .map(|waited| (waited, Limit::Reached)),
                            Waited::Exited(_) | Waited::Refused(_) => Ok((waited, Limit::Within)),
                        });
                    signal(group, libc::SIGKILL)?;
                    let (waited, limited) = ended?;
                    let status = match waited {
                        Waited::Exited(status) => status,
                        Waited::Refused(refused) => Err(
                            match wait(&arrivals, None, &now, &mut |_: &[u8]| Ok(()))
                                .and_then(|_| signal(group, libc::SIGKILL))
                            {
                                Ok(()) => refused,
                                Err(e) => std::io::Error::other(format!(
                                    "{refused}; then ending the group: {e}"
                                )),
                            },
                        ),
                        Waited::Deadline => Err(std::io::Error::other(format!(
                            "leader {group} left no status"
                        ))),
                    };
                    arrivals
                        .iter()
                        .map(|arrival| match arrival {
                            Arrival::Trace(bytes) => piece(&bytes),
                            Arrival::Exited(_) => Ok(()),
                        })
                        .collect::<std::io::Result<Vec<()>>>()?;
                    let [stdout, stderr] = readers.map(|reader| {
                        reader.join().map_err(|panic| {
                            std::io::Error::other(format!("pipe reader panicked: {panic:?}"))
                        })?
                    });
                    writer.join().map_err(|panic| {
                        std::io::Error::other(format!("stdin writer panicked: {panic:?}"))
                    })??;
                    let status = status?;
                    let ended = status
                        .code()
                        .map(Status::Exit)
                        .or_else(|| status.signal().map(Status::Signal))
                        .ok_or_else(|| {
                            std::io::Error::other(format!("{status}: neither an exit nor a signal"))
                        })?;
                    Ok(Exit {
                        end: match (limited, ended) {
                            (Limit::Reached, ended) => End::Unanswered(Abort::Timeout(ended)),
                            (Limit::Within, Status::Exit(code)) => NonZeroI32::new(code)
                                .map_or(End::Answered, |code| End::Unanswered(Abort::Exit(code))),
                            (Limit::Within, Status::Signal(signal)) => {
                                End::Unanswered(Abort::Signal(signal))
                            }
                        },
                        stdout: stdout?,
                        stderr: stderr?,
                    })
                });
            let removed = std::fs::remove_file(&path);
            let recorded = ran
                .and_then(|exit| removed.map(|()| exit))
                .map_err(Error::from)
                .and_then(|exit| {
                    exit.end
                        .code()
                        .map(|code| {
                            let trace = cas::put(store.conn(), &exit.stderr)?;
                            let answer = cas::put(store.conn(), &exit.stdout)?;
                            store.write(|conn| {
                                let (_, act, entry) = log::executed(
                                    conn,
                                    log::Ran {
                                        machine: &machine,
                                        claim: &claim,
                                        code,
                                        context: context.clone(),
                                        trace,
                                        answer,
                                    },
                                )?;
                                let written = Event::new(done.event.iter().cloned().collect(), act);
                                log::append(conn, &[(written.clone(), Some(entry))])
                                    .map(|()| written.id)
                            })
                        })
                        .transpose()
                        .map(|event| (event.or_else(|| done.event.clone()), exit.end))
                });
            let released = store
                .conn()
                .0
                .execute(
                    "UPDATE lease SET expires = unixepoch('subsec')
                     WHERE claim = ?1 AND machine = ?2 AND token = ?3
                       AND expires > unixepoch('subsec')",
                    params![claim, machine, token],
                )
                .map(drop)
                .map_err(Error::from);
            match (recorded, released) {
                (Ok((event, end)), Ok(())) => Ok(Pass::Again(Reconciled {
                    event,
                    ended: done
                        .ended
                        .into_iter()
                        .chain([Ended {
                            claim,
                            machine,
                            end,
                        }])
                        .collect(),
                })),
                (Err(first), Ok(())) => Err(first),
                (Ok(_), Err(release)) => Err(release),
                (Err(first), Err(release)) => Err(Error::Unreleased {
                    first: Box::new(first),
                    release: Box::new(release),
                }),
            }
        })();
        match passed {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(Pass::Stopped(done)) => ControlFlow::Break(Ok(done)),
            Ok(Pass::Again(done)) => ControlFlow::Continue(done),
        }
    }) {
        ControlFlow::Break(reconciled) => reconciled,
        ControlFlow::Continue(done) => Ok(done),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    Execution(String),
    Claim(String),
}

enum Flow {
    Open,
    Closed,
}

fn written(out: &mut impl Write, bytes: &[u8]) -> Result<Flow> {
    match out.write_all(bytes).and_then(|()| out.flush()) {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(Flow::Closed),
        Err(e) => Err(Error::Io(e)),
        Ok(()) => Ok(Flow::Open),
    }
}

pub fn trace(store: &Store, of: &Of, tick: Duration, mut out: impl Write) -> Result<()> {
    let log = store.read(log::read)?;
    match of {
        Of::Execution(id) => {
            let execution = unique(log.executions.keys(), id)
                .and_then(|id| log.executions.get(&id))
                .ok_or_else(|| Error::NoExecution(id.clone()))?;
            let bytes = store
                .read(|conn| cas::get(conn, &execution.trace))?
                .ok_or_else(|| Error::NoExecution(execution.id.clone()))?;
            written(&mut out, &bytes).map(drop)
        }
        Of::Claim(claim) => {
            let whole = graph::history(
                &log,
                &log.events.iter().map(|event| event.id.clone()).collect(),
            );
            let claim =
                graph::resolve(&whole, claim).ok_or_else(|| Error::NoClaim(claim.clone()))?;
            match std::iter::repeat(()).try_fold(
                (None, 0),
                |(began, sent): (Option<Lease>, usize), ()| {
                    let last = leases(store.conn()).and_then(|leases| {
                        leases
                            .into_iter()
                            .rev()
                            .find(|lease| lease.claim == claim)
                            .map(|lease| {
                                store
                                    .conn()
                                    .0
                                    .prepare(
                                        "SELECT bytes FROM trace
                                         WHERE claim = ?1 AND machine = ?2 AND token = ?3
                                         ORDER BY id",
                                    )?
                                    .query_map(
                                        params![lease.claim, lease.machine, lease.token],
                                        |r| r.get::<_, Vec<u8>>(0),
                                    )?
                                    .collect::<rusqlite::Result<Vec<Vec<u8>>>>()
                                    .map(|pieces| (lease, pieces.concat()))
                                    .map_err(Error::from)
                            })
                            .transpose()
                    });
                    match last {
                        Err(e) => ControlFlow::Break(Err(e)),
                        Ok(None) => ControlFlow::Break(Ok(())),
                        Ok(Some((lease, _)))
                            if began.as_ref().is_some_and(|first| {
                                (&first.machine, first.token) != (&lease.machine, lease.token)
                            }) =>
                        {
                            ControlFlow::Break(Ok(()))
                        }
                        Ok(Some((lease, bytes))) => {
                            match written(&mut out, bytes.get(sent..).unwrap_or(&[])) {
                                Err(e) => ControlFlow::Break(Err(e)),
                                Ok(Flow::Closed) => ControlFlow::Break(Ok(())),
                                Ok(Flow::Open) => match lease.held {
                                    Held::Ended => ControlFlow::Break(Ok(())),
                                    Held::Live => {
                                        std::thread::sleep(tick);
                                        ControlFlow::Continue((Some(lease), bytes.len()))
                                    }
                                },
                            }
                        }
                    }
                },
            ) {
                ControlFlow::Break(followed) => followed,
                ControlFlow::Continue(_) => Ok(()),
            }
        }
    }
}
