use crate::store::Store;
use crate::store::log::{self, Log};
use praxis_log::{self as entry, Action, Claim, Exit};
use crate::{Error, Refusal, Result};
use fips205::slh_dsa_sha2_128s::PublicKey;
use fips205::traits::{SerDes, Verifier};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Key<'a> {
    pub id: &'a str,
    pub signature: &'a dyn Fn(&[u8]) -> Vec<u8>,
}

fn sealed(by: &Key<'_>, from: BTreeSet<String>, claim: String, exit: Exit) -> Result<Action> {
    let stated = entry::stated(by.id, &claim, exit, &from);
    let signature = (by.signature)(&stated);
    let valid = match (
        <[u8; 32]>::try_from(entry::unhex(by.id)),
        <[u8; 7856]>::try_from(signature.clone()),
    ) {
        (Ok(key), Ok(signed)) => match PublicKey::try_from_bytes(&key) {
            Ok(public) => public.verify(&stated, &signed, &[]),
            Err(_) => false,
        },
        (Ok(_) | Err(_), Ok(_) | Err(_)) => false,
    };
    if valid {
        Ok(Action::new(by.id.to_owned(), claim, exit, from, signature))
    } else {
        Err(Error::Refused(Refusal::Signature {
            key: by.id.to_owned(),
        }))
    }
}

fn shaped(log: &Log, entry: &Claim) -> Result<Claim> {
    let entry = Claim {
        statement: entry.statement.clone(),
        premises: entry
            .premises
            .iter()
            .map(|premise| log::resolve(log, premise))
            .collect::<Result<_>>()?,
        conclusion: entry
            .conclusion
            .as_deref()
            .map(|conclusion| log::resolve(log, conclusion))
            .transpose()?,
    };
    let refusals: Vec<Refusal> = match (
        entry.statement.is_empty(),
        entry.premises.is_empty(),
        &entry.conclusion,
    ) {
        (true, true, None) => vec![Refusal::NoStatement],
        (_, true, Some(_)) => vec![Refusal::ConclusionAlone],
        (false, true, None) if entry::encoded(&entry.statement, |_| true, || false) => {
            vec![Refusal::EncodedClaim]
        }
        (false, true, None) | (true, false, _) => entry
            .premises
            .iter()
            .chain(&entry.conclusion)
            .filter(|named| match log.claims.get(*named) {
                Some(found) => !found.premises.is_empty(),
                None => false,
            })
            .take(1)
            .map(|named| Refusal::NotAStatement(named.clone()))
            .collect(),
        (false, false, _) => vec![Refusal::StatementBesidePremises],
    };
    match refusals.into_iter().next() {
        Some(why) => Err(Error::Refused(why)),
        None => Ok(entry),
    }
}

pub fn claim(store: &mut Store, entry: &Claim, by: &Key<'_>) -> Result<String> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let entry = shaped(&log, entry)?;
        let id = entry.id();
        let pair = BTreeSet::from([(by.id.to_owned(), id.clone())]);
        let signed: Vec<Exit> = log
            .actions
            .iter()
            .filter(|action| pair.contains(&(action.key.clone(), action.claim.clone())))
            .map(|action| action.exit)
            .collect();
        match signed.as_slice() {
            [] => {
                let action = sealed(by, log::last(&log.actions), id.clone(), Exit::Proved)?;
                log::append(
                    conn,
                    std::slice::from_ref(&action),
                    std::slice::from_ref(&entry),
                )?;
                Ok(id)
            }
            [Exit::Proved, ..] => Ok(id),
            [Exit::NotProved | Exit::Declined, ..] => Err(Error::Refused(Refusal::Signed {
                key: by.id.to_owned(),
                claim: id,
            })),
        }
    })
}

pub fn sign(store: &mut Store, claim: &str, exit: Exit, by: &Key<'_>) -> Result<String> {
    let named = BTreeSet::from([claim.to_owned()]);
    let given: Vec<Claim> = store
        .given
        .iter()
        .filter(|entry| named.contains(&entry.id()))
        .cloned()
        .collect();
    store.write(|conn| match log::read(conn) {
        Ok(log) => {
            let (entries, refused) = given.iter().fold(
                (Vec::new(), Vec::new()),
                |(entries, refused): (Vec<Claim>, Vec<_>), entry| match shaped(&log, entry) {
                    Ok(entry) => (entries.into_iter().chain([entry]).collect(), refused),
                    Err(e) => (entries, refused.into_iter().chain([e]).collect()),
                },
            );
            let known = entry::Log {
                claims: log
                    .claims
                    .clone()
                    .into_iter()
                    .chain(entries.iter().map(|entry| (entry.id(), entry.clone())))
                    .collect(),
                ..log
            };
            match (refused.into_iter().next(), log::resolve(&known, claim)) {
                (None, Ok(claim)) => {
                    let pair = BTreeSet::from([(by.id.to_owned(), claim.clone())]);
                    let fresh = !known
                        .actions
                        .iter()
                        .any(|action| pair.contains(&(action.key.clone(), action.claim.clone())));
                    if fresh {
                        match sealed(by, log::last(&known.actions), claim, exit) {
                            Ok(action) => match log::append(
                                conn,
                                std::slice::from_ref(&action),
                                &entries,
                            ) {
                                Ok(()) => Ok(action.id),
                                Err(e) => Err(e),
                            },
                            Err(e) => Err(e),
                        }
                    } else {
                        Err(Error::Refused(Refusal::Signed {
                            key: by.id.to_owned(),
                            claim,
                        }))
                    }
                }
                (Some(e), _) | (None, Err(e)) => Err(e),
            }
        }
        Err(e) => Err(e),
    })
}
