use std::ffi::{CString, OsString};
use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Exit(i32),
    Signal(i32),
    Timeout,
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exit(code) => write!(f, "exit {code}"),
            Self::Signal(signal) => write!(f, "signal {signal}"),
            Self::Timeout => f.write_str("the time limit"),
        }
    }
}

pub const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub end: End,
    pub trace: Vec<u8>,
}

enum Limit {
    Within,
    Reached,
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

pub fn terminal() -> std::io::Result<Option<File>> {
    match OpenOptions::new().read(true).write(true).open("/dev/tty") {
        Ok(tty) => {
            Ok((unsafe { libc::tcgetpgrp(tty.as_raw_fd()) == libc::getpgrp() }).then_some(tty))
        }
        Err(e) if matches!(e.raw_os_error(), Some(libc::ENXIO | libc::ENOTTY)) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn run(
    dir: &Path,
    bytes: &[u8],
    context: Vec<u8>,
    limit: Duration,
    terminal: Option<&File>,
    lease: &File,
) -> std::io::Result<Ran> {
    let template = CString::new(dir.join("run.XXXXXX").into_os_string().into_vec())?.into_raw();
    let made = unsafe { libc::mkdtemp(template) };
    let named = unsafe { CString::from_raw(template) };
    let scratch = if made.is_null() {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(PathBuf::from(OsString::from_vec(named.into_bytes())))
    }?;
    let path = scratch.join("machine");
    let tty = terminal.map(AsRawFd::as_raw_fd);
    let held = lease.as_raw_fd();
    let ran = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&path)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| {
            let mut child = unsafe {
                Command::new(&path)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .pre_exec(move || {
                        let led = libc::fcntl(held, libc::F_SETFD, 0) != -1
                            && match tty {
                                Some(fd) => {
                                    libc::setpgid(0, 0) == 0 && {
                                        libc::signal(libc::SIGTTOU, libc::SIG_IGN);
                                        let given = libc::tcsetpgrp(fd, libc::getpid());
                                        libc::signal(libc::SIGTTOU, libc::SIG_DFL);
                                        given == 0
                                    }
                                }
                                None => libc::setsid() != -1,
                            };
                        led.then_some(()).ok_or_else(std::io::Error::last_os_error)
                    })
                    .spawn()
            }?;
            let group = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
            let mut sink = child
                .stdin
                .take()
                .ok_or_else(|| std::io::Error::other("spawned without a stdin pipe"))?;
            let mut pipe = child
                .stderr
                .take()
                .ok_or_else(|| std::io::Error::other("spawned without a stderr pipe"))?;
            let reader = std::thread::spawn(move || {
                let mut read = Vec::new();
                pipe.read_to_end(&mut read).map(|_| read)
            });
            let writer = std::thread::spawn(move || match sink.write_all(&context) {
                Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
                written => written,
            });
            let (exit, exits) = mpsc::channel();
            std::thread::spawn(move || exit.send(child.wait()));
            let ended = match exits.recv_timeout(limit) {
                Ok(status) => Ok((status, Limit::Within)),
                Err(e @ RecvTimeoutError::Disconnected) => Err(std::io::Error::other(e)),
                Err(RecvTimeoutError::Timeout) => signal(group, libc::SIGTERM)
                    .and_then(|()| match exits.recv_timeout(GRACE) {
                        Ok(status) => Ok(status),
                        Err(e @ RecvTimeoutError::Disconnected) => Err(std::io::Error::other(e)),
                        Err(RecvTimeoutError::Timeout) => signal(group, libc::SIGKILL)
                            .and_then(|()| exits.recv().map_err(std::io::Error::other)),
                    })
                    .map(|status| (status, Limit::Reached)),
            };
            signal(group, libc::SIGKILL)?;
            tty.map_or(Ok(()), |fd| {
                let taken = unsafe {
                    libc::signal(libc::SIGTTOU, libc::SIG_IGN);
                    let taken = libc::tcsetpgrp(fd, libc::getpgrp());
                    libc::signal(libc::SIGTTOU, libc::SIG_DFL);
                    taken
                };
                (taken == 0)
                    .then_some(())
                    .ok_or_else(std::io::Error::last_os_error)
            })?;
            let (status, limited) = ended?;
            let trace = reader.join().map_err(|panic| {
                std::io::Error::other(format!("the trace's reader panicked: {panic:?}"))
            })??;
            writer.join().map_err(|panic| {
                std::io::Error::other(format!("the context's writer panicked: {panic:?}"))
            })??;
            let status = status?;
            Ok(Ran {
                end: match (limited, status.code(), status.signal()) {
                    (Limit::Reached, _, _) => Ok(End::Timeout),
                    (Limit::Within, Some(code), _) => Ok(End::Exit(code)),
                    (Limit::Within, None, Some(signal)) => Ok(End::Signal(signal)),
                    (Limit::Within, None, None) => Err(std::io::Error::other(format!(
                        "{status}: neither an exit nor a signal"
                    ))),
                }?,
                trace,
            })
        });
    let removed = std::fs::remove_dir_all(&scratch);
    ran.and_then(|ran| removed.map(|()| ran))
}
