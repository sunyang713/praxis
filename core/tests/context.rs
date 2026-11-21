#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::context::{self, Context};
use praxis_core::delegate::{self, End};
use std::process::Command;
use std::time::Duration;

#[test]
fn records_are_the_statement_then_each_premise_then_the_conclusion() {
    let context = Context {
        statement: Vec::new(),
        premises: vec![b"The fleet has 100 nodes".to_vec(), b"b".to_vec()],
        conclusion: Some(b"Capacity is 100,000".to_vec()),
    };
    assert_eq!(
        String::from_utf8(context::encode(&context)).unwrap(),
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
    assert_eq!(
        context::encode(&context),
        b"statement 19\nPeak load is 60,000\n"
    );
}

#[test]
fn a_shell_machine_reads_every_record_back() {
    let bytes = b"statement 3\nabc\n# heading\npremise 1\n\0\xff no newline".to_vec();
    let context = Context {
        statement: b"premise 5\n".to_vec(),
        premises: vec![bytes.clone(), Vec::new(), b"\n\n".to_vec()],
        conclusion: Some(Vec::new()),
    };
    let mut machine = Command::new("/bin/sh");
    machine.args([
        "-c",
        r#"while IFS= read -r header; do
             printf '[%s]' "${header% *}"
             dd bs=1 count="${header##* }" 2>/dev/null
             [ -z "$(dd bs=1 count=1 2>/dev/null)" ] || exit 2
             printf ']'
           done"#,
    ]);
    let ran = delegate::run(
        machine,
        context::encode(&context),
        Duration::from_secs(10),
        std::time::Instant::now,
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(
        ran.stdout,
        [
            &b"[statement]premise 5\n]"[..],
            b"[premise]",
            &bytes,
            b"][premise]][premise]\n\n]",
            b"[conclusion]]",
        ]
        .concat()
    );
}
