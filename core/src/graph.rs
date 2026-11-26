use crate::entry::{Act, Event, Execution, Parts};
use crate::store::log::Log;
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;

pub type Relation = BTreeSet<(String, String)>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub accepted: bool,
    pub contested: bool,
    pub contradiction: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub assign: String,
    pub claim: String,
    pub machine: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub event: Option<String>,
    pub environment: Option<String>,
    pub machines: BTreeSet<String>,
    pub events: Vec<Event>,
    pub ahead: Vec<String>,
    pub environments: Vec<String>,
    pub claims: BTreeMap<String, Parts>,
    pub order: Vec<String>,
    pub numbers: BTreeMap<String, usize>,
    pub revisions: Vec<(String, String)>,
    pub executions: Vec<Execution>,
    pub counted: BTreeSet<String>,
    pub current: BTreeSet<String>,
    pub accepted: BTreeSet<String>,
    pub reading: BTreeMap<String, Reading>,
    pub pairs: Vec<Pair>,
    pub pending: BTreeSet<(String, String)>,
    pub leases: BTreeSet<(String, String)>,
    pub sets: BTreeMap<String, BTreeSet<String>>,
    pub relations: BTreeMap<String, Relation>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct History {
    pub(crate) events: Vec<Event>,
    pub(crate) claims: BTreeMap<String, Parts>,
    pub(crate) order: Vec<String>,
    pub(crate) numbers: BTreeMap<String, usize>,
    pub(crate) revisions: Vec<(String, String)>,
    pub(crate) executions: Vec<Execution>,
    pub(crate) assigns: BTreeSet<String>,
    pub(crate) pairs: Vec<Pair>,
    pub(crate) environments: BTreeMap<String, BTreeSet<String>>,
    pub(crate) machines: BTreeSet<String>,
}

pub(crate) fn fixpoint<T: PartialEq + Clone>(start: T, step: impl Fn(&T) -> T) -> T {
    std::iter::successors(Some(start.clone()), |reached| {
        let next = step(reached);
        (next != *reached).then_some(next)
    })
    .fold(start, |_, reached| reached)
}

pub(crate) fn latest(revisions: &[(String, String)], entry: &str) -> String {
    std::iter::successors(
        Some((entry.to_owned(), None)),
        |(at, after): &(String, Option<usize>)| {
            revisions
                .iter()
                .enumerate()
                .rev()
                .take_while(|(index, _)| after.is_none_or(|after| *index > after))
                .find(|(_, (_, of))| of == at)
                .map(|(index, (revision, _))| (revision.clone(), Some(index)))
        },
    )
    .fold(entry.to_owned(), |_, (reached, _)| reached)
}

pub(crate) fn unique<'a>(
    ids: impl IntoIterator<Item = &'a String>,
    prefix: &str,
) -> Option<String> {
    let matched: Vec<&String> = ids
        .into_iter()
        .filter(|id| id.starts_with(prefix))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    matched
        .first()
        .filter(|_| matched.len() == 1)
        .map(|id| (*id).clone())
}

pub(crate) fn resolve(history: &History, name: &str) -> Option<String> {
    name.strip_prefix("px-")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(|n| {
            history
                .numbers
                .iter()
                .find(|(_, number)| **number == n)
                .map(|(id, _)| id.clone())
        })
        .or_else(|| Some(name.to_owned()))
        .filter(|id| history.claims.contains_key(id))
}

fn first<'a>(ids: impl Iterator<Item = &'a String>) -> Vec<String> {
    ids.enumerate()
        .map(|(index, id)| (id, index))
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<BTreeMap<&String, usize>>()
        .into_iter()
        .map(|(id, index)| (index, id.clone()))
        .collect::<BTreeMap<usize, String>>()
        .into_values()
        .collect()
}

fn claimed(event: &Event) -> Option<&String> {
    match &event.act {
        Act::Claim { claim } => Some(claim),
        Act::Revise { .. }
        | Act::Execute { .. }
        | Act::Assign { .. }
        | Act::Unassign { .. }
        | Act::Declare { .. } => None,
    }
}

pub(crate) fn event(log: &Log, prefix: &str) -> Result<String> {
    unique(log.events.iter().map(|event| &event.id), prefix)
        .ok_or_else(|| Error::NoEvent(prefix.to_owned()))
}

pub(crate) fn history(log: &Log, heads: &BTreeSet<String>) -> History {
    let reached = log
        .events
        .iter()
        .rev()
        .fold(heads.clone(), |reached, event| {
            if reached.contains(&event.id) {
                reached
                    .into_iter()
                    .chain(event.parents.iter().cloned())
                    .collect()
            } else {
                reached
            }
        });
    let events: Vec<Event> = log
        .events
        .iter()
        .filter(|event| reached.contains(&event.id))
        .cloned()
        .collect();
    let order = first(events.iter().filter_map(claimed));
    let claims: BTreeMap<String, Parts> = order
        .iter()
        .filter_map(|id| log.claims.get(id).map(|parts| (id.clone(), parts.clone())))
        .collect();
    let environments: BTreeMap<String, BTreeSet<String>> = events
        .iter()
        .filter_map(|event| match &event.act {
            Act::Declare { environment } => log
                .environments
                .get(environment)
                .map(|machines| (environment.clone(), machines.clone())),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. } => None,
        })
        .collect();
    let revisions: Vec<(String, String)> = events
        .iter()
        .filter_map(|event| match &event.act {
            Act::Revise { revision, of } => Some((revision.clone(), of.clone())),
            Act::Claim { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. }
            | Act::Declare { .. } => None,
        })
        .collect();
    let executions: Vec<Execution> = events
        .iter()
        .filter_map(|event| match &event.act {
            Act::Execute { execution, .. } => log.executions.get(execution).cloned(),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. }
            | Act::Declare { .. } => None,
        })
        .collect();
    let assigned: Vec<Pair> = events
        .iter()
        .filter_map(|event| match &event.act {
            Act::Assign { claim, machine } => Some(Pair {
                assign: event.id.clone(),
                claim: claim.clone(),
                machine: machine.clone(),
            }),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Unassign { .. }
            | Act::Declare { .. } => None,
        })
        .collect();
    let removed: BTreeSet<&String> = events
        .iter()
        .flat_map(|event| match &event.act {
            Act::Unassign { assigns } => assigns.iter().collect(),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Declare { .. } => Vec::new(),
        })
        .collect();
    let machines: BTreeSet<String> = assigned
        .iter()
        .map(|pair| pair.machine.clone())
        .chain(executions.iter().map(|execution| execution.machine.clone()))
        .chain(environments.values().flatten().cloned())
        .chain(
            revisions
                .iter()
                .filter(|(_, of)| !claims.contains_key(of) && !environments.contains_key(of))
                .flat_map(|(revision, of)| [revision.clone(), of.clone()]),
        )
        .collect();
    History {
        numbers: first(log.events.iter().filter_map(claimed))
            .into_iter()
            .zip(1..)
            .collect(),
        assigns: assigned.iter().map(|pair| pair.assign.clone()).collect(),
        pairs: assigned
            .into_iter()
            .filter(|pair| !removed.contains(&pair.assign))
            .collect(),
        events,
        claims,
        order,
        revisions,
        executions,
        environments,
        machines,
    }
}

#[derive(Clone, Debug, Default)]
struct Truth {
    seen: BTreeSet<String>,
    current: BTreeSet<String>,
    accepted: BTreeSet<String>,
    revisions: Vec<(String, String)>,
    accepts: BTreeSet<String>,
}

fn descendants(revisions: &[(String, String)], claim: &str) -> BTreeSet<String> {
    fixpoint(BTreeSet::from([claim.to_owned()]), |reached| {
        revisions
            .iter()
            .filter(|(_, of)| reached.contains(of))
            .map(|(revision, _)| revision.clone())
            .chain(reached.iter().cloned())
            .collect()
    })
    .into_iter()
    .filter(|revision| revision != claim)
    .collect()
}

pub(crate) fn read(
    log: &Log,
    event: Option<&str>,
    environment: Option<&str>,
    leases: BTreeSet<(String, String)>,
) -> Result<Graph> {
    let event = event.map(|prefix| self::event(log, prefix)).transpose()?;
    let history = history(log, &event.iter().cloned().collect());
    let environment = environment
        .map(|prefix| {
            unique(log.environments.keys(), prefix)
                .ok_or_else(|| Error::NoEnvironment(prefix.to_owned()))
        })
        .transpose()?
        .map(|environment| latest(&history.revisions, &environment))
        .filter(|environment| history.environments.contains_key(environment));
    let machines = environment
        .as_ref()
        .and_then(|environment| history.environments.get(environment))
        .cloned()
        .unwrap_or_default();
    let held = fixpoint(machines.clone(), |held| {
        history
            .revisions
            .iter()
            .filter(|(revision, _)| held.contains(revision))
            .map(|(_, of)| of.clone())
            .chain(held.iter().cloned())
            .collect()
    });
    let counted: BTreeSet<String> = history
        .executions
        .iter()
        .filter(|execution| held.contains(&execution.machine))
        .map(|execution| execution.id.clone())
        .collect();
    let truth = history
        .events
        .iter()
        .fold(Truth::default(), |truth, event| {
            let stepped = match &event.act {
                Act::Claim { claim } if !truth.seen.contains(claim) => Truth {
                    seen: truth.seen.iter().chain([claim]).cloned().collect(),
                    current: truth.current.iter().chain([claim]).cloned().collect(),
                    ..truth
                },
                Act::Revise { revision, of } if history.claims.contains_key(of) => Truth {
                    revisions: truth
                        .revisions
                        .iter()
                        .cloned()
                        .chain([(revision.clone(), of.clone())])
                        .collect(),
                    current: truth.current.iter().chain([revision]).cloned().collect(),
                    ..truth
                },
                Act::Execute { execution, .. } => Truth {
                    accepts: truth
                        .accepts
                        .iter()
                        .cloned()
                        .chain(
                            history
                                .executions
                                .iter()
                                .filter(|done| {
                                    done.id == *execution
                                        && done.code == 0
                                        && counted.contains(&done.id)
                                })
                                .map(|done| done.claim.clone()),
                        )
                        .collect(),
                    ..truth
                },
                Act::Claim { .. }
                | Act::Revise { .. }
                | Act::Assign { .. }
                | Act::Unassign { .. }
                | Act::Declare { .. } => truth,
            };
            let claims = &history.claims;
            match (0..=claims.len()).try_fold(stepped, |truth, _| {
                let accepted = fixpoint(&truth.current & &truth.accepts, |accepted| {
                    claims
                        .iter()
                        .filter(|(id, parts)| {
                            accepted.contains(*id) && parts.premises.is_subset(accepted)
                        })
                        .filter_map(|(_, parts)| parts.conclusion.clone())
                        .filter(|conclusion| truth.current.contains(conclusion))
                        .chain(accepted.iter().cloned())
                        .collect()
                });
                let gives: BTreeSet<String> = truth
                    .current
                    .iter()
                    .filter(|claim| {
                        truth
                            .revisions
                            .iter()
                            .rposition(|(_, of)| of == *claim)
                            .is_some_and(|revised| {
                                truth
                                    .revisions
                                    .iter()
                                    .rposition(|(revision, _)| revision == *claim)
                                    .is_none_or(|introduced| revised > introduced)
                            })
                    })
                    .filter(|claim| {
                        !accepted.contains(*claim)
                            || !descendants(&truth.revisions, claim).is_disjoint(&accepted)
                    })
                    .cloned()
                    .collect();
                if gives.is_empty() {
                    ControlFlow::Break(Truth { accepted, ..truth })
                } else {
                    ControlFlow::Continue(Truth {
                        current: &truth.current - &gives,
                        ..truth
                    })
                }
            }) {
                ControlFlow::Break(truth) | ControlFlow::Continue(truth) => truth,
            }
        });
    let declined: BTreeSet<&String> = history
        .executions
        .iter()
        .filter(|execution| execution.code != 0 && counted.contains(&execution.id))
        .map(|execution| &execution.claim)
        .collect();
    let contested: BTreeSet<String> = truth
        .accepts
        .iter()
        .filter(|claim| declined.contains(claim))
        .cloned()
        .collect();
    let contradicted: BTreeSet<String> = contradictions(&history.claims, &truth.accepted)
        .iter()
        .filter_map(|not| history.claims.get(not))
        .flat_map(|parts| parts.premises.iter().cloned())
        .collect();
    let pending: BTreeSet<(String, String)> = history
        .pairs
        .iter()
        .map(|pair| {
            (
                latest(&truth.revisions, &pair.claim),
                latest(&history.revisions, &pair.machine),
            )
        })
        .filter(|(claim, machine)| {
            machines.contains(machine)
                && truth.current.contains(claim)
                && history
                    .claims
                    .get(claim)
                    .is_some_and(|parts| parts.premises.is_subset(&truth.accepted))
                && !history
                    .executions
                    .iter()
                    .any(|execution| execution.claim == *claim && execution.machine == *machine)
        })
        .collect();
    let leased: BTreeSet<String> = pending
        .iter()
        .filter(|pair| leases.contains(*pair))
        .map(|(claim, _)| claim.clone())
        .collect();
    Ok(Graph {
        ahead: log
            .events
            .iter()
            .fold(
                (
                    event.iter().cloned().collect::<BTreeSet<String>>(),
                    Vec::new(),
                ),
                |(reached, ahead): (BTreeSet<String>, Vec<String>), next| {
                    if event.is_none() || !next.parents.is_disjoint(&reached) {
                        (
                            reached.into_iter().chain([next.id.clone()]).collect(),
                            ahead.into_iter().chain([next.id.clone()]).collect(),
                        )
                    } else {
                        (reached, ahead)
                    }
                },
            )
            .1,
        environments: first(history.events.iter().filter_map(|event| match &event.act {
            Act::Declare { environment } => Some(environment),
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. } => None,
        }))
        .into_iter()
        .filter(|environment| latest(&history.revisions, environment) == *environment)
        .collect(),
        reading: truth
            .current
            .iter()
            .map(|claim| {
                (
                    claim.clone(),
                    Reading {
                        accepted: truth.accepted.contains(claim),
                        contested: contested.contains(claim),
                        contradiction: contradicted.contains(claim),
                    },
                )
            })
            .collect(),
        sets: [
            ("accepted", truth.accepted.clone()),
            ("contested", contested),
            ("contradiction", contradicted),
            (
                "pending",
                pending.iter().map(|(claim, _)| claim.clone()).collect(),
            ),
            ("leased", leased),
        ]
        .into_iter()
        .map(|(name, members)| (name.to_owned(), members))
        .collect(),
        relations: [
            (
                "premise",
                history
                    .claims
                    .iter()
                    .flat_map(|(id, parts)| {
                        parts
                            .premises
                            .iter()
                            .map(move |premise| (id.clone(), premise.clone()))
                    })
                    .collect(),
            ),
            (
                "conclusion",
                history
                    .claims
                    .iter()
                    .filter_map(|(id, parts)| {
                        parts
                            .conclusion
                            .as_ref()
                            .map(|conclusion| (id.clone(), conclusion.clone()))
                    })
                    .collect(),
            ),
            ("revision", truth.revisions.iter().cloned().collect()),
        ]
        .into_iter()
        .map(|(name, pairs)| (name.to_owned(), pairs))
        .collect(),
        event,
        environment,
        machines,
        events: history.events,
        claims: history.claims,
        order: history.order,
        numbers: history.numbers,
        revisions: truth.revisions,
        executions: history.executions,
        counted,
        current: truth.current,
        accepted: truth.accepted,
        pairs: history.pairs,
        pending,
        leases,
    })
}

fn contradictions(
    claims: &BTreeMap<String, Parts>,
    accepted: &BTreeSet<String>,
) -> BTreeSet<String> {
    claims
        .iter()
        .filter(|(id, parts)| {
            parts.conclusion.is_none()
                && !parts.premises.is_empty()
                && accepted.contains(*id)
                && parts.premises.is_subset(accepted)
        })
        .map(|(id, _)| id.clone())
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Provenance {
    pub rests: BTreeSet<(String, String)>,
    pub ends: BTreeSet<String>,
    pub accepts: BTreeSet<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    NoLongerFollows,
    Contradiction { not: String, with: BTreeSet<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub claim: String,
    pub reason: Reason,
    pub provenance: Provenance,
    pub cause: BTreeSet<String>,
}

fn accepting(graph: &Graph) -> impl Iterator<Item = &Execution> {
    graph
        .executions
        .iter()
        .filter(|execution| execution.code == 0 && graph.counted.contains(&execution.id))
}

fn provenance(graph: &Graph, claims: &BTreeSet<String>) -> Provenance {
    let executed: BTreeSet<&String> = accepting(graph).map(|execution| &execution.claim).collect();
    let supported: Vec<(&String, &Parts)> = graph
        .claims
        .iter()
        .filter(|(id, parts)| {
            graph.accepted.contains(*id) && parts.premises.is_subset(&graph.accepted)
        })
        .collect();
    let rests_of = |reached: &BTreeSet<String>| -> BTreeSet<(String, String)> {
        supported
            .iter()
            .flat_map(|(id, parts)| {
                parts
                    .premises
                    .iter()
                    .filter(|_| reached.contains(*id))
                    .map(|premise| ((*id).clone(), premise.clone()))
                    .chain(
                        parts
                            .conclusion
                            .iter()
                            .filter(|conclusion| {
                                reached.contains(*conclusion) && !executed.contains(conclusion)
                            })
                            .map(|conclusion| (conclusion.clone(), (*id).clone())),
                    )
            })
            .collect()
    };
    let reached = fixpoint(claims.clone(), |reached| {
        rests_of(reached)
            .into_iter()
            .map(|(_, on)| on)
            .chain(reached.iter().cloned())
            .collect()
    });
    let rests = rests_of(&reached);
    Provenance {
        ends: reached
            .iter()
            .filter(|claim| {
                executed.contains(claim) && !rests.iter().any(|(from, _)| from == *claim)
            })
            .cloned()
            .collect(),
        accepts: accepting(graph)
            .filter(|execution| reached.contains(&execution.claim))
            .map(|execution| (execution.claim.clone(), execution.machine.clone()))
            .collect(),
        rests,
    }
}

pub fn diff(earlier: &Graph, later: &Graph) -> Vec<Violation> {
    let since: Vec<&(String, String)> = later
        .revisions
        .iter()
        .filter(|revision| !earlier.revisions.contains(revision))
        .collect();
    let stood = contradictions(&earlier.claims, &earlier.accepted);
    earlier
        .accepted
        .iter()
        .filter(|claim| {
            !later.accepted.contains(*claim)
                && descendants(&later.revisions, claim).is_disjoint(&later.accepted)
        })
        .map(|claim| {
            let provenance = provenance(earlier, &BTreeSet::from([claim.clone()]));
            Violation {
                claim: claim.clone(),
                reason: Reason::NoLongerFollows,
                cause: since
                    .iter()
                    .filter(|(_, of)| provenance.ends.contains(of))
                    .map(|(revision, _)| revision.clone())
                    .collect(),
                provenance,
            }
        })
        .chain(
            contradictions(&later.claims, &later.accepted)
                .into_iter()
                .filter(|not| !stood.contains(not))
                .filter_map(|not| later.claims.get(&not).map(|parts| (not, parts)))
                .flat_map(|(not, parts)| {
                    let provenance = provenance(later, &BTreeSet::from([not.clone()]));
                    parts
                        .premises
                        .iter()
                        .filter(|premise| earlier.accepted.contains(*premise))
                        .map(|premise| Violation {
                            claim: premise.clone(),
                            reason: Reason::Contradiction {
                                not: not.clone(),
                                with: parts
                                    .premises
                                    .iter()
                                    .filter(|other| *other != premise)
                                    .cloned()
                                    .collect(),
                            },
                            cause: since
                                .iter()
                                .filter(|(revision, _)| provenance.ends.contains(revision))
                                .map(|(revision, _)| revision.clone())
                                .collect(),
                            provenance: provenance.clone(),
                        })
                        .collect::<Vec<_>>()
                }),
        )
        .collect()
}
