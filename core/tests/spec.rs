//! The spec's queries are sentences of the grammar the code parses: every row
//! of `SPEC.md`'s derived vocabulary parses, and prints back as written; and
//! every word the grammar quotes is a keyword to `parts`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::{Part, Set, parts};

#[test]
fn every_word_the_specs_grammar_quotes_is_a_keyword() {
    let spec = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../SPEC.md")).unwrap();
    let words: std::collections::BTreeSet<String> = spec
        .lines()
        .skip_while(|line| *line != "### Grammar")
        .skip_while(|line| *line != "```text")
        .skip(1)
        .take_while(|line| *line != "```")
        .flat_map(|line| line.split('"').skip(1).step_by(2).map(str::to_owned))
        .filter(|word| word.chars().all(|c| c.is_ascii_lowercase()) && !word.is_empty())
        .collect();
    assert_eq!(words.len(), 10, "{words:?}");
    words.iter().for_each(|word| {
        assert_eq!(parts(word), [(Part::Keyword, word.clone())], "{word}");
    });
    // The graph's names are no keywords.
    ["true", "proved", "part", "dep"]
        .into_iter()
        .for_each(|name| {
            assert_eq!(parts(name), [(Part::Name, name.to_owned())]);
        });
}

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
    assert_eq!(queries.len(), 10);
    queries.into_iter().for_each(|text| {
        assert_eq!(
            text.parse::<Set>().map(|query| query.to_string()),
            Ok(text.to_owned()),
            "{text}"
        );
    });
}
