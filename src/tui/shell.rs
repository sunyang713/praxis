use super::{Effect, Input, Read, State, Time, Write, update};
use crate::Person;
use praxis_core::{Claim, Revision, Store, assign, claim, last, leases, reconcile, revise};
use std::collections::BTreeSet;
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
    pub work: Sender<Vec<String>>,
    pub answer: Sender<String>,
}

pub fn read(store: &Store, shell: &Shell, tag: &str, time: &Time) -> Result<Read, Box<dyn Error>> {
    let (at, leased) = match time {
        Time::Live => (last(store)?, leases(store)?),
        Time::At(action) => (BTreeSet::from([action.clone()]), BTreeSet::new()),
    };
    let reconciliation = crate::read(
        store,
        &at,
        &leased,
        &crate::trusted(&shell.home, tag, &shell.person)?,
    )?;
    let person = shell.person.as_ref().ok().map(|me| me.id.clone());
    let wide = reconcile(
        store,
        &at,
        &leased,
        &reconciliation
            .order
            .iter()
            .filter(|id| !reconciliation.claims.contains_key(*id))
            .chain(&reconciliation.machines)
            .chain(&person)
            .cloned()
            .collect(),
        &reconciliation.keys,
    )?;
    Ok(Read {
        reconciliation,
        tags: crate::tags(&shell.home),
        wide,
        person,
    })
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let stated = |statement: String| Claim {
            statement: statement.into_bytes(),
            ..Claim::default()
        };
        let trusted = || crate::Trusted {
            machines: state.read.reconciliation.machines.clone(),
            keys: state.read.reconciliation.keys.clone(),
        };
        let tagged = |trusted: &crate::Trusted| {
            crate::trust(&shell.home, &state.tag, trusted).map(|()| {
                format!(
                    "the tag {} trusts {} and {}",
                    state.tag,
                    crate::plural(trusted.machines.len(), "machine"),
                    crate::plural(trusted.keys.len(), "key")
                )
            })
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
                            .map(Some)
                            .map_err(|e| e.to_string())
                    }
                    Write::Revise { of, statement } => crate::by(&me, |by| {
                        revise(store, &Revision::Claim(stated(statement)), &[of], by)
                    })
                    .map(Some)
                    .map_err(|e| e.to_string()),
                })
                .map_or_else(
                    |e| Some(Input::Failed(e)),
                    |created| created.map(Input::Created),
                ),
            Some(Effect::Assign(claims, text)) => Some(
                shell
                    .person
                    .clone()
                    .and_then(|me| {
                        let machine =
                            crate::machine(store, &shell.person, &text, &shell.start)
                                .map_err(|e| e.to_string())?;
                        claims
                            .iter()
                            .try_for_each(|claim| {
                                crate::by(&me, |by| assign(store, claim, &machine, by))
                                    .map(drop)
                                    .map_err(|e| e.to_string())
                            })
                            .map(|()| crate::id(&machine))
                    })
                    .map_or_else(Input::Failed, |machine| {
                        let told = format!(
                            "assigned {} to {}{}",
                            claims
                                .iter()
                                .map(|claim| crate::label(&state.read.reconciliation, claim))
                                .collect::<Vec<_>>()
                                .join(" "),
                            crate::abbrev(&machine),
                            if state.read.reconciliation.machines.contains(&machine) {
                                String::new()
                            } else {
                                format!(
                                    "; the tag {} does not trust it: T in the machines trusts it",
                                    state.tag
                                )
                            }
                        );
                        Input::Machine(machine, told)
                    }),
            ),
            Some(Effect::Trust(texts)) => Some(
                texts
                    .iter()
                    .try_fold(crate::Trusted::default(), |named, text| {
                        crate::member(text, &shell.start)
                            .map(|member| crate::joined(&named, &member))
                    })
                    .and_then(|named| {
                        tagged(&crate::joined(&trusted(), &named)).map(|told| (named, told))
                    })
                    .map_or_else(Input::Failed, |(named, told)| {
                        match named.machines.into_iter().next() {
                            Some(machine) => Input::Machine(machine, told),
                            None => Input::Told(told),
                        }
                    }),
            ),
            Some(Effect::Distrust(machine)) => Some(
                tagged(&crate::parted(
                    &trusted(),
                    &crate::Trusted {
                        machines: [machine].into(),
                        ..crate::Trusted::default()
                    },
                ))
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
            Some(Effect::Answer(text)) => shell
                .answer
                .send(text)
                .err()
                .map(|e| Input::Failed(e.to_string())),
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
