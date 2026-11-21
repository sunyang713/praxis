#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::{
    self, Error, Found, Name, NotAName, Part, Set, Structure, Term, Unknown, parts,
};
use praxis_core::standing;
use praxis_core::store::{self, Parts};
use std::collections::BTreeSet;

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

fn stated(statement: &[u8]) -> Parts {
    Parts {
        statement: statement.to_vec(),
        ..Parts::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Parts {
    Parts {
        statement: Vec::new(),
        premises: ids(premises),
        conclusion: conclusion.cloned(),
    }
}

#[test]
fn the_graph_vocabulary_derives_from_the_primitives() {
    let mut conn = store::open(std::path::Path::new(":memory:")).unwrap();
    let [nodes, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| store::claim(&mut conn, &stated(statement.as_bytes())).unwrap());
    let product = store::claim(&mut conn, &gives(&[&nodes, &rate], Some(&capacity))).unwrap();
    let margin = store::claim(&mut conn, &gives(&[&capacity, &peak], Some(&serves))).unwrap();
    let not = store::claim(&mut conn, &gives(&[&capacity, &peak], None)).unwrap();
    [&nodes, &rate, &peak].into_iter().for_each(|claim| {
        store::execute(&mut conn, claim, b"a person", 0, b"").unwrap();
    });
    [&product, &margin, &not].into_iter().for_each(|claim| {
        store::execute(&mut conn, claim, b"a calculator", 0, b"").unwrap();
    });
    store::execute(&mut conn, &margin, b"an abacus", 1, b"").unwrap();
    let ten = store::revise(&mut conn, &stated(b"The fleet has 10 nodes"), &nodes).unwrap();
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let graph = standing::at(&store::log(&conn).unwrap(), i64::MAX, &|_| true);
    let structure = query::structure(&graph, &store::live(&conn).unwrap());
    let ask = |text: &str| query::eval(&text.parse().unwrap(), &structure).unwrap();

    assert_eq!(
        ask(&format!("(image premise \"{product}\")")),
        ids(&[&nodes, &rate])
    );
    assert_eq!(
        ask(&format!("(image conclusion \"{product}\")")),
        ids(&[&capacity])
    );
    assert_eq!(
        ask(&format!("(image (converse conclusion) \"{capacity}\")")),
        ids(&[&product, &again])
    );
    assert_eq!(
        ask(&format!("(image (converse premise) \"{capacity}\")")),
        ids(&[&margin, &not])
    );
    assert_eq!(
        ask(&format!("(image (converse revision) \"{nodes}\")")),
        ids(&[&ten])
    );
    assert_eq!(
        ask(&format!("(image revision \"{again}\")")),
        ids(&[&product])
    );
    assert_eq!(ask("(minus * accepted)"), ids(&[&ten, &again]));
    assert_eq!(ask("contested"), ids(&[&margin]));
    assert_eq!(ask("contradiction"), ids(&[&capacity, &peak]));
    assert_eq!(ask("queued"), ids(&[&again]));
    assert_eq!(ask("(intersect)"), ask("*"));
    assert_eq!(
        ask("(intersect accepted (image (converse conclusion) *) (minus * contested))"),
        ids(&[&product])
    );
    assert_eq!(
        ask("(union \"px-none\" (intersect queued leased))"),
        BTreeSet::new()
    );

    let order = |text: &str| query::sequence(&text.parse().unwrap(), &structure).unwrap();
    let seq = |claims: &[&String]| -> Vec<String> {
        claims.iter().map(|claim| (*claim).clone()).collect()
    };
    assert_eq!(
        order("*"),
        seq(&[
            &nodes, &rate, &capacity, &peak, &serves, &product, &margin, &not, &ten, &again
        ])
    );
    assert_eq!(order("(sort created *)"), order("*"));
    let three = format!("(union \"{product}\" (union \"{nodes}\" \"{rate}\"))");
    assert_eq!(
        order(&format!("(sort (topo premise) {three})")),
        seq(&[&product, &nodes, &rate])
    );
    assert_eq!(
        order(&format!("(sort (topo (converse premise)) {three})")),
        seq(&[&nodes, &rate, &product])
    );

    let focus: Name = "focus".parse().unwrap();
    assert_eq!(
        query::eval(&"(minus focus accepted)".parse().unwrap(), &structure),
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
            .chain([(focus, ids(&[&ten, &nodes]))])
            .collect(),
        ..structure.clone()
    };
    assert_eq!(
        query::eval(&"(minus focus accepted)".parse().unwrap(), &focused),
        Ok(ids(&[&ten]))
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
    let order = |text: &str| query::sequence(&text.parse().unwrap(), &structure).unwrap();
    assert_eq!(order("(sort (topo dep) *)"), chain);
    assert_eq!(
        order("(sort (topo (converse dep)) *)"),
        chain.iter().rev().cloned().collect::<Vec<_>>()
    );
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

#[test]
fn match_reads_each_claims_id_number_and_statement_ignoring_case() {
    let mut conn = store::open(std::path::Path::new(":memory:")).unwrap();
    let ship = store::claim(&mut conn, &stated(b"Ship the TUI")).unwrap();
    let docs = store::claim(&mut conn, &stated(b"write the docs")).unwrap();
    let blob = store::claim(&mut conn, &stated(b"\xff\xfeTUI\xff")).unwrap();
    store::execute(&mut conn, &docs, b"a test", 0, b"").unwrap();
    let graph = standing::at(&store::log(&conn).unwrap(), i64::MAX, &|_| true);
    let structure = query::structure(&graph, &store::live(&conn).unwrap());
    let ask = |text: &str| query::eval(&text.parse().unwrap(), &structure).unwrap();
    assert_eq!(ask("(match \"tui\")"), ids(&[&ship, &blob]));
    assert_eq!(ask("(match \"SHIP\")"), ids(&[&ship]));
    assert_eq!(ask(&format!("(match \"{docs}\")")), ids(&[&docs]));
    assert_eq!(ask("(match \"px-2\")"), ids(&[&docs]));
    assert_eq!(ask("(match \"\u{fffd}\u{fffd}tui\")"), ids(&[&blob]));
    assert_eq!(ask("(match \"nothing has this\")"), BTreeSet::new());
    assert_eq!(
        ask("(intersect (match \"the\") (minus * accepted))"),
        ids(&[&ship])
    );
}
