use serde::Deserialize;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub struct Context {
    pub statement: Vec<u8>,
    pub premises: Vec<Vec<u8>>,
    pub conclusion: Option<Vec<u8>>,
}

pub const ASKED: &str = "You judge one claim. Give your reasons, then your verdict. Accept only \
                         when you are sure, and reject when you cannot tell.";

const VERDICTS: [(&str, u8); 2] = [("accept", 0), ("reject", 1)];

#[derive(Deserialize)]
struct Reply {
    is_error: bool,
    duration_ms: u64,
    num_turns: u64,
    structured_output: Judged,
}

#[derive(Deserialize)]
struct Judged {
    reasons: String,
    verdict: String,
}

fn record(rest: &[u8]) -> Option<(&str, &[u8], &[u8])> {
    let line = rest.iter().position(|byte| *byte == b'\n')?;
    let (kind, length) = std::str::from_utf8(rest.get(..line)?)
        .ok()?
        .split_once(' ')?;
    let end = length.parse::<usize>().ok()?.checked_add(line + 1)?;
    rest.get(line + 1..end)
        .zip(rest.get(end..))
        .map(|(value, rest)| (kind, value, rest))
}

pub fn context(bytes: &[u8]) -> Option<Context> {
    let records: Vec<(&str, &[u8], &[u8])> =
        std::iter::successors(record(bytes), |(_, _, rest)| record(rest)).collect();
    let values = |named: &str| -> Vec<Vec<u8>> {
        records
            .iter()
            .filter(|(kind, _, _)| *kind == named)
            .map(|(_, value, _)| value.to_vec())
            .collect()
    };
    let premises = values("premise");
    let conclusions = values("conclusion");
    let shape = std::iter::once("statement")
        .chain(premises.iter().map(|_| "premise"))
        .chain(conclusions.iter().map(|_| "conclusion"));
    (records.last().is_some_and(|(_, _, rest)| rest.is_empty())
        && records.iter().map(|(kind, _, _)| *kind).eq(shape)
        && conclusions.len() < 2)
        .then(|| Context {
            statement: values("statement").concat(),
            premises,
            conclusion: conclusions.into_iter().next(),
        })
}

pub fn reached(statement: &[u8]) -> Option<(String, String, String)> {
    let text = std::str::from_utf8(statement).ok()?;
    let (named, commit) = text.rsplit_once(" has reached commit ")?;
    let (branch, repository) = named.split_once(" of ")?;
    ([40, 64].contains(&commit.len())
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && !branch.is_empty()
        && !branch.contains(char::is_whitespace)
        && !repository.is_empty())
    .then(|| (branch.to_owned(), repository.to_owned(), commit.to_owned()))
}

pub fn checkout(
    dir: &Path,
    repository: &str,
    commit: &str,
    then: impl FnOnce(&Path) -> std::io::Result<(u8, String)>,
) -> std::io::Result<(u8, String)> {
    std::fs::create_dir(dir)?;
    let judged =
        (|| -> std::io::Result<(u8, String)> {
            let mut archive = Command::new("git")
                .args(["-C", repository, "archive", "--format=tar", commit])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let unpacked =
                Command::new("tar")
                    .args(["-x", "-f", "-", "-C"])
                    .arg(dir)
                    .stdin(archive.stdout.take().ok_or_else(|| {
                        std::io::Error::other("git archive spawned without a pipe")
                    })?)
                    .status()?;
            let archived = archive.wait_with_output()?;
            if archived.status.success() && unpacked.success() {
                then(dir)
            } else {
                Ok((
                    2,
                    format!(
                        "{}git archive {commit}: {}; tar: {unpacked}",
                        String::from_utf8_lossy(&archived.stderr),
                        archived.status
                    ),
                ))
            }
        })();
    let removed = std::fs::remove_dir_all(dir);
    judged.and_then(|judged| removed.map(|()| judged))
}

pub fn premised(claim: &Context) -> Option<String> {
    let premises: String = claim
        .premises
        .iter()
        .map(|premise| format!("Premise: {}\n", String::from_utf8_lossy(premise)))
        .collect();
    (!claim.premises.is_empty()).then(|| {
        claim.conclusion.as_ref().map_or_else(
            || {
                format!(
                    "{ASKED} The claim is that its premises are not all true together. Accept \
                     when the premises cannot all hold, and reject when they can.\n\n{premises}"
                )
            },
            |conclusion| {
                format!(
                    "{ASKED} The claim is that its premises give its conclusion. Take every \
                     premise as true. Accept when the conclusion follows from the premises by \
                     themselves, adding no fact that no premise states, and reject when it does \
                     not.\n\n{premises}Conclusion: {}\n",
                    String::from_utf8_lossy(conclusion)
                )
            },
        )
    })
}

pub fn ask(
    model: &str,
    effort: &str,
    tools: &str,
    dir: &Path,
    asked: &str,
) -> std::io::Result<(u8, String)> {
    let schema = serde_json::json!({
        "type": "object",
        "properties": {
            "reasons": {"type": "string"},
            "verdict": {"enum": VERDICTS.map(|(word, _)| word)},
        },
        "required": ["reasons", "verdict"],
        "additionalProperties": false,
    });
    let mut claude = Command::new("claude")
        .current_dir(dir)
        .args(["-p", "--model", model, "--effort", effort])
        .args(["--system-prompt", "", "--tools", tools, "--restricted"])
        .args([
            "--safe-mode",
            "--setting-sources",
            "",
            "--strict-mcp-config",
        ])
        .args(["--no-session-persistence", "--output-format", "json"])
        .args(["--json-schema", &schema.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    claude
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("claude spawned without a stdin pipe"))?
        .write_all(asked.as_bytes())?;
    let ended = claude.wait_with_output()?;
    let reply = serde_json::from_slice::<Reply>(&ended.stdout);
    Ok(reply
        .as_ref()
        .ok()
        .filter(|reply| ended.status.success() && !reply.is_error)
        .and_then(|reply| {
            VERDICTS
                .iter()
                .find(|(word, _)| *word == reply.structured_output.verdict)
                .map(|(word, code)| {
                    (
                        *code,
                        format!(
                            "{}\n{word}\n{model} at {effort} effort: {} ms, turns {}",
                            reply.structured_output.reasons, reply.duration_ms, reply.num_turns
                        ),
                    )
                })
        })
        .unwrap_or_else(|| {
            (
                2,
                format!(
                    "{}\nno verdict: claude {}, {}",
                    String::from_utf8_lossy(&ended.stdout),
                    ended.status,
                    reply.as_ref().map_or_else(
                        |e| e.to_string(),
                        |reply| format!("is_error {}", reply.is_error)
                    )
                ),
            )
        }))
}

pub fn judge(
    context: &[u8],
    model: &str,
    effort: &str,
    question: impl FnOnce(&Context) -> Option<String>,
    judges: &str,
) -> std::io::Result<(u8, String)> {
    match self::context(context).as_ref().and_then(question) {
        Some(asked) => ask(model, effort, "", Path::new("."), &asked),
        None => Ok((2, judges.to_owned())),
    }
}
