use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let (code, trace) = std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
        .and_then(|context| {
            praxis_machines::prove(
                &context,
                "claude-haiku-5-5",
                "low",
                |claim| {
                    praxis_machines::premised(claim).or_else(|| {
                        (claim.premises.is_empty()
                            && claim.conclusion.is_none()
                            && !claim.statement.is_empty())
                        .then(|| {
                            format!(
                                "{} It is proved when what the claim states is so, and not \
                                 proved when it is not.\n\nClaim: {}\n",
                                praxis_machines::ASKED,
                                String::from_utf8_lossy(&claim.statement)
                            )
                        })
                    })
                },
                "oracle proves a statement, premises with a conclusion, or a NOT",
            )
        })
        .unwrap_or_else(|e| (2, format!("oracle: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
