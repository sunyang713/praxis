use fips205::traits::SerDes;
use praxis::{cli, manual, mcp, tui};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::ExitCode;

fn started<R>(
    verb: &str,
    args: &[String],
    start: &std::path::Path,
    found: impl FnOnce(Vec<std::path::PathBuf>, String) -> R,
    refused: impl FnOnce(String) -> R,
) -> R {
    let (stores, key, others) = args.chunks(2).fold(
        (Vec::new(), String::new(), 0_usize),
        |(stores, key, others): (Vec<std::path::PathBuf>, String, usize), pair| match pair {
            [flag, value] => match flag.as_str() {
                "--store" => (vec![start.join(value)], key, others),
                "--key" => (stores, value.clone(), others),
                _ => (stores, key, others + 1),
            },
            _ => (stores, key, others + 1),
        },
    );
    match others {
        0 => found(stores, key),
        _ => refused(format!("usage: praxis {verb} [--store DIR] [--key NAME]")),
    }
}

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
    let disk = |file: &std::path::Path| match std::fs::read(file) {
        Ok(bytes) => (vec![bytes], String::new()),
        Err(e) => (Vec::new(), format!("{}: {e}", file.display())),
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["help" | "--help" | "-h"] | ["view" | "key" | "verify", "--help" | "-h", ..] => {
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
            verb @ ("init" | "query" | "work" | "diff" | "context" | "view" | "verify"),
            given @ ..,
        ] if given
            .iter()
            .take_while(|arg| !matches!(**arg, "--"))
            .any(|arg| matches!(*arg, "--key")) =>
        {
            eprintln!(
                "praxis: praxis {verb} signs no action and takes no --key. Run praxis {verb} \
                 without --key: praxis claim and praxis sign take --key NAME"
            );
            ExitCode::FAILURE
        }
        [
            verb @ ("init" | "claim" | "query" | "work" | "diff" | "context" | "sign"),
            ..,
        ] => cli::main(verb, &rest, &disk),
        ["tui", ..] => {
            let start = std::env::current_dir().unwrap();
            let refused = |said: String| {
                eprintln!("praxis tui: {said}");
                ExitCode::FAILURE
            };
            started(
                "tui",
                &rest,
                &start,
                |stores, key| {
                    praxis_core::discover(
                        &start,
                        &stores,
                        |dir| tui::main(dir.to_owned(), key, &disk),
                        refused,
                    )
                },
                refused,
            )
        }
        ["mcp", ..] => {
            let start = std::env::current_dir().unwrap();
            let refused = |said: String| {
                eprintln!("praxis mcp: {said}");
                ExitCode::FAILURE
            };
            started(
                "mcp",
                &rest,
                &start,
                |stores, key| match std::env::current_exe() {
                    Ok(praxis) => match std::fs::read(&praxis) {
                        Ok(program) => mcp::main(
                            &start,
                            &stores,
                            &key,
                            &program,
                            &disk,
                            &|dir, args| match std::process::Command::new(&praxis)
                                .args(args)
                                .current_dir(dir)
                                .stdin(std::process::Stdio::null())
                                .output()
                            {
                                Ok(ran) => (ran.stdout, ran.stderr),
                                Err(e) => (Vec::new(), Vec::from(format!("praxis: {e}\n"))),
                            },
                            || ExitCode::SUCCESS,
                            refused,
                        ),
                        Err(e) => refused(e.to_string()),
                    },
                    Err(e) => refused(e.to_string()),
                },
                refused,
            )
        }
        ["wui", ..] => praxis::wui::main(&rest),
        ["verify"] | ["verify", "--store", _] => {
            let start = std::env::current_dir().unwrap();
            let named: Vec<std::path::PathBuf> =
                rest.iter().skip(1).map(|dir| start.join(dir)).collect();
            praxis_core::discover(
                &start,
                &named,
                |dir| match praxis_core::open(dir) {
                    Ok(store) => praxis_core::verify(
                        &store,
                        |claims, actions| {
                            println!(
                                "checked {claims} {} and {actions} {}: each claim's id, and \
                                 each action's id, signature, and from",
                                match claims {
                                    1 => "claim",
                                    _ => "claims",
                                },
                                match actions {
                                    1 => "action",
                                    _ => "actions",
                                }
                            );
                            ExitCode::SUCCESS
                        },
                        |why| {
                            eprintln!("praxis: {why}");
                            ExitCode::FAILURE
                        },
                    ),
                    Err(e) => {
                        eprintln!("praxis: {e}");
                        ExitCode::FAILURE
                    }
                },
                |said| {
                    eprintln!("praxis: {said}");
                    ExitCode::FAILURE
                },
            )
        }
        [
            "view",
            word @ ("trust" | "aside" | "goal" | "assign" | "machine"),
            given @ ..,
        ] => cli::main(
            &format!("view {word}"),
            &match (*word, given) {
                ("machine", [options @ .., program]) => {
                    let start = std::env::current_dir().unwrap();
                    let named: Vec<std::path::PathBuf> = options
                        .chunks(2)
                        .flat_map(|pair| match pair {
                            ["--store", dir] => vec![start.join(dir)],
                            _ => Vec::new(),
                        })
                        .collect();
                    let folder = match praxis_core::discover(
                        &start,
                        &named,
                        |dir| Ok(dir.join(".praxis")),
                        Err,
                    ) {
                        Ok(folder) => folder,
                        Err(said) => {
                            eprintln!("praxis: {said}");
                            return ExitCode::FAILURE;
                        }
                    };
                    let bytes = match std::fs::read(start.join(program)) {
                        Ok(bytes) => bytes,
                        Err(e) => {
                            eprintln!(
                                "praxis view machine: {}: {e}. Name the file of a program, as \
                                 in `praxis view machine ./sum`",
                                start.join(program).display()
                            );
                            return ExitCode::FAILURE;
                        }
                    };
                    let hash = praxis_core::hash(&bytes);
                    let kept = folder.join("machines").join(&hash);
                    let private = folder.join("keys").join(&hash);
                    match kept.is_file() {
                        true => {}
                        false => {
                            std::fs::create_dir_all(folder.join("machines")).unwrap();
                            (&std::fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .mode(0o555)
                                .open(&kept)
                                .unwrap())
                                .write_all(&bytes)
                                .unwrap();
                        }
                    }
                    match private.is_file() {
                        true => {}
                        false => {
                            std::fs::create_dir_all(folder.join("keys")).unwrap();
                            (&std::fs::OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .mode(0o600)
                                .open(&private)
                                .unwrap())
                                .write_all(
                                    &fips205::slh_dsa_sha2_128s::try_keygen()
                                        .unwrap()
                                        .1
                                        .into_bytes(),
                                )
                                .unwrap();
                        }
                    }
                    options
                        .iter()
                        .map(|option| (*option).to_owned())
                        .chain([
                            praxis_core::hex(
                                &std::fs::read(&private)
                                    .unwrap()
                                    .into_iter()
                                    .skip(32)
                                    .collect::<Vec<u8>>(),
                            ),
                            hash,
                        ])
                        .collect::<Vec<String>>()
                }
                _ => rest.iter().skip(1).cloned().collect::<Vec<_>>(),
            },
            &disk,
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
