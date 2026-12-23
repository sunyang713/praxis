pub mod smt;

use serde::Deserialize;
use std::io::Write;
use std::path::Path;
use std::process::Child;

type Spawns<'a> = &'a dyn Fn(&Path, &[&str]) -> (Vec<Child>, String);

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

fn record<'a, R>(
    rest: &'a [u8],
    found: impl FnOnce(&'a [u8], &'a [u8], &'a [u8]) -> R,
    none: impl FnOnce() -> R,
) -> R {
    match rest.iter().position(|byte| *byte == b'\n') {
        Some(line) => match rest
            .split_at(line)
            .0
            .splitn(2, |byte| *byte == b' ')
            .collect::<Vec<&[u8]>>()
            .as_slice()
        {
            [head, length] => match std::str::from_utf8(length) {
                Ok(digits) => match digits.parse::<usize>() {
                    Ok(length) => match rest.split_at(line + 1).1.split_at_checked(length) {
                        Some((value, rest)) => found(*head, value, rest),
                        None => none(),
                    },
                    Err(_) => none(),
                },
                Err(_) => none(),
            },
            _ => none(),
        },
        None => none(),
    }
}

pub fn context<R>(
    bytes: &[u8],
    stated: impl FnOnce(&[u8]) -> R,
    premised: impl FnOnce(&[Vec<u8>], &[Vec<u8>]) -> R,
    other: impl FnOnce() -> R,
) -> R {
    let records: Vec<(&[u8], &[u8], &[u8])> = std::iter::successors(
        record(bytes, |head, value, rest| Some((head, value, rest)), || None),
        |(_, _, rest)| record(*rest, |head, value, rest| Some((head, value, rest)), || None),
    )
    .collect();
    let premises: Vec<Vec<u8>> = records
        .iter()
        .take_while(|(head, _, _)| *head == b"premise")
        .map(|(_, value, _)| value.to_vec())
        .collect();
    match (
        records.as_slice(),
        records.split_at(premises.len()).1,
        premises.as_slice(),
    ) {
        ([], _, _) | ([.., (_, _, [_, ..])], _, _) => other(),
        ([(b"statement", statement, _)], _, _) => stated(statement),
        (_, [], [_, ..]) => premised(&premises, &[]),
        (_, [(b"conclusion", conclusion, _)], [_, ..]) => {
            premised(&premises, &[conclusion.to_vec()])
        }
        _ => other(),
    }
}

pub fn commit<'a, R>(
    statement: &'a [u8],
    found: impl FnOnce(&'a [u8]) -> R,
    other: impl FnOnce() -> R,
) -> R {
    match statement.strip_prefix(b"commit ") {
        Some(rest) => match rest
            .splitn(2, |byte| *byte == 0)
            .collect::<Vec<&[u8]>>()
            .as_slice()
        {
            [length, body] if length.to_vec() == Vec::from(body.len().to_string()) => found(*body),
            _ => other(),
        },
        None => other(),
    }
}

pub fn failed(program: &str) -> impl FnOnce(std::io::Error) -> std::io::Error + '_ {
    move |e| std::io::Error::other(format!("{program}: {e}"))
}

pub fn premised(premises: &[Vec<u8>], conclusion: &[Vec<u8>]) -> String {
    let premises: String = premises
        .iter()
        .map(|premise| format!("Premise: {}\n", String::from_utf8_lossy(premise)))
        .collect();
    match conclusion {
        [] => {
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
        }
        [conclusion, ..] => {
            format!(
                "{ASKED} The claim is that its premises give its conclusion. Take every \
                 premise as true. It is proved when the conclusion follows from the premises \
                 by themselves, adding no fact that no premise states, and not proved when \
                 it does not. A conclusion that a premise states follows from it, even where \
                 other premises conflict with that premise.\n\n{premises}Conclusion: {}\n",
                String::from_utf8_lossy(conclusion)
            )
        }
    }
}

pub fn answer<R>(
    spawn: Spawns<'_>,
    model: &str,
    effort: &str,
    tools: &str,
    dir: &Path,
    question: &str,
    schema: &serde_json::Value,
    answered: impl FnOnce(serde_json::Value, String) -> R,
    unanswered: impl FnOnce(String) -> R,
    failed: impl FnOnce(String) -> R,
) -> R {
    let (spawned, why) = spawn(
        dir,
        &[
            "-p",
            "--model",
            model,
            "--effort",
            effort,
            "--system-prompt",
            "",
            "--tools",
            tools,
            "--restricted",
            "--safe-mode",
            "--setting-sources",
            "",
            "--strict-mcp-config",
            "--no-session-persistence",
            "--output-format",
            "json",
            "--json-schema",
            &*schema.to_string(),
        ],
    );
    match spawned.into_iter().next() {
        Some(claude) => match &claude.stdin {
            Some(sink) => match write!(&*sink, "{question}") {
                Ok(()) => match claude.wait_with_output() {
                    Ok(ended) => match serde_json::from_slice::<Reply>(&ended.stdout) {
                        Ok(reply) => match (ended.status.success(), reply.is_error) {
                            (true, false) => answered(
                                reply.structured_output,
                                format!(
                                    "{model} at {effort} effort: {} ms, turns {}",
                                    reply.duration_ms, reply.num_turns
                                ),
                            ),
                            (_, _) => unanswered(format!(
                                "{}\nno answer: claude {}, is_error {}",
                                String::from_utf8_lossy(&ended.stdout),
                                ended.status,
                                reply.is_error
                            )),
                        },
                        Err(e) => unanswered(format!(
                            "{}\nno answer: claude {}, {e}",
                            String::from_utf8_lossy(&ended.stdout),
                            ended.status
                        )),
                    },
                    Err(e) => failed(e.to_string()),
                },
                Err(e) => failed(e.to_string()),
            },
            None => failed("claude spawned without a stdin pipe".to_owned()),
        },
        None => failed(format!("claude: {why}")),
    }
}

pub fn ask<R>(
    spawn: Spawns<'_>,
    model: &str,
    effort: &str,
    tools: &str,
    dir: &Path,
    asked: &str,
    ended: impl Fn(u8, String) -> R,
    failed: impl FnOnce(String) -> R,
) -> R {
    answer(
        spawn,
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
        |output, spent| match serde_json::from_value::<Answer>(output) {
            Ok(answer) => {
                let (code, word) = match answer.proved {
                    true => (0, "proved"),
                    false => (1, "not proved"),
                };
                ended(code, format!("{}\n{word}\n{spent}", answer.reasons))
            }
            Err(e) => ended(1, format!("structured_output: {e}")),
        },
        |trace| ended(1, trace),
        failed,
    )
}
