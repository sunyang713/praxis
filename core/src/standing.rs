use crate::graph::{self, Detail, Event, Execution, Live, Parts, Work};
use crate::store::{self, Store};
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::path::PathBuf;

pub type Relation = BTreeSet<(String, String)>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub seq: i64,
    pub events: Vec<Event>,
    pub claims: BTreeMap<String, Parts>,
    pub order: Vec<String>,
    pub revisions: Vec<(String, String)>,
    pub executions: Vec<(String, Execution)>,
    pub current: BTreeSet<String>,
    pub accepted: BTreeSet<String>,
    pub standing: BTreeMap<String, Standing>,
    pub queued: Vec<(String, String)>,
    pub leased: BTreeSet<(String, String)>,
    pub machines: BTreeMap<String, PathBuf>,
    pub sets: BTreeMap<String, BTreeSet<String>>,
    pub relations: BTreeMap<String, Relation>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Point {
    Live,
    At(i64),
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

pub fn at(store: &Store, point: Point, counts: &dyn Fn(&Execution) -> bool) -> Result<Graph> {
    let tx = store.conn.unchecked_transaction()?;
    let rows: Vec<(i64, String, String, String)> = tx
        .prepare("SELECT seq, claim, type, ts FROM log ORDER BY seq")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let events: Vec<Event> = rows
        .into_iter()
        .map(|(seq, claim, kind, ts)| {
            let detail = match kind.as_str() {
                "claim" => Ok(Detail::Claim(graph::entry(&tx, seq)?)),
                "revise" => Ok(Detail::Revise {
                    of: tx
                        .prepare_cached("SELECT of FROM log_revise WHERE seq = ?1")?
                        .query_row([seq], |r| r.get(0))?,
                }),
                "execute" => Ok(Detail::Execute(
                    tx.prepare_cached(
                        "SELECT id, machine, context, trace, answer, code, time
                         FROM log_execute WHERE seq = ?1",
                    )?
                    .query_row([seq], |r| {
                        Ok(Execution {
                            id: r.get(0)?,
                            work: Work {
                                machine: r.get(1)?,
                                context: r.get(2)?,
                                trace: r.get(3)?,
                                answer: r.get(4)?,
                            },
                            code: r.get(5)?,
                            time: r.get(6)?,
                        })
                    })?,
                )),
                other => Err(Error::UnknownEvent(other.to_owned())),
            }?;
            Ok(Event {
                seq,
                claim,
                ts,
                detail,
            })
        })
        .collect::<Result<_>>()?;
    let live = match point {
        Point::Live => graph::live(&tx)?,
        Point::At(_) => Live::default(),
    };
    tx.commit()?;
    let through = match point {
        Point::Live => i64::MAX,
        Point::At(seq) => seq,
    };
    let graph = events.iter().take_while(|event| event.seq <= through).fold(
        Graph::default(),
        |graph, event| {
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
        },
    );
    let declined: BTreeSet<&String> = graph
        .executions
        .iter()
        .filter(|(_, execution)| execution.code != 0)
        .map(|(claim, _)| claim)
        .collect();
    let contested: BTreeSet<String> = accepts(&graph)
        .into_iter()
        .filter(|claim| declined.contains(claim))
        .collect();
    let contradicted: BTreeSet<String> = contradictions(&graph)
        .iter()
        .filter_map(|not| graph.claims.get(not))
        .flat_map(|parts| parts.premises.iter().cloned())
        .collect();
    Ok(Graph {
        events,
        standing: graph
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
            .collect(),
        sets: [
            ("accepted", graph.accepted.clone()),
            ("contested", contested),
            ("contradiction", contradicted),
            (
                "leased",
                live.leased.iter().map(|(claim, _)| claim.clone()).collect(),
            ),
            (
                "queued",
                live.queued.iter().map(|(claim, _)| claim.clone()).collect(),
            ),
        ]
        .into_iter()
        .map(|(name, members)| (name.to_owned(), members))
        .collect(),
        relations: [
            (
                "premise",
                graph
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
                graph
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
            ("revision", graph.revisions.iter().cloned().collect()),
        ]
        .into_iter()
        .map(|(name, pairs)| (name.to_owned(), pairs))
        .collect(),
        queued: live.queued,
        leased: live.leased,
        machines: store::machines(store)?,
        ..graph
    })
}

fn accepts(graph: &Graph) -> BTreeSet<String> {
    graph
        .executions
        .iter()
        .filter(|(_, execution)| execution.code == 0)
        .map(|(claim, _)| claim.clone())
        .collect()
}

fn revisions(graph: &Graph, claim: &str) -> BTreeSet<String> {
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

fn contradictions(graph: &Graph) -> BTreeSet<String> {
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

fn provenance(graph: &Graph, claims: &BTreeSet<String>) -> Provenance {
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

pub fn diff(earlier: &Graph, later: &Graph) -> Vec<Violation> {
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
