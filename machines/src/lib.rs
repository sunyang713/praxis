pub mod smt;

use serde::Deserialize;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

pub enum Context {
    Stated(Vec<u8>),
    Premised {
        premises: Vec<Vec<u8>>,
        conclusion: Option<Vec<u8>>,
    },
}

pub const ASKED: &str = "You are asked whether one claim is proved. Give your reasons, then say \
                         whether the claim is proved: true only when you are sure, and false when \
                         it is not or when you cannot tell.";

#[derive(Deserialize)]
struct Reply {
    is_error: bool,
    duration_ms: u64,
    num_turns: u64,
    structured_output: serde_json::Value,
}

#[derive(Deserialize)]
struct Answer {
    reasons: String,
    proved: bool,
}

fn record(rest: &[u8]) -> Option<(&str, &[u8], &[u8])> {
    let line = rest.iter().position(|byte| *byte == b'\n')?;
    let (head, length) = std::str::from_utf8(rest.get(..line)?)
        .ok()?
        .split_once(' ')?;
    let end = length.parse::<usize>().ok()?.checked_add(line + 1)?;
    rest.get(line + 1..end)
        .zip(rest.get(end..))
        .map(|(value, rest)| (head, value, rest))
}

pub fn context(bytes: &[u8]) -> Option<Context> {
    let records: Vec<(&str, &[u8], &[u8])> =
        std::iter::successors(record(bytes), |(_, _, rest)| record(rest)).collect();
    let premises: Vec<Vec<u8>> = records
        .iter()
        .take_while(|(head, _, _)| *head == "premise")
        .map(|(_, value, _)| value.to_vec())
        .collect();
    records
        .last()
        .filter(|(_, _, rest)| rest.is_empty())
        .and_then(
            |_| match (records.as_slice(), records.get(premises.len()..)) {
                ([("statement", statement, _)], _) => Some(Context::Stated(statement.to_vec())),
                (_, Some([])) if !premises.is_empty() => Some(Context::Premised {
                    premises,
                    conclusion: None,
                }),
                (_, Some([("conclusion", conclusion, _)])) if !premises.is_empty() => {
                    Some(Context::Premised {
                        premises,
                        conclusion: Some(conclusion.to_vec()),
                    })
                }
                _ => None,
            },
        )
}

pub fn commit(statement: &[u8]) -> Option<&[u8]> {
    let rest = statement.strip_prefix(b"commit ")?;
    let end = rest.iter().position(|byte| *byte == 0)?;
    let body = rest.get(end + 1..)?;
    (rest.get(..end)? == body.len().to_string().as_bytes()).then_some(body)
}

pub fn failed(program: &str) -> impl FnOnce(std::io::Error) -> std::io::Error + '_ {
    move |e| std::io::Error::other(format!("{program}: {e}"))
}

pub fn checkout(
    dir: &Path,
    repository: &str,
    commit: &str,
    then: impl FnOnce(&Path) -> std::io::Result<(u8, String)>,
) -> std::io::Result<(u8, String)> {
    std::fs::create_dir(dir)?;
    let ran = (|| -> std::io::Result<(u8, String)> {
        let mut archive = Command::new("git")
            .args(["-C", repository, "archive", "--format=tar", commit])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(failed("git archive"))?;
        let unpacked = Command::new("tar")
            .args(["-x", "-f", "-", "-C"])
            .arg(dir)
            .stdin(archive.stdout.take().ok_or_else(|| {
                std::io::Error::other("git archive spawned without a stdout pipe")
            })?)
            .status()
            .map_err(failed("tar"))?;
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
    ran.and_then(|ran| removed.map(|()| ran))
}

pub fn premised(claim: &Context) -> Option<String> {
    let Context::Premised {
        premises,
        conclusion,
    } = claim
    else {
        return None;
    };
    let premises: String = premises
        .iter()
        .map(|premise| format!("Premise: {}\n", String::from_utf8_lossy(premise)))
        .collect();
    Some(conclusion.as_ref().map_or_else(
        || {
            format!(
                "{ASKED} The claim is that its premises are not all true together. It is \
                 proved when the premises cannot all be true, and not proved when they can. A \
                 premise that states a rule for a kind of case, such as what happens when a \
                 deploy fails or what every rollback needs, applies to cases of that kind that \
                 occur: rules that no case of a kind they govern could satisfy together \
                 cannot all be true, though no premise says that such a case occurs. A rule \
                 stated without a word such as every, all, each, always, or never gives way \
                 to an exception, and only a rule is an exception: a premise that states a \
                 rule for the cases of another rule's kind that meet a condition the other \
                 rule does not name governs those cases, and the two rules do not conflict. \
                 A rule stated with such a word gives way to none. Each rule applies to each \
                 case of its kind that no exception governs, so a premise that states a \
                 case that a rule does not allow conflicts with the rule. Use no fact that no premise states, such as that a case of one kind is a \
                 case of another.\n\n{premises}"
            )
        },
        |conclusion| {
            format!(
                "{ASKED} The claim is that its premises give its conclusion. Take every \
                 premise as true. It is proved when the conclusion follows from the premises \
                 by themselves, adding no fact that no premise states, and not proved when \
                 it does not. A conclusion that a premise states follows from it, even where \
                 other premises conflict with that premise.\n\n{premises}Conclusion: {}\n",
                String::from_utf8_lossy(conclusion)
            )
        },
    ))
}

pub fn answer(
    model: &str,
    effort: &str,
    tools: &str,
    dir: &Path,
    asked: &str,
    schema: &serde_json::Value,
) -> std::io::Result<Result<(serde_json::Value, String), String>> {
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
        .spawn()
        .map_err(failed("claude"))?;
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
        .map(|reply| {
            (
                reply.structured_output.clone(),
                format!(
                    "{model} at {effort} effort: {} ms, turns {}",
                    reply.duration_ms, reply.num_turns
                ),
            )
        })
        .ok_or_else(|| {
            format!(
                "{}\nno answer: claude {}, {}",
                String::from_utf8_lossy(&ended.stdout),
                ended.status,
                reply.as_ref().map_or_else(
                    |e| e.to_string(),
                    |reply| format!("is_error {}", reply.is_error)
                )
            )
        }))
}

pub fn ask(
    model: &str,
    effort: &str,
    tools: &str,
    dir: &Path,
    asked: &str,
) -> std::io::Result<(u8, String)> {
    answer(
        model,
        effort,
        tools,
        dir,
        asked,
        &serde_json::json!({
            "type": "object",
            "properties": {
                "reasons": {"type": "string"},
                "proved": {"type": "boolean"},
            },
            "required": ["reasons", "proved"],
            "additionalProperties": false,
        }),
    )
    .map(|answered| {
        answered
            .and_then(|(output, spent)| {
                serde_json::from_value::<Answer>(output)
                    .map(|answer| {
                        let (code, word) = match answer.proved {
                            true => (0, "proved"),
                            false => (1, "not proved"),
                        };
                        (code, format!("{}\n{word}\n{spent}", answer.reasons))
                    })
                    .map_err(|e| format!("structured_output: {e}"))
            })
            .unwrap_or_else(|trace| (2, trace))
    })
}

pub fn prove(
    context: &[u8],
    model: &str,
    effort: &str,
    question: impl FnOnce(&Context) -> Option<String>,
    proves: &str,
) -> std::io::Result<(u8, String)> {
    match self::context(context).as_ref().and_then(question) {
        Some(asked) => ask(model, effort, "", Path::new("."), &asked),
        None => Ok((77, proves.to_owned())),
    }
}
