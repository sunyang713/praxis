use crate::Result;
use crate::graph::parts;
use rusqlite::Connection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub statement: Vec<u8>,
    pub premises: Vec<Vec<u8>>,
    pub conclusion: Option<Vec<u8>>,
}

pub fn context(conn: &Connection, claim: &str) -> Result<Context> {
    let named = parts(conn, claim)?;
    Ok(Context {
        premises: named
            .premises
            .iter()
            .map(|premise| parts(conn, premise).map(|parts| parts.statement))
            .collect::<Result<_>>()?,
        conclusion: named
            .conclusion
            .as_deref()
            .map(|conclusion| parts(conn, conclusion).map(|parts| parts.statement))
            .transpose()?,
        statement: named.statement,
    })
}

pub fn encode(context: &Context) -> Vec<u8> {
    records(
        std::iter::once(("statement", context.statement.as_slice()))
            .chain(
                context
                    .premises
                    .iter()
                    .map(|premise| ("premise", premise.as_slice())),
            )
            .chain(
                context
                    .conclusion
                    .iter()
                    .map(|conclusion| ("conclusion", conclusion.as_slice())),
            ),
    )
}

pub fn records<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a [u8])>) -> Vec<u8> {
    pairs
        .into_iter()
        .map(|(key, value)| [format!("{key} {}\n", value.len()).as_bytes(), value, b"\n"].concat())
        .collect::<Vec<_>>()
        .concat()
}
