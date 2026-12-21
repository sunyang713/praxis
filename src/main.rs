use fips205::traits::SerDes;
use praxis::{cli, manual, mcp, tui};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest: Vec<String> = args.iter().skip(1).cloned().collect();
    let misused = || {
        eprint!("{}", manual::usage());
        ExitCode::FAILURE
    };
    let unfound = |e: std::io::Error| {
        eprintln!("praxis help --machines: {e}");
        ExitCode::FAILURE
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["help" | "--help" | "-h"] | ["view" | "key", "--help" | "-h", ..] => {
            print!("{}", manual::usage());
            ExitCode::SUCCESS
        }
        ["help" | "--help" | "-h", "--roff"] => {
            print!("{}", manual::page());
            ExitCode::SUCCESS
        }
        ["help" | "--help" | "-h", "--machines"] => match std::env::current_exe() {
            Ok(exe) => match praxis::machines(&exe) {
                Ok(folder) => {
                    println!("{}", folder.display());
                    ExitCode::SUCCESS
                }
                Err(e) => unfound(e),
            },
            Err(e) => unfound(e),
        },
        ["help" | "--help" | "-h", name] => match manual::COMMANDS
            .iter()
            .filter(|(command, ..)| {
                command.chars().eq(name.chars())
                    || command.chars().take_while(|c| *c != ' ').eq(name.chars())
            })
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
            .collect::<Vec<_>>()
            .as_slice()
        {
            [] => misused(),
            described => {
                print!("{}", described.join("\n"));
                ExitCode::SUCCESS
            }
        },
        [
            verb @ ("init" | "claim" | "query" | "work" | "diff" | "context" | "sign"),
            ..,
        ] => cli::main(verb, &rest),
        ["tui", ..] => tui::main(&rest),
        ["mcp", ..] => mcp::main(&rest),
        ["wui", ..] => praxis::wui::main(&rest),
        ["view", word @ ("trust" | "aside" | "goal" | "assign"), ..] => cli::main(
            &format!("view {word}"),
            &rest.iter().skip(1).cloned().collect::<Vec<_>>(),
        ),
        ["key", form @ .., name] => {
            let start = std::env::current_dir().unwrap();
            match (
                name.chars().take(1).any(|c| c.is_ascii_lowercase())
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                start
                    .ancestors()
                    .find(|dir| dir.join(".praxis").join("praxis.db").is_file()),
            ) {
                (false, _) => {
                    eprintln!(
                        "praxis key: {name:?} is no name of a key. Name a key with a lowercase \
                         letter, then lowercase letters, digits, and -"
                    );
                    ExitCode::FAILURE
                }
                (true, None) => {
                    eprintln!(
                        "praxis key: no store in {} or above it. Make a store with `praxis init`",
                        start.display()
                    );
                    ExitCode::FAILURE
                }
                (true, Some(dir)) => {
                    let file = dir.join(".praxis").join("keys").join(name);
                    match form {
                        [] => {
                            if file.exists() {
                                eprintln!(
                                    "praxis key: {} exists; nothing changed. Print its key with \
                                     `praxis key --public {name}`, or make a key under another \
                                     name",
                                    file.display()
                                );
                                ExitCode::FAILURE
                            } else {
                                let (public, private) =
                                    fips205::slh_dsa_sha2_128s::try_keygen().unwrap();
                                std::fs::create_dir_all(dir.join(".praxis").join("keys")).unwrap();
                                (&std::fs::OpenOptions::new()
                                    .write(true)
                                    .create_new(true)
                                    .mode(0o600)
                                    .open(&file)
                                    .unwrap())
                                    .write_all(&private.into_bytes())
                                    .unwrap();
                                println!("{}", praxis_core::hex(&public.into_bytes()));
                                ExitCode::SUCCESS
                            }
                        }
                        ["--public"] => match std::fs::read(&file) {
                            Ok(private) => {
                                if private.len() == 64 {
                                    println!(
                                        "{}",
                                        praxis_core::hex(
                                            &private.iter().skip(32).copied().collect::<Vec<u8>>()
                                        )
                                    );
                                    ExitCode::SUCCESS
                                } else {
                                    eprintln!(
                                        "praxis key: {} has {} bytes, and a private key of \
                                         SLH-DSA-SHA2-128s has 64",
                                        file.display(),
                                        private.len()
                                    );
                                    ExitCode::FAILURE
                                }
                            }
                            Err(e) => {
                                eprintln!(
                                    "praxis key: {}: {e}. Make the key with `praxis key {name}`",
                                    file.display()
                                );
                                ExitCode::FAILURE
                            }
                        },
                        _ => misused(),
                    }
                }
            }
        }
        _ => misused(),
    }
}
