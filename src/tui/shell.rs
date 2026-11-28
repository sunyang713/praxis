use super::{Effect, Input, Read, State, Time, Word, Write, update};
use crate::Person;
use praxis_core::{At, Clock, Executed, Parts, Revision, Store, assign, claim, revise};
use std::collections::BTreeSet;
use std::error::Error;
use std::ops::ControlFlow;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

pub struct Shell {
    pub praxis: PathBuf,
    pub root: PathBuf,
    pub home: PathBuf,
    pub start: PathBuf,
    pub person: Result<Person, String>,
    pub clock: Clock,
    pub page: Sender<String>,
}

pub fn read(store: &Store, shell: &Shell, tag: &str, time: &Time) -> Result<Read, Box<dyn Error>> {
    Ok(Read {
        graph: crate::read(
            store,
            &match time {
                Time::Live => At::Now(shell.clock),
                Time::At(action) => At::Action(action),
            },
            &crate::held(&shell.home, tag, &shell.person)?,
        )?,
        tags: crate::tags(&shell.home),
    })
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let stated = |statement: String| Parts {
            statement: statement.into_bytes(),
            ..Parts::default()
        };
        let answer = match pending.next() {
            None => return ControlFlow::Break(Some(state)),
            Some(Effect::Quit) => return ControlFlow::Break(None),
            Some(Effect::Read(time)) => Some(read(store, shell, &state.tag, &time).map_or_else(
                |e| Input::Failed(e.to_string()),
                |read| Input::Read(Box::new(read)),
            )),
            Some(Effect::Write(write)) => shell
                .person
                .clone()
                .and_then(|me| match write {
                    Write::Claim(statement) => {
                        crate::by(&me, |by| claim(store, &stated(statement), by))
                            .map(|wrote| Some(wrote.id))
                            .map_err(|e| e.to_string())
                    }
                    Write::Revise { of, statement } => crate::by(&me, |by| {
                        revise(store, &Revision::Claim(stated(statement)), &[of], by)
                    })
                    .map(|wrote| Some(wrote.id))
                    .map_err(|e| e.to_string()),
                    Write::Judge(claim, word) => crate::judge(
                        store,
                        &me,
                        &claim,
                        match word {
                            Word::Yes => "yes",
                            Word::No => "no",
                        },
                        shell.clock,
                    )
                    .map_err(|e| e.to_string())
                    .and_then(|executed| match executed {
                        Executed::Execution { .. } => Ok(None),
                        Executed::NoAnswer(end) => {
                            Err(format!("your machine gave no answer: {end}"))
                        }
                    }),
                })
                .map_or_else(
                    |e| Some(Input::Failed(e)),
                    |created| created.map(Input::Created),
                ),
            Some(Effect::Assign(claims, text)) => shell
                .person
                .clone()
                .and_then(|me| {
                    let machine = crate::machine(&text, &shell.start)?;
                    claims.iter().try_for_each(|claim| {
                        crate::by(&me, |by| assign(store, claim, &machine, by))
                            .map(drop)
                            .map_err(|e| e.to_string())
                    })
                })
                .err()
                .map(Input::Failed),
            Some(Effect::Hold(texts)) => Some(
                texts
                    .iter()
                    .map(|text| {
                        crate::machine(text, &shell.start).map(|machine| crate::id(&machine))
                    })
                    .collect::<Result<BTreeSet<String>, String>>()
                    .and_then(|named| {
                        let held = &state.read.graph.machines | &named;
                        crate::hold(&shell.home, &state.tag, &held).map(|()| {
                            format!("the tag {} holds {} machines", state.tag, held.len())
                        })
                    })
                    .map_or_else(Input::Failed, Input::Told),
            ),
            Some(Effect::Page(execution)) => shell
                .page
                .send(execution)
                .err()
                .map(|e| Input::Failed(e.to_string())),
            Some(Effect::Work(claims)) => Command::new(&shell.praxis)
                .arg("work")
                .args(["--store", &shell.root.display().to_string()])
                .args([
                    "--tag",
                    &state.tag,
                    &claims
                        .iter()
                        .map(|claim| format!("\"{claim}\""))
                        .reduce(|union, claim| format!("(union {union} {claim})"))
                        .unwrap_or_default(),
                ])
                .current_dir(&shell.start)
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
