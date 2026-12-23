use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

const PROVES: &str = "entails proves a claim with premises";

fn main() -> ExitCode {
    let failed = |why: String| (2, format!("entails: {why}"));
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => praxis_machines::context(
            &context,
            |_| (77, PROVES.to_owned()),
            |premises, conclusion| {
                praxis_machines::ask(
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
                    &praxis_machines::premised(premises, conclusion),
                    |code, trace| (code, trace),
                    failed,
                )
            },
            || (77, PROVES.to_owned()),
        ),
        Err(e) => failed(e.to_string()),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
