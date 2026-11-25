use super::{Effect, Input, Page, Read, State, Time, Write, update};
use praxis_core::{Interface, Parts, Point, Store, at, claim, enqueue, execute, revise};
use std::error::Error;
use std::fs;
use std::ops::ControlFlow;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

pub struct Shell {
    pub praxis: PathBuf,
    pub root: PathBuf,
    pub home: PathBuf,
    pub focus: PathBuf,
    pub by: Interface,
    pub page: Sender<Page>,
}

pub fn read(store: &Store, focus: &Path, time: Time) -> Result<Read, Box<dyn Error>> {
    Ok(Read {
        graph: at(
            store,
            match time {
                Time::Live => Point::Live,
                Time::At(seq) => Point::At(seq),
            },
            &|_| true,
        )?,
        focus: fs::read_to_string(focus)?
            .lines()
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect(),
    })
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let answer = match pending.next() {
            None => return ControlFlow::Break(Some(state)),
            Some(Effect::Quit) => return ControlFlow::Break(None),
            Some(Effect::Read(time)) => Some(
                read(store, &shell.focus, time)
                    .map_or_else(|e| Input::Failed(e.to_string()), Input::Read),
            ),
            Some(Effect::Write(write)) => match write {
                Write::Claim(statement) => claim(
                    store,
                    &Parts {
                        statement: statement.into_bytes(),
                        ..Parts::default()
                    },
                )
                .map(Some),
                Write::Revise { of, statement } => revise(
                    store,
                    &Parts {
                        statement: statement.into_bytes(),
                        ..Parts::default()
                    },
                    &of,
                )
                .map(Some),
                Write::Accept(claim) => execute(store, &claim, &shell.by, 0, &[]).map(|_| None),
            }
            .map_or_else(
                |e| Some(Input::Failed(e.to_string())),
                |created| created.map(Input::Created),
            ),
            Some(Effect::Page(execution)) => shell
                .page
                .send(Page::Execution(execution))
                .err()
                .map(|e| Input::Failed(e.to_string())),
            Some(Effect::Follow(claim)) => shell
                .page
                .send(Page::Follow(claim))
                .err()
                .map(|e| Input::Failed(e.to_string())),
            Some(Effect::Focus(ids)) => fs::write(
                &shell.focus,
                ids.iter().map(|id| format!("{id}\n")).collect::<String>(),
            )
            .err()
            .map(|e| Input::Failed(e.to_string())),
            Some(Effect::Enqueue(claims)) => at(store, Point::Live, &|_| true)
                .map_err(|e| e.to_string())
                .and_then(|graph| {
                    let entries: Vec<(String, String)> = claims
                        .iter()
                        .flat_map(|claim| {
                            graph
                                .machines
                                .keys()
                                .map(move |machine| (claim.clone(), machine.clone()))
                        })
                        .collect();
                    if entries.is_empty() {
                        Err(format!(
                            "no machine in {} to queue for",
                            store.dir.join("machines").display()
                        ))
                    } else {
                        enqueue(store, &entries).map_err(|e| e.to_string())
                    }
                })
                .err()
                .map(Input::Failed),
            Some(Effect::Reconcile) => Command::new(&shell.praxis)
                .arg("work")
                .arg("--store")
                .arg(&shell.root)
                .env("HOME", &shell.home)
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map(|mut child| std::thread::spawn(move || child.wait()))
                .map_err(|e| format!("{}: {e}", shell.praxis.display()))
                .err()
                .map(Input::Failed),
        };
        ControlFlow::Continue(match answer {
            Some(input) => {
                let (state, effects) = update(state, input);
                (state, effects.into_iter().chain(pending).collect())
            }
            None => (state, pending.collect()),
        })
    }) {
        ControlFlow::Break(ended) => ended,
        ControlFlow::Continue((state, _)) => Some(state),
    }
}
