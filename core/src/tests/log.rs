use super::{LIMIT, assign, by, claim, free, gives, id, now, script, stated, store, worded};
use crate::{Act, End, Error, Executed, Exit, Parts, Refusal, Revision, Store};
use std::collections::BTreeSet;
use std::time::SystemTime;

#[test]
fn an_entrys_id_is_the_hash_of_its_form() {
    let mut store = store("log-form", std::process::id());
    let free = free();
    let a = claim(&mut store, &stated("a"));
    let b = claim(&mut store, &stated("b"));
    let c = claim(&mut store, &stated("c"));
    assert_eq!(a, crate::hash(b"claim 2\0\na"));
    let (low, high) = (a.clone().min(b.clone()), a.clone().max(b.clone()));
    let lines = format!("premise {low}\npremise {high}\nconclusion {c}\n\n");
    assert_eq!(
        claim(&mut store, &gives(&[&a, &b], Some(&c))),
        crate::hash(format!("claim {}\0{lines}", lines.len()).as_bytes())
    );
    let again = crate::claim(&mut store, &stated("a"), &by(&free)).unwrap();
    assert_eq!((again.action, again.id), (None, a.clone()));
    let actions = now(&store, &[], SystemTime::now).actions;
    let [first, second] = [0, 1].map(|at| actions.get(at).unwrap());
    let form = format!(
        "type claim\nclaim {a}\nby {}\nanswer {}\n",
        id(&free),
        crate::hash(b"yes")
    );
    assert_eq!(
        first.id,
        crate::hash(format!("action {}\0{form}", form.len()).as_bytes())
    );
    assert_eq!(second.after, BTreeSet::from([first.id.clone()]));
    assert_eq!(actions.len(), 4);
}

#[test]
fn the_log_refuses_what_breaks_an_entrys_shape() {
    let mut store = store("log-refuses", std::process::id());
    let free = free();
    let a = claim(&mut store, &stated("a"));
    let b = claim(&mut store, &stated("b"));
    let k = claim(&mut store, &gives(&[&a], Some(&b)));
    let none = "0".repeat(64);
    let refused = |refusal: Refusal| Err(refusal.to_string());
    let claimed = |store: &mut Store, parts: &Parts| {
        crate::claim(store, parts, &by(&free))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        claimed(&mut store, &Parts::default()),
        refused(Refusal::NoStatement)
    );
    assert_eq!(
        claimed(
            &mut store,
            &Parts {
                conclusion: Some(a.clone()),
                ..stated("c")
            }
        ),
        refused(Refusal::ConclusionAlone)
    );
    assert_eq!(
        claimed(
            &mut store,
            &Parts {
                statement: b"words".to_vec(),
                ..gives(&[&a], None)
            }
        ),
        refused(Refusal::StatementBesidePremises)
    );
    assert_eq!(
        claimed(&mut store, &gives(&[&a], Some(&k))),
        refused(Refusal::ConclusionWithPremises(k.clone()))
    );
    assert_eq!(
        claimed(&mut store, &gives(&[&none], None)),
        Err(Error::NoClaim(none.clone()).to_string())
    );
    assert_eq!(
        crate::assign(&mut store, &none, &free, &by(&free))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string()),
        Err(Error::NoClaim(none.clone()).to_string())
    );
    let revised = |store: &mut Store, revision: &Revision, of: &String| {
        crate::revise(store, revision, std::slice::from_ref(of), &by(&free))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        revised(&mut store, &Revision::Claim(stated("a")), &a),
        refused(Refusal::RevisionOfItself)
    );
    assert_eq!(
        revised(&mut store, &Revision::Claim(stated("c")), &id(&free)),
        refused(Refusal::RevisionAcrossKinds(id(&free)))
    );
    assert_eq!(
        revised(&mut store, &Revision::Machine(b"#!/bin/sh\n".to_vec()), &a),
        refused(Refusal::RevisionAcrossKinds(a.clone()))
    );
    let made = now(&store, &[], SystemTime::now).actions;
    let first = made.first().unwrap().id.clone();
    assert_eq!(
        crate::withdraw(&mut store, std::slice::from_ref(&first), &by(&free))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string()),
        refused(Refusal::NotAnAssign(first))
    );
    let never = script("exit 1");
    assert_eq!(
        crate::claim(&mut store, &stated("c"), &by(&never))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string()),
        refused(Refusal::NotAccepted {
            machine: id(&never),
            end: End::Exit(1)
        })
    );
    assert_eq!(
        now(&store, &[], SystemTime::now).actions.len(),
        made.len(),
        "a refused act writes nothing"
    );
}

#[test]
fn a_machine_speaks_once_on_a_claim() {
    let mut store = store("log-once", std::process::id());
    let judge = worded("judge");
    let a = claim(&mut store, &stated("a"));
    let free = free();
    let executed = |store: &mut Store, answer: &[u8], assigned: Option<&crate::By<'_>>| {
        crate::execute(store, &a, &judge, answer, LIMIT, assigned).map_err(|e| e.to_string())
    };
    assert_eq!(
        executed(&mut store, b"no", None),
        Err(Refusal::NoAssign {
            machine: id(&judge),
            claim: a.clone()
        }
        .to_string()),
        "no execution is recorded where no assign names the machine on the claim"
    );
    let first = executed(&mut store, b"no", Some(&by(&free))).unwrap();
    assert_eq!(
        now(&store, &[&free, &judge], SystemTime::now)
            .actions
            .iter()
            .map(|action| action.act.word())
            .collect::<Vec<_>>(),
        ["claim", "assign", "execute"],
        "the assign is written before the execution it was missing for"
    );
    assert!(
        matches!(
            first,
            Executed::Execution {
                exit: Exit::Reject,
                ..
            }
        ),
        "{first:?}"
    );
    assert_eq!(
        executed(&mut store, b"yes", None),
        Err(Refusal::Spoke {
            machine: id(&judge),
            claim: a.clone()
        }
        .to_string())
    );
    let read = now(&store, &[&judge], SystemTime::now);
    assert_eq!(
        (read.accept.len(), read.reject),
        (0, BTreeSet::from([(a, id(&judge))]))
    );
}

#[test]
fn an_assignment_made_again_after_a_withdraw_is_in_force() {
    let mut store = store("log-withdraw", std::process::id());
    let (free, judge, other) = (free(), worded("judge"), worded("other"));
    let a = claim(&mut store, &stated("a"));
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let first = assign(&mut store, &a, &judge);
    assert_eq!(
        now(&store, &[&free, &judge], SystemTime::now).assignment,
        pair
    );
    assert_eq!(
        now(&store, &[&judge], SystemTime::now).assignment,
        BTreeSet::new(),
        "an assign counts only where its machine is held"
    );
    crate::withdraw(&mut store, std::slice::from_ref(&first), &by(&other)).unwrap();
    assert_eq!(
        now(&store, &[&free, &judge], SystemTime::now).assignment,
        pair,
        "a withdraw by a machine the reader does not hold removes nothing"
    );
    assert_eq!(
        now(&store, &[&free, &judge, &other], SystemTime::now).assignment,
        BTreeSet::new()
    );
    let second = assign(&mut store, &a, &judge);
    assert_ne!(first, second);
    let read = now(&store, &[&free, &judge, &other], SystemTime::now);
    assert_eq!(read.assignment, pair);
    assert!(
        matches!(
            &read.actions.last().unwrap().act,
            Act::Assign { machine, .. } if *machine == id(&judge)
        ),
        "{:?}",
        read.actions.last()
    );
}
