use crate::cas;
use crate::context::{context, encode, records};
use crate::graph::{self, Token, Work};
use crate::store::{self, Store};
use crate::{Error, Result};
use rusqlite::{OptionalExtension, params};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::num::NonZeroI32;
use std::ops::ControlFlow;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub abbrev: String,
    pub client: Option<String>,
}

pub fn execute(
    store: &mut Store,
    claim: &str,
    by: &Interface,
    code: i32,
    answer: &[u8],
) -> Result<String> {
    let claim = graph::resolve(&store.conn, claim)?;
    let read = encode(&context(&store.conn, &claim)?);
    let label = format!("{} {}", by.name, by.abbrev);
    let machine = records(
        std::iter::once(("interface", label.as_bytes()))
            .chain(by.client.iter().map(|client| ("client", client.as_bytes()))),
    );
    let answer = cas::put(&store.conn, answer)?.to_string();
    let work = Work {
        machine: cas::put(&store.conn, &machine)?.to_string(),
        context: cas::put(&store.conn, &read)?.to_string(),
        trace: answer.clone(),
        answer,
    };
    graph::record(&mut store.conn, None, &claim, &work, code)
}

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

pub const GRACE: Duration = Duration::from_secs(2);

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

pub(crate) const ACQUIRE: &str = "
INSERT INTO token (claim, machine, holder, epoch, expires, started, entry)
SELECT ?1, ?2, ?3, 1, unixepoch('subsec') + ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
       coalesce(max(id), 0) FROM queue WHERE true
ON CONFLICT (claim, machine) DO UPDATE
  SET holder = excluded.holder, epoch = token.epoch + 1, expires = excluded.expires,
      started = excluded.started, entry = excluded.entry
  WHERE token.expires <= unixepoch('subsec')
RETURNING epoch";

pub fn reconcile(
    store: &mut Store,
    holder: &str,
    limit: Duration,
    now: fn() -> Instant,
) -> Result<Vec<(String, String, End)>> {
    let machines = store::machines(store)?;
    match std::iter::repeat(()).try_fold(Vec::new(), |ended: Vec<(String, String, End)>, ()| {
        let next = store
            .conn
            .unchecked_transaction()
            .map_err(Error::from)
            .and_then(|tx| {
                let live = graph::live(&tx)?;
                tx.commit()?;
                Ok(live
                    .queued
                    .into_iter()
                    .filter(|entry| !live.leased.contains(entry))
                    .find_map(|(claim, machine)| {
                        machines
                            .get(&machine)
                            .cloned()
                            .map(|path| (claim, machine, path))
                    }))
            });
        match next.and_then(|next| {
            next.map(|(claim, machine, path): (String, String, PathBuf)| {
                let conn = &mut store.conn;
                let input = encode(&context(conn, &claim)?);
                let script = cas::put(conn, &std::fs::read(&path)?)?.to_string();
                let read = cas::put(conn, &input)?.to_string();
                let lease = limit + GRACE;
                let token = conn
                    .query_row(
                        ACQUIRE,
                        params![claim, script, holder, lease.as_secs_f64()],
                        |r| r.get(0),
                    )
                    .optional()?
                    .map(|epoch| Token {
                        claim: claim.clone(),
                        machine: script.clone(),
                        epoch,
                    })
                    .ok_or_else(|| Error::Held(claim.clone()))?;
                let exited = {
                    let mut trace = |piece: &[u8]| {
                        conn.execute(
                            "INSERT INTO trace (claim, machine, epoch, bytes) VALUES (?1, ?2, ?3, ?4)",
                            params![token.claim, token.machine, token.epoch, piece],
                        )
                        .map(drop)
                        .map_err(std::io::Error::other)
                    };
                    (|| -> std::io::Result<Exit> {
                        let mut child = Command::new(&path)
                            .process_group(0)
                            .stdin(Stdio::piped())
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped())
                            .spawn()?;
                        let group =
                            libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
                        let mut sink = child.stdin.take().ok_or_else(|| {
                            std::io::Error::other("spawned without a stdin pipe")
                        })?;
                        let out = child.stdout.take().ok_or_else(|| {
                            std::io::Error::other("spawned without a stdout pipe")
                        })?;
                        let err = child.stderr.take().ok_or_else(|| {
                            std::io::Error::other("spawned without a stderr pipe")
                        })?;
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
                                            .map(|piece| {
                                                (!piece.is_empty()).then(|| piece.to_vec())
                                            })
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
                        let ended = wait(&arrivals, Some(now() + limit), &now, &mut trace)
                            .and_then(|waited| match waited {
                                Waited::Deadline => signal(group, libc::SIGTERM)
                                    .and_then(|()| {
                                        wait(&arrivals, Some(now() + GRACE), &now, &mut trace)
                                    })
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
                                Arrival::Trace(piece) => trace(&piece),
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
                                std::io::Error::other(format!(
                                    "{status}: neither an exit nor a signal"
                                ))
                            })?;
                        Ok(Exit {
                            end: match (timed_out, ended) {
                                (true, ended) => End::Unanswered(Abort::Timeout(ended)),
                                (false, Status::Exit(code)) => NonZeroI32::new(code)
                                    .map_or(End::Answered, |code| {
                                        End::Unanswered(Abort::Exit(code))
                                    }),
                                (false, Status::Signal(signal)) => {
                                    End::Unanswered(Abort::Signal(signal))
                                }
                            },
                            stdout: stdout?,
                            stderr: stderr?,
                        })
                    })()
                };
                let recorded = exited.map_err(Error::from).and_then(|exit| {
                    match exit.end {
                        End::Answered => Some(0),
                        End::Unanswered(Abort::Exit(code)) => Some(code.get()),
                        End::Unanswered(Abort::Signal(_) | Abort::Timeout(_)) => None,
                    }
                    .map(|code| {
                        let work = Work {
                            machine: script.clone(),
                            context: read.clone(),
                            trace: cas::put(conn, &exit.stderr)?.to_string(),
                            answer: cas::put(conn, &exit.stdout)?.to_string(),
                        };
                        conn.execute(
                            "UPDATE token SET expires = unixepoch('subsec') + ?4
                             WHERE claim = ?1 AND machine = ?2 AND epoch = ?3
                               AND expires > unixepoch('subsec')",
                            params![token.claim, token.machine, token.epoch, lease.as_secs_f64()],
                        )
                        .map_err(Error::from)
                        .and_then(|n| {
                            (n == 1)
                                .then_some(())
                                .ok_or_else(|| Error::Lapsed(token.claim.clone()))
                        })?;
                        graph::record(conn, Some(&token), &claim, &work, code)
                    })
                    .transpose()
                    .map(|_| exit.end)
                });
                let released = conn
                    .execute(
                        "UPDATE token SET expires = unixepoch('subsec')
                         WHERE claim = ?1 AND machine = ?2 AND epoch = ?3
                           AND expires > unixepoch('subsec')",
                        params![token.claim, token.machine, token.epoch],
                    )
                    .map_err(Error::from)
                    .and_then(|n| {
                        (n == 1)
                            .then_some(())
                            .ok_or_else(|| Error::Lapsed(token.claim.clone()))
                    });
                match (recorded, released) {
                    (Ok(end), Ok(())) => Ok((claim, machine, end)),
                    (Ok(_), Err(release)) | (Err(release), Ok(())) => Err(release),
                    (Err(first), Err(release)) => Err(Error::Unreleased {
                        first: Box::new(first),
                        release: Box::new(release),
                    }),
                }
            })
            .transpose()
        }) {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(None) => ControlFlow::Break(Ok(ended)),
            Ok(Some(one)) => ControlFlow::Continue(ended.into_iter().chain([one]).collect()),
        }
    }) {
        ControlFlow::Break(reconciled) => reconciled,
        ControlFlow::Continue(ended) => Ok(ended),
    }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    Execution(String),
    Claim(String),
}

pub fn trace(store: &Store, of: &Of, tick: Duration, mut out: impl Write) -> Result<()> {
    match of {
        Of::Execution(id) => {
            let bytes: Vec<u8> = store
                .conn
                .query_row(
                    "SELECT b.content FROM log_execute e JOIN blobs b ON b.hash = e.trace
                     WHERE e.id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or_else(|| Error::Missing(id.clone()))?;
            match out.write_all(&bytes).and_then(|()| out.flush()) {
                Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
                written => written.map_err(Error::Io),
            }
        }
        Of::Claim(claim) => {
            let claim = graph::resolve(&store.conn, claim)?;
            type Began = Option<(String, i64)>;
            match std::iter::repeat(()).try_fold(
                (None, 0),
                |(began, written): (Began, usize), ()| {
                    let read = store
                        .conn
                        .prepare(
                            "SELECT k.machine, k.epoch, k.expires > unixepoch('subsec'), t.bytes
                             FROM (SELECT * FROM token WHERE claim = ?1
                                   ORDER BY started DESC, machine LIMIT 1) k
                             LEFT JOIN trace t
                               ON t.claim = k.claim AND t.machine = k.machine
                              AND t.epoch = k.epoch
                             ORDER BY t.id",
                        )
                        .and_then(|mut statement| {
                            statement
                                .query_map([&claim], |r| {
                                    Ok((
                                        r.get::<_, String>(0)?,
                                        r.get::<_, i64>(1)?,
                                        r.get::<_, bool>(2)?,
                                        r.get::<_, Option<Vec<u8>>>(3)?,
                                    ))
                                })?
                                .collect::<rusqlite::Result<Vec<_>>>()
                        })
                        .map(|rows| {
                            rows.first().map(|(machine, epoch, live, _)| {
                                (
                                    machine.clone(),
                                    *epoch,
                                    *live,
                                    rows.iter()
                                        .filter_map(|(_, _, _, piece)| piece.as_deref())
                                        .collect::<Vec<&[u8]>>()
                                        .concat(),
                                )
                            })
                        });
                    match read {
                        Err(e) => ControlFlow::Break(Err(Error::from(e))),
                        Ok(None) => ControlFlow::Break(Ok(())),
                        Ok(Some((machine, epoch, _, _)))
                            if began
                                .as_ref()
                                .is_some_and(|first| *first != (machine.clone(), epoch)) =>
                        {
                            ControlFlow::Break(Ok(()))
                        }
                        Ok(Some((machine, epoch, live, bytes))) => match out
                            .write_all(bytes.get(written..).unwrap_or(&[]))
                            .and_then(|()| out.flush())
                        {
                            Err(e) if e.kind() == ErrorKind::BrokenPipe => {
                                ControlFlow::Break(Ok(()))
                            }
                            Err(e) => ControlFlow::Break(Err(Error::Io(e))),
                            Ok(()) if !live => ControlFlow::Break(Ok(())),
                            Ok(()) => {
                                std::thread::sleep(tick);
                                ControlFlow::Continue((Some((machine, epoch)), bytes.len()))
                            }
                        },
                    }
                },
            ) {
                ControlFlow::Break(followed) => followed,
                ControlFlow::Continue(_) => Ok(()),
            }
        }
    }
}
