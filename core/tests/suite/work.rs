use super::{assign, claim, gives, id, machine, now, sign, stated, store, writer};
use praxis_core::{Machine, Verdict};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn a_claims_context_is_its_statements_as_length_prefixed_records() {
    let mut store = store("work-context", std::process::id());
    let peak = claim(&mut store, &stated("Peak load is 60,000"));
    let less = claim(&mut store, &stated("Capacity is 10,000"));
    let serves = claim(&mut store, &stated("The fleet serves peak load"));
    let margin = claim(&mut store, &gives(&[&less, &peak], Some(&serves)));
    let [low, high] = if less < peak {
        ["Capacity is 10,000", "Peak load is 60,000"]
    } else {
        ["Peak load is 60,000", "Capacity is 10,000"]
    };
    let read = now(&store, &[], &[]);
    assert_eq!(
        praxis_core::context(&read.claims, &margin).map(String::from_utf8),
        Some(Ok(format!(
            "statement 0\n\npremise {}\n{low}\npremise {}\n{high}\n\
             conclusion 26\nThe fleet serves peak load\n",
            low.len(),
            high.len()
        )))
    );
    assert_eq!(
        praxis_core::context(&read.claims, &peak).map(String::from_utf8),
        Some(Ok("statement 19\nPeak load is 60,000\n".to_owned()))
    );
    assert_eq!(praxis_core::context(&read.claims, "no claim"), None);
}

#[test]
fn a_reconciliation_gives_the_bytes_of_the_machines_its_reader_trusts() {
    let mut store = store("work-bytes", std::process::id());
    let (trusted, other) = (machine("trusted"), machine("other"));
    let unseen = Machine::Hash(praxis_core::hash(b"unseen"));
    let a = claim(&mut store, &stated("a"));
    [&trusted, &other, &unseen]
        .into_iter()
        .for_each(|machine| drop(assign(&mut store, &a, machine)));
    let Machine::Bytes(bytes) = &trusted else {
        panic!("{trusted:?}")
    };
    assert_eq!(
        now(&store, &[&trusted, &unseen], &[]).bytes,
        BTreeMap::from([(id(&trusted), bytes.clone())]),
        "the store holds no bytes of a machine named by its hash alone, and gives none of a \
         machine the reader does not trust"
    );
}

#[test]
fn a_lease_has_one_holder_who_waits_and_its_token_only_grows() {
    let mut store = store("work-lease", std::process::id());
    let judge = machine("judge");
    let a = claim(&mut store, &stated("a"));
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let first = praxis_core::lease(&mut store, "px-1", &id(&judge)).unwrap();
    assert_eq!(first.token, 1);
    assert_eq!(praxis_core::leases(&store).unwrap(), pair);
    assert_eq!(now(&store, &[], &[]).lease, pair);
    let root = store.dir.parent().unwrap().to_owned();
    let machine = id(&judge);
    let (took, taken) = mpsc::channel();
    let waiter = std::thread::spawn(move || {
        let mut other = praxis_core::open(&root).unwrap();
        took.send(
            praxis_core::lease(&mut other, "px-1", &machine)
                .unwrap()
                .token,
        )
        .unwrap();
    });
    assert_eq!(
        taken.recv_timeout(Duration::from_millis(300)),
        Err(mpsc::RecvTimeoutError::Timeout),
        "a second taker waits while the first holds the lease"
    );
    drop(first);
    assert_eq!(
        taken.recv_timeout(Duration::from_secs(10)),
        Ok(2),
        "the kernel frees the lock when its holder lets go, and the token grows"
    );
    waiter.join().unwrap();
    assert_eq!(praxis_core::leases(&store).unwrap(), BTreeSet::new());
    let held = praxis_core::lease(&mut store, "px-1", &id(&judge)).unwrap();
    assert_eq!(held.token, 3);
    sign(&mut store, &a, &judge, Verdict::Accept, &writer());
    assert_eq!(
        now(&store, &[], &[]).lease,
        BTreeSet::new(),
        "a signed verdict ends the lease, since the assignment is unsigned no longer"
    );
}
