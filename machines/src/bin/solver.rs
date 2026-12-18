use serde::Deserialize;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

#[derive(Deserialize)]
struct Translation {
    declarations: String,
    assertions: Vec<String>,
}

fn main() -> ExitCode {
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|bytes| match praxis_machines::context(&bytes) {
            Some(praxis_machines::Context::Premised {
                premises,
                conclusion,
            }) => {
                let statements: Vec<String> = premises
                    .iter()
                    .chain(&conclusion)
                    .map(|statement| String::from_utf8_lossy(statement).into_owned())
                    .collect();
                let translated = praxis_machines::answer(
                    "claude-haiku-5-5",
                    "low",
                    "",
                    Path::new("."),
                    &format!(
                        "Translate each numbered statement into SMT-LIB 2 for the solver z3, so \
                         that the solver can decide whether the statements can all be true \
                         together. Use one symbol for one concept across every statement, and \
                         declare every sort, function, and constant the statements use. A \
                         statement that states a rule for a kind of case, such as what happens \
                         when a deploy fails or what every rollback needs, applies to cases of \
                         that kind that occur: translate it as the rule together with the existence \
                         of a case of that kind, in the one term for that statement. Assert no \
                         fact that no statement states, such as that a case of one kind is a \
                         case of another. Give \
                         `declarations`, the SMT-LIB lines that declare them, and `assertions`, \
                         one SMT-LIB term of sort Bool for each statement, in the statements' \
                         order.\n\n{}",
                        statements
                            .iter()
                            .enumerate()
                            .map(|(at, statement)| format!("{}. {statement}\n", at + 1))
                            .collect::<String>()
                    ),
                    &serde_json::json!({
                        "type": "object",
                        "properties": {
                            "declarations": {"type": "string"},
                            "assertions": {"type": "array", "items": {"type": "string"}},
                        },
                        "required": ["declarations", "assertions"],
                        "additionalProperties": false,
                    }),
                )?
                .and_then(|(output, spent)| {
                    serde_json::from_value::<Translation>(output)
                        .map_err(|e| format!("structured_output: {e}"))
                        .and_then(|translation| {
                            let given = translation.assertions.len();
                            (given == statements.len())
                                .then_some((translation, spent))
                                .ok_or_else(|| {
                                    format!(
                                        "the translation gives {given} assertions for {} \
                                         statements",
                                        statements.len()
                                    )
                                })
                        })
                });
                match translated {
                    Err(trace) => Ok((2, trace)),
                    Ok((translation, spent)) => {
                        let script = format!(
                            "(set-option :produce-unsat-cores true)\n\
                             (set-option :smt.core.minimize true)\n{}\n{}(check-sat)\n\
                             (get-unsat-core)\n",
                            translation.declarations,
                            translation
                                .assertions
                                .iter()
                                .enumerate()
                                .map(|(at, assertion)| {
                                    match (at < premises.len(), at + 1) {
                                        (true, named) => {
                                            format!("(assert (! {assertion} :named s{named}))\n")
                                        }
                                        (false, named) => format!(
                                            "(assert (! (not {assertion}) :named s{named}))\n"
                                        ),
                                    }
                                })
                                .collect::<String>()
                        );
                        let mut z3 = Command::new("z3")
                            .args(["-in", "-T:30"])
                            .stdin(Stdio::piped())
                            .stdout(Stdio::piped())
                            .stderr(Stdio::piped())
                            .spawn()
                            .map_err(praxis_machines::failed("z3"))?;
                        z3.stdin
                            .take()
                            .ok_or_else(|| std::io::Error::other("z3 spawned without a stdin pipe"))?
                            .write_all(script.as_bytes())?;
                        let ended = z3.wait_with_output()?;
                        let said = String::from_utf8_lossy(&ended.stdout).into_owned();
                        let lines: Vec<&str> = said.lines().map(str::trim).collect();
                        let at = lines
                            .iter()
                            .position(|line| ["sat", "unsat", "unknown", "timeout"].contains(line));
                        let erred = lines
                            .iter()
                            .take(at.unwrap_or(lines.len()))
                            .any(|line| line.starts_with("(error"));
                        let (code, word) = match (erred, at.and_then(|at| lines.get(at))) {
                            (false, Some(&"unsat")) => (0, "proved"),
                            (false, Some(&"sat")) => (1, "not proved"),
                            (false, Some(&"unknown")) => {
                                (1, "not proved: z3 answered unknown, no certain answer")
                            }
                            (false, Some(&"timeout")) => (
                                1,
                                "not proved: z3 timed out after 30 seconds, no certain answer",
                            ),
                            _ => (2, "no answer"),
                        };
                        let core: String = at
                            .filter(|_| code == 0)
                            .and_then(|at| lines.get(at + 1))
                            .map(|core| {
                                core.trim_matches(|c| c == '(' || c == ')')
                                    .split_whitespace()
                                    .filter_map(|name| {
                                        name.strip_prefix('s')
                                            .and_then(|number| number.parse::<usize>().ok())
                                            .and_then(|number| {
                                                statements.get(number - 1).map(|statement| {
                                                    match number <= premises.len() {
                                                        true => {
                                                            format!("premise {number}: {statement}\n")
                                                        }
                                                        false => {
                                                            format!("the conclusion, denied: {statement}\n")
                                                        }
                                                    }
                                                })
                                            })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        Ok((
                            code,
                            format!(
                                "{word}\n{}{spent}\nz3, {}:\n{script}z3 said:\n{said}{}",
                                match core.is_empty() {
                                    true => String::new(),
                                    false => format!("cannot all be true together:\n{core}"),
                                },
                                ended.status,
                                String::from_utf8_lossy(&ended.stderr)
                            ),
                        ))
                    }
                }
            }
            Some(praxis_machines::Context::Stated(_)) | None => {
                Ok((77, "solver proves a claim with premises".to_owned()))
            }
        })
        .unwrap_or_else(|e| (2, format!("solver: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
