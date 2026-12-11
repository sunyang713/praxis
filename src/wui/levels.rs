use super::{STATEMENTS, escape};
use praxis_core::{Term, View, query};
use std::collections::BTreeSet;
use std::error::Error;
use std::path::Path;

pub const OFFERED: [usize; 3] = [1, 2, 3];

pub const FIRST: usize = 2;

fn binomial(n: u128, k: u128) -> u128 {
    if k > n {
        0
    } else {
        (0..k).fold(1, |sets, at| sets * (n - at) / (at + 1))
    }
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub fn page(
    read: &View,
    named_view: &str,
    store: &Path,
    chosen: &BTreeSet<usize>,
) -> Result<(String, String), Box<dyn Error>> {
    let statements: BTreeSet<String> = query(read, &STATEMENTS.parse::<Term>()?)?
        .into_iter()
        .collect();
    let made: BTreeSet<(BTreeSet<String>, Option<String>)> = read
        .claims
        .values()
        .filter(|claim| !claim.premises.is_empty())
        .map(|claim| (claim.premises.clone(), claim.conclusion.clone()))
        .collect();
    let n = u128::try_from(statements.len())?;
    let rows: String = OFFERED
        .iter()
        .map(|k| {
            let whole = made
                .iter()
                .filter(|(premises, conclusion)| {
                    conclusion.is_none()
                        && premises.len() == *k
                        && premises.is_subset(&statements)
                        && (*k == 1
                            || premises.iter().all(|member| {
                                made.contains(&(
                                    premises
                                        .iter()
                                        .filter(|other| *other != member)
                                        .cloned()
                                        .collect(),
                                    Some(member.clone()),
                                ))
                            }))
                })
                .count();
            let sets = binomial(n, u128::try_from(*k)?);
            let lacking = sets - u128::try_from(whole)?;
            let checked = if chosen.contains(k) { " checked" } else { "" };
            Ok(format!(
                r#"<label class="level"><input type="checkbox" name="level" value="{k}"{checked}> level {k} <b>{lacking}</b> of {sets} sets lack a claim</label>"#
            ))
        })
        .collect::<Result<String, Box<dyn Error>>>()?;
    let levels: String = chosen.iter().map(|k| format!(" {k}")).collect();
    let program = format!(
        r#""$(dirname "$(realpath "$(command -v praxis)")")/../libexec/praxis/level" --store {} --view {}"#,
        quoted(&store.display().to_string()),
        quoted(named_view)
    );
    let named = escape(named_view);
    Ok((
        "levels".to_owned(),
        format!(
            r#"<section class="levels"><h1>Levels</h1><p class="note">At level k, every k current claims with no premises have their k + 1 claims with premises: one for each member as the conclusion of the others, and one NOT of them all. The named view {named} reads {n} current claims with no premises, and the count beside each level is the number of sets of exactly k of them that lack one of those claims. One level does not stand in for a lower one. The page writes nothing to the store.</p><form action="/levels" method="get"><input type="hidden" name="view" value="{named}">{rows}<button type="submit">Choose these levels</button></form><p class="note">To write the claims that the chosen levels lack, run the program level in a shell:</p><pre><code>{write}</code></pre><p class="note">To list the sets that lack a claim, one to a line:</p><pre><code>{check}</code></pre></section>"#,
            write = escape(&format!("{program}{levels}")),
            check = escape(&format!("{program} --check{levels}")),
        ),
    ))
}
