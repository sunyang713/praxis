use praxis::{cli, mcp, tui};
use std::process::ExitCode;

const USAGE: &str = "usage: praxis tui [--store DIR]
       praxis mcp
       praxis claim [--store DIR] (<statement> | --premise <claim>... [--conclusion <claim>])
       praxis revise [--store DIR] (<statement> | --premise <claim>... [--conclusion <claim>] | --machine <file>) --supersedes <claim or machine>...
       praxis assign [--store DIR] <claim> <machine file or hash>
       praxis withdraw [--store DIR] <assign action>...
       praxis query [--store DIR] [--tag TAG] <query>
       praxis work [--store DIR] [--tag TAG] [QUERY]
       praxis diff [--store DIR] [--tag TAG] [--with TAG] [<first action> [<second action>]]
       praxis trust [--tag TAG] <machine file, machine hash, key file, or key:ID>...
       praxis distrust [--tag TAG] <machine file, machine hash, key file, or key:ID>...
";

fn main() -> ExitCode {
    let commands = [
        ("tui", tui::main as fn(&[String]) -> ExitCode),
        ("mcp", mcp::main),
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
