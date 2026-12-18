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
    let dir = std::env::temp_dir().join(format!("praxis-git-entails-{}", std::process::id()));
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|context| {
            let claim = match praxis_machines::context(&context) {
                Some(praxis_machines::Context::Premised {
                    premises,
                    conclusion,
                }) => Some((premises, conclusion)),
                Some(praxis_machines::Context::Stated(_)) | None => None,
            };
            let commits: Vec<(&Vec<u8>, &[u8])> = claim
                .iter()
                .flat_map(|(premises, _)| premises)
                .filter_map(|premise| praxis_machines::commit(premise).map(|body| (premise, body)))
                .collect();
            match (claim.as_ref(), commits.as_slice()) {
                (Some((premises, conclusion)), [(premise, commit)]) => {
                    let others: Vec<String> = premises
                        .iter()
                        .filter(|other| other != premise)
                        .map(|other| String::from_utf8_lossy(other).into_owned())
                        .collect();
                    let conclusion = conclusion
                        .as_ref()
                        .map(|conclusion| String::from_utf8_lossy(conclusion).into_owned());
                    let looked = others
                        .iter()
                        .chain(&conclusion)
                        .flat_map(|words| words.split('`').skip(1).step_by(2))
                        .filter(|span| span.starts_with('/'))
                        .map(|folder| held(folder, commit).map(|held| (folder, held)))
                        .collect::<std::io::Result<Vec<_>>>()?;
                    let premised: String = others
                        .iter()
                        .map(|other| format!("Premise: {other}\n"))
                        .collect();
                    match looked
                        .iter()
                        .find_map(|(folder, held)| held.as_ref().ok().map(|id| (folder, id)))
                    {
                        Some((folder, id)) => {
                            let named = format!(
                                "The current directory contains the files of commit {id} of the \
                                 repository at {folder}, and that commit is a premise of the \
                                 claim: read the files, and say whether the claim is proved of \
                                 that code."
                            );
                            let asked = conclusion.as_ref().map_or_else(
                                || {
                                    format!(
                                        "{} The claim is that its premises are not all true \
                                         together. {named} It is proved when the other premises \
                                         cannot all be true of that code, and not proved when they \
                                         can.\n\n{premised}",
                                        praxis_machines::ASKED
                                    )
                                },
                                |conclusion| {
                                    format!(
                                        "{} The claim is that its premises give its conclusion. \
                                         {named} Take every other premise as true. It is proved \
                                         when the conclusion is true of that code with the other \
                                         premises, and not proved when it is \
                                         not.\n\n{premised}Conclusion: {conclusion}\n",
                                        praxis_machines::ASKED
                                    )
                                },
                            );
                            praxis_machines::checkout(&dir, folder, id, |dir| {
                                praxis_machines::ask(
                                    "claude-haiku-5-5",
                                    "low",
                                    "Read,Grep,Glob",
                                    dir,
                                    &asked,
                                )
                            })
                        }
                        None => Ok((
                            if looked.is_empty() { 77 } else { 2 },
                            looked
                                .iter()
                                .filter_map(|(_, held)| held.as_ref().err().cloned())
                                .chain([PROVES.to_owned()])
                                .collect::<Vec<_>>()
                                .join("\n"),
                        )),
                    }
                }
                _ => Ok((77, PROVES.to_owned())),
            }
        })
        .unwrap_or_else(|e| (2, format!("git-entails: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
