use praxis::{cli, manual, mcp, tui};
use std::process::ExitCode;

fn main() -> ExitCode {
    let commands = [
        (
            "init",
            (|args| cli::main("init", args)) as fn(&[String]) -> ExitCode,
        ),
        ("tui", tui::main),
        ("mcp", mcp::main),
        ("wui", praxis::wui::main),
        ("claim", |args| cli::main("claim", args)),
        ("query", |args| cli::main("query", args)),
        ("run", |args| cli::main("run", args)),
        ("work", |args| cli::main("work", args)),
        ("diff", |args| cli::main("diff", args)),
        ("trust", |args| cli::main("trust", args)),
        ("distrust", |args| cli::main("distrust", args)),
        ("aside", |args| cli::main("aside", args)),
        ("goal", |args| cli::main("goal", args)),
        ("order", |args| cli::main("order", args)),
    ];
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if ["help", "--help", "-h"].contains(&command.as_str()) => {
            let described = match rest {
                [] => Some(Ok(manual::usage())),
                [roff] if roff == "--roff" => Some(Ok(manual::page())),
                [machines] if machines == "--machines" => Some(
                    std::env::current_exe()
                        .and_then(|exe| praxis::machines(&exe))
                        .map(|folder| format!("{}\n", folder.display()))
                        .map_err(|e| format!("praxis help --machines: {e}")),
                ),
                [name] => manual::COMMANDS
                    .iter()
                    .find(|(command, ..)| command == name)
                    .map(|(name, arguments, text)| {
                        format!(
                            "usage: praxis {name} {arguments}\n\n{text}\n{}",
                            manual::OPTIONS
                                .iter()
                                .filter(|(option, _)| arguments.contains(option))
                                .map(|(option, text)| format!("\n{option}\n{text}\n"))
                                .collect::<String>()
                        )
                    })
                    .map(Ok),
                _ => None,
            };
            match described {
                Some(Ok(text)) => {
                    print!("{text}");
                    ExitCode::SUCCESS
                }
                Some(Err(e)) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
                None => {
                    eprint!("{}", manual::usage());
                    ExitCode::FAILURE
                }
            }
        }
        named => named
            .and_then(|(command, rest)| {
                commands
                    .iter()
                    .find(|(name, _)| name == command)
                    .map(|(_, start)| start(rest))
            })
            .unwrap_or_else(|| {
                eprint!("{}", manual::usage());
                ExitCode::FAILURE
            }),
    }
}
