use crate::rules;
use crate::store::{Store, log};
use praxis_log::{Claim, Log};
use std::collections::BTreeMap;

pub fn verify<R>(
    store: &Store,
    sound: impl FnOnce(usize, usize) -> R,
    broken: impl FnOnce(String) -> R,
) -> R {
    let rows = store.read(|conn| Ok(log::rows(conn))).unwrap();
    let held = rules::held(&Log {
        actions: rows
            .actions
            .iter()
            .map_while(|(_, bytes)| {
                rules::formed(bytes, |action| vec![action], |_| Vec::new())
                    .into_iter()
                    .next()
            })
            .collect(),
        claims: rows
            .claims
            .iter()
            .map(|(_, id, bytes)| (id.clone(), Claim::from(bytes.as_slice())))
            .collect(),
        numbers: BTreeMap::new(),
    });
    let entering: BTreeMap<usize, (&String, &Claim)> = held
        .claims
        .iter()
        .map(|(id, (place, entry))| (*place, (id, entry)))
        .collect();
    let misnamed = rows.claims.iter().flat_map(|(_, id, bytes)| {
        rules::identified(id, bytes, Vec::new, |why| {
            vec![format!("the claim {id} breaks a rule: {why}")]
        })
    });
    let refused = rows
        .actions
        .iter()
        .enumerate()
        .flat_map(|(place, (id, bytes))| {
            let arrived: Vec<(&String, &Claim)> = match entering.get(&place) {
                Some(pair) => vec![*pair],
                None => Vec::new(),
            };
            let given: Vec<Claim> = arrived
                .iter()
                .map(|(_, entry)| Claim::clone(entry))
                .collect();
            let ruled: Vec<String> = [
                rules::identified(id, bytes, Vec::new, |why| vec![why]),
                rules::formed(
                    bytes,
                    |action| {
                        rules::admitted(
                            &held,
                            place,
                            &rules::Stated {
                                key: &action.key,
                                claim: &action.claim,
                                exit: action.exit,
                                from: &action.from,
                            },
                            &given,
                            |_| rules::verified(&action, Vec::new, |why| vec![why]),
                            |why| vec![why],
                            |why| vec![why],
                        )
                    },
                    |why| vec![why],
                ),
            ]
            .concat();
            arrived
                .iter()
                .flat_map(|(named, entry)| {
                    rules::shaped(&held, place, entry, Vec::new, |why| {
                        vec![format!("the claim {named} breaks a rule: {why}")]
                    })
                })
                .chain(
                    ruled
                        .into_iter()
                        .map(|why| format!("the action {id} breaks a rule: {why}")),
                )
                .take(1)
                .collect::<Vec<String>>()
        });
    let unnamed = rows
        .claims
        .iter()
        .filter(|(_, id, _)| match held.claims.get(id) {
            Some((place, _)) => *place == rows.actions.len(),
            None => false,
        })
        .map(|(_, id, _)| {
            format!(
                "the claim {id} breaks a rule: every claim of a store is named by an action, \
                 and no action names this claim"
            )
        });
    match misnamed.chain(refused).chain(unnamed).next() {
        Some(why) => broken(why),
        None => sound(rows.claims.len(), rows.actions.len()),
    }
}
