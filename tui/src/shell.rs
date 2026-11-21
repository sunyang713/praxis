use crate::{Effect, Input, Page, Read, State, Time, Write, update};
use praxis_core::standing;
use praxis_core::store::{self, Connection, Live, Parts};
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
    let log = store::log(conn)?;
    let (seq, live) = match time {
        Time::Live => (i64::MAX, store::live(conn)?),
        Time::At(seq) => (seq, Live::default()),
    };
    Ok(Read {
        graph: standing::at(&log, seq, &|_| true),
        live,
        log,
        focus: fs::read_to_string(focus)?
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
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
                    Write::Claim(statement) => store::claim(
                        conn,
                        &Parts {
                            statement: statement.into_bytes(),
                            ..Parts::default()
                        },
                    )
                    .map(Some)
                    .map_err(store::Error::from),
                    Write::Revise { of, statement } => store::revise(
                        conn,
                        &Parts {
                            statement: statement.into_bytes(),
                            ..Parts::default()
                        },
                        &of,
                    )
                    .map(Some)
                    .map_err(store::Error::from),
                    Write::Accept(claim) => {
                        store::execute(conn, &claim, &shell.machine, 0, &[]).map(|_| None)
                    }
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
            Effect::Enqueue(claims) => {
                let folder = shell.home.join(".praxis").join("machines");
                match store::machines(&folder)
                    .map_err(|e| format!("{}: {e}", folder.display()))
                    .and_then(|machines| {
                        let entries: Vec<(String, String)> = claims
                            .iter()
                            .flat_map(|claim| {
                                machines
                                    .keys()
                                    .map(move |machine| (claim.clone(), machine.clone()))
                            })
                            .collect();
                        if entries.is_empty() {
                            Err(format!("no machine in {} to queue for", folder.display()))
                        } else {
                            store::enqueue(conn, &entries).map_err(|e| e.to_string())
                        }
                    })
                    .err()
                {
                    Some(message) => perform(conn, shell, state, Input::Failed(message)),
                    None => Some(state),
                }
            }
            Effect::Reconcile => match Command::new(&shell.praxis)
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
