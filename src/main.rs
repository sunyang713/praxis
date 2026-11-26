use praxis::{cli, mcp, tui};
use std::process::ExitCode;

const USAGE: &str = "usage: praxis tui [--store DIR]
       praxis mcp
       praxis reconcile [--store DIR] [--at EVENT] [--environment ENV] [QUERY]
       praxis diff [--store DIR] [--environment ENV] <earlier event> <later event>
       praxis declare [--store DIR] [--at EVENT] [--me] <machine file or hash>...
       praxis assign [--store DIR] [--at EVENT] <claim> <machine file or hash>
";

fn main() -> ExitCode {
    let commands = [
        ("tui", tui::main as fn(&[String]) -> ExitCode),
        ("mcp", mcp::main),
        ("reconcile", |args| cli::main("reconcile", args)),
        ("diff", |args| cli::main("diff", args)),
        ("declare", |args| cli::main("declare", args)),
        ("assign", |args| cli::main("assign", args)),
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
