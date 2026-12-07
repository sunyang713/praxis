use std::io::Read;
use std::process::{Command, ExitCode};

const JUDGES: &str = "git judges \"<branch> of <repository> has reached commit <hash>\", or a \
                      claim with premises that names one such claim";

fn main() -> ExitCode {
    let dir = std::env::temp_dir().join(format!("praxis-git-{}", std::process::id()));
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|context| match praxis_machines::context(&context) {
            Some(claim) if claim.premises.is_empty() && claim.conclusion.is_none() => {
                match praxis_machines::reached(&claim.statement) {
                    Some((branch, repository, commit)) => {
                        let tip = format!("refs/heads/{branch}");
                        let ended = Command::new("git")
                            .args(["-C", &repository, "merge-base", "--is-ancestor"])
                            .args([&commit, &tip])
                            .output()?;
                        Ok((
                            match ended.status.code() {
                                Some(0) => 0,
                                Some(1) => 1,
                                _ => 2,
                            },
                            format!(
                                "{}git merge-base --is-ancestor {commit} {tip}: {}",
                                String::from_utf8_lossy(&ended.stderr),
                                ended.status
                            ),
                        ))
                    }
                    None => Ok((2, JUDGES.to_owned())),
                }
            }
            Some(claim) => {
                let commits: Vec<_> = claim
                    .premises
                    .iter()
                    .filter_map(|premise| {
                        praxis_machines::reached(premise).map(|named| (premise, named))
                    })
                    .collect();
                match commits.as_slice() {
                    [(premise, (_, repository, commit))] => {
                        let others: String = claim
                            .premises
                            .iter()
                            .filter(|other| other != premise)
                            .map(|other| format!("Premise: {}\n", String::from_utf8_lossy(other)))
                            .collect();
                        let named = format!(
                            "The current directory holds the files of commit {commit} of \
                             {repository}, which the premise \"{}\" names: read them, and judge \
                             the claim of that code.",
                            String::from_utf8_lossy(premise)
                        );
                        let asked = claim.conclusion.as_ref().map_or_else(
                            || {
                                format!(
                                    "{} The claim is that its premises are not all true \
                                     together. {named} Accept when the other premises cannot \
                                     all hold of that code, and reject when they can.\n\n{others}",
                                    praxis_machines::ASKED
                                )
                            },
                            |conclusion| {
                                format!(
                                    "{} The claim is that its premises give its conclusion. \
                                     {named} Take every other premise as true. Accept when the \
                                     conclusion holds of that code with the other premises, and \
                                     reject when it does not.\n\n{others}Conclusion: {}\n",
                                    praxis_machines::ASKED,
                                    String::from_utf8_lossy(conclusion)
                                )
                            },
                        );
                        praxis_machines::checkout(&dir, repository, commit, |dir| {
                            praxis_machines::ask(
                                "claude-opus-5-5",
                                "max",
                                "Read,Grep,Glob",
                                dir,
                                &asked,
                            )
                        })
                    }
                    _ => Ok((2, JUDGES.to_owned())),
                }
            }
            None => Ok((2, JUDGES.to_owned())),
        })
        .unwrap_or_else(|e| (2, format!("git: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
