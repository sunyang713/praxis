//! PD14's context form: records of a header `<key…> <byte length>`, the bytes,
//! and `\n`, in one fixed order, readable by a shell check.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::context::{self, Context, Dependency, Name, NotAName};
use praxis_core::delegate::{self, End};
use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

fn name(text: &str) -> Name {
    text.parse().unwrap()
}

#[test]
fn records_are_the_request_then_dependencies_by_id() {
    let context = Context {
        request: b"implement the auth handler".to_vec(),
        dependencies: BTreeMap::from([
            (
                name("px-b2"),
                Dependency {
                    request: b"b".to_vec(),
                    proof: b"B".to_vec(),
                },
            ),
            (
                name("px-a1"),
                Dependency {
                    request: b"design".to_vec(),
                    proof: b"spec".to_vec(),
                },
            ),
        ]),
    };
    assert_eq!(
        String::from_utf8(context::encode(&context)).unwrap(),
        "request 26\nimplement the auth handler\n\
         dependency px-a1 request 6\ndesign\n\
         dependency px-a1 proof 4\nspec\n\
         dependency px-b2 request 1\nb\n\
         dependency px-b2 proof 1\nB\n"
    );
}

#[test]
fn an_empty_value_is_a_zero_length_record() {
    let context = Context {
        request: Vec::new(),
        dependencies: BTreeMap::new(),
    };
    assert_eq!(context::encode(&context), b"request 0\n\n");
}

#[test]
fn a_name_is_one_header_word() {
    assert_eq!(name("px-1vc5"), name("px-1vc5"));
    ["", "a b", "a\nb", "a\tb", "a\u{7f}"]
        .into_iter()
        .for_each(|text| assert_eq!(text.parse::<Name>(), Err(NotAName(text.to_owned()))));
}

// A machine splits the context with `read` and `dd bs=1 count=<length>`, and
// prints each record back as `[key]value]`. Values that look like headers,
// hold NUL, are only newlines, or end without a newline come through whole:
// lengths, not lines, end them. `dd bs=1` reads one byte per read(2), so it
// stops at the length; `head -c` buffers, and on a pipe it swallowed every
// record after the first.
#[test]
fn a_shell_machine_reads_every_record_back() {
    let proof = b"request 3\nabc\n# heading\ndependency x proof 1\n\0\xff no newline".to_vec();
    let context = Context {
        request: b"dependency forged request 5\n".to_vec(),
        dependencies: BTreeMap::from([
            (
                name("px-a1"),
                Dependency {
                    request: Vec::new(),
                    proof: proof.clone(),
                },
            ),
            (
                name("px-a2"),
                Dependency {
                    request: b"\n\n".to_vec(),
                    proof: Vec::new(),
                },
            ),
        ]),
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
        |_| Ok(()),
    )
    .unwrap();
    assert_eq!(ran.end, End::Answered);
    assert_eq!(
        ran.stdout,
        [
            &b"[request]dependency forged request 5\n]"[..],
            b"[dependency px-a1 request]]",
            b"[dependency px-a1 proof]",
            &proof,
            b"][dependency px-a2 request]\n\n]",
            b"[dependency px-a2 proof]]",
        ]
        .concat()
    );
}
