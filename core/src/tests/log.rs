#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{by, claim, declare, gives, head, person, revise, stated, store};
use crate::{Act, Error, Machine, Parts, Refusal, Revision, Wrote};

fn form(kind: &str, body: &str) -> String {
    crate::hash(format!("{kind} {}\0{body}", body.len()).as_bytes())
}

fn said(wrote: crate::Result<Wrote>) -> Result<String, String> {
    wrote.map(|wrote| wrote.id).map_err(|e| e.to_string())
}

fn refused(why: Refusal) -> Result<String, String> {
    Err(Error::Refused(why).to_string())
}

#[test]
fn one_entry_is_one_claim_named_by_the_hash_of_its_form() {
    let mut store = store("log-entry", std::process::id());
    let first = crate::claim(&mut store, &[], &stated("Peak load is 60,000")).unwrap();
    assert_eq!(first.id, form("claim", "\nPeak load is 60,000"));
    assert_eq!(
        first.event,
        Some(form("event", &format!("act claim\nclaim {}\n", first.id)))
    );
    let parents = head(&store);
    let again = crate::claim(&mut store, &parents, &stated("Peak load is 60,000")).unwrap();
    assert_eq!(
        (again.id, again.event),
        (first.id.clone(), None),
        "an entry among the events it descends from writes nothing"
    );
    let not = claim(&mut store, &gives(&[&first.id], None));
    assert_eq!(not, form("claim", &format!("premise {}\n\n", first.id)));
    let environment = declare(&mut store, &[by(&person("b")), by(&person("a"))]);
    let [a, b] = [person("a"), person("b")];
    let (low, high) = if a < b { (a, b) } else { (b, a) };
    assert_eq!(
        environment,
        form("environment", &format!("machine {low}\nmachine {high}\n"))
    );
}

#[test]
fn an_event_names_its_parent_and_an_execution_names_its_parts() {
    let mut store = store("log-event", std::process::id());
    let claimed = crate::claim(&mut store, &[], &stated("x")).unwrap();
    let parent = claimed.event.unwrap();
    let executed = crate::execute(
        &mut store,
        std::slice::from_ref(&parent),
        &claimed.id,
        &person("p"),
        3,
        b"no",
    )
    .unwrap();
    let graph = crate::at(&store, executed.event.as_deref(), None).unwrap();
    let [execution]: [crate::Execution; 1] = graph.executions.clone().try_into().unwrap();
    let context = crate::hash(b"statement 1\nx\n");
    let answer = crate::hash(b"no");
    assert_eq!(
        (
            &execution.context,
            &execution.trace,
            &execution.answer,
            execution.code
        ),
        (&context, &answer, &answer, 3)
    );
    assert_eq!(
        execution.id,
        form(
            "execution",
            &format!(
                "machine {}\nclaim {}\nexit 3\nanswer {answer}\ntime {}\n",
                person("p"),
                claimed.id,
                execution.time
            )
        )
    );
    assert_eq!(
        executed.event,
        Some(form(
            "event",
            &format!(
                "parent {parent}\nact execute\nexecution {}\ncontext {context}\ntrace {answer}\n",
                execution.id
            )
        ))
    );
}

#[test]
fn a_claim_whose_parts_break_its_shape_is_refused_and_leaves_no_event() {
    let mut store = store("log-refused", std::process::id());
    let a = claim(&mut store, &stated("a"));
    let k = claim(&mut store, &gives(&[&a], Some(&a)));
    let parents = head(&store);
    assert_eq!(
        said(crate::claim(&mut store, &parents, &Parts::default())),
        refused(Refusal::NoStatement)
    );
    assert_eq!(
        said(crate::claim(
            &mut store,
            &parents,
            &Parts {
                statement: b"words".to_vec(),
                ..gives(&[&a], None)
            }
        )),
        refused(Refusal::StatementBesidePremises)
    );
    assert_eq!(
        said(crate::claim(&mut store, &parents, &gives(&[], Some(&a)))),
        refused(Refusal::ConclusionAlone)
    );
    assert_eq!(
        said(crate::claim(&mut store, &parents, &gives(&[&a], Some(&k)))),
        refused(Refusal::ConclusionWithPremises(k.clone()))
    );
    assert_eq!(
        said(crate::claim(
            &mut store,
            &parents,
            &gives(&[&"px-9".to_owned()], None)
        )),
        Err(Error::NoClaim("px-9".to_owned()).to_string())
    );
    assert_eq!(crate::at(&store, None, None).unwrap().ahead.len(), 2);
    assert_eq!(
        claim(&mut store, &gives(&[&"px-1".to_owned()], None)),
        gives(&[&a], None).id()
    );
}

#[test]
fn the_log_refuses_what_names_nothing_of_its_kind() {
    let mut store = store("log-kinds", std::process::id());
    let a = claim(&mut store, &stated("a"));
    let environment = declare(&mut store, &[by(&person("p"))]);
    let parents = head(&store);
    assert_eq!(
        said(crate::revise(
            &mut store,
            &parents,
            &Revision::Claim(stated("a")),
            &a
        )),
        refused(Refusal::RevisionOfItself)
    );
    assert_eq!(
        said(crate::revise(
            &mut store,
            &parents,
            &Revision::Machine(b"m".to_vec()),
            &a
        )),
        refused(Refusal::RevisionAcrossKinds(a.clone()))
    );
    assert_eq!(
        said(crate::revise(
            &mut store,
            &parents,
            &Revision::Claim(stated("b")),
            &environment
        )),
        refused(Refusal::RevisionAcrossKinds(environment.clone()))
    );
    assert_eq!(
        said(crate::revise(
            &mut store,
            &parents,
            &Revision::Claim(stated("b")),
            "nothing"
        )),
        refused(Refusal::NoEntry("nothing".to_owned()))
    );
    assert_eq!(
        said(crate::unassign(&mut store, &parents, &parents)),
        refused(Refusal::NotAnAssign(parents.concat()))
    );
    assert_eq!(
        said(crate::assign(
            &mut store,
            &parents,
            &a,
            &Machine::Hash("ABC".to_owned())
        )),
        refused(Refusal::NotAHash("ABC".to_owned()))
    );
    assert_eq!(
        said(crate::claim(&mut store, &["0000".to_owned()], &stated("b"))),
        Err(Error::NoEvent("0000".to_owned()).to_string())
    );
    assert_eq!(crate::at(&store, None, None).unwrap().ahead.len(), 2);
}

#[test]
fn the_log_is_append_only() {
    let mut store = store("log-append-only", std::process::id());
    let a = claim(&mut store, &stated("a"));
    super::execute(&mut store, &a, &person("p"), 0);
    let conn = rusqlite::Connection::open(store.dir.join("praxis.db")).unwrap();
    let refusals: Vec<String> = [
        "UPDATE event SET act = 'revise'",
        "DELETE FROM event",
        "DELETE FROM record",
        "UPDATE claim SET statement = x'00'",
        "DELETE FROM blobs",
    ]
    .into_iter()
    .map(|sql| {
        conn.execute(sql, [])
            .map_or_else(|e| e.to_string(), |n| format!("{n} rows changed"))
    })
    .collect();
    assert_eq!(
        refusals,
        [
            "the log is append-only",
            "the log is append-only",
            "the log is append-only",
            "the log is append-only",
            "blobs are immutable"
        ]
    );
}

#[test]
fn two_writes_on_one_parent_are_two_branches_and_a_merge_reads_both() {
    let mut store = store("log-branches", std::process::id());
    let a = crate::claim(&mut store, &[], &stated("a")).unwrap();
    let root = vec![a.event.clone().unwrap()];
    let b = crate::claim(&mut store, &root, &stated("b")).unwrap();
    let c = crate::claim(&mut store, &root, &stated("c")).unwrap();
    let claims = |store: &crate::Store, event: &Option<String>| -> Vec<String> {
        crate::at(store, event.as_deref(), None).unwrap().order
    };
    assert_eq!(claims(&store, &b.event), [a.id.clone(), b.id.clone()]);
    assert_eq!(claims(&store, &c.event), [a.id.clone(), c.id.clone()]);
    assert_eq!(
        crate::at(&store, b.event.as_deref(), None)
            .unwrap()
            .numbers
            .get(&c.id),
        Some(&3),
        "a store numbers its claims in the order it made them, on every branch"
    );
    let on_b = crate::claim(&mut store, &[b.event.clone().unwrap()], &stated("c")).unwrap();
    assert_ne!(
        on_b.event, None,
        "c is not among the events b descends from"
    );
    let merged = crate::claim(
        &mut store,
        &[b.event.clone().unwrap(), c.event.clone().unwrap()],
        &stated("d"),
    )
    .unwrap();
    assert_eq!(claims(&store, &merged.event).len(), 4);
    let graph = crate::at(&store, merged.event.as_deref(), None).unwrap();
    assert_eq!(
        graph.events.last().map(|event| event.parents.len()),
        Some(2)
    );
    assert_eq!(
        crate::at(&store, a.event.as_deref(), None)
            .unwrap()
            .ahead
            .len(),
        4,
        "every later event descends from the first"
    );
}

#[test]
fn a_revision_builds_each_claim_that_names_the_revised_premise_again() {
    let mut store = store("log-rebuilt", std::process::id());
    let [nodes, rate, capacity] = ["100 nodes", "1,000 each", "capacity 100,000"]
        .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&nodes, &rate], Some(&capacity)));
    let ten = revise(&mut store, &stated("10 nodes"), &nodes);
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let graph = crate::at(&store, head(&store).first().map(String::as_str), None).unwrap();
    assert_eq!(
        graph
            .events
            .iter()
            .skip(4)
            .map(|event| event.act.clone())
            .collect::<Vec<_>>(),
        [
            Act::Claim { claim: ten.clone() },
            Act::Revise {
                revision: ten.clone(),
                of: nodes.clone()
            },
            Act::Claim {
                claim: again.clone()
            },
            Act::Revise {
                revision: again.clone(),
                of: product.clone()
            },
        ]
    );
    assert_eq!(
        graph
            .events
            .iter()
            .skip(5)
            .zip(graph.events.iter().skip(4))
            .filter(|(event, before)| !event.parents.contains(&before.id))
            .count(),
        0,
        "an act that writes several events chains them"
    );
    assert_eq!(graph.revisions, [(ten, nodes), (again, product)]);
}

#[test]
fn restating_an_earlier_entry_gives_the_earlier_claim() {
    let mut store = store("log-revert", std::process::id());
    let a = claim(&mut store, &stated("a"));
    let b = revise(&mut store, &stated("b"), &a);
    let back = revise(&mut store, &stated("a"), &b);
    assert_eq!(back, a);
    let graph = crate::at(&store, head(&store).first().map(String::as_str), None).unwrap();
    assert_eq!(graph.current.iter().collect::<Vec<_>>(), [&a]);
    assert_eq!(graph.revisions, [(b.clone(), a.clone()), (a, b)]);
}
