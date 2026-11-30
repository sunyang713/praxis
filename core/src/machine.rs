use std::ffi::{CString, OsString};
use std::io::{ErrorKind, Read, Write};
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

pub const GRACE: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    pub end: End,
    pub trace: Vec<u8>,
    pub printed: Vec<u8>,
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

pub(crate) fn run(
    dir: &Path,
    bytes: &[u8],
    input: Vec<u8>,
    limit: Option<Duration>,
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
    let ran = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o700)
        .open(&path)
        .and_then(|mut file| file.write_all(bytes))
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
            let readers = [
                child
                    .stdout
                    .take()
                    .map(|out| -> Box<dyn Read + Send> { Box::new(out) }),
                child
                    .stderr
                    .take()
                    .map(|err| -> Box<dyn Read + Send> { Box::new(err) }),
            ]
            .map(|pipe| {
                pipe.map(|mut pipe| {
                    std::thread::spawn(move || {
                        let mut read = Vec::new();
                        pipe.read_to_end(&mut read).map(|_| read)
                    })
                })
            });
            let writer = std::thread::spawn(move || match sink.write_all(&input) {
                Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
                written => written,
            });
            let (exit, exits) = mpsc::channel();
            std::thread::spawn(move || exit.send(child.wait()));
            let ended = match limit.map_or_else(
                || exits.recv().map_err(RecvTimeoutError::from),
                |limit| exits.recv_timeout(limit),
            ) {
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
            let (status, limited) = ended?;
            let [printed, trace] = readers.map(|reader| {
                reader
                    .ok_or_else(|| std::io::Error::other("spawned without an output pipe"))
                    .and_then(|reader| {
                        reader.join().map_err(|panic| {
                            std::io::Error::other(format!(
                                "a reader of the machine's output panicked: {panic:?}"
                            ))
                        })?
                    })
            });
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
                trace: trace?,
                printed: printed?,
            })
        });
    let removed = std::fs::remove_dir_all(&scratch);
    ran.and_then(|ran| removed.map(|()| ran))
}
