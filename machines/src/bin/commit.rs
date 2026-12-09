use ssh_key::{HashAlg, PublicKey, SshSig};
use std::io::Read;
use std::process::ExitCode;

fn body(statement: &[u8]) -> Option<&[u8]> {
    let rest = statement.strip_prefix(b"commit ")?;
    let end = rest.iter().position(|byte| *byte == 0)?;
    let body = rest.get(end + 1..)?;
    (rest.get(..end)? == body.len().to_string().as_bytes()).then_some(body)
}

fn signers(body: &[u8]) -> Vec<String> {
    let (headers, message) = body.split_at(
        body.windows(2)
            .position(|pair| pair == b"\n\n")
            .map_or(body.len(), |at| at + 1),
    );
    let lines: Vec<&[u8]> = headers.split_inclusive(|byte| *byte == b'\n').collect();
    let payload: Vec<u8> = lines
        .iter()
        .enumerate()
        .filter(|(at, _)| {
            !lines
                .iter()
                .take(at + 1)
                .rfind(|line| !line.starts_with(b" "))
                .is_some_and(|line| line.starts_with(b"gpgsig"))
        })
        .flat_map(|(_, line)| line.iter().copied())
        .chain(message.iter().copied())
        .collect();
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with(b"gpgsig"))
        .filter_map(|(at, line)| {
            let armored: Vec<u8> = line
                .iter()
                .skip_while(|byte| **byte != b' ')
                .skip(1)
                .copied()
                .chain(
                    lines
                        .iter()
                        .skip(at + 1)
                        .take_while(|more| more.starts_with(b" "))
                        .flat_map(|more| more.iter().skip(1).copied()),
                )
                .collect();
            let signature = SshSig::from_pem(&armored).ok()?;
            let public = signature.public_key();
            PublicKey::from(public.clone())
                .verify("git", &payload, &signature)
                .ok()?;
            Some(
                public
                    .fingerprint(HashAlg::Sha256)
                    .as_bytes()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect(),
            )
        })
        .collect()
}

fn main() -> ExitCode {
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|context| {
            let itself = std::fs::read(std::env::current_exe()?)?;
            let key = itself
                .len()
                .checked_sub(64)
                .and_then(|at| itself.get(at..))
                .filter(|key| {
                    key.iter()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(byte))
                })
                .map(|key| String::from_utf8_lossy(key).into_owned());
            let claim = praxis_machines::context(&context)
                .filter(|claim| claim.premises.is_empty() && claim.conclusion.is_none());
            Ok(
                match (key, claim.as_ref().and_then(|claim| body(&claim.statement))) {
                    (None, _) => (
                        2,
                        "commit carries no key: its file ends with no key's id, 64 hex digits"
                            .to_owned(),
                    ),
                    (Some(_), None) => (
                        2,
                        "commit judges a claim whose statement is a commit, the bytes git hashes \
                         for it"
                            .to_owned(),
                    ),
                    (Some(key), Some(body)) => {
                        let signers = signers(body);
                        if signers.contains(&key) {
                            (0, format!("the key {key} signed the commit"))
                        } else {
                            (
                                1,
                                format!(
                                    "the key {key} did not sign the commit; the keys whose SSH \
                                     signatures on it hold: {}",
                                    if signers.is_empty() {
                                        "none".to_owned()
                                    } else {
                                        signers.join(", ")
                                    }
                                ),
                            )
                        }
                    }
                },
            )
        })
        .unwrap_or_else(|e| (2, format!("commit: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
