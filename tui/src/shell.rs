use crate::{Effect, Input, Page, Read, State, Time, Write, update};
use praxis_core::store::{self, Connection};
use std::error::Error;
use std::fs;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

pub struct Shell {
    pub praxis: PathBuf,
    pub root: PathBuf,
    pub home: PathBuf,
    pub focus: PathBuf,
    pub machine: Vec<u8>,
    pub ran: Sender<Input>,
    pub page: Sender<Page>,
}

pub fn read(conn: &Connection, focus: &Path, time: Time) -> Result<Read, Box<dyn Error>> {
    let snapshot = match time {
        Time::Live => store::snapshot(conn)?,
        Time::At(seq) => store::at(conn, seq)?,
    };
    Ok(Read {
        proofs: store::proofs(conn, &snapshot)?,
        log: store::log(conn)?,
        work: store::work(conn)?,
        focus: fs::read_to_string(focus)?
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
        snapshot,
    })
}

pub fn perform(conn: &mut Connection, shell: &Shell, state: State, input: Input) -> Option<State> {
    let (state, effects) = update(state, input);
    effects
        .into_iter()
        .try_fold(state, |state, effect| match effect {
            Effect::Quit => None,
            Effect::Read(time) => {
                let input = read(conn, &shell.focus, time)
                    .map_or_else(|e| Input::Failed(e.to_string()), Input::Read);
                perform(conn, shell, state, input)
            }
            Effect::Write(write) => {
                let wrote = match write {
                    Write::Claim(request) => store::claim(conn, &request)
                        .map(Some)
                        .map_err(store::Error::from),
                    Write::Compose { on, plan } => store::compose(conn, &on, &plan)
                        .map(|created| created.into_iter().next())
                        .map_err(store::Error::from),
                    Write::Revise { claim, request } => store::revise(conn, &claim, &request)
                        .map(|()| None)
                        .map_err(store::Error::from),
                    Write::Prove {
                        claim,
                        proof,
                        started,
                    } => store::prove(conn, &claim, &shell.machine, &proof, started as f64)
                        .map(|()| None),
                    Write::Accept(claim) => store::accept(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                    Write::Reject(claim) => store::reject(conn, &claim)
                        .map(|()| None)
                        .map_err(store::Error::from),
                };
                match wrote.map_or_else(
                    |e| Some(Input::Failed(e.to_string())),
                    |created| created.map(Input::Created),
                ) {
                    Some(input) => perform(conn, shell, state, input),
                    None => Some(state),
                }
            }
            Effect::Page(hash) => match store::blob(conn, &hash)
                .map_err(|e| e.to_string())
                .and_then(|bytes| {
                    shell
                        .page
                        .send(Page::Bytes(bytes))
                        .map_err(|e| e.to_string())
                })
                .err()
            {
                Some(message) => perform(conn, shell, state, Input::Failed(message)),
                None => Some(state),
            },
            Effect::Follow(claim) => match shell.page.send(Page::Follow(claim)).err() {
                Some(e) => perform(conn, shell, state, Input::Failed(e.to_string())),
                None => Some(state),
            },
            Effect::Focus(ids) => match fs::write(
                &shell.focus,
                ids.iter().map(|id| format!("{id}\n")).collect::<String>(),
            )
            .err()
            {
                Some(e) => perform(conn, shell, state, Input::Failed(e.to_string())),
                None => Some(state),
            },
            Effect::Enqueue(claims) => match store::enqueue(conn, &claims).err() {
                Some(e) => perform(conn, shell, state, Input::Failed(e.to_string())),
                None => Some(state),
            },
            Effect::Drain => match Command::new(&shell.praxis)
                .arg("work")
                .arg("--store")
                .arg(&shell.root)
                .env("HOME", &shell.home)
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map(|child| {
                    let ran = shell.ran.clone();
                    std::thread::spawn(move || {
                        let said = child.wait_with_output().map_or_else(
                            |e| format!("{e}"),
                            |output| {
                                let lines: Vec<String> = [&output.stdout, &output.stderr]
                                    .into_iter()
                                    .flat_map(|bytes| {
                                        String::from_utf8_lossy(bytes)
                                            .lines()
                                            .map(str::trim)
                                            .filter(|line| !line.is_empty())
                                            .map(str::to_owned)
                                            .collect::<Vec<_>>()
                                    })
                                    .collect();
                                if lines.is_empty() {
                                    output.status.to_string()
                                } else {
                                    lines.join("; ")
                                }
                            },
                        );
                        ran.send(Input::Ran(said))
                    });
                })
                .map_err(|e| format!("{}: {e}", shell.praxis.display()))
                .err()
            {
                Some(message) => perform(conn, shell, state, Input::Failed(message)),
                None => Some(state),
            },
        })
}
