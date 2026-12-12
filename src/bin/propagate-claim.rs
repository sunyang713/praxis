use praxis::strategy::{self, Shape};
use std::collections::BTreeSet;
use std::process::ExitCode;

const USAGE: &str = "usage: propagate-claim [--store DIR] [--key FILE] [--view NAME]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = strategy::options(&args);
    let ran = if options.rest.is_empty() {
        strategy::propagation(&options).and_then(|(shapes, propagated)| {
            let there: BTreeSet<&Shape> = shapes.values().collect();
            propagated
                .iter()
                .map(|propagation| &propagation.revision)
                .filter(|revision| !there.contains(revision))
                .collect::<BTreeSet<&Shape>>()
                .into_iter()
                .map(|revision| strategy::claim(&options, revision))
                .collect::<Result<Vec<String>, String>>()
        })
    } else {
        Err(USAGE.to_owned())
    };
    match ran {
        Ok(lines) => {
            print!(
                "{}",
                lines
                    .iter()
                    .map(|line| format!("{line}\n"))
                    .collect::<String>()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("propagate-claim: {e}");
            ExitCode::from(2)
        }
    }
}
