#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{gives, machine, now, stated, store};
use crate::context::{Context, encode};
use crate::{Detail, End, Parts};
use std::time::{Duration, Instant};

#[test]
fn records_are_the_statement_then_each_premise_then_the_conclusion() {
    let context = Context {
        statement: Vec::new(),
        premises: vec![b"The fleet has 100 nodes".to_vec(), b"b".to_vec()],
        conclusion: Some(b"Capacity is 100,000".to_vec()),
    };
    assert_eq!(
        String::from_utf8(encode(&context)).unwrap(),
        "statement 0\n\n\
         premise 23\nThe fleet has 100 nodes\n\
         premise 1\nb\n\
         conclusion 19\nCapacity is 100,000\n"
    );
}

#[test]
fn a_claim_with_no_premises_is_one_record() {
    let context = Context {
        statement: b"Peak load is 60,000".to_vec(),
        premises: Vec::new(),
        conclusion: None,
    };
    assert_eq!(encode(&context), b"statement 19\nPeak load is 60,000\n");
}

#[test]
fn a_shell_machine_reads_every_record_back() {
    let mut store = store("context-shell", std::process::id());
    let bytes = b"statement 3\nabc\n# heading\npremise 1\n\0\xff no newline".to_vec();
    let odd = crate::claim(
        &mut store,
        &Parts {
            statement: bytes.clone(),
            ..Parts::default()
        },
    )
    .unwrap();
    let blank = crate::claim(&mut store, &stated("\n\n")).unwrap();
    let end = crate::claim(&mut store, &stated("premise 5\n")).unwrap();
    let claim = crate::claim(&mut store, &gives(&[&odd, &blank], Some(&end))).unwrap();
    let reader = machine(
        &store,
        "reader",
        r#"#!/bin/sh
while IFS= read -r header; do
  printf '[%s]' "${header% *}"
  dd bs=1 count="${header##* }" 2>/dev/null
  [ -z "$(dd bs=1 count=1 2>/dev/null)" ] || exit 2
  printf ']'
done
"#,
    );
    crate::enqueue(&mut store, &[(claim.clone(), reader)]).unwrap();
    let ended =
        crate::reconcile(&mut store, "test", Duration::from_secs(10), Instant::now).unwrap();
    assert_eq!(
        ended.iter().map(|(_, _, end)| *end).collect::<Vec<_>>(),
        [End::Answered]
    );
    let answer = now(&store)
        .events
        .into_iter()
        .find_map(|event| match event.detail {
            Detail::Execute(execution) => Some(execution.work.answer),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .unwrap();
    let premises: Vec<&[u8]> = [(&odd, bytes.as_slice()), (&blank, b"\n\n".as_slice())]
        .into_iter()
        .collect::<std::collections::BTreeMap<_, _>>()
        .into_values()
        .collect();
    assert_eq!(
        store
            .conn
            .query_row("SELECT content FROM blobs WHERE hash = ?1", [answer], |r| {
                r.get::<_, Vec<u8>>(0)
            })
            .unwrap(),
        [
            &b"[statement]][premise]"[..],
            premises.first().unwrap(),
            b"][premise]",
            premises.get(1).unwrap(),
            b"][conclusion]premise 5\n]",
        ]
        .concat()
    );
}
