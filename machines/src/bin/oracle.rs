use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};

const MODEL: &str = "claude-opus-5-5";

const EFFORT: &str = "low";

const TOOLS: &str = "Read,Grep,Glob";

const PROMPT: &str = "You judge one claim. Look with your tools at the files you can read, and \
                      take nothing on trust that you can check there. Reply with your reasons, \
                      then a last line that is exactly `accept` or exactly `reject`. When you \
                      cannot tell, end with neither word.";

const STATED: &str = "Accept when what the claim states is so, and reject when it is not.";

const GIVES: &str = "The claim is that its premises give its conclusion. Take every premise as \
                     true. Accept when the conclusion follows from the premises by themselves, \
                     and reject when it does not.";

const NOT: &str = "The claim is that its premises are not all true together. Accept when the \
                   premises cannot all hold, and reject when they can.";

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
        let premises = stated("premise")
            .iter()
            .map(|premise| format!("Premise: {premise}\n"))
            .collect::<String>();
        let asked = match (
            whole,
            stated("statement").first().filter(|text| !text.is_empty()),
            premises.is_empty(),
            stated("conclusion").first(),
        ) {
            (true, Some(statement), true, None) => {
                Some(format!("{PROMPT} {STATED}\n\nClaim: {statement}\n"))
            }
            (true, None, false, Some(conclusion)) => Some(format!(
                "{PROMPT} {GIVES}\n\n{premises}Conclusion: {conclusion}\n"
            )),
            (true, None, false, None) => Some(format!("{PROMPT} {NOT}\n\n{premises}")),
            _ => None,
        };
        match asked {
            Some(asked) => {
                let mut model = Command::new("claude")
                    .args(["-p", "--model", MODEL, "--effort", EFFORT])
                    .args(["--system-prompt", "", "--tools", TOOLS, "--safe-mode"])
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
            None => {
                eprintln!("oracle judges a statement, premises with a conclusion, or a NOT");
                Ok(2)
            }
        }
    })();
    match judged {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("oracle: {e}");
            ExitCode::from(2)
        }
    }
}
