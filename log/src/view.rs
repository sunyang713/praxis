use crate::entry::{Action, Claim, Exit};
use crate::{Error, Log, Result};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub keys: BTreeSet<String>,
    pub limits: BTreeSet<(String, String)>,
    pub counts: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub actions: Vec<Action>,
    pub claims: BTreeMap<String, Claim>,
    pub numbers: BTreeMap<String, usize>,
    pub order: Vec<String>,
    pub premise: BTreeSet<(String, String)>,
    pub conclusion: BTreeSet<(String, String)>,
    pub accept: BTreeSet<(String, String)>,
    pub reject: BTreeSet<(String, String)>,
    pub decline: BTreeSet<(String, String)>,
    pub sets: BTreeMap<String, BTreeSet<String>>,
    pub relations: BTreeMap<String, BTreeSet<(String, String)>>,
}

impl View {
    pub fn relation(&self, name: &str) -> Option<&BTreeSet<(String, String)>> {
        [
            ("premise", &self.premise),
            ("conclusion", &self.conclusion),
            ("accept", &self.accept),
            ("reject", &self.reject),
            ("decline", &self.decline),
        ]
        .into_iter()
        .find(|(named, _)| *named == name)
        .map(|(_, relation)| relation)
        .or_else(|| self.relations.get(name))
    }
}

pub(crate) fn fixpoint<T: PartialEq + Clone>(start: T, step: impl Fn(&T) -> T) -> T {
    std::iter::successors(Some(start.clone()), |reached| {
        let next = step(reached);
        (next != *reached).then_some(next)
    })
    .fold(start, |_, reached| reached)
}

pub(crate) fn closure(relation: &BTreeSet<(String, String)>) -> BTreeSet<(String, String)> {
    std::iter::successors(
        Some((relation.clone(), relation.clone())),
        |(reached, fresh)| {
            let next: BTreeSet<(String, String)> = fresh
                .iter()
                .flat_map(|(a, b)| {
                    relation
                        .range((b.clone(), String::new())..)
                        .take_while(move |(x, _)| x == b)
                        .map(move |(_, c)| (a.clone(), c.clone()))
                })
                .filter(|pair| !reached.contains(pair))
                .collect();
            (!next.is_empty()).then(|| (reached | &next, next))
        },
    )
    .last()
    .map(|(reached, _)| reached)
    .unwrap_or_default()
}

fn accepted_from(
    claims: &BTreeMap<String, Claim>,
    accept: &BTreeSet<(String, String)>,
    among: &BTreeSet<String>,
) -> BTreeSet<String> {
    fixpoint(
        accept
            .iter()
            .map(|(from, _)| from)
            .filter(|claim| among.contains(*claim))
            .cloned()
            .collect::<BTreeSet<String>>(),
        |accepted| {
            claims
                .iter()
                .filter(|(id, entry)| accepted.contains(*id) && entry.premises.is_subset(accepted))
                .filter_map(|(_, entry)| entry.conclusion.clone())
                .filter(|conclusion| among.contains(conclusion))
                .chain(accepted.iter().cloned())
                .collect()
        },
    )
}

pub(crate) fn identified(numbers: &BTreeMap<String, usize>, claim: &str) -> String {
    claim
        .strip_prefix("px-")
        .and_then(|number| number.parse::<usize>().ok())
        .and_then(|number| {
            numbers
                .iter()
                .find(|(_, numbered)| **numbered == number)
                .map(|(id, _)| id.clone())
        })
        .unwrap_or_else(|| claim.to_owned())
}

pub fn accepted(view: &View, among: &BTreeSet<String>) -> BTreeSet<String> {
    accepted_from(
        &view.claims,
        &view.accept,
        &(&among
            .iter()
            .map(|claim| identified(&view.numbers, claim))
            .collect::<BTreeSet<String>>()
            - &view.aside),
    )
}

pub fn view(
    log: &Log,
    at: &BTreeSet<String>,
    keys: &BTreeSet<String>,
    limits: &BTreeSet<(String, String)>,
    aside: &BTreeSet<String>,
) -> Result<View> {
    let named: BTreeMap<&String, &Action> = log
        .actions
        .iter()
        .map(|action| (&action.id, action))
        .collect();
    let absent: Vec<&String> = at
        .iter()
        .filter(|id| !named.contains_key(id))
        .take(1)
        .collect();
    let heights: BTreeMap<String, usize> = std::iter::successors(Some(at.clone()), |frontier| {
        let before: BTreeSet<String> = frontier
            .iter()
            .filter_map(|id| named.get(id))
            .flat_map(|action| action.from.iter().cloned())
            .collect();
        if before.is_empty() {
            None
        } else {
            Some(before)
        }
    })
    .enumerate()
    .flat_map(|(height, frontier)| frontier.into_iter().map(move |id| (id, height)))
    .collect();
    let actions: Vec<Action> = log
        .actions
        .iter()
        .filter_map(|action| {
            heights
                .get(&action.id)
                .map(|height| ((Reverse(*height), &action.id), action))
        })
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .cloned()
        .collect();
    match absent.as_slice() {
        [id, ..] => Err(Error::NoAction((*id).clone())),
        [] => Ok(seen(log, actions, keys, limits, aside)),
    }
}

pub fn seen(
    log: &Log,
    actions: Vec<Action>,
    keys: &BTreeSet<String>,
    limits: &BTreeSet<(String, String)>,
    aside: &BTreeSet<String>,
) -> View {
    let claims: BTreeMap<String, Claim> = actions
        .iter()
        .flat_map(|action| match log.claims.get(&action.claim) {
            Some(entry) => vec![(action.claim.clone(), entry.clone())],
            None => Vec::new(),
        })
        .collect();
    let listed: BTreeMap<&String, &BTreeSet<String>> = actions
        .iter()
        .map(|action| (&action.id, &action.from))
        .collect();
    let bounded: BTreeSet<&String> = limits.iter().map(|(key, _)| key).collect();
    let named: BTreeSet<(&String, &String)> = limits.iter().map(|(key, id)| (key, id)).collect();
    let within: BTreeSet<(&String, &String)> = std::iter::successors(Some(named), |frontier| {
        let before: BTreeSet<(&String, &String)> = frontier
            .iter()
            .flat_map(|(key, id)| match listed.get(id) {
                Some(from) => from
                    .iter()
                    .map(|earlier| (*key, earlier))
                    .collect::<Vec<_>>(),
                None => Vec::new(),
            })
            .collect();
        if before.is_empty() {
            None
        } else {
            Some(before)
        }
    })
    .flatten()
    .collect();
    let counts: BTreeSet<String> = actions
        .iter()
        .filter(|action| {
            keys.contains(&action.key)
                && (!bounded.contains(&action.key)
                    || within.contains(&(&action.key, &action.id)))
        })
        .map(|action| action.id.clone())
        .collect();
    let signed = |chosen: &dyn Fn(Exit) -> bool| -> BTreeSet<(String, String)> {
        actions
            .iter()
            .filter(|action| chosen(action.exit) && counts.contains(&action.id))
            .map(|action| (action.claim.clone(), action.key.clone()))
            .collect()
    };
    let firsts: BTreeMap<String, usize> = actions
        .iter()
        .flat_map(|action| [action.claim.clone(), action.key.clone()])
        .enumerate()
        .map(|(index, id)| (id, index))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    View {
        keys: keys.clone(),
        limits: limits.clone(),
        aside: aside
            .iter()
            .map(|claim| identified(&log.numbers, claim))
            .collect(),
        numbers: log
            .numbers
            .iter()
            .filter(|(claim, _)| claims.contains_key(*claim))
            .map(|(claim, number)| (claim.clone(), *number))
            .collect(),
        order: firsts
            .into_iter()
            .map(|(id, index)| (index, id))
            .collect::<BTreeMap<usize, String>>()
            .into_values()
            .collect(),
        premise: claims
            .iter()
            .flat_map(|(id, entry)| {
                entry
                    .premises
                    .iter()
                    .map(move |premise| (id.clone(), premise.clone()))
            })
            .collect(),
        conclusion: claims
            .iter()
            .filter_map(|(id, entry)| {
                entry
                    .conclusion
                    .as_ref()
                    .map(|conclusion| (id.clone(), conclusion.clone()))
            })
            .collect(),
        reject: signed(&|byte| crate::exit::exit(byte, || false, || true, || false)),
        decline: signed(&|byte| crate::exit::exit(byte, || false, || false, || true)),
        accept: signed(&|byte| crate::exit::exit(byte, || true, || false, || false)),
        sets: BTreeMap::new(),
        relations: BTreeMap::new(),
        claims,
        counts,
        actions,
    }
}

pub fn owed(
    view: &View,
    claims: &BTreeSet<String>,
    machines: &[String],
) -> Vec<(String, String)> {
    let signs: BTreeSet<(&String, &String)> = view
        .actions
        .iter()
        .map(|action| (&action.claim, &action.key))
        .collect();
    let signed = &signs;
    view.order
        .iter()
        .filter(|claim| {
            claims.contains(*claim)
                && view.claims.contains_key(*claim)
                && !view.aside.contains(*claim)
        })
        .flat_map(|claim| {
            machines
                .iter()
                .filter(move |machine| !signed.contains(&(claim, *machine)))
                .map(move |machine| (claim.clone(), machine.clone()))
        })
        .collect()
}

fn contradictions(
    claims: &BTreeMap<String, Claim>,
    accepted: &BTreeSet<String>,
) -> BTreeSet<String> {
    claims
        .iter()
        .filter(|(id, entry)| {
            entry.conclusion.is_none()
                && !entry.premises.is_empty()
                && accepted.contains(*id)
                && entry.premises.is_subset(accepted)
        })
        .map(|(id, _)| id.clone())
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
    pub rests: BTreeSet<(String, String)>,
    pub ends: BTreeSet<String>,
    pub accepts: BTreeSet<(String, String)>,
    pub chain: usize,
    pub contested: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    NoLongerAccepted,
    Contradiction { not: String, with: BTreeSet<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cause {
    Sign { claim: String, key: String },
    Key { claim: String, key: String },
    Aside { claim: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Worse {
    pub claim: String,
    pub reason: Reason,
    pub provenance: Provenance,
    pub cause: BTreeSet<Cause>,
}

fn chain(
    rests: &BTreeSet<(String, String)>,
    premise: &BTreeSet<(String, String)>,
    from: &str,
    seen: &BTreeSet<String>,
) -> usize {
    rests
        .iter()
        .filter(|(at, to)| at == from && !seen.contains(to))
        .map(|(at, to)| {
            usize::from(premise.contains(&(at.clone(), to.clone())))
                + chain(
                    rests,
                    premise,
                    to,
                    &seen.iter().cloned().chain([to.clone()]).collect(),
                )
        })
        .max()
        .unwrap_or(0)
}

pub fn provenance(view: &View, accepted: &BTreeSet<String>, named: &str) -> Provenance {
    let claim = identified(&view.numbers, named);
    let signed: BTreeSet<&String> = view.accept.iter().map(|(from, _)| from).collect();
    let supported: Vec<(&String, &Claim)> = view
        .claims
        .iter()
        .filter(|(id, entry)| accepted.contains(*id) && entry.premises.is_subset(accepted))
        .collect();
    let rests_of = |reached: &BTreeSet<String>| -> BTreeSet<(String, String)> {
        supported
            .iter()
            .flat_map(|(id, entry)| {
                entry
                    .premises
                    .iter()
                    .filter(|_| reached.contains(*id))
                    .map(|premise| ((*id).clone(), premise.clone()))
                    .chain(
                        entry
                            .conclusion
                            .iter()
                            .filter(|conclusion| {
                                reached.contains(*conclusion) && !signed.contains(conclusion)
                            })
                            .map(|conclusion| (conclusion.clone(), (*id).clone())),
                    )
            })
            .collect()
    };
    let reached = fixpoint(BTreeSet::from([claim.clone()]), |reached| {
        rests_of(reached)
            .into_iter()
            .map(|(_, on)| on)
            .chain(reached.iter().cloned())
            .collect()
    });
    let rests = rests_of(&reached);
    Provenance {
        chain: chain(
            &rests,
            &view.premise,
            &claim,
            &BTreeSet::from([claim.clone()]),
        ),
        contested: reached
            .iter()
            .filter(|claim| {
                view.accept.iter().any(|(from, _)| from == *claim)
                    && view.reject.iter().any(|(from, _)| from == *claim)
            })
            .cloned()
            .collect(),
        ends: reached
            .iter()
            .filter(|claim| signed.contains(claim) && !rests.iter().any(|(from, _)| from == *claim))
            .cloned()
            .collect(),
        accepts: view
            .accept
            .iter()
            .filter(|(from, _)| reached.contains(from))
            .cloned()
            .collect(),
        rests,
    }
}

fn cause(
    claim: &String,
    provenance: &Provenance,
    read: &View,
    other: &View,
) -> BTreeSet<Cause> {
    provenance
        .accepts
        .iter()
        .filter(|accept| !other.accept.contains(*accept))
        .map(|(from, key)| {
            if other.keys.contains(key) {
                Cause::Sign {
                    claim: from.clone(),
                    key: key.clone(),
                }
            } else {
                Cause::Key {
                    claim: from.clone(),
                    key: key.clone(),
                }
            }
        })
        .chain(
            provenance
                .rests
                .iter()
                .flat_map(|(from, to)| [from, to])
                .chain([claim])
                .filter(|reached| other.aside.contains(*reached) && !read.aside.contains(*reached))
                .map(|reached| Cause::Aside {
                    claim: reached.clone(),
                }),
        )
        .collect()
}

pub fn worse(
    first: &View,
    before: &BTreeSet<String>,
    second: &View,
    after: &BTreeSet<String>,
) -> Vec<(String, Reason)> {
    let stood: BTreeSet<&String> = contradictions(&first.claims, before)
        .iter()
        .filter_map(|not| first.claims.get(not))
        .flat_map(|entry| &entry.premises)
        .collect();
    before
        .iter()
        .filter(|claim| !after.contains(*claim))
        .map(|claim| (claim.clone(), Reason::NoLongerAccepted))
        .chain(
            contradictions(&second.claims, after)
                .into_iter()
                .filter_map(|not| second.claims.get(&not).map(|entry| (not, entry)))
                .flat_map(|(not, entry)| {
                    entry
                        .premises
                        .iter()
                        .filter(|premise| !stood.contains(premise))
                        .map(|premise| {
                            (
                                premise.clone(),
                                Reason::Contradiction {
                                    not: not.clone(),
                                    with: entry
                                        .premises
                                        .iter()
                                        .filter(|other| *other != premise)
                                        .cloned()
                                        .collect(),
                                },
                            )
                        })
                        .collect::<Vec<_>>()
                }),
        )
        .collect()
}

pub fn diff(first: &View, second: &View) -> Vec<Worse> {
    let before = accepted(first, &first.claims.keys().cloned().collect());
    let after = accepted(second, &second.claims.keys().cloned().collect());
    worse(first, &before, second, &after)
        .into_iter()
        .map(|(claim, reason)| {
            let (provenance, cause) = match &reason {
                Reason::NoLongerAccepted => {
                    let provenance = provenance(first, &before, &claim);
                    let cause = cause(&claim, &provenance, first, second);
                    (provenance, cause)
                }
                Reason::Contradiction { not, .. } => {
                    let provenance = provenance(second, &after, not);
                    let cause = cause(not, &provenance, second, first);
                    (provenance, cause)
                }
            };
            Worse {
                claim,
                reason,
                provenance,
                cause,
            }
        })
        .collect()
}
