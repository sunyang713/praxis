use super::{Basis, Effect, Input, Job, Read, State, Time, update};
use crate::Person;
use praxis_core::{Claim, Store, claim, last, leases};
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
    pub work: Sender<Job>,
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
            .chain(&basis.trusted.order)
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
                    "the named view {} has {}, {} and {}, and sets aside {}",
                    state.named_view,
                    crate::plural(trusted.machines.len(), "machine"),
                    crate::plural(trusted.keys.len(), "key"),
                    crate::plural(trusted.goals.len(), "goal"),
                    crate::plural(trusted.aside.len(), "claim")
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
            Some(Effect::Claim(statement)) => Some(
                shell
                    .person
                    .clone()
                    .and_then(|me| {
                        crate::by(&me, |by| {
                            claim(
                                store,
                                &Claim {
                                    statement: statement.into_bytes(),
                                    ..Claim::default()
                                },
                                by,
                            )
                        })
                        .map_err(|e| e.to_string())
                    })
                    .map_or_else(Input::Failed, Input::Created),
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
            Some(Effect::Join(other)) => Some(
                kept(&crate::joined(&trusted(), &other)).map_or_else(Input::Failed, Input::Told),
            ),
            Some(Effect::Part(other)) => Some(
                kept(&crate::parted(&trusted(), &other)).map_or_else(Input::Failed, Input::Told),
            ),
            Some(Effect::Answer(text)) => shell
                .answer
                .send(text)
                .err()
                .map(|e| Input::Failed(e.to_string())),
            Some(Effect::Job(job)) => shell
                .work
                .send(job)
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
