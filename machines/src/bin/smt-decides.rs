use praxis_machines::smt::{self, Disagreement, Statement};
use praxis_z3::{Answer, Z3};
use std::io::Read;
use std::process::ExitCode;

const PROVES: &str = "smt-decides proves a claim with premises whose statements are SMT-LIB";

enum Ended {
    Refused(String),
    Failed(String),
}

fn decided(premises: &[Vec<u8>], conclusion: Option<&[u8]>) -> Result<(u8, String), Ended> {
    let labeled: Vec<(String, &[u8])> = premises
        .iter()
        .enumerate()
        .map(|(at, premise)| (format!("premise {}", at + 1), premise.as_slice()))
        .chain(conclusion.map(|conclusion| ("the conclusion".to_owned(), conclusion)))
        .collect();
    let named = |at: usize| {
        labeled
            .get(at)
            .map_or("a statement", |(label, _)| label.as_str())
    };
    let statements = labeled
        .iter()
        .map(|(label, bytes)| {
            smt::statement(bytes).map_err(|e| {
                Ended::Refused(format!("{label} is not SMT-LIB that smt-decides reads: {e}"))
            })
        })
        .collect::<Result<Vec<Statement>, Ended>>()?;
    smt::disagreement(&statements).map_or(
        Ok(()),
        |Disagreement {
             statements: [first, second],
             declarations: [earlier, later],
         }| {
            Err(Ended::Refused(format!(
                "{} and {} declare {} differently: {earlier} and {later}",
                named(first),
                named(second),
                earlier.key().1
            )))
        },
    )?;
    let z3 = Z3::new().map_err(Ended::Failed)?;
    let formulas = labeled
        .iter()
        .map(|(label, bytes)| {
            std::str::from_utf8(bytes)
                .map_err(|e| e.to_string())
                .and_then(|text| z3.read(text))
                .map_err(|e| Ended::Refused(format!("{label} is not SMT-LIB that z3 reads: {e}")))
        })
        .collect::<Result<Vec<_>, Ended>>()?;
    let (given, denied) = formulas.split_at(premises.len());
    let limits = format!(
        "{}, seed {}, limit {} s",
        praxis_z3::version(),
        praxis_z3::SEED,
        praxis_z3::SECONDS
    );
    z3.decide(given, denied.first().copied())
        .map_err(Ended::Failed)
        .map(|answer| match answer {
            Answer::Unsatisfiable(core) => (
                0,
                format!(
                    "proved\ncannot all be true together:\n{}{limits}",
                    core.iter()
                        .filter_map(|at| {
                            labeled.get(*at).map(|(label, bytes)| {
                                format!(
                                    "{}: {}\n",
                                    match *at < premises.len() {
                                        true => label.as_str(),
                                        false => "the conclusion, denied",
                                    },
                                    String::from_utf8_lossy(bytes).trim_end()
                                )
                            })
                        })
                        .collect::<String>()
                ),
            ),
            Answer::Satisfiable => (
                1,
                format!(
                    "not proved: z3 satisfies {} together\n{limits}",
                    match conclusion {
                        Some(_) => "the premises and the denied conclusion",
                        None => "the premises",
                    }
                ),
            ),
            Answer::Unknown(reason) => (
                1,
                format!("not proved: z3 answered unknown ({reason}), no certain answer\n{limits}"),
            ),
        })
}

fn main() -> ExitCode {
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => praxis_machines::context(
            &context,
            |_| (77, PROVES.to_owned()),
            |premises, conclusion| match decided(
                premises,
                match conclusion {
                    [conclusion, ..] => Some(conclusion.as_slice()),
                    [] => None,
                },
            ) {
                Ok(ended) => ended,
                Err(Ended::Refused(why)) => (77, why),
                Err(Ended::Failed(why)) => (2, format!("smt-decides: {why}")),
            },
            || (77, PROVES.to_owned()),
        ),
        Err(e) => (2, format!("smt-decides: {e}")),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
