use ssh_key::{HashAlg, PublicKey, SshSig};
use std::io::Read;
use std::process::ExitCode;

const PROVES: &str =
    "git-commit proves a claim whose statement is a commit, the bytes git hashes for it";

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
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => match std::env::current_exe() {
            Ok(exe) => match std::fs::read(exe) {
                Ok(itself) => match itself.rchunks_exact(64).next() {
                    Some(ending)
                        if ending.iter().all(|byte| {
                            byte.is_ascii_digit() || (b'a'..=b'f').contains(byte)
                        }) =>
                    {
                        praxis_machines::context(
                            &context,
                            |statement| {
                                praxis_machines::commit(
                                    statement,
                                    |body| {
                                        let key = format!("{}", String::from_utf8_lossy(ending));
                                        let signers = signers(body);
                                        if signers.contains(&key) {
                                            (0, format!("the key {key} signed the commit"))
                                        } else {
                                            (
                                                1,
                                                format!(
                                                    "the key {key} did not sign the commit; the keys whose SSH \
                                                     signatures on it are valid: {}",
                                                    if signers.is_empty() {
                                                        "none".to_owned()
                                                    } else {
                                                        signers.join(", ")
                                                    }
                                                ),
                                            )
                                        }
                                    },
                                    || (77, PROVES.to_owned()),
                                )
                            },
                            |_, _| (77, PROVES.to_owned()),
                            || (77, PROVES.to_owned()),
                        )
                    }
                    Some(_) | None => (
                        2,
                        "git-commit carries no key: its file ends with no key's id, 64 hex digits"
                            .to_owned(),
                    ),
                },
                Err(e) => (2, format!("git-commit: {e}")),
            },
            Err(e) => (2, format!("git-commit: {e}")),
        },
        Err(e) => (2, format!("git-commit: {e}")),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
