use crate::error::{Error, Result};
use crate::rules;
use crate::store::Store;
use crate::store::log::{self, Log};
use praxis_log::{self as entry, Action, Claim, Exit};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Key<'a> {
    pub id: &'a str,
    pub signature: &'a dyn Fn(&[u8]) -> Vec<u8>,
}

fn sealed<R>(
    by: &Key<'_>,
    stated: &rules::Stated<'_>,
    accept: impl FnOnce(Action) -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let action = Action::new(
        stated.key.to_owned(),
        stated.claim.to_owned(),
        stated.exit,
        stated.from.clone(),
        (by.signature)(&entry::stated(
            stated.key,
            stated.claim,
            stated.exit,
            stated.from,
        )),
    );
    rules::verified(&action, || accept(action.clone()), refuse)
}

fn resolved<R>(
    log: &Log,
    entry: &Claim,
    found: impl FnOnce(Claim) -> R,
    missing: impl FnOnce(Error) -> R,
) -> R {
    let premises: Result<BTreeSet<String>> = entry
        .premises
        .iter()
        .map(|premise| log::resolve(log, premise))
        .collect();
    let conclusion: Result<Vec<String>> = std::iter::empty()
        .chain(&entry.conclusion)
        .map(|conclusion| log::resolve(log, conclusion))
        .collect();
    match (premises, conclusion) {
        (Ok(premises), Ok(conclusion)) => found(Claim {
            statement: entry.statement.clone(),
            premises,
            conclusion: conclusion.into_iter().next(),
        }),
        (Err(e), _) | (_, Err(e)) => missing(e),
    }
}

pub fn claim(store: &mut Store, entry: &Claim, by: &Key<'_>) -> Result<String> {
    store.write(|conn| match log::read(conn) {
        Ok(log) => resolved(
            &log,
            entry,
            |entry| {
                let id = entry.id();
                let from = log::last(&log.actions);
                let stated = rules::Stated {
                    key: by.id,
                    claim: &id,
                    exit: Exit::Proved,
                    from: &from,
                };
                let held = rules::held(&log);
                rules::admitted(
                    &held,
                    log.actions.len(),
                    &stated,
                    std::slice::from_ref(&entry),
                    |fresh| {
                        rules::unsigned(
                            &held,
                            log.actions.len(),
                            &stated,
                            || {
                                sealed(
                                    by,
                                    &stated,
                                    |action| {
                                        log::append(conn, &action, &fresh);
                                        Ok(id.clone())
                                    },
                                    |why| Err(Error::Refused(why)),
                                )
                            },
                            |_| Ok(id.clone()),
                            |why| Err(Error::Refused(why)),
                        )
                    },
                    |why| Err(Error::Refused(why)),
                )
            },
            Err,
        ),
        Err(e) => Err(e),
    })
}

pub fn sign(store: &mut Store, claim: &str, exit: Exit, by: &Key<'_>) -> Result<String> {
    let named = BTreeSet::from([claim.to_owned()]);
    let given: Vec<Claim> = store
        .given
        .iter()
        .filter(|entry| named.contains(&entry.id()))
        .cloned()
        .collect();
    store.write(|conn| match log::read(conn) {
        Ok(log) => {
            let entries: Result<Vec<Claim>> = given
                .iter()
                .map(|entry| resolved(&log, entry, Ok, Err))
                .collect();
            let on: Result<String> = match (log::resolve(&log, claim), given.as_slice()) {
                (Ok(id), _) => Ok(id),
                (Err(_), [_, ..]) => Ok(claim.to_owned()),
                (Err(e), []) => Err(e),
            };
            match (entries, on) {
                (Ok(entries), Ok(id)) => {
                    let from = log::last(&log.actions);
                    let stated = rules::Stated {
                        key: by.id,
                        claim: &id,
                        exit,
                        from: &from,
                    };
                    let held = rules::held(&log);
                    rules::admitted(
                        &held,
                        log.actions.len(),
                        &stated,
                        &entries,
                        |fresh| {
                            rules::unsigned(
                                &held,
                                log.actions.len(),
                                &stated,
                                || {
                                    sealed(
                                        by,
                                        &stated,
                                        |action| {
                                            log::append(conn, &action, &fresh);
                                            Ok(action.id)
                                        },
                                        |why| Err(Error::Refused(why)),
                                    )
                                },
                                |why| Err(Error::Refused(why)),
                                |why| Err(Error::Refused(why)),
                            )
                        },
                        |why| Err(Error::Refused(why)),
                    )
                }
                (Err(e), _) | (_, Err(e)) => Err(e),
            }
        }
        Err(e) => Err(e),
    })
}
