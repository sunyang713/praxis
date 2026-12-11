use praxis::strategy::{self, Options, Shape};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

const USAGE: &str =
    "usage: build-again [--store DIR] [--key FILE] --view NAME (claiming | revising)";

struct Built {
    from: String,
    again: Shape,
}

fn built(options: &Options) -> Result<(BTreeMap<String, Shape>, Vec<Built>), String> {
    let accepted = strategy::labels(options, "(accepted *)")?;
    if !accepted.is_empty() {
        return Err(format!(
            "{} accepted in the named view read: its `revises` leaves out each revision that \
             is not accepted of a claim that is, so build-again reads with a named view whose \
             machines accepted nothing, such as a name with no file in ~/.config/praxis/views/, \
             which has your key and your own machine",
            accepted.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    let shapes = strategy::shapes(options)?;
    let revised = strategy::labels(options, "revised")?;
    let ends =
        |claim: &String, place: fn(&Shape, &String) -> bool| -> Result<Vec<String>, String> {
            strategy::labels(
                options,
                &format!("(minus (image (converse (closure revises)) \"{claim}\") revised)"),
            )
            .map(|revisions| {
                revisions
                    .into_iter()
                    .filter(|revision| shapes.get(revision).is_none_or(|shape| place(shape, claim)))
                    .collect()
            })
        };
    let naming = strategy::labels(
        options,
        "(minus (union (image (converse premise) revised) (image (converse conclusion) revised)) revised)",
    )?;
    let again: Vec<Built> = naming
        .iter()
        .filter_map(|from| shapes.get(from).map(|shape| (from, shape)))
        .map(|(from, shape)| {
            let premises: Vec<Vec<String>> = shape
                .premises
                .iter()
                .map(|premise| {
                    if revised.contains(premise) {
                        ends(premise, |revision, revised| {
                            revision.conclusion.is_some() || !revision.premises.contains(revised)
                        })
                        .map(|ends| {
                            if ends.is_empty() {
                                vec![premise.clone()]
                            } else {
                                ends
                            }
                        })
                    } else {
                        Ok(vec![premise.clone()])
                    }
                })
                .collect::<Result<_, String>>()?;
            let conclusions: Vec<Option<String>> = match &shape.conclusion {
                Some(conclusion) if revised.contains(conclusion) => ends(conclusion, |_, _| false)
                    .map(|ends| {
                        if ends.is_empty() {
                            vec![Some(conclusion.clone())]
                        } else {
                            ends.into_iter().map(Some).collect()
                        }
                    })?,
                conclusion => vec![conclusion.clone()],
            };
            Ok(premises
                .iter()
                .fold(
                    vec![BTreeSet::new()],
                    |chosen: Vec<BTreeSet<String>>, choices| {
                        chosen
                            .iter()
                            .flat_map(|set| {
                                choices.iter().map(move |choice| {
                                    set.iter()
                                        .cloned()
                                        .chain([choice.clone()])
                                        .collect::<BTreeSet<String>>()
                                })
                            })
                            .collect()
                    },
                )
                .into_iter()
                .flat_map(|premises| {
                    conclusions.iter().map(move |conclusion| Shape {
                        premises: premises.clone(),
                        conclusion: conclusion.clone(),
                    })
                })
                .filter(|again| again != shape)
                .map(|again| Built {
                    from: from.clone(),
                    again,
                })
                .collect::<Vec<Built>>())
        })
        .collect::<Result<Vec<Vec<Built>>, String>>()?
        .into_iter()
        .flatten()
        .collect();
    Ok((shapes, again))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = strategy::options(&args);
    let ran = built(&options).and_then(|(shapes, again)| {
        let there: BTreeMap<&Shape, &String> =
            shapes.iter().map(|(label, shape)| (shape, label)).collect();
        match options.rest.as_slice() {
            [word] if word == "claiming" => again
                .iter()
                .map(|built| &built.again)
                .filter(|shape| !there.contains_key(shape))
                .collect::<BTreeSet<&Shape>>()
                .into_iter()
                .map(|shape| strategy::claim(&options, shape))
                .collect::<Result<Vec<String>, String>>(),
            [word] if word == "revising" => again
                .iter()
                .filter_map(|built| there.get(&built.again).map(|label| (built, *label)))
                .map(|(built, label)| {
                    strategy::labels(&options, &format!("(image revises \"{label}\")"))
                        .map(|revises| (built, label, revises.contains(&built.from)))
                })
                .collect::<Result<Vec<_>, String>>()?
                .into_iter()
                .filter(|(_, _, done)| !done)
                .map(|(built, label, _)| {
                    strategy::praxis(
                        &std::iter::once("revise".to_owned())
                            .chain(options.given.iter().cloned())
                            .chain([label.clone(), "--revises".to_owned(), built.from.clone()])
                            .collect::<Vec<_>>(),
                    )
                    .map(|lines| lines.join("\n"))
                })
                .collect::<Result<Vec<String>, String>>(),
            _ => Err(USAGE.to_owned()),
        }
    });
    match ran {
        Ok(lines) => {
            print!(
                "{}",
                lines
                    .iter()
                    .map(|line| format!("{line}\n"))
                    .collect::<String>()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("build-again: {e}");
            ExitCode::from(2)
        }
    }
}
