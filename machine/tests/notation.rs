//! The notation of automata-spec `:104-112`, on the four definitions of
//! `:306-383` (copied verbatim) and on one text per refusal.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_machine::notation::{Error, Found, parse};
use praxis_machine::{Accept, Invalid, Machine, Step, Symbol, Target};

fn step(done: Option<Target>, fail: Option<Target>, see: &[usize]) -> Step<()> {
    Step {
        done,
        fail,
        see: see.iter().copied().collect(),
        bind: (),
    }
}

fn machine(steps: Vec<Step<()>>, finals: Vec<Accept>) -> Machine<()> {
    let mut steps = steps.into_iter();
    Machine::new(steps.next().unwrap(), steps.collect(), finals).unwrap()
}

fn to_step(i: usize) -> Option<Target> {
    Some(Target::Step(i))
}

fn to_final(i: usize) -> Option<Target> {
    Some(Target::Final(i))
}

// `:307-316`.
const IMPLEMENT_VERIFY: &str = "
machine implement-verify {
  implement [initial]
  verify    [see implement]
  done      [final]

  implement -- done --> verify
  implement -- fail --> implement
  verify    -- done --> done
  verify    -- fail --> implement
}
";

fn implement_verify() -> Machine<()> {
    machine(
        vec![
            step(to_step(1), to_step(0), &[]),
            step(to_final(0), to_step(0), &[0]),
        ],
        vec![Accept::Hold],
    )
}

#[test]
fn the_four_definitions_of_the_spec_parse_to_their_tuples() {
    // `:328-340`, `:352-367`, `:377-382`.
    let adversarial = "
machine adversarial {
  red     [initial, see collide]
  blue    [see collide]
  collide [see red blue]
  done    [final]

  red     -- done --> blue
  red     -- fail --> red
  blue    -- done --> collide
  blue    -- fail --> blue
  collide -- done --> done
  collide -- fail --> red
}
";
    let pipeline = "
machine pipeline {
  plan      [initial]
  implement [see plan]
  review    [see implement]
  revise    [see review, see implement]
  done      [final]

  plan      -- done --> implement
  plan      -- fail --> plan
  implement -- done --> review
  implement -- fail --> implement
  review    -- done --> done
  review    -- fail --> revise
  revise    -- done --> review
  revise    -- fail --> revise
}
";
    let identity = "
machine identity {
  prove [initial]
  done  [final, auto-accept]

  prove -- done --> done
}
";
    assert_eq!(parse(IMPLEMENT_VERIFY), Ok(implement_verify()));
    assert_eq!(
        parse(adversarial),
        Ok(machine(
            vec![
                step(to_step(1), to_step(0), &[2]),
                step(to_step(2), to_step(1), &[2]),
                step(to_final(0), to_step(0), &[0, 1]),
            ],
            vec![Accept::Hold],
        ))
    );
    assert_eq!(
        parse(pipeline),
        Ok(machine(
            vec![
                step(to_step(1), to_step(0), &[]),
                step(to_step(2), to_step(1), &[0]),
                step(to_final(0), to_step(3), &[1]),
                step(to_step(2), to_step(3), &[1, 2]),
            ],
            vec![Accept::Hold],
        ))
    );
    assert_eq!(
        parse(identity),
        Ok(machine(
            vec![step(to_final(0), None, &[])],
            vec![Accept::Auto]
        ))
    );
}

#[test]
fn labels_and_layout_do_not_change_the_machine() {
    // `:457-464`'s labels, without its role list, on one line.
    assert_eq!(
        parse(
            "machine m{s0[initial]s1[see s0]done[final] s0 -- done --> s1 s0 -- fail --> s0 \
             s1 -- done --> done s1 -- fail --> s0}"
        ),
        Ok(implement_verify())
    );
    // Declaration order fixes the indices: finals may sit among the steps.
    assert_eq!(
        parse(
            "machine m {
              a    [initial]
              done [final]
              b    [see a]
              a -- done --> b
              a -- fail --> a
              b -- done --> done
              b -- fail --> a
            }"
        ),
        Ok(implement_verify())
    );
}

fn at(line: usize, text: &str) -> Found {
    Found::Token {
        line,
        text: text.to_owned(),
    }
}

#[test]
fn a_text_outside_the_grammar_is_a_syntax_error() {
    [
        // Option C's role list (`:223`) is not in `:105`.
        ("machine iv [construct, check] {", "{", at(1, "[")),
        (
            "machine m {\n  a [initial]",
            "a declaration, a transition, or }",
            Found::End,
        ),
        (
            "machine m {\n  a [initial]\n  a -> a\n}",
            "a declaration, a transition, or }",
            at(3, "a"),
        ),
        (
            "machine m { a [] }",
            "initial, final, see, or auto-accept",
            at(1, "]"),
        ),
        ("machine m { a [see] }", "a name", at(1, "]")),
        ("machine m { a [initial final] }", "]", at(1, "final")),
        ("machine m { -a [initial] }", "a name", at(1, "-a")),
        (
            "machine m { a -- retry --> a }",
            "done or fail",
            at(1, "retry"),
        ),
        // Declarations come before transitions (`:105`).
        (
            "machine m { a [initial] a -- done --> a b [final] }",
            "a transition or }",
            at(1, "b"),
        ),
        (
            "machine m { a [initial] } }",
            "the end of the text",
            at(1, "}"),
        ),
        ("", "machine", Found::End),
    ]
    .into_iter()
    .for_each(|(source, expected, found)| {
        assert_eq!(
            parse(source),
            Err(Error::Syntax { expected, found }),
            "{source}"
        );
    });
}

fn owned(text: &str) -> String {
    text.to_owned()
}

#[test]
fn a_sentence_that_is_not_a_machine_is_refused() {
    [
        (
            "a [initial] a [final]",
            Error::Redeclared { state: owned("a") },
        ),
        (
            "a [initial, initial] b [final]",
            Error::Repeated {
                state: owned("a"),
                annotation: owned("initial"),
            },
        ),
        (
            "a [initial, see a b, see a] b [final]",
            Error::Repeated {
                state: owned("a"),
                annotation: owned("see a"),
            },
        ),
        (
            "a [initial, final]",
            Error::FinalExcludes {
                state: owned("a"),
                annotation: "initial",
            },
        ),
        (
            "a [initial] b [final, see a]",
            Error::FinalExcludes {
                state: owned("b"),
                annotation: "see",
            },
        ),
        (
            "a [initial, auto-accept] b [final]",
            Error::AutoAcceptNeedsFinal { state: owned("a") },
        ),
        ("a [see a] b [final]", Error::NoInitial),
        ("b [final, auto-accept]", Error::NoInitial),
        (
            "a [see a] b [initial] c [final]",
            Error::InitialNotFirst { state: owned("b") },
        ),
        (
            "a [initial] b [initial] c [final]",
            Error::InitialNotFirst { state: owned("b") },
        ),
        (
            "a [initial, see z] b [final]",
            Error::Undeclared { name: owned("z") },
        ),
        (
            "a [initial] b [final] a -- done --> z",
            Error::Undeclared { name: owned("z") },
        ),
        (
            "a [initial] b [final] z -- done --> a",
            Error::Undeclared { name: owned("z") },
        ),
        (
            "a [initial, see b] b [final]",
            Error::SeesFinal {
                state: owned("a"),
                target: owned("b"),
            },
        ),
        (
            "a [initial] b [final] b -- done --> a",
            Error::FromFinal { state: owned("b") },
        ),
        (
            "a [initial] b [final] a -- fail --> a a -- fail --> b",
            Error::Twice {
                state: owned("a"),
                symbol: Symbol::Fail,
            },
        ),
        (
            "a [initial] a -- done --> a",
            Error::Invalid(Invalid::NoFinal),
        ),
    ]
    .into_iter()
    .for_each(|(body, error)| {
        assert_eq!(
            parse(&format!("machine m {{ {body} }}")),
            Err(error),
            "{body}"
        );
    });
}

#[test]
fn errors_name_what_they_refuse() {
    assert_eq!(
        parse("machine m {\n  a [initial]\n  a -> a\n}")
            .unwrap_err()
            .to_string(),
        "expected a declaration, a transition, or }, found `a` on line 3"
    );
    assert_eq!(
        parse("machine m { a [initial] b [final] a -- fail --> a a -- fail --> b }")
            .unwrap_err()
            .to_string(),
        "a has two `fail` transitions"
    );
}
