use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::ExitCode;

fn record(rest: &[u8]) -> Option<((String, String), &[u8])> {
    let line = rest.iter().position(|byte| *byte == b'\n')?;
    let (head, length) = std::str::from_utf8(rest.get(..line)?)
        .ok()?
        .split_once(' ')?;
    let end = length.parse::<usize>().ok()?.checked_add(line + 1)?;
    rest.get(line + 1..end)
        .zip(rest.get(end..))
        .map(|(value, rest)| {
            (
                (head.to_owned(), String::from_utf8_lossy(value).into_owned()),
                rest,
            )
        })
}

fn main() -> ExitCode {
    let asked = (|| -> std::io::Result<u8> {
        let mut context = Vec::new();
        std::io::stdin().read_to_end(&mut context)?;
        let records: Vec<((String, String), &[u8])> =
            std::iter::successors(record(&context), |(_, rest)| record(rest)).collect();
        let whole = records
            .last()
            .map_or(context.is_empty(), |(_, rest)| rest.is_empty());
        let itself = std::fs::read(std::env::current_exe()?)?;
        let name = itself
            .len()
            .checked_sub(64)
            .and_then(|at| itself.get(at..))
            .filter(|name| name.iter().all(u8::is_ascii_hexdigit))
            .map_or_else(
                || "a person".to_owned(),
                |name| format!("the holder of the key {}", String::from_utf8_lossy(name)),
            );
        let claim: String = records
            .iter()
            .filter(|((_, value), _)| !value.is_empty())
            .map(|((head, value), _)| match head.as_str() {
                "statement" => format!("{value}\n"),
                other => format!("{other}: {value}\n"),
            })
            .collect();
        let mut terminal = OpenOptions::new().read(true).write(true).open("/dev/tty")?;
        write!(
            terminal,
            "\nPraxis asks {name} to judge this claim:\n\n{claim}\naccept or reject? "
        )?;
        let mut answer = String::new();
        BufReader::new(&terminal).read_line(&mut answer)?;
        Ok(match (whole, answer.trim()) {
            (true, "accept" | "a") => 0,
            (true, "reject" | "r") => 1,
            _ => 2,
        })
    })();
    match asked {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("person: {e}");
            ExitCode::from(2)
        }
    }
}
