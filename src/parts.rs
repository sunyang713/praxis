use praxis_core::View;

pub const NAMES: [&str; 2] = ["part", "year"];

const OPEN: &str = " (";

const CLOSE: &str = "): ";

const DIGITS: usize = 4;

pub fn relations(read: View) -> View {
    let placed: Vec<(String, [String; 2])> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            let statement = std::str::from_utf8(&entry.statement).ok()?;
            statement
                .match_indices(OPEN)
                .find_map(|(at, _)| {
                    let part = statement.get(..at)?;
                    let after = statement.get(at + OPEN.len()..)?;
                    let year = after.get(..DIGITS)?;
                    let text = after.get(DIGITS..)?.strip_prefix(CLOSE)?;
                    (!part.is_empty()
                        && !text.is_empty()
                        && year.bytes().all(|byte| byte.is_ascii_digit()))
                    .then(|| [part.to_owned(), year.to_owned()])
                })
                .map(|found| (id.clone(), found))
        })
        .collect();
    crate::related(
        read,
        NAMES.iter().enumerate().map(|(at, name)| {
            (
                *name,
                placed
                    .iter()
                    .filter_map(|(id, values)| {
                        values.get(at).map(|value| (id.clone(), value.clone()))
                    })
                    .collect(),
            )
        }),
    )
}
