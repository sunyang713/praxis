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
                "claude-opus-5-5",
                "low",
                praxis_machines::premised,
                "follows proves a claim with premises",
            )
        })
        .unwrap_or_else(|e| (2, format!("follows: {e}")));
    eprintln!("{trace}");
    ExitCode::from(code)
}
