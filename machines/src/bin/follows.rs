use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};

const MODEL: &str = "opus";

const PROMPT: &str = "You judge one claim: that its premises give its conclusion. Take every \
                      premise as true. Judge only whether the conclusion follows from the \
                      premises by themselves, adding no fact that no premise states. Reply with \
                      your reasons, then a last line that is exactly `accept` when the conclusion \
                      follows and exactly `reject` when it does not.";

fn record(rest: &[u8]) -> Option<((String, String), &[u8])> {
    let line = rest.iter().position(|byte| *byte == b'\n')?;
    let (kind, length) = std::str::from_utf8(rest.get(..line)?)
        .ok()?
        .split_once(' ')?;
    let end = line + 1 + length.parse::<usize>().ok()?;
    (rest.get(end) == Some(&b'\n'))
        .then(|| rest.get(line + 1..end).zip(rest.get(end + 1..)))
        .flatten()
        .map(|(value, rest)| {
            (
                (kind.to_owned(), String::from_utf8_lossy(value).into_owned()),
                rest,
            )
        })
}

fn main() -> ExitCode {
    let judged = (|| -> std::io::Result<u8> {
        let mut context = Vec::new();
        std::io::stdin().read_to_end(&mut context)?;
        let records: Vec<((String, String), &[u8])> =
            std::iter::successors(record(&context), |(_, rest)| record(rest)).collect();
        let whole = records.last().is_some_and(|(_, rest)| rest.is_empty());
        let stated = |named: &str| -> Vec<&String> {
            records
                .iter()
                .filter(|((kind, _), _)| kind == named)
                .map(|((_, value), _)| value)
                .collect()
        };
        let premises = stated("premise");
        match (whole, premises.is_empty(), stated("conclusion").first()) {
            (true, false, Some(conclusion)) => {
                let asked = format!(
                    "{PROMPT}\n\n{}Conclusion: {conclusion}\n",
                    premises
                        .iter()
                        .map(|premise| format!("Premise: {premise}\n"))
                        .collect::<String>()
                );
                let mut model = Command::new("claude")
                    .args(["-p", "--model", MODEL, "--tools", "", "--safe-mode"])
                    .args(["--setting-sources", "", "--strict-mcp-config"])
                    .arg("--no-session-persistence")
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()?;
                model
                    .stdin
                    .take()
                    .ok_or_else(|| std::io::Error::other("claude spawned without a stdin pipe"))?
                    .write_all(asked.as_bytes())?;
                let ended = model.wait_with_output()?;
                let said = String::from_utf8_lossy(&ended.stdout);
                eprint!("{said}");
                Ok(
                    match (
                        ended.status.success(),
                        said.lines().rev().find(|line| !line.trim().is_empty()),
                    ) {
                        (true, Some(last)) if last.trim() == "accept" => 0,
                        (true, Some(last)) if last.trim() == "reject" => 1,
                        _ => 2,
                    },
                )
            }
            _ => {
                eprintln!("follows judges a claim with premises and a conclusion");
                Ok(2)
            }
        }
    })();
    match judged {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("follows: {e}");
            ExitCode::from(2)
        }
    }
}
