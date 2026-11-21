#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub statement: Vec<u8>,
    pub premises: Vec<Vec<u8>>,
    pub conclusion: Option<Vec<u8>>,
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
