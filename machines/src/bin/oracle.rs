use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

fn main() -> ExitCode {
    let failed = |why: String| (2, format!("oracle: {why}"));
    let (code, trace) = match std::io::stdin()
        .lock()
        .bytes()
        .collect::<std::io::Result<Vec<u8>>>()
    {
        Ok(context) => match praxis_machines::context(
            &context,
            |statement| match statement {
                [] => Vec::new(),
                [_, ..] => vec![format!(
                    "{} It is proved when what the claim states is so, and not \
                     proved when it is not.\n\nClaim: {}\n",
                    praxis_machines::ASKED,
                    String::from_utf8_lossy(statement)
                )],
            },
            |premises, conclusion| vec![praxis_machines::premised(premises, conclusion)],
            Vec::new,
        )
        .as_slice()
        {
            [asked] => praxis_machines::ask(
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
                asked,
                |code, trace| (code, trace),
                failed,
            ),
            _ => (
                77,
                "oracle proves a statement, premises with a conclusion, or a NOT".to_owned(),
            ),
        },
        Err(e) => failed(e.to_string()),
    };
    eprintln!("{trace}");
    ExitCode::from(code)
}
