use super::{assign, claim, gives, id, machine, now, sign, stated, store, writer};
use crate::{Leased, Machine, Verdict};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn early() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000)
}

fn late() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(2_000)
}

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
    let read = now(&store, &[], &[], SystemTime::now);
    assert_eq!(
        crate::context(&read.claims, &margin).map(String::from_utf8),
        Some(Ok(format!(
            "statement 0\n\npremise {}\n{low}\npremise {}\n{high}\n\
             conclusion 26\nThe fleet serves peak load\n",
            low.len(),
            high.len()
        )))
    );
    assert_eq!(
        crate::context(&read.claims, &peak).map(String::from_utf8),
        Some(Ok("statement 19\nPeak load is 60,000\n".to_owned()))
    );
    assert_eq!(crate::context(&read.claims, "no claim"), None);
}

#[test]
fn a_reconciliation_gives_the_bytes_of_the_machines_its_reader_trusts() {
    let mut store = store("work-bytes", std::process::id());
    let (trusted, other) = (machine("trusted"), machine("other"));
    let unseen = Machine::Hash(crate::hash(b"unseen"));
    let a = claim(&mut store, &stated("a"));
    [&trusted, &other, &unseen]
        .into_iter()
        .for_each(|machine| drop(assign(&mut store, &a, machine)));
    let Machine::Bytes(bytes) = &trusted else {
        panic!("{trusted:?}")
    };
    assert_eq!(
        now(&store, &[&trusted, &unseen], &[], SystemTime::now).bytes,
        BTreeMap::from([(id(&trusted), bytes.clone())]),
        "the store holds no bytes of a machine named by its hash alone, and gives none of a \
         machine the reader does not trust"
    );
}

#[test]
fn a_lease_has_one_holder_until_it_lapses_and_its_token_only_grows() {
    let mut store = store("work-lease", std::process::id());
    let judge = machine("judge");
    let a = claim(&mut store, &stated("a"));
    let minute = Duration::from_secs(60);
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let leased = |store: &mut crate::Store, worker: &str, clock: crate::Clock| {
        crate::lease(store, "px-1", &id(&judge), worker, minute, clock).unwrap()
    };
    assert_eq!(leased(&mut store, "first", early), Leased::Token(1));
    assert_eq!(leased(&mut store, "first", early), Leased::Token(1));
    assert_eq!(
        leased(&mut store, "second", early),
        Leased::Worker("first".to_owned())
    );
    assert_eq!(now(&store, &[], &[], early).lease, pair);
    assert_eq!(now(&store, &[], &[], late).lease, BTreeSet::new());
    assert_eq!(leased(&mut store, "second", late), Leased::Token(2));
    assert_eq!(
        leased(&mut store, "first", late),
        Leased::Worker("second".to_owned())
    );
    assert_eq!(now(&store, &[], &[], late).lease, pair);
    sign(&mut store, &a, &judge, Verdict::Accept, &writer());
    assert_eq!(
        now(&store, &[], &[], late).lease,
        BTreeSet::new(),
        "a signed verdict ends the lease, since the assignment is unsigned no longer"
    );
}
