use super::{Basis, Effect, Input, Read, State, Time, Write, update};
use crate::Person;
use praxis_core::{Claim, Revision, Store, assign, claim, last, leases, revise};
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

fn basis(
    store: &Store,
    shell: &Shell,
    named_view: &str,
    time: &Time,
) -> Result<Basis, Box<dyn Error>> {
    let (at, leased) = match time {
        Time::Live => (last(store)?, leases(store)?),
        Time::At(action) => (BTreeSet::from([action.clone()]), BTreeSet::new()),
    };
    Ok(Basis {
        at,
        leased,
        trusted: crate::trusted(&shell.home, named_view, &shell.person)?,
        named_views: crate::named_views(&shell.home),
    })
}

fn viewed(store: &Store, shell: &Shell, basis: Basis) -> Result<Read, Box<dyn Error>> {
    let view = crate::read(store, &basis.at, &basis.leased, &basis.trusted)?;
    let person = shell.person.as_ref().ok().map(|me| me.id.clone());
    let wide = praxis_core::view(
        store,
        &basis.at,
        &basis.leased,
        &view
            .order
            .iter()
            .filter(|id| !view.claims.contains_key(*id))
            .chain(&view.machines)
            .chain(&person)
            .cloned()
            .collect(),
        &view.keys,
        &view.aside,
    )?;
    Ok(Read {
        view,
        wide,
        person,
        basis,
    })
}

pub fn read(
    store: &Store,
    shell: &Shell,
    named_view: &str,
    time: &Time,
) -> Result<Read, Box<dyn Error>> {
    viewed(store, shell, basis(store, shell, named_view, time)?)
}

pub fn perform(store: &mut Store, shell: &Shell, state: State, input: Input) -> Option<State> {
    match std::iter::repeat(()).try_fold(update(state, input), |(state, effects), ()| {
        let mut pending = effects.into_iter();
        let trusted = || crate::Trusted {
            machines: state.read.view.machines.clone(),
            keys: state.read.view.keys.clone(),
            ..state.read.basis.trusted.clone()
        };
        let kept = |trusted: &crate::Trusted| {
            crate::trust(&shell.home, &state.named_view, trusted).map(|()| {
                format!(
                    "the named view {} has {} and {}",
                    state.named_view,
                    crate::plural(trusted.machines.len(), "machine"),
                    crate::plural(trusted.keys.len(), "key")
                )
            })
        };
        let answer = match pending.next() {
            None => return ControlFlow::Break(Some(state)),
            Some(Effect::Quit) => return ControlFlow::Break(None),
            Some(Effect::Read(time)) => match basis(store, shell, &state.named_view, &time) {
                Err(e) => Some(Input::Failed(e.to_string())),
                Ok(basis) if basis == state.read.basis => None,
                Ok(basis) => Some(viewed(store, shell, basis).map_or_else(
                    |e| Input::Failed(e.to_string()),
                    |read| Input::Read(Box::new(read)),
                )),
            },
            Some(Effect::Write(write)) => shell
                .person
                .clone()
                .and_then(|me| match write {
                    Write::Claim(statement) => crate::by(&me, |by| {
                        claim(
                            store,
                            &Claim {
                                statement: statement.into_bytes(),
                                ..Claim::default()
                            },
                            by,
                        )
                    })
                    .map(Some)
                    .map_err(|e| e.to_string()),
                    Write::Revise { of, revision } => crate::by(&me, |by| {
                        revise(store, &Revision::Claim(revision), &[of], by)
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
                        let machine = crate::machine(store, &shell.person, &text, &shell.start)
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
                                .map(|claim| crate::label(&state.read.view, claim))
                                .collect::<Vec<_>>()
                                .join(" "),
                            crate::abbrev(&machine),
                            if state.read.view.machines.contains(&machine) {
                                String::new()
                            } else {
                                format!(
                                    "; the named view {} lacks the machine: press T in the machines to trust it",
                                    state.named_view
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
                        kept(&crate::joined(&trusted(), &named)).map(|told| (named, told))
                    })
                    .map_or_else(Input::Failed, |(named, told)| {
                        match named.machines.into_iter().next() {
                            Some(machine) => Input::Machine(machine, told),
                            None => Input::Told(told),
                        }
                    }),
            ),
            Some(Effect::Distrust(machine)) => Some(
                kept(&crate::parted(
                    &trusted(),
                    &crate::Trusted {
                        machines: [machine].into(),
                        ..crate::Trusted::default()
                    },
                ))
                .map_or_else(Input::Failed, Input::Told),
            ),
            Some(Effect::Prove(claim)) => shell
                .person
                .clone()
                .and_then(|me| {
                    if state
                        .read
                        .view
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
