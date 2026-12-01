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
            std::iter::once(("statement", named.statement.as_slice()))
                .chain(premises)
                .chain(conclusion)
                .flat_map(|(kind, value)| {
                    [format!("{kind} {}\n", value.len()).as_bytes(), value, b"\n"].concat()
                })
                .collect(),
        )
    })
}
