use super::{
    Keyed, armored, assign, by, claim, gives, id, key, machine, now, sign, stated, store, writer,
};
use crate::{Act, Error, Parts, Refusal, Revision, Signer, Store, Verdict};
use std::collections::BTreeSet;
use std::time::SystemTime;

#[test]
fn an_entrys_id_is_the_hash_of_its_form() {
    let mut store = store("log-form", std::process::id());
    let writer = writer();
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
    let again = by(&writer, |by| crate::claim(&mut store, &stated("a"), by)).unwrap();
    assert_eq!((again.action, again.id), (None, a.clone()));
    let actions = now(&store, &[], &[], SystemTime::now).actions;
    let [first, second] = [0, 1].map(|at| actions.get(at).unwrap());
    let form = format!(
        "type claim\nclaim {a}\nkey {}\nsignature {}\n",
        writer.id, first.signature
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
    let writer = writer();
    let judge = machine("judge");
    let a = claim(&mut store, &stated("a"));
    let b = claim(&mut store, &stated("b"));
    let k = claim(&mut store, &gives(&[&a], Some(&b)));
    assign(&mut store, &a, &judge);
    let none = "0".repeat(64);
    let refused = |refusal: Refusal| Err(refusal.to_string());
    let claimed = |store: &mut Store, parts: &Parts| {
        by(&writer, |by| crate::claim(store, parts, by))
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
        by(&writer, |by| crate::assign(&mut store, &none, &judge, by))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string()),
        Err(Error::NoClaim(none.clone()).to_string())
    );
    let revised = |store: &mut Store, revision: &Revision, of: &String| {
        by(&writer, |by| {
            crate::revise(store, revision, std::slice::from_ref(of), by)
        })
        .map(|wrote| wrote.id)
        .map_err(|e| e.to_string())
    };
    assert_eq!(
        revised(&mut store, &Revision::Claim(stated("a")), &a),
        refused(Refusal::RevisionOfItself)
    );
    assert_eq!(
        revised(&mut store, &Revision::Claim(stated("c")), &id(&judge)),
        refused(Refusal::RevisionAcrossKinds(id(&judge)))
    );
    assert_eq!(
        revised(&mut store, &Revision::Machine(b"#!/bin/sh\n".to_vec()), &a),
        refused(Refusal::RevisionAcrossKinds(a.clone()))
    );
    let made = now(&store, &[], &[], SystemTime::now).actions;
    let first = made.first().unwrap().id.clone();
    assert_eq!(
        by(&writer, |by| crate::withdraw(
            &mut store,
            std::slice::from_ref(&first),
            by
        ))
        .map(|wrote| wrote.id)
        .map_err(|e| e.to_string()),
        refused(Refusal::NotAnAssign(first))
    );
    assert_eq!(
        now(&store, &[], &[], SystemTime::now).actions.len(),
        made.len(),
        "a refused act writes nothing"
    );
}

#[test]
fn the_log_writes_no_action_its_key_did_not_sign() {
    let mut store = store("log-signature", std::process::id());
    let (writer, other) = (writer(), key(2));
    let claimed = |store: &mut Store, signer: &Signer<'_>| {
        crate::claim(store, &stated("a"), signer)
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        claimed(
            &mut store,
            &Signer {
                key: &writer.id,
                sign: &|lines| armored(&other, lines),
            }
        ),
        Err(Refusal::Signature {
            key: writer.id.clone(),
            why: "the signature is another key's".to_owned()
        }
        .to_string())
    );
    let over_other_lines = claimed(
        &mut store,
        &Signer {
            key: &writer.id,
            sign: &|_| armored(&writer, b"other lines"),
        },
    );
    assert!(
        matches!(&over_other_lines, Err(e) if e.contains("no signature of the key")),
        "{over_other_lines:?}"
    );
    let unarmored = claimed(
        &mut store,
        &Signer {
            key: &writer.id,
            sign: &|_| Ok(b"yes".to_vec()),
        },
    );
    assert!(
        matches!(&unarmored, Err(e) if e.contains("no signature of the key")),
        "{unarmored:?}"
    );
    assert_eq!(now(&store, &[], &[], SystemTime::now).actions.len(), 0);
    assert_eq!(
        by(&writer, |by| claimed(&mut store, by)),
        Ok(stated("a").id())
    );
}

#[test]
fn a_key_signs_one_verdict_of_a_machine_on_a_claim_under_an_assignment() {
    let mut store = store("log-once", std::process::id());
    let (writer, other) = (writer(), key(2));
    let judge = machine("judge");
    let a = claim(&mut store, &stated("a"));
    let signed = |store: &mut Store, verdict: Verdict, key: &Keyed| {
        by(key, |by| crate::sign(store, &a, &judge, verdict, by))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string())
    };
    assert_eq!(
        signed(&mut store, Verdict::Reject, &writer),
        Err(Refusal::NoAssign {
            machine: id(&judge),
            claim: a.clone()
        }
        .to_string()),
        "no verdict is signed where no assign names the machine on the claim"
    );
    let assigned = assign(&mut store, &a, &judge);
    signed(&mut store, Verdict::Reject, &writer).unwrap();
    assert_eq!(
        signed(&mut store, Verdict::Accept, &writer),
        Err(Refusal::Signed {
            key: writer.id.clone(),
            machine: id(&judge),
            claim: a.clone()
        }
        .to_string())
    );
    signed(&mut store, Verdict::Accept, &other).unwrap();
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let read = now(&store, &[&judge], &[&writer], SystemTime::now);
    assert_eq!((read.accept, read.reject), (BTreeSet::new(), pair.clone()));
    let both = now(&store, &[&judge], &[&writer, &other], SystemTime::now);
    assert_eq!(
        (both.accept, both.reject),
        (pair.clone(), pair),
        "two keys' verdicts of one machine that differ leave the claim contested"
    );
    by(&writer, |by| {
        crate::withdraw(&mut store, std::slice::from_ref(&assigned), by)
    })
    .unwrap();
    assert_eq!(
        signed(&mut store, Verdict::Accept, &key(3)),
        Err(Refusal::NoAssign {
            machine: id(&judge),
            claim: a.clone()
        }
        .to_string()),
        "a withdrawn assign is no standing order"
    );
}

#[test]
fn an_assignment_made_again_after_a_withdraw_is_in_force() {
    let mut store = store("log-withdraw", std::process::id());
    let (writer, other) = (writer(), key(2));
    let judge = machine("judge");
    let a = claim(&mut store, &stated("a"));
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let first = assign(&mut store, &a, &judge);
    assert_eq!(
        now(&store, &[&judge], &[&writer], SystemTime::now).assignment,
        pair
    );
    assert_eq!(
        now(&store, &[&judge], &[], SystemTime::now).assignment,
        BTreeSet::new(),
        "an assign counts only where its key is held"
    );
    by(&other, |by| {
        crate::withdraw(&mut store, std::slice::from_ref(&first), by)
    })
    .unwrap();
    assert_eq!(
        now(&store, &[&judge], &[&writer], SystemTime::now).assignment,
        pair,
        "a withdraw under a key the reader does not hold removes nothing"
    );
    assert_eq!(
        now(&store, &[&judge], &[&writer, &other], SystemTime::now).assignment,
        BTreeSet::new()
    );
    let second = assign(&mut store, &a, &judge);
    assert_ne!(first, second);
    let read = now(&store, &[&judge], &[&writer, &other], SystemTime::now);
    assert_eq!(read.assignment, pair);
    assert!(
        matches!(
            &read.actions.last().unwrap().act,
            Act::Assign { machine, .. } if *machine == id(&judge)
        ),
        "{:?}",
        read.actions.last()
    );
    sign(&mut store, &a, &judge, Verdict::Accept, &writer);
    assert_eq!(
        now(&store, &[&judge], &[&writer], SystemTime::now).accept,
        pair
    );
}
