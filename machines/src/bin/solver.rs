use serde::Deserialize;
use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

#[derive(Deserialize)]
struct Translation {
    declarations: String,
    assertions: Vec<String>,
}

fn main() -> ExitCode {
    let failed = |why: String| (2, format!("solver: {why}"));
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => praxis_machines::context(
            &context,
            |_| (77, "solver proves a claim with premises".to_owned()),
            |premises, conclusion| {
                let statements: Vec<String> = premises
                    .iter()
                    .chain(conclusion)
                    .map(|text| format!("{}", String::from_utf8_lossy(text)))
                    .collect();
                praxis_machines::answer(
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
                    |output, spent| match serde_json::from_value::<Translation>(output) {
                        Ok(translation) => match translation.assertions.len() == statements.len() {
                        true => {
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
                        match praxis_z3::Z3::new() {
                        Ok(z3) => match z3.eval(&script) {
                        Ok(said) => {
                        let bytes = Vec::from(said.clone());
                        let spaced: Vec<u8> =
                            std::iter::successors(Some((Vec::new(), bytes.as_slice())), |(_, rest)| {
                                match *rest {
                                    [] => None,
                                    [0x09 | 0x0b..=0x0d | 0x20, rest @ ..]
                                    | [0xc2, 0x85 | 0xa0, rest @ ..]
                                    | [0xe1, 0x9a, 0x80, rest @ ..]
                                    | [0xe2, 0x80, 0x80..=0x8a | 0xa8 | 0xa9 | 0xaf, rest @ ..]
                                    | [0xe2, 0x81, 0x9f, rest @ ..]
                                    | [0xe3, 0x80, 0x80, rest @ ..] => Some((vec![b' '], rest)),
                                    [byte, rest @ ..] => Some((vec![*byte], rest)),
                                }
                            })
                            .flat_map(|(bytes, _)| bytes)
                            .collect();
                        let lines: Vec<&[u8]> = spaced
                            .split(|byte| *byte == b'\n')
                            .map(<[u8]>::trim_ascii)
                            .collect();
                        let (code, word, core): (u8, &str, String) = match lines.iter().position(|line| {
                            [
                                b"sat".as_slice(),
                                b"unsat".as_slice(),
                                b"unknown".as_slice(),
                                b"timeout".as_slice(),
                            ]
                            .contains(line)
                        }) {
                            Some(at) => match (
                                lines.iter().take(at).any(|line| line.starts_with(b"(error")),
                                lines.split_at(at).1,
                            ) {
                                (false, [b"unsat", after @ ..]) => (
                                    0,
                                    "proved",
                                    after
                                        .iter()
                                        .take(1)
                                        .flat_map(|core| {
                                            std::iter::successors(Some(*core), |core| match *core {
                                                [b'(' | b')', rest @ ..] | [rest @ .., b'(' | b')'] => {
                                                    Some(rest)
                                                }
                                                _ => None,
                                            })
                                            .last()
                                            .unwrap()
                                            .split(|byte| *byte == b' ')
                                            .flat_map(|name| match name {
                                                [b's', digits @ ..] => match std::str::from_utf8(digits) {
                                                    Ok(digits) => match digits.parse::<usize>() {
                                                        Ok(number) => match statements
                                                            .get(number.wrapping_sub(1))
                                                        {
                                                            Some(statement) => {
                                                                vec![match number <= premises.len() {
                                                                    true => format!(
                                                                        "premise {number}: {statement}\n"
                                                                    ),
                                                                    false => format!(
                                                                        "the conclusion, denied: {statement}\n"
                                                                    ),
                                                                }]
                                                            }
                                                            None => Vec::new(),
                                                        },
                                                        Err(_) => Vec::new(),
                                                    },
                                                    Err(_) => Vec::new(),
                                                },
                                                _ => Vec::new(),
                                            })
                                            .collect::<Vec<String>>()
                                        })
                                        .collect(),
                                ),
                                (false, [b"sat", ..]) => (1, "not proved", String::new()),
                                (false, [b"unknown", ..]) => (
                                    1,
                                    "not proved: z3 answered unknown, no certain answer",
                                    String::new(),
                                ),
                                (false, [b"timeout", ..]) => (
                                    1,
                                    "not proved: z3 timed out after 30 seconds, no certain answer",
                                    String::new(),
                                ),
                                _ => (2, "no answer", String::new()),
                            },
                            None => (2, "no answer", String::new()),
                        };
                        (
                            code,
                            format!(
                                "{word}\n{}{spent}\n{}, seed {}, limit {} s:\n{script}z3 said:\n{said}",
                                match core.is_empty() {
                                    true => String::new(),
                                    false => format!("cannot all be true together:\n{core}"),
                                },
                                praxis_z3::version(),
                                praxis_z3::SEED,
                                praxis_z3::SECONDS
                            ),
                        )
                        }
                        Err(e) => failed(e),
                        },
                        Err(e) => failed(e),
                        }
                        }
                        false => (
                            2,
                            format!(
                                "the translation gives {} assertions for {} statements",
                                translation.assertions.len(),
                                statements.len()
                            ),
                        ),
                        },
                        Err(e) => (2, format!("structured_output: {e}")),
                    },
                    |trace| (2, trace),
                    failed,
                )
            },
            || (77, "solver proves a claim with premises".to_owned()),
        ),
        Err(e) => failed(e.to_string()),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
