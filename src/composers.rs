use praxis_core::View;
use std::collections::BTreeSet;

pub const NAMES: [&str; 4] = ["composer", "born", "died", "by"];

const LIVED: &str = ") is a composer of the Western tradition.";

const OPEN: &str = " (";

const BETWEEN: char = '-';

const BY: &str = " is by ";

const END: &str = ".";

const DIGITS: usize = 4;

fn year(text: &str) -> Option<String> {
    (text.len() == DIGITS && text.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.to_owned())
}

fn lived(statement: &str) -> Option<[String; 3]> {
    let (name, years) = statement.strip_suffix(LIVED)?.rsplit_once(OPEN)?;
    let (born, died) = years.split_once(BETWEEN)?;
    Some([
        Some(name.to_owned()).filter(|name| !name.is_empty())?,
        year(born)?,
        year(died)?,
    ])
}

fn attributed(statement: &str) -> Option<String> {
    statement
        .strip_suffix(END)?
        .rsplit_once(BY)
        .map(|(_, name)| name.to_owned())
        .filter(|name| !name.is_empty())
}

pub fn relations(read: View) -> View {
    let statements: Vec<(String, String)> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            std::str::from_utf8(&entry.statement)
                .ok()
                .map(|statement| (id.clone(), statement.to_owned()))
        })
        .collect();
    let lives: Vec<(&String, [String; 3])> = statements
        .iter()
        .filter_map(|(id, statement)| lived(statement).map(|found| (id, found)))
        .collect();
    let works: BTreeSet<(String, String)> = statements
        .iter()
        .filter_map(|(id, statement)| attributed(statement).map(|name| (id.clone(), name)))
        .collect();
    let [composer, born, died, by] = NAMES;
    crate::related(
        read,
        [composer, born, died]
            .into_iter()
            .enumerate()
            .map(|(at, name)| {
                (
                    name,
                    lives
                        .iter()
                        .filter_map(|(id, values)| {
                            values.get(at).map(|value| ((*id).clone(), value.clone()))
                        })
                        .collect(),
                )
            })
            .chain([(by, works)]),
    )
}
