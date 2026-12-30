use fips205::traits::SerDes;
use praxis::{cli, manual, mcp, tui};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::process::ExitCode;

fn started<R>(
    usage: &str,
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
        _ => refused(format!("usage: praxis {usage}")),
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
    let lease = |dir: &std::path::Path, name: &str| match std::fs::create_dir_all(dir) {
        Ok(()) => match std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join(name))
        {
            Ok(held) => match held.lock() {
                Ok(()) => (vec![held], String::new()),
                Err(e) => (Vec::new(), e.to_string()),
            },
            Err(e) => (Vec::new(), e.to_string()),
        },
        Err(e) => (Vec::new(), e.to_string()),
    };
    let pair = |folder: &std::path::Path, bytes: &[u8]| -> (String, String) {
        let hash = praxis_core::hash(bytes);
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
                    .write_all(bytes)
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
        (
            praxis_core::hex(
                &std::fs::read(&private)
                    .unwrap()
                    .into_iter()
                    .skip(32)
                    .collect::<Vec<u8>>(),
            ),
            hash,
        )
    };
    let unread = |e: String| {
        (
            Vec::new(),
            format!(
                "--limit is no count of seconds: {e}. Give the time limit of each run as a \
                 whole number of seconds, as in `praxis work --limit 60`"
            ),
        )
    };
    let limit: (Vec<std::time::Duration>, String) = match args
        .iter()
        .position(|arg| matches!(arg.as_str(), "--limit"))
    {
        Some(at) => match args.get(at + 1) {
            Some(value) => match args[at + 1].parse::<u64>() {
                Ok(count) => (vec![std::time::Duration::from_secs(count)], String::new()),
                Err(e) => unread(format!("failed to parse '{value}': {e}")),
            },
            None => unread("the '--limit' option doesn't have an associated value".to_owned()),
        },
        None => (Vec::new(), String::new()),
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
            verb @ ("init" | "query" | "log" | "work" | "diff" | "context" | "view" | "verify"),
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
            verb @ ("init" | "claim" | "query" | "log" | "work" | "diff" | "context" | "sign"),
            ..,
        ] => cli::main(verb, &rest, &disk, &lease, &pair, &limit),
        ["tui", ..] => {
            let start = std::env::current_dir().unwrap();
            let refused = |said: String| {
                eprintln!("praxis tui: {said}");
                ExitCode::FAILURE
            };
            started(
                "tui [--store DIR] [--key NAME]",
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
        [first @ "mcp", ..] | [first @ "view", "mcp", ..] => {
            let start = std::env::current_dir().unwrap();
            let (verb, options, given, level, told): (&str, &str, Vec<String>, usize, &str) =
                match *first {
                    "view" => (
                        "view mcp",
                        "[--store DIR]",
                        rest.iter().skip(1).cloned().collect(),
                        2,
                        "You are an agent here, working for a person. This server, `praxis view \
                         mcp`, changes a named view, the file of a person's choices: the keys \
                         trusted, the claims set aside, the goals, the assigned machines, the \
                         machines, and the names of keys. It takes no key and signs nothing, \
                         and no tool of it \
                         writes to the store's log.\n\nThe server has one tool for each command \
                         under `praxis view`: `trust`, `aside`, `goal`, `assign`, `machine`, \
                         and `name`. \
                         A tool's description is the manual's text for its command. A tool \
                         takes the command's arguments and options under their names, and \
                         answers with what the command prints. `trust`, `aside`, and `name` \
                         ask the person before they change the keys that a named view trusts, \
                         the claims that it sets aside, and the name that it gives a key. The \
                         commands of the top level of `praxis`, \
                         such as `claim`, `query`, and `work`, are the tools of a second \
                         server, `praxis mcp`.",
                    ),
                    _ => (
                        "mcp",
                        "[--store DIR] [--key NAME]",
                        rest.clone(),
                        1,
                        "You are an agent here, working for a person, and each claim you write \
                         is signed with the private key that `praxis mcp --key` named. A claim \
                         you write is signed with the person's key, so it is accepted in every \
                         view that trusts the person.\n\nThis server, `praxis \
                         mcp`, has one tool for each command of the top level of `praxis`: \
                         `init`, `key`, `claim`, `sign`, `query`, `log`, `context`, `diff`, \
                         `work`, and \
                         `verify`. A tool's description is the manual's text for its command. A \
                         tool takes the command's arguments and options under their names, and \
                         answers with what the command prints. A tool takes no key: each write \
                         of the session is signed with the private key that `praxis mcp --key` \
                         named. The commands under `praxis view` are the tools of a second \
                         server, `praxis view mcp`: `trust`, `aside`, `goal`, `assign`, \
                         `machine`, and `name`.",
                    ),
                };
            let refused = |said: String| {
                eprintln!("praxis {verb}: {said}");
                ExitCode::FAILURE
            };
            started(
                &format!("{verb} {options}"),
                &given,
                &start,
                |stores, key| match std::env::current_exe() {
                    Ok(praxis) => match std::fs::read(&praxis) {
                        Ok(program) => mcp::main(
                            &start,
                            &stores,
                            &key,
                            &program,
                            &disk,
                            &lease,
                            &pair,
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
                            level,
                            told,
                        ),
                        Err(e) => refused(e.to_string()),
                    },
                    Err(e) => refused(e.to_string()),
                },
                refused,
            )
        }
        ["wui", ..] => praxis::wui::main(
            &rest,
            |folder| {
                if folder.join("render").is_file() {
                    std::io::BufRead::lines(std::io::BufReader::new(
                        std::fs::File::open(folder.join("render")).unwrap(),
                    ))
                    .map(|line| line.unwrap())
                    .collect()
                } else {
                    Vec::new()
                }
            },
            |path, text| std::fs::write(path, text).unwrap(),
            &[],
            &["start"],
        ),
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
            word @ ("trust" | "aside" | "goal" | "assign" | "machine" | "name"),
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
                    options
                        .iter()
                        .map(|option| (*option).to_owned())
                        .chain(<[String; 2]>::from(pair(&folder, &bytes)))
                        .collect::<Vec<String>>()
                }
                _ => rest.iter().skip(1).cloned().collect::<Vec<_>>(),
            },
            &disk,
            &lease,
            &pair,
            &limit,
        ),
        ["key", form @ .., name] => {
            let start = std::env::current_dir().unwrap();
            let (named, form): (Vec<std::path::PathBuf>, &[&str]) = match form {
                ["--store", dir, rest @ ..] | [rest @ .., "--store", dir] => {
                    (vec![start.join(dir)], rest)
                }
                _ => (Vec::new(), form),
            };
            match (
                name.chars().take(1).any(|c| c.is_ascii_lowercase())
                    && name
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                praxis_core::discover(&start, &named, |dir| Ok(dir.to_owned()), Err),
            ) {
                (false, _) => {
                    eprintln!(
                        "praxis key: {name:?} is no name of a key. Name a key with a lowercase \
                         letter, then lowercase letters, digits, and -"
                    );
                    ExitCode::FAILURE
                }
                (true, Err(said)) => {
                    eprintln!("praxis key: {said}");
                    ExitCode::FAILURE
                }
                (true, Ok(dir)) => {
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
