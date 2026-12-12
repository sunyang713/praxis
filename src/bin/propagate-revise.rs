use praxis::strategy::{self, Shape};
use std::collections::BTreeMap;
use std::process::ExitCode;

const USAGE: &str = "usage: propagate-revise [--store DIR] [--key FILE] [--view NAME]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = strategy::options(&args);
    let ran = if options.rest.is_empty() {
        strategy::propagation(&options).and_then(|(shapes, propagated)| {
            let there: BTreeMap<&Shape, &String> =
                shapes.iter().map(|(label, shape)| (shape, label)).collect();
            propagated
                .iter()
                .filter_map(|propagation| {
                    there
                        .get(&propagation.revision)
                        .map(|label| (*label, &propagation.revises))
                })
                .map(|(label, revised)| {
                    strategy::labels(&options, &format!("(image revises \"{label}\")"))
                        .map(|revises| (label, revised, revises.contains(revised)))
                })
                .collect::<Result<Vec<_>, String>>()?
                .into_iter()
                .filter(|(_, _, there)| !there)
                .map(|(label, revised, _)| {
                    strategy::praxis(
                        &std::iter::once("revise".to_owned())
                            .chain(options.given.iter().cloned())
                            .chain([label.clone(), "--revises".to_owned(), revised.clone()])
                            .collect::<Vec<_>>(),
                    )
                    .map(|lines| lines.join("\n"))
                })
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
            eprintln!("propagate-revise: {e}");
            ExitCode::from(2)
        }
    }
}
