use praxis::{cli, mcp, tui};
use std::process::ExitCode;

const USAGE: &str = "usage: praxis tui [--store DIR] [--key FILE]
       praxis mcp [--store DIR] [--key FILE]
       praxis claim [--store DIR] [--key FILE] (<statement> | --premise <claim>... [--conclusion <claim>])
       praxis revise [--store DIR] [--key FILE] (<statement> | --premise <claim>... [--conclusion <claim>] | --machine <file>) --supersedes <claim or machine>...
       praxis assign [--store DIR] [--key FILE] <claim> <machine file or hash>
       praxis withdraw [--store DIR] [--key FILE] <assign action>...
       praxis query [--store DIR] [--key FILE] [--tag TAG] <query>
       praxis work [--store DIR] [--key FILE] [--tag TAG] [QUERY]
       praxis diff [--store DIR] [--key FILE] [--tag TAG] [--with TAG] [--narrow QUERY] [<first action> [<second action>]]
       praxis trust [--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...
       praxis distrust [--key FILE] [--tag TAG] <machine file, machine hash, key file, or key:ID>...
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
    match args.split_first() {
        Some((command, _)) if ["help", "--help", "-h"].contains(&command.as_str()) => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        named => named
            .and_then(|(command, rest)| {
                commands
                    .iter()
                    .find(|(name, _)| name == command)
                    .map(|(_, start)| start(rest))
            })
            .unwrap_or_else(|| {
                eprint!("{USAGE}");
                ExitCode::FAILURE
            }),
    }
}
