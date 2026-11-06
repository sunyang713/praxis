//! PD14's context form: records of a header `<key…> <byte length>`, the bytes,
//! and `\n`, in one fixed order, readable by a shell check.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::context::{self, Context, Dependency, Name, NotAName};
use praxis_core::delegate::{self, Event};
use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

fn name(text: &str) -> Name {
    text.parse().unwrap()
}

#[test]
fn records_are_the_request_then_dependencies_by_id_then_outputs_by_state() {
    let context = Context {
        request: b"implement the auth handler".to_vec(),
        dependencies: BTreeMap::from([
            (
                name("px-b2"),
                Dependency {
                    request: b"b".to_vec(),
                    material: b"B".to_vec(),
                },
            ),
            (
                name("px-a1"),
                Dependency {
                    request: b"design".to_vec(),
                    material: b"spec".to_vec(),
                },
            ),
        ]),
        from: BTreeMap::from([(name("implement"), b"out".to_vec())]),
    };
    assert_eq!(
        String::from_utf8(context::encode(&context)).unwrap(),
        "request 26\nimplement the auth handler\n\
         dependency px-a1 request 6\ndesign\n\
         dependency px-a1 material 4\nspec\n\
         dependency px-b2 request 1\nb\n\
         dependency px-b2 material 1\nB\n\
         from implement 3\nout\n"
    );
}

#[test]
fn an_empty_value_is_a_zero_length_record() {
    let context = Context {
        request: Vec::new(),
        dependencies: BTreeMap::new(),
        from: BTreeMap::new(),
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

// A check splits the context with `read` and `dd bs=1 count=<length>`, and
// prints each record back as `[key]value]`. Materials that look like headers,
// hold NUL, or end without a newline come through whole: lengths, not lines,
// end them. `dd bs=1` reads one byte per read(2), so it stops at the length;
// `head -c` buffers, and on a pipe it swallowed every record after the first.
#[test]
fn a_shell_check_reads_every_record_back() {
    let material = b"request 3\nabc\n# heading\nfrom x 1\n\0\xff no newline".to_vec();
    let context = Context {
        request: b"from forged 5\n".to_vec(),
        dependencies: BTreeMap::from([(
            name("px-a1"),
            Dependency {
                request: Vec::new(),
                material: material.clone(),
            },
        )]),
        from: BTreeMap::from([(name("implement"), b"\n\n".to_vec())]),
    };
    let mut check = Command::new("/bin/sh");
    check.args([
        "-c",
        r#"while IFS= read -r header; do
             printf '[%s]' "${header% *}"
             dd bs=1 count="${header##* }" 2>/dev/null
             [ -z "$(dd bs=1 count=1 2>/dev/null)" ] || exit 2
             printf ']'
           done"#,
    ]);
    let exit = delegate::run(check, context::encode(&context), Duration::from_secs(10)).unwrap();
    assert_eq!(exit.event, Event::Done);
    assert_eq!(
        exit.stdout,
        [
            &b"[request]from forged 5\n]"[..],
            b"[dependency px-a1 request]]",
            b"[dependency px-a1 material]",
            &material,
            b"][from implement]\n\n]",
        ]
        .concat()
    );
}
