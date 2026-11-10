//! The spec's queries are sentences of the grammar the code parses: every row
//! of `SPEC.md`'s derived vocabulary parses, and prints back as written.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::Set;

#[test]
fn every_query_in_the_specs_vocabulary_parses_as_written() {
    let spec = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../SPEC.md")).unwrap();
    let queries: Vec<&str> = spec
        .lines()
        .skip_while(|line| *line != "### Derived vocabulary")
        .skip_while(|line| !line.starts_with('|'))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|row| row.rsplit('`').nth(1))
        .collect();
    assert_eq!(queries.len(), 9);
    queries.into_iter().for_each(|text| {
        assert_eq!(
            text.parse::<Set>().map(|query| query.to_string()),
            Ok(text.to_owned()),
            "{text}"
        );
    });
}
