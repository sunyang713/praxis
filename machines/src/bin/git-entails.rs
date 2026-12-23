use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};

const PROVES: &str = "git-entails proves a claim with premises of which exactly one is a commit, and \
                      whose other premises or conclusion name, as an absolute path between \
                      backticks, the folder of a repository that contains the commit";

fn held(folder: &str, commit: &[u8]) -> std::io::Result<Result<String, String>> {
    let mut hashing = Command::new("git")
        .args(["-C", folder, "hash-object", "-t", "commit", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(praxis_machines::failed("git hash-object"))?;
    hashing
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("git hash-object spawned without a stdin pipe"))?
        .write_all(commit)?;
    let hashed = hashing.wait_with_output()?;
    let id = String::from_utf8_lossy(&hashed.stdout).trim().to_owned();
    let found = Command::new("git")
        .args(["-C", folder, "cat-file", "-e", &format!("{id}^{{commit}}")])
        .output()
        .map_err(praxis_machines::failed("git cat-file"))?;
    Ok(if hashed.status.success() && found.status.success() {
        Ok(id)
    } else {
        Err(format!(
            "no such commit in {folder}: {}{}",
            String::from_utf8_lossy(&hashed.stderr),
            String::from_utf8_lossy(&found.stderr)
        ))
    })
}

fn main() -> ExitCode {
    let failed = |why: String| (2, format!("git-entails: {why}"));
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => praxis_machines::context(
            &context,
            |_| (77, PROVES.to_owned()),
            |premises, conclusion| match premises
                .iter()
                .filter_map(|premise| {
                    praxis_machines::commit(premise, |body| Some((premise, body)), || None)
                })
                .collect::<Vec<(&Vec<u8>, &[u8])>>()
                .as_slice()
            {
                [(premise, commit)] => {
                    let others: Vec<&Vec<u8>> =
                        premises.iter().filter(|other| other != premise).collect();
                    match others
                        .iter()
                        .copied()
                        .chain(conclusion)
                        .flat_map(|words| words.split(|byte| *byte == b'`').skip(1).step_by(2))
                        .filter(|span| span.starts_with(b"/"))
                        .map(|span| {
                            let folder = format!("{}", String::from_utf8_lossy(span));
                            match held(&folder, commit) {
                                Ok(held) => Ok((folder, held)),
                                Err(e) => Err(e),
                            }
                        })
                        .collect::<std::io::Result<Vec<_>>>()
                    {
                        Ok(looked) => match looked.iter().find_map(|(folder, held)| match held {
                            Ok(id) => Some((folder, id)),
                            Err(_) => None,
                        }) {
                            Some((folder, id)) => {
                                let named = format!(
                                    "The current directory contains the files of commit {id} of the \
                                     repository at {folder}, and that commit is a premise of the \
                                     claim: read the files, and say whether the claim is proved of \
                                     that code."
                                );
                                let premised: String = others
                                    .iter()
                                    .map(|other| {
                                        format!("Premise: {}\n", String::from_utf8_lossy(other))
                                    })
                                    .collect();
                                let dir = std::env::temp_dir()
                                    .join(format!("praxis-git-entails-{}", std::process::id()));
                                match std::fs::create_dir(&dir) {
                                    Ok(()) => {
                                        let ran = match std::io::pipe() {
                                            Ok((reader, writer)) => match (|| {
                                                Command::new("git")
                                                    .arg("-C")
                                                    .arg(folder)
                                                    .args(["archive", "--format=tar"])
                                                    .arg(id)
                                                    .stdout(writer)
                                                    .stderr(Stdio::piped())
                                                    .spawn()
                                            })() {
                                                Ok(archive) => match Command::new("tar")
                                                    .args(["-x", "-f", "-", "-C"])
                                                    .arg(&dir)
                                                    .stdin(reader)
                                                    .status()
                                                {
                                                    Ok(unpacked) => match archive.wait_with_output() {
                                                        Ok(archived) => {
                                                            if archived.status.success()
                                                                && unpacked.success()
                                                            {
                                                                praxis_machines::ask(
                                                                    &|dir, args| match Command::new("claude")
                                                                        .current_dir(dir)
                                                                        .args(args)
                                                                        .stdin(Stdio::piped())
                                                                        .stdout(Stdio::piped())
                                                                        .spawn()
                                                                    {
                                                                        Ok(claude) => (vec![claude], String::new()),
                                                                        Err(e) => (Vec::new(), e.to_string()),
                                                                    },
                                                                    "claude-haiku-5-5",
                                                                    "low",
                                                                    "Read,Grep,Glob",
                                                                    &dir,
                                                                    &match conclusion {
                                                                        [] => format!(
                                                                            "{} The claim is that its premises are not all true \
                                                                             together. {named} It is proved when the other premises \
                                                                             cannot all be true of that code, and not proved when they \
                                                                             can.\n\n{premised}",
                                                                            praxis_machines::ASKED
                                                                        ),
                                                                        [conclusion, ..] => format!(
                                                                            "{} The claim is that its premises give its conclusion. \
                                                                             {named} Take every other premise as true. It is proved \
                                                                             when the conclusion is true of that code with the other \
                                                                             premises, and not proved when it is \
                                                                             not.\n\n{premised}Conclusion: {}\n",
                                                                            praxis_machines::ASKED,
                                                                            String::from_utf8_lossy(conclusion)
                                                                        ),
                                                                    },
                                                                    |code, trace| Ok((code, trace)),
                                                                    Err,
                                                                )
                                                            } else {
                                                                Ok((
                                                                    2,
                                                                    format!(
                                                                        "{}git archive {id}: {}; tar: {unpacked}",
                                                                        String::from_utf8_lossy(&archived.stderr),
                                                                        archived.status
                                                                    ),
                                                                ))
                                                            }
                                                        }
                                                        Err(e) => Err(e.to_string()),
                                                    },
                                                    Err(e) => Err(format!("tar: {e}")),
                                                },
                                                Err(e) => Err(format!("git archive: {e}")),
                                            },
                                            Err(e) => Err(format!("git archive: {e}")),
                                        };
                                        match (ran, std::fs::remove_dir_all(&dir)) {
                                            (Err(why), Ok(()) | Err(_)) => failed(why),
                                            (Ok(_), Err(e)) => failed(e.to_string()),
                                            (Ok(ran), Ok(())) => ran,
                                        }
                                    }
                                    Err(e) => failed(e.to_string()),
                                }
                            }
                            None => (
                                match looked.as_slice() {
                                    [] => 77,
                                    [_, ..] => 2,
                                },
                                looked
                                    .iter()
                                    .filter_map(|(_, held)| match held {
                                        Ok(_) => None,
                                        Err(why) => Some(why.clone()),
                                    })
                                    .chain([PROVES.to_owned()])
                                    .collect::<Vec<_>>()
                                    .join("\n"),
                            ),
                        },
                        Err(e) => failed(e.to_string()),
                    }
                }
                _ => (77, PROVES.to_owned()),
            },
            || (77, PROVES.to_owned()),
        ),
        Err(e) => failed(e.to_string()),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
