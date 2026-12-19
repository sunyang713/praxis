use super::theme::{Vocabulary, a};
use leptos::prelude::*;
use praxis_core::{Term, View, query};
use std::collections::BTreeSet;
use std::error::Error;
use std::path::Path;

const OFFERED: [usize; 3] = [1, 2, 3];

pub const FIRST: usize = 2;

fn gcd(a: u128, b: u128) -> u128 {
    std::iter::successors(Some((a, b)), |&(a, b)| (b != 0).then(|| (b, a % b)))
        .last()
        .map_or(a, |(a, _)| a)
}

fn binomial(n: u128, k: u128) -> Option<u128> {
    if k > n {
        Some(0)
    } else {
        (0..k.min(n - k)).try_fold(1, |sets, at| {
            let shared = gcd(sets, at + 1);
            (sets / shared).checked_mul((n - at) / ((at + 1) / shared))
        })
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
    words: &Vocabulary,
) -> Result<(String, AnyView), Box<dyn Error>> {
    let statements: BTreeSet<String> = query(read, &"(minus * (image (converse premise) *))".parse::<Term>()?)?
        .into_iter()
        .collect();
    let made: BTreeSet<(BTreeSet<String>, Option<String>)> = read
        .claims
        .values()
        .filter(|claim| !claim.premises.is_empty())
        .map(|claim| (claim.premises.clone(), claim.conclusion.clone()))
        .collect();
    let n = statements.len();
    let lack = format!(" sets lack {}", a(words.rule));
    let rows = OFFERED
        .iter()
        .chain(chosen)
        .collect::<BTreeSet<&usize>>()
        .into_iter()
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
            let whole = u128::try_from(whole)?;
            let counted = binomial(u128::try_from(n)?, u128::try_from(*k)?).map_or_else(
                || {
                    view! {
                        <b>{format!("all but {whole}")}</b>
                        " of more than 2"
                        <sup>"128"</sup>
                        {lack.clone()}
                    }
                    .into_any()
                },
                |sets| view! { <b>{sets - whole}</b>{format!(" of {sets}{lack}")} }.into_any(),
            );
            let k = *k;
            Ok(view! {
                <label class="level">
                    <input type="checkbox" name="level" value=k checked=chosen.contains(&k)/>
                    {format!(" level {k} ")}
                    {counted}
                </label>
            }
            .into_any())
        })
        .collect::<Result<Vec<AnyView>, Box<dyn Error>>>()?;
    let levels: String = chosen.iter().map(|k| format!(" {k}")).collect();
    let program = format!(
        r#""$(dirname "$(realpath "$(command -v praxis)")")/../libexec/praxis/level" --store {} --view {}"#,
        quoted(&store.display().to_string()),
        quoted(named_view)
    );
    Ok((
        "levels".to_owned(),
        view! {
            <section class="levels">
                <h1>"Levels"</h1>
                <p class="note">{words.level}</p>
                <form action="/" method="get">
                    <input type="hidden" name="view" value="levels"/>
                    <input type="hidden" name="named" value=named_view.to_owned()/>
                    {super::part::hidden()}
                    {rows}
                    <label class="level">
                        "another level "
                        <input type="number" name="level" min="1" max=n/>
                    </label>
                </form>
                <p class="note">
                    {format!(
                        "To write each {} that the chosen levels lack, run the program level in a shell:",
                        words.rule,
                    )}
                </p>
                <pre><code>{format!("{program}{levels}")}</code></pre>
                <p class="note">"To list the sets that lack one, one to a line:"</p>
                <pre><code>{format!("{program} --check{levels}")}</code></pre>
            </section>
        }
        .into_any(),
    ))
}
