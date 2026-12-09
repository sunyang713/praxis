use crate::entry::Claim;
use std::collections::BTreeMap;

pub fn context(claims: &BTreeMap<String, Claim>, claim: &str) -> Option<Vec<u8>> {
    let statement = |id: &String| claims.get(id).map(|entry| entry.statement.as_slice());
    claims.get(claim).and_then(|named| {
        let premises = named
            .premises
            .iter()
            .map(|premise| statement(premise).map(|text| ("premise", text)))
            .collect::<Option<Vec<_>>>()?;
        let conclusion = named
            .conclusion
            .iter()
            .map(|conclusion| statement(conclusion).map(|text| ("conclusion", text)))
            .collect::<Option<Vec<_>>>()?;
        Some(
            match premises.as_slice() {
                [] => vec![("statement", named.statement.as_slice())],
                [..] => premises.into_iter().chain(conclusion).collect(),
            }
            .into_iter()
            .flat_map(|(head, value)| {
                [format!("{head} {}\n", value.len()).as_bytes(), value].concat()
            })
            .collect(),
        )
    })
}
