use crate::entry::{Action, Claim, Type};
use crate::store::{Store, cas, log};
use crate::{Error, Result};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub bytes: BTreeMap<String, Vec<u8>>,
    pub actions: Vec<Action>,
    pub claims: BTreeMap<String, Claim>,
    pub numbers: BTreeMap<String, usize>,
    pub order: Vec<String>,
    pub premise: BTreeSet<(String, String)>,
    pub conclusion: BTreeSet<(String, String)>,
    pub revises: BTreeSet<(String, String)>,
    pub assignment: BTreeSet<(String, String)>,
    pub accept: BTreeSet<(String, String)>,
    pub reject: BTreeSet<(String, String)>,
    pub lease: BTreeSet<(String, String)>,
    pub sets: BTreeMap<String, BTreeSet<String>>,
}

impl View {
    pub fn relation(&self, name: &str) -> Option<&BTreeSet<(String, String)>> {
        [
            ("premise", &self.premise),
            ("conclusion", &self.conclusion),
            ("revises", &self.revises),
            ("assignment", &self.assignment),
            ("accept", &self.accept),
            ("reject", &self.reject),
            ("lease", &self.lease),
        ]
        .into_iter()
        .find(|(named, _)| *named == name)
        .map(|(_, relation)| relation)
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
    fixpoint(relation.clone(), |reached| {
        relation
            .iter()
            .cloned()
            .chain(reached.iter().flat_map(|(a, b)| {
                relation
                    .range((b.clone(), String::new())..)
                    .take_while(move |(x, _)| x == b)
                    .map(move |(_, c)| (a.clone(), c.clone()))
            }))
            .collect()
    })
}

fn pairs<'a>(
    actions: impl Iterator<Item = &'a Action>,
    of: fn(&crate::entry::Line) -> Option<&String>,
) -> BTreeSet<(String, String)> {
    actions
        .flat_map(|action| match &action.r#type {
            Type::Revise { revision, revises } => of(revision)
                .into_iter()
                .flat_map(|new| revises.iter().map(move |old| (new.clone(), old.clone())))
                .collect(),
            Type::Claim { .. }
            | Type::Assign { .. }
            | Type::Withdraw { .. }
            | Type::Sign { .. } => Vec::new(),
        })
        .collect()
}

pub(crate) fn led<'a>(
    actions: impl Iterator<Item = &'a Action>,
    of: fn(&crate::entry::Line) -> Option<&String>,
) -> BTreeSet<(String, String)> {
    closure(&pairs(actions, of))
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

pub fn accepted(view: &View, among: &BTreeSet<String>) -> BTreeSet<String> {
    accepted_from(&view.claims, &view.accept, &(among - &view.aside))
}

pub fn view(
    store: &Store,
    at: &BTreeSet<String>,
    leases: &BTreeSet<(String, String)>,
    machines: &BTreeSet<String>,
    keys: &BTreeSet<String>,
    aside: &BTreeSet<String>,
) -> Result<View> {
    let (log, bytes) = store.read(|conn| {
        Ok((
            log::read(conn)?,
            machines
                .iter()
                .map(|machine| {
                    cas::get(conn, machine).map(|blob| blob.map(|bytes| (machine.clone(), bytes)))
                })
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .flatten()
                .collect::<BTreeMap<String, Vec<u8>>>(),
        ))
    })?;
    let named: BTreeMap<&String, &Action> = log
        .actions
        .iter()
        .map(|action| (&action.id, action))
        .collect();
    at.iter()
        .find(|id| !named.contains_key(id))
        .map_or(Ok(()), |id| Err(Error::NoAction(id.clone())))?;
    let heights: BTreeMap<String, usize> = std::iter::successors(Some(at.clone()), |frontier| {
        let before: BTreeSet<String> = frontier
            .iter()
            .filter_map(|id| named.get(id))
            .flat_map(|action| action.after.iter().cloned())
            .collect();
        (!before.is_empty()).then_some(before)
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
    let claims: BTreeMap<String, Claim> = actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Claim { claim } => log
                .claims
                .get(claim)
                .map(|entry| (claim.clone(), entry.clone())),
            Type::Revise { .. }
            | Type::Sign { .. }
            | Type::Assign { .. }
            | Type::Withdraw { .. } => None,
        })
        .collect();
    let counting: Vec<&Action> = actions
        .iter()
        .filter(|action| keys.contains(&action.key))
        .collect();
    let revised = led(counting.iter().copied(), crate::entry::Line::claim);
    let moved = led(counting.iter().copied(), crate::entry::Line::machine);
    let signed = |exit: crate::entry::Exit| -> BTreeSet<(String, String)> {
        counting
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit: ended,
                } if *ended == exit && machines.contains(machine) => {
                    Some((claim.clone(), machine.clone()))
                }
                Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. }
                | Type::Sign { .. } => None,
            })
            .collect()
    };
    let accept = signed(crate::entry::Exit::Proved);
    let removed: BTreeSet<&String> = counting
        .iter()
        .flat_map(|action| match &action.r#type {
            Type::Withdraw { assigns } => assigns.iter().collect(),
            Type::Claim { .. } | Type::Revise { .. } | Type::Sign { .. } | Type::Assign { .. } => {
                Vec::new()
            }
        })
        .collect();
    let leading = |led: &BTreeSet<(String, String)>, earlier: &String| -> Vec<String> {
        std::iter::once(earlier.clone())
            .chain(
                led.iter()
                    .filter(|(_, to)| to == earlier)
                    .map(|(from, _)| from.clone()),
            )
            .collect()
    };
    let assignment: BTreeSet<(String, String)> = counting
        .iter()
        .filter(|action| !removed.contains(&action.id))
        .flat_map(|action| match &action.r#type {
            Type::Assign { claim, machine } => {
                let trusted: Vec<String> = leading(&moved, machine)
                    .into_iter()
                    .filter(|candidate| machines.contains(candidate))
                    .collect();
                leading(&revised, claim)
                    .into_iter()
                    .flat_map(|claim| {
                        trusted
                            .iter()
                            .filter(|candidate| {
                                !trusted.iter().any(|other| {
                                    moved.contains(&(other.clone(), (*candidate).clone()))
                                        && !moved.contains(&((*candidate).clone(), other.clone()))
                                })
                            })
                            .map(|candidate| (claim.clone(), candidate.clone()))
                            .collect::<Vec<_>>()
                    })
                    .collect()
            }
            Type::Claim { .. }
            | Type::Revise { .. }
            | Type::Sign { .. }
            | Type::Withdraw { .. } => Vec::new(),
        })
        .collect();
    let spoken: BTreeSet<(String, String)> = actions
        .iter()
        .filter_map(|action| match &action.r#type {
            Type::Sign { claim, machine, .. } => Some((claim.clone(), machine.clone())),
            Type::Claim { .. }
            | Type::Revise { .. }
            | Type::Assign { .. }
            | Type::Withdraw { .. } => None,
        })
        .collect();
    let firsts: BTreeMap<String, usize> = actions
        .iter()
        .flat_map(|action| match &action.r#type {
            Type::Claim { claim } => vec![claim.clone()],
            Type::Revise { revision, revises } => std::iter::once(revision.named())
                .chain(revises)
                .cloned()
                .collect(),
            Type::Assign { claim, machine } | Type::Sign { claim, machine, .. } => {
                vec![claim.clone(), machine.clone()]
            }
            Type::Withdraw { .. } => Vec::new(),
        })
        .enumerate()
        .map(|(index, id)| (id, index))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    Ok(View {
        machines: machines.clone(),
        keys: keys.clone(),
        aside: aside.clone(),
        bytes,
        numbers: log
            .numbers
            .into_iter()
            .filter(|(claim, _)| claims.contains_key(claim))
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
        revises: pairs(counting.iter().copied(), crate::entry::Line::claim),
        assignment,
        reject: signed(crate::entry::Exit::NotProved),
        accept,
        lease: leases - &spoken,
        sets: BTreeMap::new(),
        claims,
        actions,
    })
}

fn current(view: &View, revisions: &BTreeSet<(String, String)>) -> BTreeSet<String> {
    let revised: BTreeSet<&String> = revisions
        .iter()
        .filter(|(from, to)| !revisions.contains(&(to.clone(), from.clone())))
        .map(|(_, to)| to)
        .collect();
    view.claims
        .keys()
        .filter(|claim| !revised.contains(claim))
        .cloned()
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
    pub keys: BTreeSet<(String, String, String)>,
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
    Revision {
        revision: String,
        revised: String,
    },
    Sign {
        claim: String,
        machine: String,
    },
    Machine {
        claim: String,
        machine: String,
    },
    Key {
        claim: String,
        machine: String,
        key: String,
    },
    Aside {
        claim: String,
    },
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

pub fn provenance(view: &View, accepted: &BTreeSet<String>, claim: &str) -> Provenance {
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
    let reached = fixpoint(BTreeSet::from([claim.to_owned()]), |reached| {
        rests_of(reached)
            .into_iter()
            .map(|(_, on)| on)
            .chain(reached.iter().cloned())
            .collect()
    });
    let rests = rests_of(&reached);
    Provenance {
        keys: view
            .actions
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit: crate::entry::Exit::Proved,
                } => (reached.contains(claim)
                    && view.machines.contains(machine)
                    && view.keys.contains(&action.key))
                .then(|| (claim.clone(), machine.clone(), action.key.clone())),
                Type::Sign { .. }
                | Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. } => None,
            })
            .collect(),
        chain: chain(
            &rests,
            &view.premise,
            claim,
            &BTreeSet::from([claim.to_owned()]),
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
    [was, now]: [&BTreeSet<(String, String)>; 2],
) -> BTreeSet<Cause> {
    was.symmetric_difference(now)
        .filter(|(from, to)| provenance.ends.contains(from) || provenance.ends.contains(to))
        .map(|(from, to)| Cause::Revision {
            revision: from.clone(),
            revised: to.clone(),
        })
        .chain(provenance.accepts.iter().flat_map(|(from, to)| {
            let keys: Vec<&String> = read
                .actions
                .iter()
                .filter(|action| {
                    read.keys.contains(&action.key)
                        && matches!(
                            &action.r#type,
                            Type::Sign { claim, machine, exit: crate::entry::Exit::Proved }
                                if claim == from && machine == to
                        )
                })
                .map(|action| &action.key)
                .collect();
            match (
                other.machines.contains(to),
                other.accept.contains(&(from.clone(), to.clone())),
                keys.iter().any(|key| other.keys.contains(*key)),
            ) {
                (false, _, _) => vec![Cause::Machine {
                    claim: from.clone(),
                    machine: to.clone(),
                }],
                (true, true, _) => Vec::new(),
                (true, false, true) => vec![Cause::Sign {
                    claim: from.clone(),
                    machine: to.clone(),
                }],
                (true, false, false) => keys
                    .into_iter()
                    .map(|key| Cause::Key {
                        claim: from.clone(),
                        machine: to.clone(),
                        key: key.clone(),
                    })
                    .collect(),
            }
        }))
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

pub fn revisions(view: &View) -> BTreeSet<(String, String)> {
    let truth = accepted(view, &view.claims.keys().cloned().collect());
    closure(&view.revises)
        .into_iter()
        .filter(|(from, to)| truth.contains(from) || !truth.contains(to))
        .collect()
}

pub fn diff(first: &View, second: &View) -> Vec<Worse> {
    let was = revisions(first);
    let now = revisions(second);
    let before = accepted(first, &current(first, &was));
    let after = accepted(second, &current(second, &now));
    let stood: BTreeSet<&String> = contradictions(&first.claims, &before)
        .iter()
        .filter_map(|not| first.claims.get(not))
        .flat_map(|entry| &entry.premises)
        .collect();
    before
        .iter()
        .filter(|claim| {
            !after.contains(*claim)
                && !now
                    .iter()
                    .any(|(from, to)| to == *claim && after.contains(from))
        })
        .map(|claim| {
            let provenance = provenance(first, &before, claim);
            Worse {
                claim: claim.clone(),
                reason: Reason::NoLongerAccepted,
                cause: cause(claim, &provenance, first, second, [&was, &now]),
                provenance,
            }
        })
        .chain(
            contradictions(&second.claims, &after)
                .into_iter()
                .filter_map(|not| second.claims.get(&not).map(|entry| (not, entry)))
                .flat_map(|(not, entry)| {
                    let provenance = provenance(second, &after, &not);
                    let cause = cause(&not, &provenance, second, first, [&now, &was]);
                    entry
                        .premises
                        .iter()
                        .filter(|premise| !stood.contains(premise))
                        .map(|premise| Worse {
                            claim: premise.clone(),
                            reason: Reason::Contradiction {
                                not: not.clone(),
                                with: entry
                                    .premises
                                    .iter()
                                    .filter(|other| *other != premise)
                                    .cloned()
                                    .collect(),
                            },
                            cause: cause.clone(),
                            provenance: provenance.clone(),
                        })
                        .collect::<Vec<_>>()
                }),
        )
        .collect()
}
