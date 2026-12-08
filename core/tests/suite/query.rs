use super::{ask, claim, gives, machine, now, set as ids, sign, stated, store, writer};
use praxis_core::{Claim, Name, Reconciliation, Set, Term, Unknown, Verdict};
use std::collections::BTreeSet;

fn order(read: &Reconciliation, text: &str) -> Vec<String> {
    praxis_core::query(read, &text.parse().unwrap()).unwrap()
}

#[test]
fn print_and_parse_are_inverse() {
    [
        "*",
        "\"px-1\"",
        "focus",
        "(union focus stale)",
        "(minus * (image (converse premise) *))",
        "(image (closure (converse premise)) \"px-1\")",
        "(intersect (image premise \"a \\\"q\\\" \\\\ b\") focus)",
        "(intersect * (match \"Build \\\"X\\\"\"))",
        "(intersect)",
        "(intersect focus)",
        "(accepted (minus * (image (minus (closure revision) (converse (closure revision))) *)))",
        "(image (minus assignment (union accept reject)) *)",
        "(image (intersect accept) (image (intersect accept reject lease) *))",
    ]
    .into_iter()
    .for_each(|text| assert_eq!(text.parse::<Set>().unwrap().to_string(), text));
    assert_eq!(
        "  ( union\n\tfocus   stale )".parse::<Set>(),
        "(union focus stale)".parse::<Set>()
    );
    [
        "*",
        "(sort created *)",
        "(sort (topo premise) (intersect focus (accepted *)))",
        "(sort (topo (converse (closure premise))) (match \"x\"))",
    ]
    .into_iter()
    .for_each(|text| assert_eq!(text.parse::<Term>().unwrap().to_string(), text));
}

#[test]
fn the_grammar_refuses_what_it_does_not_derive() {
    let at = |at: usize, text: &str| format!("`{text}` at {at}");
    let end = || "the end of the query".to_owned();
    let syntax = |expected: &str, found: String| format!("expected {expected}, found {found}");
    let sets = "union, intersect, minus, image, accepted, or match";
    let relations = "converse, closure, union, intersect, or minus";
    [
        ("", syntax("a set", end())),
        ("(union *)", syntax("a set", at(8, ")"))),
        ("(union * * *)", syntax(")", at(11, "*"))),
        ("(intersect * focus", syntax("a set or )", end())),
        ("(intersect * Part)", syntax("a set", at(13, "Part"))),
        ("(foo *)", syntax(sets, at(1, "foo"))),
        ("(accepted)", syntax("a set", at(9, ")"))),
        ("(accepted * *)", syntax(")", at(12, "*"))),
        ("(match *)", syntax("a literal", at(7, "*"))),
        ("(match \"a\" \"b\")", syntax(")", at(11, "\"b\""))),
        ("(image * focus)", syntax("a relation", at(7, "*"))),
        (
            "(image (inverse premise) *)",
            syntax(relations, at(8, "inverse")),
        ),
        (
            "(image (union premise) *)",
            syntax("a relation", at(21, ")")),
        ),
        ("(image (intersect) *)", syntax("a relation", at(17, ")"))),
        ("Part", syntax("a set", at(0, "Part"))),
        ("* *", syntax("the end of the query", at(2, "*"))),
        (")", syntax("a set", at(0, ")"))),
        (
            "(image premise \"px-1",
            "the literal at 15 is not closed".to_owned(),
        ),
    ]
    .into_iter()
    .for_each(|(text, error)| {
        assert_eq!(
            text.parse::<Set>().map_err(|e| e.to_string()),
            Err(error),
            "{text}"
        );
    });
    [
        ("(sort *)", syntax("created or (topo R)", at(6, "*"))),
        ("(sort (topo) *)", syntax("a relation", at(11, ")"))),
        ("(sort created *", syntax(")", end())),
        ("(sort created * *)", syntax(")", at(16, "*"))),
        ("(union (sort created *) *)", syntax(sets, at(8, "sort"))),
    ]
    .into_iter()
    .for_each(|(text, error)| {
        assert_eq!(
            text.parse::<Term>().map_err(|e| e.to_string()),
            Err(error),
            "{text}"
        );
    });
    ["", "Part", "1a", "a b", "*", "-a"]
        .into_iter()
        .for_each(|text| {
            assert_eq!(
                text.parse::<Name>().map_err(|e| e.to_string()),
                Err(format!("not a name: {text:?}"))
            );
        });
    assert_eq!(
        ["a", "focus", "my-set2"]
            .into_iter()
            .filter(|text| text.parse::<Name>().is_err())
            .collect::<Vec<_>>(),
        Vec::<&str>::new()
    );
}

#[test]
fn a_querys_value_is_a_sequence_of_claims_and_machines() {
    let mut store = store("query-sequence", std::process::id());
    let (person, calculator) = (machine("person"), machine("calculator"));
    let [nodes, rate, capacity] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
    ]
    .map(|statement| claim(&mut store, &stated(statement)));
    let product = claim(&mut store, &gives(&[&nodes, &rate], Some(&capacity)));
    sign(&mut store, &nodes, &person, Verdict::Accept, &writer());
    sign(
        &mut store,
        &product,
        &calculator,
        Verdict::Accept,
        &writer(),
    );
    let [person, calculator] = [&person, &calculator].map(super::id);
    let read = now(&store, &[], &[]);
    let read = Reconciliation {
        machines: BTreeSet::from([person.clone(), calculator.clone()]),
        accept: BTreeSet::from([
            (nodes.clone(), person.clone()),
            (product.clone(), calculator.clone()),
        ]),
        ..read
    };
    let seq = |members: &[&String]| -> Vec<String> {
        members.iter().map(|member| (*member).clone()).collect()
    };
    assert_eq!(
        order(&read, "*"),
        seq(&[&nodes, &rate, &capacity, &product])
    );
    assert_eq!(order(&read, "(sort created *)"), order(&read, "*"));
    assert_eq!(
        order(&read, "(image accept *)"),
        seq(&[&person, &calculator])
    );
    assert_eq!(
        order(
            &read,
            &format!("(union \"{calculator}\" (union \"px-4\" \"{person}\"))")
        ),
        seq(&[&product, &person, &calculator]),
        "each member comes in the order of the action that first names it"
    );
    assert_eq!(
        order(&read, &format!("(image (converse accept) \"{person}\")")),
        seq(&[&nodes])
    );
    assert_eq!(ask(&read, "(intersect)"), ask(&read, "*"));
    assert_eq!(ask(&read, "\"px-none\""), BTreeSet::new());
    let three = format!("(union \"{product}\" (union \"{nodes}\" \"{rate}\"))");
    assert_eq!(
        order(&read, &format!("(sort (topo premise) {three})")),
        seq(&[&product, &nodes, &rate])
    );
    assert_eq!(
        order(&read, &format!("(sort (topo (converse premise)) {three})")),
        seq(&[&nodes, &rate, &product])
    );
    let focus: Name = "focus".parse().unwrap();
    assert_eq!(
        praxis_core::query(&read, &"(minus focus *)".parse().unwrap()),
        Err(Unknown::Set(focus.clone()))
    );
    assert_eq!(
        praxis_core::query(&read, &"(image focus *)".parse().unwrap()),
        Err(Unknown::Relation(focus))
    );
    let focused = Reconciliation {
        sets: [("focus".to_owned(), ids(&[&rate, &nodes]))].into(),
        ..read
    };
    assert_eq!(ask(&focused, "(minus focus (accepted *))"), ids(&[&rate]));
}

#[test]
fn closure_follows_a_chain_to_its_end_and_reverses_with_converse() {
    let chain: Vec<String> = ["a", "b", "c", "d", "e", "f"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let among = |members: &[String], pairs: &[(&str, &str)]| Reconciliation {
        order: members.to_vec(),
        claims: members
            .iter()
            .map(|member| (member.clone(), Claim::default()))
            .collect(),
        premise: pairs
            .iter()
            .map(|(x, y)| ((*x).to_owned(), (*y).to_owned()))
            .collect(),
        ..Reconciliation::default()
    };
    let read = among(
        &chain,
        &[("a", "b"), ("b", "c"), ("c", "d"), ("d", "e"), ("e", "f")],
    );
    let named = |names: &[&str]| -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    };
    assert_eq!(
        ask(&read, "(image (closure premise) \"a\")"),
        named(&["b", "c", "d", "e", "f"])
    );
    assert_eq!(
        ask(&read, "(image (converse (closure premise)) \"f\")"),
        named(&["a", "b", "c", "d", "e"])
    );
    assert_eq!(
        ask(&read, "(image (closure (converse premise)) \"f\")"),
        ask(&read, "(image (converse (closure premise)) \"f\")")
    );
    assert_eq!(
        ask(&read, "(image (minus (closure premise) premise) \"a\")"),
        named(&["c", "d", "e", "f"])
    );
    assert_eq!(
        ask(
            &read,
            "(image (intersect (closure premise) (union premise (converse premise))) \"a\")"
        ),
        named(&["b"])
    );
    assert_eq!(order(&read, "(sort (topo premise) *)"), chain);
    assert_eq!(
        order(&read, "(sort (topo (converse premise)) *)"),
        chain.iter().rev().cloned().collect::<Vec<_>>()
    );
    let cycle = among(chain.get(..3).unwrap(), &[("a", "c"), ("c", "a")]);
    assert_eq!(order(&cycle, "(sort (topo premise) *)"), ["b", "a", "c"]);
}

#[test]
fn match_reads_each_claims_id_number_and_statement_ignoring_case() {
    let mut store = store("query-match", std::process::id());
    let ship = claim(&mut store, &stated("Ship the TUI"));
    let docs = claim(&mut store, &stated("write the docs"));
    let blob = claim(
        &mut store,
        &Claim {
            statement: b"\xff\xfeTUI\xff".to_vec(),
            ..Claim::default()
        },
    );
    let read = now(&store, &[], &[]);
    assert_eq!(ask(&read, "(match \"tui\")"), ids(&[&ship, &blob]));
    assert_eq!(ask(&read, "(match \"SHIP\")"), ids(&[&ship]));
    assert_eq!(ask(&read, &format!("(match \"{docs}\")")), ids(&[&docs]));
    assert_eq!(ask(&read, "(match \"px-2\")"), ids(&[&docs]));
    assert_eq!(ask(&read, "(match \"\u{fffd}\u{fffd}tui\")"), ids(&[&blob]));
    assert_eq!(ask(&read, "(match \"nothing has this\")"), BTreeSet::new());
}
