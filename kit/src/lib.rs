#[path = "../../machines/src/smt.rs"]
pub mod smt;

mod logic;

pub use logic::{DECLARES, Parsed, READING, USES, relations, statements, within};

use praxis_log::View;
use std::collections::BTreeSet;

pub fn related<'a>(
    read: View,
    computed: impl IntoIterator<Item = (&'a str, BTreeSet<(String, String)>)>,
) -> View {
    let relations = computed
        .into_iter()
        .fold(read.relations.clone(), |relations, (name, pairs)| {
            let joined: BTreeSet<(String, String)> = relations
                .get(name)
                .into_iter()
                .flatten()
                .cloned()
                .chain(pairs)
                .collect();
            relations
                .into_iter()
                .filter(|(known, _)| known != name)
                .chain([(name.to_owned(), joined)])
                .collect()
        });
    View { relations, ..read }
}
