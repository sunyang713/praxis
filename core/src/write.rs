use crate::store::Store;
use crate::store::log::{self, Log};
use praxis_log::{self as entry, Action, Claim, Type};
use crate::{Error, Refusal, Result};
use ssh_key::encoding::Encode;
use ssh_key::{HashAlg, PublicKey, SshSig};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub struct Key<'a> {
    pub id: &'a str,
    pub signature: &'a dyn Fn(&[u8]) -> std::io::Result<Vec<u8>>,
}

fn sealed(by: &Key<'_>, predecessors: BTreeSet<String>, r#type: Type) -> Result<Action> {
    let refused = |why: String| {
        Error::Refused(Refusal::Signature {
            key: by.id.to_owned(),
            why,
        })
    };
    let lines = entry::lines(&predecessors, &r#type, by.id);
    let signature =
        SshSig::from_pem((by.signature)(lines.as_bytes())?).map_err(|e| refused(e.to_string()))?;
    let public = signature.public_key();
    (entry::hex(public.fingerprint(HashAlg::Sha256).as_bytes()) == by.id)
        .then_some(())
        .ok_or_else(|| refused("the signature is another key's".to_owned()))
        .and_then(|()| {
            PublicKey::from(public.clone())
                .verify("praxis", lines.as_bytes(), &signature)
                .map_err(|e| refused(e.to_string()))
        })?;
    let bytes = signature.encode_vec().map_err(|e| refused(e.to_string()))?;
    Ok(Action::new(
        predecessors,
        r#type,
        by.id.to_owned(),
        entry::hex(&bytes),
    ))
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
    match (
        entry.statement.is_empty(),
        entry.premises.is_empty(),
        &entry.conclusion,
    ) {
        (true, true, None) => Err(Refusal::NoStatement),
        (_, true, Some(_)) => Err(Refusal::ConclusionAlone),
        (false, false, _) => Err(Refusal::StatementBesidePremises),
        (false, true, None) if entry::encoded(&entry.statement).is_some() => {
            Err(Refusal::EncodedClaim)
        }
        (false, true, None) | (true, false, _) => entry
            .premises
            .iter()
            .chain(&entry.conclusion)
            .find(|named| {
                log.claims
                    .get(*named)
                    .is_some_and(|found| !found.premises.is_empty())
            })
            .map_or(Ok(()), |named| Err(Refusal::NotAStatement(named.clone()))),
    }
    .map_err(Error::Refused)
    .map(|()| entry)
}

pub fn claim(store: &mut Store, entry: &Claim, by: &Key<'_>) -> Result<String> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let entry = shaped(&log, entry)?;
        let id = entry.id();
        if log.claims.contains_key(&id) {
            Ok(id)
        } else {
            let action = sealed(
                by,
                log::last(&log.actions),
                Type::Claim { claim: id.clone() },
            )?;
            log::append(
                conn,
                std::slice::from_ref(&action),
                std::slice::from_ref(&entry),
            )?;
            Ok(id)
        }
    })
}

pub fn sign(
    store: &mut Store,
    claim: &str,
    machine: &str,
    exit: entry::Exit,
    by: &Key<'_>,
) -> Result<String> {
    store.write(|conn| {
        let log = log::read(conn)?;
        let claim = log::resolve(&log, claim)?;
        let machine = (machine.len() == 64
            && machine
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
        .then(|| machine.to_owned())
        .ok_or_else(|| Error::Refused(Refusal::NotAHash(machine.to_owned())))?;
        let signed = log.actions.iter().any(|action| {
            action.key == by.id
                && matches!(
                    &action.r#type,
                    Type::Sign { claim: on, machine: of, .. } if *on == claim && *of == machine
                )
        });
        let r#type = if signed {
            Err(Error::Refused(Refusal::Signed {
                key: by.id.to_owned(),
                machine,
                claim,
            }))
        } else {
            Ok(Type::Sign {
                claim,
                machine,
                exit,
            })
        }?;
        let action = sealed(by, log::last(&log.actions), r#type)?;
        log::append(conn, std::slice::from_ref(&action), &[])?;
        Ok(action.id)
    })
}
