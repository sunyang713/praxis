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
        ("view", praxis::view::main),
        ("claim", |args| cli::main("claim", args)),
        ("revise", |args| cli::main("revise", args)),
        ("withdraw", |args| cli::main("withdraw", args)),
        ("query", |args| cli::main("query", args)),
        ("work", |args| cli::main("work", args)),
        ("diff", |args| cli::main("diff", args)),
        ("trust", |args| cli::main("trust", args)),
        ("distrust", |args| cli::main("distrust", args)),
        ("assign", |args| cli::main("assign", args)),
    ];
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, rest)) if ["help", "--help", "-h"].contains(&command.as_str()) => {
            let described = match rest {
                [] => Some(manual::usage()),
                [roff] if roff == "--roff" => Some(manual::page()),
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
                    }),
                _ => None,
            };
            match described {
                Some(text) => {
                    print!("{text}");
                    ExitCode::SUCCESS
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
