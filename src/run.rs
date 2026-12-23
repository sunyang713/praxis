use crate::choices::{Assigned, Disk, Trusted, abbrev, by, label, read, told};
use crate::work::End;
use praxis_core::{Store, Term, View, coded, context, exit, last, query, sign};
use std::collections::BTreeSet;
use std::fs::File;
use std::ops::ControlFlow;
use std::path::Path;
use std::time::Duration;

pub(crate) type Lease<'a> = &'a dyn Fn(&Path, &str) -> (Vec<File>, String);

type Skipped = BTreeSet<(String, String)>;

pub(crate) fn worked<R>(
    store: Store,
    choices: &dyn Fn() -> (Vec<Trusted>, String),
    named: &str,
    queries: &[Term],
    machines: &[Assigned],
    terminal: &[File],
    disk: Disk<'_>,
    lease: Lease<'_>,
    emit: &dyn Fn(&str, &str) -> Vec<String>,
    done: impl FnOnce(usize) -> R,
    failed: impl FnOnce(String) -> R,
) -> R {
    match [store]
        .iter_mut()
        .map(|store| {
            std::iter::repeat(()).try_fold(
                Skipped::new(),
                |skipped: Skipped, ()| -> ControlFlow<Result<usize, String>, Skipped> {
                    let chosen = choices();
                    match (chosen.0.as_slice(), last(store)) {
                        ([trusted, ..], Ok(at)) => match read(store, &at, trusted) {
                            Ok(seen) => {
                                let viewed = View {
                                    claims: seen
                                        .claims
                                        .clone()
                                        .into_iter()
                                        .chain(
                                            store
                                                .given
                                                .iter()
                                                .map(|entry| (entry.id(), entry.clone())),
                                        )
                                        .collect(),
                                    order: seen
                                        .order
                                        .iter()
                                        .cloned()
                                        .chain(
                                            store
                                                .given
                                                .iter()
                                                .map(praxis_core::Claim::id)
                                                .filter(|id| !seen.claims.contains_key(id)),
                                        )
                                        .collect(),
                                    ..seen
                                };
                                match queries
                                    .iter()
                                    .map(|term| query(&viewed, term))
                                    .collect::<Result<Vec<Vec<String>>, _>>()
                                {
                                    Ok(found) => match praxis_core::owed(
                                        &viewed,
                                        &match (queries, viewed.sets.get("needed")) {
                                            ([], Some(needed)) => needed.clone(),
                                            ([], None) => BTreeSet::new(),
                                            ([_, ..], _) => found.into_iter().flatten().collect(),
                                        },
                                        &machines
                                            .iter()
                                            .map(|of| of.key.clone())
                                            .collect::<Vec<String>>(),
                                    )
                                    .into_iter()
                                    .find(|run| !skipped.contains(run))
                                    {
                                        Some((claim, key)) => match (
                                            machines
                                                .iter()
                                                .find(|of| [of.key.clone()].contains(&key)),
                                            context(&viewed, &claim),
                                        ) {
                                            (Some(machine), Some(stated)) => {
                                                let file =
                                                    store.dir.join("machines").join(&machine.hash);
                                                let leased = lease(
                                                    &store.dir.join("lease"),
                                                    &format!("{claim}-{}", machine.key),
                                                );
                                                match (leased.0.as_slice(), last(store)) {
                                                    ([held, ..], Ok(now)) => match match praxis_core::view(
                                                        store,
                                                        &now,
                                                        &BTreeSet::new(),
                                                        &BTreeSet::new(),
                                                        &BTreeSet::new(),
                                                    )
                                                    .unwrap()
                                                    .actions
                                                    .iter()
                                                    .any(|action| {
                                                        [(claim.clone(), machine.key.clone())].contains(&(
                                                            action.claim.clone(),
                                                            action.key.clone(),
                                                        ))
                                                    }) {
                                                        false => {
                                                            let program = disk(&file);
                                                            match program.0.as_slice() {
                                                                [bytes] => match [praxis_core::hash(bytes)]
                                                                    .contains(&machine.hash)
                                                                {
                                                                    true => match crate::work::run(
                                                                        &file,
                                                                        stated,
                                                                        Duration::from_secs(90 * 60),
                                                                        terminal.first(),
                                                                        held,
                                                                    ) {
                                                                        Ok(ran) => match match ran.end {
                                                                            End::Exit(code) => {
                                                                                coded(code, |byte| vec![byte], Vec::new)
                                                                            }
                                                                            End::Signal(_) | End::Timeout => Vec::new(),
                                                                        }
                                                                        .as_slice()
                                                                        {
                                                                            [byte] => match by(&machine.me, |by| {
                                                                                sign(store, &claim, *byte, by)
                                                                            }) {
                                                                                Ok(_) => {
                                                                                    let said = exit(
                                                                                        *byte,
                                                                                        || "proved",
                                                                                        || "not proved",
                                                                                        || "declined, exit 77: the machine does not check a claim of this form",
                                                                                    );
                                                                                    Ok((
                                                                                        match (
                                                                                            viewed.keys.contains(&key),
                                                                                            viewed.limits.iter().any(|(of, _)| {
                                                                                                [of.clone()].contains(&key)
                                                                                            }),
                                                                                        ) {
                                                                                            (true, false) => said.to_owned(),
                                                                                            (true, true) => format!(
                                                                                                "{said}, and the sign does not count in the named view {named}, which limits the machine's key to actions that the log had before this sign"
                                                                                            ),
                                                                                            (false, _) => format!(
                                                                                                "{said}, and the sign does not count in the named view {named}, which does not trust the machine's key"
                                                                                            ),
                                                                                        },
                                                                                        ran.trace,
                                                                                    ))
                                                                                }
                                                                                Err(e) => Err(e.to_string()),
                                                                            },
                                                                            _ => Ok((format!("no sign, {}", ran.end), ran.trace)),
                                                                        },
                                                                        Err(e) => Err(e.to_string()),
                                                                    },
                                                                    false => Err(format!(
                                                                        "{}: the file's bytes are not the program {}, so praxis runs nothing. Remove the file, and add the program with `praxis view machine <program>`",
                                                                        file.display(),
                                                                        machine.hash
                                                                    )),
                                                                },
                                                                _ => Err(program.1.clone()),
                                                            }
                                                        }
                                                        true => Ok((
                                                            "no sign: the machine's key has already signed an exit on it"
                                                                .to_owned(),
                                                            Vec::new(),
                                                        )),
                                                    } {
                                                        Ok((said, trace)) => match told(
                                                            Box::new(|line: &str, traced: &str| {
                                                                match emit(line, traced).into_iter().next() {
                                                                    Some(why) => Err(std::io::Error::other(why)),
                                                                    None => Ok(()),
                                                                }
                                                            })
                                                            .as_mut(),
                                                            &format!(
                                                                "{} {}",
                                                                label(&viewed, &claim),
                                                                abbrev(&key)
                                                            ),
                                                            &said,
                                                            &trace,
                                                        ) {
                                                            Ok(()) => ControlFlow::Continue(
                                                                skipped
                                                                    .into_iter()
                                                                    .chain([(claim, key)])
                                                                    .collect(),
                                                            ),
                                                            Err(e) => ControlFlow::Break(Err(e.to_string())),
                                                        },
                                                        Err(why) => ControlFlow::Break(Err(why)),
                                                    },
                                                    ([], _) => ControlFlow::Break(Err(leased.1.clone())),
                                                    ([_, ..], Err(e)) => {
                                                        ControlFlow::Break(Err(e.to_string()))
                                                    }
                                                }
                                            }
                                            (None, _) => ControlFlow::Break(Err(format!(
                                                "no program of the machine {key}"
                                            ))),
                                            (Some(_), None) => {
                                                ControlFlow::Break(Err(format!("no claim {claim}")))
                                            }
                                        },
                                        None => ControlFlow::Break(Ok(skipped.len())),
                                    },
                                    Err(e) => ControlFlow::Break(Err(e.to_string())),
                                }
                            }
                            Err(e) => ControlFlow::Break(Err(e.to_string())),
                        },
                        ([], _) => ControlFlow::Break(Err(chosen.1.clone())),
                        ([_, ..], Err(e)) => ControlFlow::Break(Err(e.to_string())),
                    }
                },
            )
        })
        .next()
        .unwrap()
    {
        ControlFlow::Break(Ok(count)) => done(count),
        ControlFlow::Continue(skipped) => done(skipped.len()),
        ControlFlow::Break(Err(why)) => failed(why),
    }
}
