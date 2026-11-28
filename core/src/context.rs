use crate::entry::Parts;
use std::collections::BTreeMap;

pub fn record(key: &str, value: &[u8]) -> Vec<u8> {
    [format!("{key} {}\n", value.len()).as_bytes(), value, b"\n"].concat()
}

pub fn context(claims: &BTreeMap<String, Parts>, claim: &str) -> Option<Vec<u8>> {
    let statement = |id: &String| claims.get(id).map(|parts| parts.statement.as_slice());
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
                .map(|(key, value)| record(key, value))
                .collect::<Vec<_>>()
                .concat(),
        )
    })
}
