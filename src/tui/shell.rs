use super::{Effect, Input, Page, Read, State, Time, Write, update};
use praxis_core::{Machine, Parts, Revision, Store, assign, at, claim, declare, execute, revise};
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
    pub person: Result<String, String>,
    pub page: Sender<Page>,
}

pub fn read(
    store: &Store,
    head: Option<&str>,
    environment: Option<&str>,
    time: &Time,
) -> Result<Read, Box<dyn Error>> {
    Ok(Read {
        graph: match time {
            Time::Live => crate::followed(store, head, environment)?,
            Time::At(event) => at(store, Some(event), environment)?,
        },
    })
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let parents: Vec<String> = state.head.iter().cloned().collect();
        let answer = match pending.next() {
            None => return ControlFlow::Break(Some(state)),
            Some(Effect::Quit) => return ControlFlow::Break(None),
            Some(Effect::Read(time)) => Some(
                read(
                    store,
                    state.head.as_deref(),
                    state.environment.as_deref(),
                    &time,
                )
                .map_or_else(
                    |e| Input::Failed(e.to_string()),
                    |read| Input::Read(Box::new(read)),
                ),
            ),
            Some(Effect::Write(write)) => match write {
                Write::Claim(statement) => claim(
                    store,
                    &parents,
                    &Parts {
                        statement: statement.into_bytes(),
                        ..Parts::default()
                    },
                )
                .map(|wrote| Some(wrote.id))
                .map_err(|e| e.to_string()),
                Write::Revise { of, statement } => revise(
                    store,
                    &parents,
                    &Revision::Claim(Parts {
                        statement: statement.into_bytes(),
                        ..Parts::default()
                    }),
                    &of,
                )
                .map(|wrote| Some(wrote.id))
                .map_err(|e| e.to_string()),
                Write::Accept(claim) => shell.person.clone().and_then(|person| {
                    execute(store, &parents, &claim, &person, 0, &[])
                        .map(|_| None)
                        .map_err(|e| e.to_string())
                }),
            }
            .map_or_else(
                |e| Some(Input::Failed(e)),
                |created| created.map(Input::Created),
            ),
            Some(Effect::Assign(claims)) => {
                let machines: Vec<&String> = state
                    .read
                    .graph
                    .machines
                    .iter()
                    .filter(|machine| shell.person.as_ref() != Ok(*machine))
                    .collect();
                if machines.is_empty() {
                    Some(Input::Failed(
                        "the environment holds no machine but you: D declares one".to_owned(),
                    ))
                } else {
                    claims
                        .iter()
                        .flat_map(|claim| machines.iter().map(move |machine| (claim, machine)))
                        .try_fold(state.head.clone(), |head, (claim, machine)| {
                            assign(
                                store,
                                &head.iter().cloned().collect::<Vec<_>>(),
                                claim,
                                &Machine::Hash((*machine).clone()),
                            )
                            .map(|wrote| wrote.event.or(head))
                            .map_err(|e| e.to_string())
                        })
                        .err()
                        .map(Input::Failed)
                }
            }
            Some(Effect::Declare(texts)) => Some(
                texts
                    .iter()
                    .map(|text| crate::machine(text, &shell.start))
                    .collect::<Result<Vec<_>, String>>()
                    .and_then(|named| match &state.read.graph.environment {
                        Some(environment) => revise(
                            store,
                            &parents,
                            &Revision::Environment(
                                state
                                    .read
                                    .graph
                                    .machines
                                    .iter()
                                    .map(|machine| Machine::Hash(machine.clone()))
                                    .chain(named)
                                    .collect(),
                            ),
                            environment,
                        )
                        .map_err(|e| e.to_string()),
                        None => shell.person.clone().and_then(|person| {
                            declare(
                                store,
                                &parents,
                                &named
                                    .into_iter()
                                    .chain([Machine::Hash(person)])
                                    .collect::<Vec<_>>(),
                            )
                            .map_err(|e| e.to_string())
                        }),
                    })
                    .map_or_else(Input::Failed, |wrote| Input::Declared(wrote.id)),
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
            Some(Effect::Reconcile(claims)) => match (&state.head, &state.environment) {
                (Some(head), Some(environment)) => Command::new(&shell.praxis)
                    .arg("reconcile")
                    .args(["--store", &shell.root.display().to_string()])
                    .args([
                        "--at",
                        head,
                        "--environment",
                        environment,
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
                (None, _) => Some(Input::Failed("the log is empty".to_owned())),
                (_, None) => Some(Input::Failed("no environment: D declares one".to_owned())),
            },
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
