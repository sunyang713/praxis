use praxis_graph::{Detail, Event, Execution, Parts};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub seq: i64,
    pub claims: BTreeMap<String, Parts>,
    pub order: Vec<String>,
    pub revisions: Vec<(String, String)>,
    pub executions: Vec<(String, Execution)>,
    pub current: BTreeSet<String>,
    pub accepted: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub accepted: bool,
    pub contested: bool,
    pub contradiction: bool,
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

pub fn at(events: &[Event], seq: i64, counts: &dyn Fn(&Execution) -> bool) -> Graph {
    events
        .iter()
        .take_while(|event| event.seq <= seq)
        .fold(Graph::default(), |graph, event| {
            let read = match &event.detail {
                Detail::Claim(parts) => Graph {
                    seq: event.seq,
                    claims: graph
                        .claims
                        .into_iter()
                        .chain([(event.claim.clone(), parts.clone())])
                        .collect(),
                    order: graph
                        .order
                        .into_iter()
                        .chain([event.claim.clone()])
                        .collect(),
                    current: graph
                        .current
                        .into_iter()
                        .chain([event.claim.clone()])
                        .collect(),
                    ..graph
                },
                Detail::Revise { of } => Graph {
                    seq: event.seq,
                    revisions: graph
                        .revisions
                        .into_iter()
                        .chain([(event.claim.clone(), of.clone())])
                        .collect(),
                    current: graph
                        .current
                        .into_iter()
                        .chain([event.claim.clone()])
                        .collect(),
                    ..graph
                },
                Detail::Execute(execution) => Graph {
                    seq: event.seq,
                    executions: graph
                        .executions
                        .into_iter()
                        .chain(counts(execution).then(|| (event.claim.clone(), execution.clone())))
                        .collect(),
                    ..graph
                },
            };
            match (0..=read.claims.len()).try_fold(read, |graph, _| {
                let executed = accepts(&graph);
                let base: BTreeSet<String> = &graph.current & &executed;
                let accepted = match (0..=graph.claims.len()).try_fold(base, |accepted, _| {
                    let next: BTreeSet<String> = graph
                        .claims
                        .iter()
                        .filter(|(id, parts)| {
                            accepted.contains(*id) && parts.premises.is_subset(&accepted)
                        })
                        .filter_map(|(_, parts)| parts.conclusion.clone())
                        .filter(|conclusion| graph.current.contains(conclusion))
                        .chain(accepted.iter().cloned())
                        .collect();
                    if next == accepted {
                        ControlFlow::Break(accepted)
                    } else {
                        ControlFlow::Continue(next)
                    }
                }) {
                    ControlFlow::Break(accepted) | ControlFlow::Continue(accepted) => accepted,
                };
                let gives: BTreeSet<String> = graph
                    .current
                    .iter()
                    .filter(|claim| {
                        graph
                            .revisions
                            .iter()
                            .rposition(|(_, of)| of == *claim)
                            .is_some_and(|revised| {
                                graph
                                    .revisions
                                    .iter()
                                    .rposition(|(revision, _)| revision == *claim)
                                    .is_none_or(|introduced| revised > introduced)
                            })
                    })
                    .filter(|claim| {
                        !accepted.contains(*claim)
                            || !revisions(&graph, claim).is_disjoint(&accepted)
                    })
                    .cloned()
                    .collect();
                if gives.is_empty() {
                    ControlFlow::Break(Graph { accepted, ..graph })
                } else {
                    ControlFlow::Continue(Graph {
                        current: &graph.current - &gives,
                        ..graph
                    })
                }
            }) {
                ControlFlow::Break(graph) | ControlFlow::Continue(graph) => graph,
            }
        })
}

pub fn number(graph: &Graph, claim: &str) -> Option<usize> {
    graph
        .order
        .iter()
        .position(|id| id == claim)
        .map(|index| index + 1)
}

pub fn named(graph: &Graph, name: &str) -> Option<String> {
    name.strip_prefix("px-")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(|n| n.checked_sub(1))
        .and_then(|index| graph.order.get(index))
        .or_else(|| graph.order.iter().find(|id| *id == name))
        .cloned()
}

pub fn accepts(graph: &Graph) -> BTreeSet<String> {
    graph
        .executions
        .iter()
        .filter(|(_, execution)| execution.code == 0)
        .map(|(claim, _)| claim.clone())
        .collect()
}

pub fn revisions(graph: &Graph, claim: &str) -> BTreeSet<String> {
    match (0..=graph.revisions.len()).try_fold(BTreeSet::from([claim.to_owned()]), |reached, _| {
        let next: BTreeSet<String> = graph
            .revisions
            .iter()
            .filter(|(_, of)| reached.contains(of))
            .map(|(revision, _)| revision.clone())
            .chain(reached.iter().cloned())
            .collect();
        if next == reached {
            ControlFlow::Break(reached)
        } else {
            ControlFlow::Continue(next)
        }
    }) {
        ControlFlow::Break(reached) | ControlFlow::Continue(reached) => reached
            .into_iter()
            .filter(|revision| revision != claim)
            .collect(),
    }
}

pub fn contested(graph: &Graph) -> BTreeSet<String> {
    let declined: BTreeSet<&String> = graph
        .executions
        .iter()
        .filter(|(_, execution)| execution.code != 0)
        .map(|(claim, _)| claim)
        .collect();
    accepts(graph)
        .into_iter()
        .filter(|claim| declined.contains(claim))
        .collect()
}

pub fn contradictions(graph: &Graph) -> BTreeSet<String> {
    graph
        .claims
        .iter()
        .filter(|(id, parts)| {
            parts.conclusion.is_none()
                && !parts.premises.is_empty()
                && graph.accepted.contains(*id)
                && parts.premises.is_subset(&graph.accepted)
        })
        .map(|(id, _)| id.clone())
        .collect()
}

pub fn standing(graph: &Graph) -> BTreeMap<String, Standing> {
    let contested = contested(graph);
    let contradicted: BTreeSet<&String> = contradictions(graph)
        .iter()
        .filter_map(|not| graph.claims.get(not))
        .flat_map(|parts| &parts.premises)
        .collect();
    graph
        .current
        .iter()
        .map(|claim| {
            (
                claim.clone(),
                Standing {
                    accepted: graph.accepted.contains(claim),
                    contested: contested.contains(claim),
                    contradiction: contradicted.contains(claim),
                },
            )
        })
        .collect()
}

pub fn diff(
    earlier: &Graph,
    later: &Graph,
) -> BTreeMap<String, (Option<Standing>, Option<Standing>)> {
    let (before, after) = (standing(earlier), standing(later));
    before
        .keys()
        .chain(after.keys())
        .map(|claim| {
            (
                claim.clone(),
                (before.get(claim).copied(), after.get(claim).copied()),
            )
        })
        .filter(|(_, (before, after))| before != after)
        .collect()
}

pub fn provenance(graph: &Graph, claims: &BTreeSet<String>) -> Provenance {
    let executed = accepts(graph);
    let rests = match (0..=graph.claims.len()).try_fold(
        (claims.clone(), BTreeSet::new()),
        |(reached, _): (BTreeSet<String>, BTreeSet<(String, String)>), _| {
            let rests: BTreeSet<(String, String)> = graph
                .claims
                .iter()
                .filter(|(id, parts)| {
                    graph.accepted.contains(*id) && parts.premises.is_subset(&graph.accepted)
                })
                .flat_map(|(id, parts)| {
                    parts
                        .premises
                        .iter()
                        .filter(|_| reached.contains(id))
                        .map(|premise| (id.clone(), premise.clone()))
                        .chain(
                            parts
                                .conclusion
                                .iter()
                                .filter(|conclusion| {
                                    reached.contains(*conclusion) && !executed.contains(*conclusion)
                                })
                                .map(|conclusion| (conclusion.clone(), id.clone())),
                        )
                })
                .collect();
            let next: BTreeSet<String> = rests
                .iter()
                .map(|(_, on)| on.clone())
                .chain(reached.iter().cloned())
                .collect();
            if next == reached {
                ControlFlow::Break((reached, rests))
            } else {
                ControlFlow::Continue((next, rests))
            }
        },
    ) {
        ControlFlow::Break((_, rests)) | ControlFlow::Continue((_, rests)) => rests,
    };
    let reached: BTreeSet<&String> = claims
        .iter()
        .chain(rests.iter().map(|(_, on)| on))
        .collect();
    Provenance {
        ends: reached
            .iter()
            .filter(|claim| {
                executed.contains(**claim) && !rests.iter().any(|(from, _)| from == **claim)
            })
            .map(|claim| (*claim).clone())
            .collect(),
        accepts: graph
            .executions
            .iter()
            .filter(|(claim, execution)| execution.code == 0 && reached.contains(claim))
            .map(|(claim, execution)| (claim.clone(), execution.work.machine.clone()))
            .collect(),
        rests,
    }
}

pub fn violations(earlier: &Graph, later: &Graph) -> Vec<Violation> {
    let since = later
        .revisions
        .get(earlier.revisions.len()..)
        .unwrap_or(&[]);
    let stood = contradictions(earlier);
    earlier
        .accepted
        .iter()
        .filter(|claim| {
            !later.accepted.contains(*claim) && revisions(later, claim).is_disjoint(&later.accepted)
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
            contradictions(later)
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
