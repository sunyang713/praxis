#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::{
    assign, by, claim, declare, execute, gives, now, person, revise, set as ids, stated, store,
};
use crate::Graph;
use crate::query::{Error, Found, Name, NotAName, Set, Term, Unknown};
use std::collections::BTreeSet;

fn ask(graph: &Graph, text: &str) -> BTreeSet<String> {
    crate::query(graph, &text.parse().unwrap())
        .unwrap()
        .into_iter()
        .collect()
}

fn order(graph: &Graph, text: &str) -> Vec<String> {
    crate::query(graph, &text.parse().unwrap()).unwrap()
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
    assert_eq!(
        ["a", "focus", "my-set2"]
            .into_iter()
            .filter(|text| text.parse::<Name>().is_err())
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}

#[test]
fn the_graph_vocabulary_derives_from_the_primitives() {
    let mut store = store("query-vocabulary", std::process::id());
    let [someone, calculator, abacus] = [person("person"), person("calculator"), person("abacus")];
    let [nodes, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&nodes, &rate], Some(&capacity)));
    let margin = claim(&mut store, &gives(&[&capacity, &peak], Some(&serves)));
    let not = claim(&mut store, &gives(&[&capacity, &peak], None));
    let environment = declare(&mut store, &[by(&someone), by(&calculator), by(&abacus)]);
    [&nodes, &rate, &peak]
        .into_iter()
        .for_each(|claim| drop(execute(&mut store, claim, &someone, 0)));
    [&product, &margin, &not]
        .into_iter()
        .for_each(|claim| drop(execute(&mut store, claim, &calculator, 0)));
    execute(&mut store, &margin, &abacus, 1);
    let ten = revise(&mut store, &stated("The fleet has 10 nodes"), &nodes);
    assign(&mut store, &ten, &by(&someone));
    let again = gives(&[&ten, &rate], Some(&capacity)).id();
    let graph = now(&store, &environment);

    assert_eq!(
        ask(&graph, &format!("(image premise \"{product}\")")),
        ids(&[&nodes, &rate])
    );
    assert_eq!(
        ask(&graph, &format!("(image conclusion \"{product}\")")),
        ids(&[&capacity])
    );
    assert_eq!(
        ask(
            &graph,
            &format!("(image (converse conclusion) \"{capacity}\")")
        ),
        ids(&[&product, &again])
    );
    assert_eq!(
        ask(
            &graph,
            &format!("(image (converse premise) \"{capacity}\")")
        ),
        ids(&[&margin, &not])
    );
    assert_eq!(
        ask(&graph, &format!("(image (converse revision) \"{nodes}\")")),
        ids(&[&ten])
    );
    assert_eq!(
        ask(&graph, &format!("(image revision \"{again}\")")),
        ids(&[&product])
    );
    assert_eq!(ask(&graph, "(minus * accepted)"), ids(&[&ten, &again]));
    assert_eq!(ask(&graph, "contested"), ids(&[&margin]));
    assert_eq!(ask(&graph, "contradiction"), ids(&[&capacity, &peak]));
    assert_eq!(ask(&graph, "pending"), ids(&[&ten]));
    assert_eq!(ask(&graph, "(intersect)"), ask(&graph, "*"));
    assert_eq!(
        ask(
            &graph,
            "(intersect accepted (image (converse conclusion) *) (minus * contested))"
        ),
        ids(&[&product])
    );
    assert_eq!(
        ask(&graph, "(union \"px-none\" (intersect pending leased))"),
        BTreeSet::new()
    );
    assert_eq!(ask(&graph, "\"px-6\""), ids(&[&product]));

    let seq = |claims: &[&String]| -> Vec<String> {
        claims.iter().map(|claim| (*claim).clone()).collect()
    };
    assert_eq!(
        order(&graph, "*"),
        seq(&[
            &nodes, &rate, &capacity, &peak, &serves, &product, &margin, &not, &ten, &again
        ])
    );
    assert_eq!(order(&graph, "(sort created *)"), order(&graph, "*"));
    let three = format!("(union \"{product}\" (union \"{nodes}\" \"{rate}\"))");
    assert_eq!(
        order(&graph, &format!("(sort (topo premise) {three})")),
        seq(&[&product, &nodes, &rate])
    );
    assert_eq!(
        order(&graph, &format!("(sort (topo (converse premise)) {three})")),
        seq(&[&nodes, &rate, &product])
    );

    let focus: Name = "focus".parse().unwrap();
    assert_eq!(
        crate::query(&graph, &"(minus focus accepted)".parse().unwrap()),
        Err(Unknown::Set(focus.clone()))
    );
    assert_eq!(
        crate::query(&graph, &"(image focus *)".parse().unwrap()),
        Err(Unknown::Relation(focus))
    );
    let focused = Graph {
        sets: graph
            .sets
            .clone()
            .into_iter()
            .chain([("focus".to_owned(), ids(&[&ten, &nodes]))])
            .collect(),
        ..graph.clone()
    };
    assert_eq!(ask(&focused, "(minus focus accepted)"), ids(&[&ten]));
}

#[test]
fn closure_follows_a_chain_to_its_end_and_reverses_with_converse() {
    let chain: Vec<String> = ["a", "b", "c", "d", "e", "f"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let graph = Graph {
        order: chain.clone(),
        current: chain.iter().cloned().collect(),
        relations: [(
            "dep".to_owned(),
            chain
                .iter()
                .zip(chain.iter().skip(1))
                .map(|(x, y)| (x.clone(), y.clone()))
                .collect(),
        )]
        .into(),
        ..Graph::default()
    };
    let named = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    assert_eq!(
        ask(&graph, "(image (closure dep) \"a\")"),
        named(&["b", "c", "d", "e", "f"])
    );
    assert_eq!(
        ask(&graph, "(image (converse (closure dep)) \"f\")"),
        named(&["a", "b", "c", "d", "e"])
    );
    assert_eq!(
        ask(&graph, "(image (closure (converse dep)) \"f\")"),
        ask(&graph, "(image (converse (closure dep)) \"f\")")
    );
    assert_eq!(ask(&graph, "(image (closure dep) \"f\")"), BTreeSet::new());
    assert_eq!(order(&graph, "(sort (topo dep) *)"), chain);
    assert_eq!(
        order(&graph, "(sort (topo (converse dep)) *)"),
        chain.iter().rev().cloned().collect::<Vec<_>>()
    );
    let cycle = Graph {
        order: chain.iter().take(3).cloned().collect(),
        current: chain.iter().take(3).cloned().collect(),
        relations: [(
            "dep".to_owned(),
            [("a", "c"), ("c", "a")]
                .into_iter()
                .map(|(x, y)| (x.to_owned(), y.to_owned()))
                .collect(),
        )]
        .into(),
        ..Graph::default()
    };
    assert_eq!(order(&cycle, "(sort (topo dep) *)"), ["b", "a", "c"]);
}

#[test]
fn match_reads_each_claims_id_number_and_statement_ignoring_case() {
    let mut store = store("query-match", std::process::id());
    let tester = person("test");
    let ship = claim(&mut store, &stated("Ship the TUI"));
    let docs = claim(&mut store, &stated("write the docs"));
    let blob = claim(
        &mut store,
        &crate::Parts {
            statement: b"\xff\xfeTUI\xff".to_vec(),
            ..crate::Parts::default()
        },
    );
    let environment = declare(&mut store, &[by(&tester)]);
    execute(&mut store, &docs, &tester, 0);
    let graph = now(&store, &environment);
    assert_eq!(ask(&graph, "(match \"tui\")"), ids(&[&ship, &blob]));
    assert_eq!(ask(&graph, "(match \"SHIP\")"), ids(&[&ship]));
    assert_eq!(ask(&graph, &format!("(match \"{docs}\")")), ids(&[&docs]));
    assert_eq!(ask(&graph, "(match \"px-2\")"), ids(&[&docs]));
    assert_eq!(
        ask(&graph, "(match \"\u{fffd}\u{fffd}tui\")"),
        ids(&[&blob])
    );
    assert_eq!(ask(&graph, "(match \"nothing has this\")"), BTreeSet::new());
    assert_eq!(
        ask(&graph, "(intersect (match \"the\") (minus * accepted))"),
        ids(&[&ship])
    );
}
