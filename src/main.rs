use praxis::{cli, mcp, tui, work};
use std::process::ExitCode;

const USAGE: &str = "usage: praxis tui [--store DIR]
       praxis mcp
       praxis work [--store DIR]
       praxis enqueue [--store DIR] <claim>
       praxis diff [--store DIR] <earlier seq> <later seq>
";

fn main() -> ExitCode {
    let commands = [
        ("tui", tui::main as fn(&[String]) -> ExitCode),
        ("mcp", mcp::main),
        ("work", work::main),
        ("enqueue", |args| cli::main("enqueue", args)),
        ("diff", |args| cli::main("diff", args)),
    ];
    let args: Vec<String> = std::env::args().skip(1).collect();
    args.split_first()
        .and_then(|(command, rest)| {
            commands
                .iter()
                .find(|(name, _)| name == command)
                .map(|(_, start)| start(rest))
        })
        .unwrap_or_else(|| {
            eprint!("{USAGE}");
            ExitCode::FAILURE
        })
}
