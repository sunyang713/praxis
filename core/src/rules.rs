//! The rules of a store, which SPEC states under "Claims" and "The store".
//! Each function takes what is offered and what the store already contains,
//! and applies `accept`, or applies `refuse` to the reason.

use fips205::slh_dsa_sha2_128s::PublicKey;
use fips205::traits::{SerDes, Verifier};
use praxis_log::{Action, Claim, Exit, Log, encoded, hash, stated, unhex};
use std::collections::{BTreeMap, BTreeSet};

/// What a store contains. A place is an action's position in the log, and the
/// store before a place is the store with the actions of the lower places.
pub(crate) struct Held {
    /// Each claim by its id, with the place of the first action that names it.
    pub claims: BTreeMap<String, (usize, Claim)>,
    /// The place of each action by its id.
    pub actions: BTreeMap<String, usize>,
    /// The place and the exit of the first action of each key on each claim.
    pub signed: BTreeMap<(String, String), (usize, Exit)>,
}

/// The four fields of an action that its signature covers.
pub(crate) struct Stated<'a> {
    pub key: &'a str,
    pub claim: &'a str,
    pub exit: Exit,
    pub from: &'a BTreeSet<String>,
}

pub(crate) fn held(log: &Log) -> Held {
    let named: BTreeMap<&String, usize> = log
        .actions
        .iter()
        .enumerate()
        .rev()
        .map(|(place, action)| (&action.claim, place))
        .collect();
    Held {
        claims: log
            .claims
            .iter()
            .map(|(id, entry)| {
                let place = match named.get(id) {
                    Some(place) => *place,
                    None => log.actions.len(),
                };
                (id.clone(), (place, entry.clone()))
            })
            .collect(),
        actions: log
            .actions
            .iter()
            .enumerate()
            .rev()
            .map(|(place, action)| (action.id.clone(), place))
            .collect(),
        signed: log
            .actions
            .iter()
            .enumerate()
            .rev()
            .map(|(place, action)| {
                (
                    (action.key.clone(), action.claim.clone()),
                    (place, action.exit),
                )
            })
            .collect(),
    }
}

/// The id of a claim and the id of an action are the SHA-256 of the encoding.
pub(crate) fn identified<R>(
    id: &str,
    bytes: &[u8],
    accept: impl FnOnce() -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let computed = hash(bytes);
    if [computed.clone()].contains(&id.to_owned()) {
        accept()
    } else {
        refuse(format!(
            "an id is the SHA-256 of the encoding under it, and this encoding's is {computed}"
        ))
    }
}

/// A statement is nonempty and is no encoding of a claim with premises, a
/// claim with a conclusion has premises, and each premise and each conclusion
/// is a statement that the store before `before` contains.
pub(crate) fn shaped<R>(
    held: &Held,
    before: usize,
    entry: &Claim,
    accept: impl FnOnce() -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let lacking = |named: &String| -> Vec<String> {
        match held.claims.get(named) {
            Some((place, found)) if *place < before && found.premises.is_empty() => Vec::new(),
            Some((place, _)) if *place < before => vec![format!(
                "{named} is a claim with premises: each premise and each conclusion is a \
                 statement"
            )],
            Some(_) | None => vec![format!(
                "{named} is not in the store: each premise and each conclusion is a statement \
                 in the store"
            )],
        }
    };
    let refusals: Vec<String> = match (
        entry.statement.is_empty(),
        entry.premises.is_empty(),
        &entry.conclusion,
    ) {
        (true, true, None) => {
            vec!["empty statement: a claim with no premises has a statement".to_owned()]
        }
        (_, true, Some(_)) => {
            vec!["a conclusion with no premises: a claim with a conclusion has premises".to_owned()]
        }
        (false, true, None) => encoded(
            &entry.statement,
            |_| {
                vec![
                    "a statement that is the encoding of a claim with premises is that claim: \
                     write it with its premises"
                        .to_owned(),
                ]
            },
            Vec::new,
        ),
        (true, false, _) => entry
            .premises
            .iter()
            .chain(&entry.conclusion)
            .flat_map(lacking)
            .take(1)
            .collect(),
        (false, false, _) => vec![
            "a statement beside premises: a claim with premises has an empty statement".to_owned(),
        ],
    };
    match refusals.into_iter().next() {
        Some(why) => refuse(why),
        None => accept(),
    }
}

/// An action is the bytes of its five fields: 7,921 bytes and 32 more for each
/// action that its from lists, an exit byte of exit 0, 1, or 77, and a from in
/// ascending order.
pub(crate) fn formed<R>(
    bytes: &[u8],
    accept: impl FnOnce(Action) -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let exit: Vec<u8> = bytes.iter().skip(64).take(1).copied().collect();
    match (
        bytes.len() >= 7921 && (bytes.len() - 7921).is_multiple_of(32),
        exit.as_slice(),
        Action::try_from(bytes),
    ) {
        (true, [0x00 | 0x01 | 0x4d], Ok(action)) => accept(action),
        (true, [0x00 | 0x01 | 0x4d], Err(_)) => refuse(
            "a from that does not list its ids in ascending order: each id of a from is \
             greater than the id before it"
                .to_owned(),
        ),
        (true, _, _) => refuse(format!(
            "the exit byte {}: a sign names exit 0, 1, or 77 with the byte 0x00, 0x01, or 0x4d",
            exit.iter()
                .map(|byte| format!("{byte:#04x}"))
                .collect::<String>()
        )),
        (false, _, _) => refuse(format!(
            "an action of {} bytes: an action has 7,921 bytes and 32 more for each action that \
             its from lists",
            bytes.len()
        )),
    }
}

/// Whether what an action states, with the claims that the write gives, may
/// enter the store before `before`: the claim that it names is in the store,
/// or the write gives it and it is shaped; the log has each action that its
/// from lists; and its key has signed no exit on its claim. Signing exit 0
/// again on a claim is writing a claim that the same key has written, which
/// adds no action: `already` takes the reason for a caller that refuses it.
/// `accept` takes the given claims that enter the store with the action.
pub(crate) fn admitted<'a, R>(
    held: &Held,
    before: usize,
    stated: &Stated<'_>,
    given: &'a [Claim],
    accept: impl FnOnce(Vec<&'a Claim>) -> R,
    already: impl FnOnce(String) -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let offered: Vec<&Claim> = given
        .iter()
        .filter(|entry| [entry.id()].contains(&stated.claim.to_owned()))
        .take(1)
        .collect();
    let unshaped: Vec<String> = offered
        .iter()
        .flat_map(|entry| shaped(held, before, entry, Vec::new, |why| vec![why]))
        .collect();
    let contained = match held.claims.get(stated.claim) {
        Some((place, _)) => *place < before,
        None => false,
    };
    let unnamed: Vec<String> = if contained || !offered.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "the sign names the claim {}, which is not in the store and which the write does \
             not give",
            stated.claim
        )]
    };
    let unlisted: Vec<String> = stated
        .from
        .iter()
        .filter(|id| match held.actions.get(*id) {
            Some(place) => *place >= before,
            None => true,
        })
        .map(|id| {
            format!(
                "the from lists the action {id}, which is not in the log: an action lists \
                 actions that the log already has"
            )
        })
        .collect();
    let signed: Vec<Exit> = match held
        .signed
        .get(&(stated.key.to_owned(), stated.claim.to_owned()))
    {
        Some((place, exit)) if *place < before => vec![*exit],
        Some(_) | None => Vec::new(),
    };
    let said = format!(
        "the key {} has already signed an exit on the claim {}",
        stated.key, stated.claim
    );
    match (
        [unshaped, unnamed, unlisted].concat().into_iter().next(),
        signed.as_slice(),
        stated.exit,
    ) {
        (Some(why), _, _) => refuse(why),
        (None, [], _) => accept(if contained { Vec::new() } else { offered }),
        (None, [Exit::Proved, ..], Exit::Proved) => already(said),
        (None, [_, ..], _) => refuse(said),
    }
}

/// An action's signature verifies under its key over the bytes before the
/// signature.
pub(crate) fn verified<R>(
    action: &Action,
    accept: impl FnOnce() -> R,
    refuse: impl FnOnce(String) -> R,
) -> R {
    let signed = stated(&action.key, &action.claim, action.exit, &action.from);
    let valid = match (
        <[u8; 32]>::try_from(unhex(&action.key)),
        <[u8; 7856]>::try_from(action.signature.clone()),
    ) {
        (Ok(key), Ok(signature)) => match PublicKey::try_from_bytes(&key) {
            Ok(public) => public.verify(&signed, &signature, &[]),
            Err(_) => false,
        },
        (Ok(_) | Err(_), Ok(_) | Err(_)) => false,
    };
    if valid {
        accept()
    } else {
        refuse(format!(
            "the signature is not valid under the key {}: sign the action's bytes before the \
             signature with the private key of that key",
            action.key
        ))
    }
}
