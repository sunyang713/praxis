//! The query (PD19): printing and parsing are inverse, the grammar refuses
//! what it does not derive, complete-spec's vocabulary (`:412-449`)
//! evaluates as derived from the primitives, and any text cuts into typed
//! pieces that rejoin it.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::{
    self, Error, Found, Name, NotAName, Part, Set, Structure, Term, Unknown, parts,
};
use praxis_core::store;
use praxis_graph::{Compose, Ref};
use rusqlite::Connection;
use std::collections::{BTreeMap, BTreeSet};

// `parts` reads a whole query, a partial one, a literal left open, and
// characters no query holds; the pieces' texts rejoin each text exactly.
#[test]
fn any_text_cuts_into_typed_pieces_that_rejoin_it() {
    use Part::{All, Keyword, Literal, Name, Paren, Space};
    let cases: [(&str, Vec<(Part, &str)>); 4] = [
        (
            r#"(sort created (intersect true "px-1" (match "a \"b\"") *))"#,
            vec![
                (Paren, "("),
                (Keyword, "sort"),
                (Space, " "),
                (Keyword, "created"),
                (Space, " "),
                (Paren, "("),
                (Keyword, "intersect"),
                (Space, " "),
                (Name, "true"),
                (Space, " "),
                (Literal, r#""px-1""#),
                (Space, " "),
                (Paren, "("),
                (Keyword, "match"),
                (Space, " "),
                (Literal, r#""a \"b\"""#),
                (Paren, ")"),
                (Space, " "),
                (All, "*"),
                (Paren, ")"),
                (Paren, ")"),
            ],
        ),
        (
            "(image (closure pa",
            vec![
                (Paren, "("),
                (Keyword, "image"),
                (Space, " "),
                (Paren, "("),
                (Keyword, "closure"),
                (Space, " "),
                (Name, "pa"),
            ],
        ),
        (
            "(match  \"op",
            vec![
                (Paren, "("),
                (Keyword, "match"),
                (Space, "  "),
                (Literal, "\"op"),
            ],
        ),
        (
            "  ) Px! ( ",
            vec![
                (Space, "  "),
                (Paren, ")"),
                (Space, " "),
                (Name, "Px!"),
                (Space, " "),
                (Paren, "("),
                (Space, " "),
            ],
        ),
    ];
    cases.into_iter().for_each(|(text, expected)| {
        let cut = parts(text);
        assert_eq!(
            cut.iter()
                .map(|(_, piece)| piece.as_str())
                .collect::<String>(),
            text
        );
        assert_eq!(
            cut,
            expected
                .into_iter()
                .map(|(part, piece)| (part, piece.to_owned()))
                .collect::<Vec<_>>(),
            "{text}"
        );
    });
}

#[test]
fn print_and_parse_are_inverse() {
    [
        "*",
        "\"px-1\"",
        "true",
        "(union true stale)",
        "(minus * (image (converse part) *))",
        "(image (closure (converse part)) \"px-1\")",
        "(intersect (image dep \"a \\\"q\\\" \\\\ b\") proved)",
        "(intersect * (match \"Build \\\"X\\\"\"))",
        "(intersect)",
        "(intersect true)",
        "(intersect true focus (minus * stale))",
    ]
    .into_iter()
    .for_each(|text| assert_eq!(text.parse::<Set>().unwrap().to_string(), text));
    assert_eq!(
        "  ( union\n\ttrue   stale )".parse::<Set>(),
        "(union true stale)".parse::<Set>()
    );
    // A sort is outermost (PD31).
    [
        "*",
        "(intersect true focus)",
        "(sort created *)",
        "(sort (topo dep) (intersect true focus))",
        "(sort (topo (converse (closure part))) (match \"x\"))",
    ]
    .into_iter()
    .for_each(|text| assert_eq!(text.parse::<Term>().unwrap().to_string(), text));
}

#[test]
fn the_grammar_refuses_what_it_does_not_derive() {
    let at = |at: usize, text: &str| Found::Token {
        at,
        text: text.to_owned(),
    };
    let syntax = |expected: &'static str, found: Found| Error::Syntax { expected, found };
    [
        ("", syntax("a set", Found::End)),
        ("(union *)", syntax("a set", at(8, ")"))),
        ("(union * * *)", syntax(")", at(11, "*"))),
        ("(intersect * true", syntax("a set or )", Found::End)),
        ("(intersect * Part)", syntax("a set", at(13, "Part"))),
        (
            "(foo *)",
            syntax("union, intersect, minus, image, or match", at(1, "foo")),
        ),
        ("(match *)", syntax("a literal", at(7, "*"))),
        ("(match \"a\" \"b\")", syntax(")", at(11, "\"b\""))),
        ("(image * true)", syntax("a relation", at(7, "*"))),
        (
            "(image (inverse part) *)",
            syntax("converse or closure", at(8, "inverse")),
        ),
        ("Part", syntax("a set", at(0, "Part"))),
        ("* *", syntax("the end of the query", at(2, "*"))),
        (")", syntax("a set", at(0, ")"))),
        ("(image part \"px-1", Error::Unclosed { at: 12 }),
    ]
    .into_iter()
    .for_each(|(text, error)| assert_eq!(text.parse::<Set>(), Err(error), "{text}"));
    [
        ("(sort *)", syntax("created or (topo R)", at(6, "*"))),
        ("(sort (topo) *)", syntax("a relation", at(11, ")"))),
        ("(sort created *", syntax(")", Found::End)),
        ("(sort created * *)", syntax(")", at(16, "*"))),
        (
            "(union (sort created *) *)",
            syntax("union, intersect, minus, image, or match", at(8, "sort")),
        ),
    ]
    .into_iter()
    .for_each(|(text, error)| assert_eq!(text.parse::<Term>(), Err(error), "{text}"));
    ["", "Part", "1a", "a b", "*", "-a"]
        .into_iter()
        .for_each(|text| assert_eq!(text.parse::<Name>(), Err(NotAName(text.to_owned()))));
    assert!(
        ["a", "focus", "my-set2"]
            .into_iter()
            .all(|text| text.parse::<Name>().is_ok())
    );
}

fn ids(claims: &[&String]) -> BTreeSet<String> {
    claims.iter().map(|claim| (*claim).clone()).collect()
}

#[test]
fn the_graph_vocabulary_derives_from_the_primitives() {
    let mut conn = Connection::open_in_memory().unwrap();
    praxis_graph::init(&conn).unwrap();
    let ship = praxis_graph::claim(&mut conn, "ship X").unwrap();
    let [design, build, docs]: [String; 3] = praxis_graph::compose(
        &mut conn,
        &ship,
        &Compose {
            claims: vec!["design X".into(), "build X".into(), "document X".into()],
            parts: (0..3)
                .map(|i| (Ref::New(i), Ref::Existing(ship.clone())))
                .collect(),
            deps: vec![(Ref::New(1), Ref::New(0)), (Ref::New(2), Ref::New(1))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    let [unit]: [String; 1] = praxis_graph::compose(
        &mut conn,
        &build,
        &Compose {
            claims: vec!["build X's unit".into()],
            parts: vec![(Ref::New(0), Ref::Existing(build.clone()))],
            ..Compose::default()
        },
    )
    .unwrap()
    .try_into()
    .unwrap();
    praxis_graph::prove(
        &mut conn,
        &design,
        &praxis_graph::Work {
            machine: "a person's".into(),
            context: "the design's context".into(),
            trace: "the design's hash".into(),
            answer: "the design's hash".into(),
        },
    )
    .unwrap();
    praxis_graph::accept(&mut conn, &design).unwrap();
    let structure = query::structure(&praxis_graph::snapshot(&conn).unwrap(), &BTreeMap::new());
    let ask = |text: &str| query::eval(&text.parse().unwrap(), &structure).unwrap();

    // sub, sup, sub*
    assert_eq!(
        ask(&format!("(image (converse part) \"{ship}\")")),
        ids(&[&design, &build, &docs])
    );
    assert_eq!(ask(&format!("(image part \"{unit}\")")), ids(&[&build]));
    assert_eq!(
        ask(&format!("(image (closure (converse part)) \"{ship}\")")),
        ids(&[&design, &build, &docs, &unit])
    );
    // pred, succ, pred*
    assert_eq!(ask(&format!("(image dep \"{docs}\")")), ids(&[&build]));
    assert_eq!(
        ask(&format!("(image (converse dep) \"{design}\")")),
        ids(&[&build])
    );
    assert_eq!(
        ask(&format!("(image (closure dep) \"{docs}\")")),
        ids(&[&build, &design])
    );
    // (source sup *) and (source sub *): roots and leaves
    assert_eq!(ask("(minus * (image (converse part) *))"), ids(&[&ship]));
    assert_eq!(
        ask("(minus * (image part *))"),
        ids(&[&design, &docs, &unit])
    );
    // Open leaves whose dependencies are all true: `docs` depends on an open
    // claim, so `unit` alone.
    assert_eq!(
        ask("(minus (minus (minus * true) (image part *)) (image (converse dep) (minus * true)))"),
        ids(&[&unit])
    );
    assert_eq!(ask("(intersect true proved)"), ids(&[&design]));
    // Any number of terms (PD29): none is every claim, one is itself.
    assert_eq!(ask("(intersect)"), ask("*"));
    assert_eq!(ask("(intersect proved)"), ids(&[&design]));
    assert_eq!(
        ask(&format!(
            "(intersect (minus * true) (image (converse part) \"{ship}\") (minus * (image part *)))"
        )),
        ids(&[&docs])
    );
    assert_eq!(
        ask("(union \"px-none\" (intersect stale leased))"),
        BTreeSet::new()
    );

    // A set's sequence is creation order; a topological sort puts each claim
    // before every claim the relation's closure reaches from it, and a claim
    // the set leaves out still carries the order through (PD31). build
    // depends on design, docs on build.
    let order = |text: &str| query::sequence(&text.parse().unwrap(), &structure).unwrap();
    let seq = |claims: &[&String]| -> Vec<String> {
        claims.iter().map(|claim| (*claim).clone()).collect()
    };
    assert_eq!(order("*"), seq(&[&ship, &design, &build, &docs, &unit]));
    assert_eq!(order("(sort created *)"), order("*"));
    assert_eq!(
        order("(sort (topo dep) *)"),
        seq(&[&ship, &docs, &build, &design, &unit])
    );
    assert_eq!(
        order("(sort (topo (converse dep)) *)"),
        seq(&[&ship, &design, &build, &docs, &unit])
    );
    assert_eq!(
        order(&format!("(sort (topo dep) (minus * \"{build}\"))")),
        seq(&[&ship, &docs, &design, &unit])
    );

    // A name the structure lacks is refused; an interface adds its own.
    let focus: Name = "focus".parse().unwrap();
    assert_eq!(
        query::eval(&"(minus focus true)".parse().unwrap(), &structure),
        Err(Unknown::Set(focus.clone()))
    );
    assert_eq!(
        query::eval(&"(image focus *)".parse().unwrap(), &structure),
        Err(Unknown::Relation(focus.clone()))
    );
    let focused = Structure {
        sets: structure
            .sets
            .clone()
            .into_iter()
            .chain([(focus, ids(&[&docs, &design]))])
            .collect(),
        ..structure.clone()
    };
    assert_eq!(
        query::eval(&"(minus focus true)".parse().unwrap(), &focused),
        Ok(ids(&[&docs]))
    );
}

#[test]
fn closure_follows_a_chain_to_its_end_and_reverses_with_converse() {
    let chain: Vec<String> = ["a", "b", "c", "d", "e", "f"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let structure = Structure {
        claims: chain.iter().cloned().collect(),
        sets: [].into(),
        relations: [(
            "dep".parse().unwrap(),
            chain
                .iter()
                .zip(chain.iter().skip(1))
                .map(|(x, y)| (x.clone(), y.clone()))
                .collect(),
        )]
        .into(),
        texts: [].into(),
    };
    let ask = |text: &str| query::eval(&text.parse().unwrap(), &structure).unwrap();
    let named = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    assert_eq!(
        ask("(image (closure dep) \"a\")"),
        named(&["b", "c", "d", "e", "f"])
    );
    assert_eq!(
        ask("(image (converse (closure dep)) \"f\")"),
        named(&["a", "b", "c", "d", "e"])
    );
    assert_eq!(
        ask("(image (closure (converse dep)) \"f\")"),
        ask("(image (converse (closure dep)) \"f\")")
    );
    assert_eq!(ask("(image (closure dep) \"f\")"), BTreeSet::new());
    // Against the chain's creation order, its converse sorts newest first.
    let order = |text: &str| query::sequence(&text.parse().unwrap(), &structure).unwrap();
    assert_eq!(order("(sort (topo dep) *)"), chain);
    assert_eq!(
        order("(sort (topo (converse dep)) *)"),
        chain.iter().rev().cloned().collect::<Vec<_>>()
    );
    // On a cycle, the oldest claim left goes first.
    let cycle = Structure {
        claims: chain.iter().take(3).cloned().collect(),
        relations: [(
            "dep".parse().unwrap(),
            [("a", "c"), ("c", "a")]
                .into_iter()
                .map(|(x, y)| (x.to_owned(), y.to_owned()))
                .collect(),
        )]
        .into(),
        ..structure.clone()
    };
    assert_eq!(
        query::sequence(&"(sort (topo dep) *)".parse().unwrap(), &cycle).unwrap(),
        ["b", "a", "c"]
    );
}

// PD24: the claims whose id, request, or proof contains the text, ignoring
// case; a proof is read as UTF-8 with invalid bytes replaced.
#[test]
fn match_reads_each_claims_id_request_and_proof_ignoring_case() {
    let mut conn = store::open(std::path::Path::new(":memory:")).unwrap();
    let ship = store::claim(&mut conn, "Ship the TUI").unwrap();
    let docs = store::claim(&mut conn, "write the docs").unwrap();
    let blob = store::claim(&mut conn, "a binary material").unwrap();
    store::prove(&mut conn, &docs, b"a test", b"see the TUI section", 0.0).unwrap();
    store::prove(&mut conn, &blob, b"a test", b"\xff\xfeTUI\xff", 0.0).unwrap();
    let snapshot = store::snapshot(&conn).unwrap();
    let proofs = store::proofs(&conn, &snapshot).unwrap();
    assert_eq!(
        proofs.get(&docs).map(Vec::as_slice),
        Some(&b"see the TUI section"[..])
    );
    let structure = query::structure(&snapshot, &proofs);
    let ask = |text: &str| query::eval(&text.parse().unwrap(), &structure).unwrap();
    let ids = |claims: &[&String]| -> BTreeSet<String> {
        claims.iter().map(|claim| (*claim).clone()).collect()
    };
    assert_eq!(ask("(match \"tui\")"), ids(&[&ship, &docs, &blob]));
    assert_eq!(ask("(match \"SHIP\")"), ids(&[&ship]));
    assert_eq!(ask(&format!("(match \"{docs}\")")), ids(&[&docs]));
    assert_eq!(ask("(match \"\u{fffd}\u{fffd}tui\")"), ids(&[&blob]));
    assert_eq!(ask("(match \"nothing has this\")"), BTreeSet::new());
    assert_eq!(
        ask("(intersect (match \"the\") (minus * proved))"),
        ids(&[&ship])
    );
}
