use praxis_core::View;
use std::collections::{BTreeMap, BTreeSet};

pub const NAMES: [&str; 3] = ["row", "column", "digit"];

const FORM: [&str; 3] = ["The cell at row ", ", column ", " of the puzzle holds "];

const END: &[u8] = b".";

pub fn relations(read: View) -> View {
    let placed: Vec<(String, Vec<String>)> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            FORM.iter()
                .try_fold(
                    (Vec::new(), entry.statement.as_slice()),
                    |(found, rest): (Vec<String>, &[u8]), before| {
                        let after = rest.strip_prefix(before.as_bytes())?;
                        let count = after
                            .iter()
                            .take_while(|byte| byte.is_ascii_digit())
                            .count();
                        let (number, rest) = after.split_at(count);
                        (count > 0).then(|| {
                            (
                                found
                                    .into_iter()
                                    .chain([String::from_utf8_lossy(number).into_owned()])
                                    .collect(),
                                rest,
                            )
                        })
                    },
                )
                .filter(|(_, rest)| *rest == END)
                .map(|(found, _)| (id.clone(), found))
        })
        .collect();
    View {
        relations: read
            .relations
            .clone()
            .into_iter()
            .chain(NAMES.iter().enumerate().map(|(at, name)| {
                (
                    (*name).to_owned(),
                    placed
                        .iter()
                        .filter_map(|(id, values)| {
                            values.get(at).map(|value| (id.clone(), value.clone()))
                        })
                        .collect::<BTreeSet<(String, String)>>(),
                )
            }))
            .collect::<BTreeMap<String, BTreeSet<(String, String)>>>(),
        ..read
    }
}
