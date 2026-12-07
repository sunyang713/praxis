use std::io::Read;
use std::process::{Command, ExitCode, Stdio};

const MARK: &[u8] = b"\ncommand: ";

const JUDGES: &str = "command judges a claim whose one premise is \"<branch> of <repository> \
                      has reached commit <hash>\" and which has a conclusion";

fn main() -> ExitCode {
    let dir = std::env::temp_dir().join(format!("praxis-command-{}", std::process::id()));
    let itself = std::env::current_exe().and_then(std::fs::read);
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|context| {
            let itself = itself?;
            let command = itself
                .windows(MARK.len())
                .rposition(|window| window == MARK)
                .and_then(|at| itself.get(at + MARK.len()..))
                .and_then(|rest| rest.strip_suffix(b"\n"))
                .filter(|line| !line.is_empty() && !line.contains(&b'\n'))
                .and_then(|line| std::str::from_utf8(line).ok());
            match (command, praxis_machines::context(&context)) {
                (Some(command), Some(claim)) => {
                    match (claim.premises.as_slice(), &claim.conclusion) {
                        ([premise], Some(_)) => match praxis_machines::reached(premise) {
                            Some((_, repository, commit)) => {
                                praxis_machines::checkout(&dir, &repository, &commit, |dir| {
                                    let ran = Command::new("sh")
                                        .args(["-c", command])
                                        .current_dir(dir)
                                        .stdin(Stdio::null())
                                        .stdout(std::io::stderr())
                                        .status()?;
                                    Ok((
                                        if ran.success() { 0 } else { 1 },
                                        format!("sh -c {command:?} at {commit}: {ran}"),
                                    ))
                                })
                            }
                            None => Ok((2, JUDGES.to_owned())),
                        },
                        _ => Ok((2, JUDGES.to_owned())),
                    }
                }
                (None, _) => Ok((
                    2,
                    "command holds no command: its file ends with no line \
                     \"command: <command>\""
                        .to_owned(),
                )),
                (Some(_), None) => Ok((2, JUDGES.to_owned())),
            }
        })
        .unwrap_or_else(|e| (2, format!("command: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
