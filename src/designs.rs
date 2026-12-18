use praxis_core::View;
use std::collections::BTreeSet;

pub const NAMES: [&str; 4] = ["slot", "option", "mass", "cost"];

const THE: &str = "The ";

const LINKS: [&str; 2] = [" is the ", " are the "];

const NUMBERS: &str = ": ";

const GRAMS: &str = " g, ";

const DOLLARS: &str = " dollars.";

fn number(text: &str) -> Option<String> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
    [whole, fraction]
        .iter()
        .all(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| text.to_owned())
}

fn part(statement: &str) -> Option<[String; 4]> {
    let rest = statement.strip_prefix(THE)?.strip_suffix(DOLLARS)?;
    let (slot, chosen) = LINKS
        .iter()
        .filter_map(|link| rest.split_once(link))
        .min_by_key(|(slot, _)| slot.len())?;
    let (option, numbers) = chosen.rsplit_once(NUMBERS)?;
    let (mass, cost) = numbers.split_once(GRAMS)?;
    Some([
        Some(slot.to_owned()).filter(|slot| !slot.is_empty())?,
        Some(option.to_owned()).filter(|option| !option.is_empty())?,
        number(mass)?,
        number(cost)?,
    ])
}

pub fn relations(read: View) -> View {
    let found: Vec<(String, [String; 4])> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.premises.is_empty())
        .filter_map(|(id, entry)| {
            std::str::from_utf8(&entry.statement)
                .ok()
                .and_then(part)
                .map(|values| (id.clone(), values))
        })
        .collect();
    crate::related(
        read,
        NAMES.iter().enumerate().map(|(at, name)| {
            (
                *name,
                found
                    .iter()
                    .filter_map(|(id, values)| {
                        values.get(at).map(|value| (id.clone(), value.clone()))
                    })
                    .collect::<BTreeSet<(String, String)>>(),
            )
        }),
    )
}
