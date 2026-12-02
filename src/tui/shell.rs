use super::{Effect, Input, Read, State, Time, Write, update};
use crate::Person;
use praxis_core::{At, Claim, Clock, Revision, Store, assign, claim, revise};
use std::error::Error;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

pub struct Shell {
    pub praxis: PathBuf,
    pub root: PathBuf,
    pub home: PathBuf,
    pub start: PathBuf,
    pub person: Result<Person, String>,
    pub clock: Clock,
    pub work: Sender<Vec<String>>,
}

pub fn read(store: &Store, shell: &Shell, tag: &str, time: &Time) -> Result<Read, Box<dyn Error>> {
    Ok(Read {
        reconciliation: crate::read(
            store,
            &match time {
                Time::Live => At::Now(shell.clock),
                Time::At(action) => At::Action(action),
            },
            &crate::trusted(&shell.home, tag, &shell.person)?,
        )?,
        tags: crate::tags(&shell.home),
    })
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let stated = |statement: String| Claim {
            statement: statement.into_bytes(),
            ..Claim::default()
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
            Some(Effect::Trust(texts)) => Some(
                texts
                    .iter()
                    .try_fold(crate::Trusted::default(), |named, text| {
                        crate::member(text, &shell.start)
                            .map(|member| crate::joined(&named, &member))
                    })
                    .and_then(|named| {
                        let trusted = crate::joined(
                            &crate::Trusted {
                                machines: state.read.reconciliation.machines.clone(),
                                keys: state.read.reconciliation.keys.clone(),
                            },
                            &named,
                        );
                        crate::trust(&shell.home, &state.tag, &trusted).map(|()| {
                            format!(
                                "the tag {} trusts {} machines and {} keys",
                                state.tag,
                                trusted.machines.len(),
                                trusted.keys.len()
                            )
                        })
                    })
                    .map_or_else(Input::Failed, Input::Told),
            ),
            Some(Effect::Judge(claim)) => shell
                .person
                .clone()
                .and_then(|me| {
                    if state
                        .read
                        .reconciliation
                        .assignment
                        .contains(&(claim.clone(), me.id.clone()))
                    {
                        Ok(())
                    } else {
                        crate::by(&me, |by| assign(store, &claim, &me.machine, by))
                            .map(drop)
                            .map_err(|e| e.to_string())
                    }
                })
                .and_then(|()| shell.work.send(vec![claim]).map_err(|e| e.to_string()))
                .err()
                .map(Input::Failed),
            Some(Effect::Work(claims)) => shell
                .work
                .send(claims)
                .err()
                .map(|e| Input::Failed(e.to_string())),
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
