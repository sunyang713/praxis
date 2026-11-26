pub mod cli;
pub mod mcp;
pub mod tui;

use praxis_core::{Graph, Machine, Store, at};
use std::path::Path;
use std::process::Command;

pub fn abbrev(executable: &[u8]) -> String {
    praxis_core::hash(executable).chars().take(6).collect()
}

pub fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

pub fn label(graph: &Graph, id: &str) -> String {
    graph
        .numbers
        .get(id)
        .map_or_else(|| short(id), |n| format!("px-{n}"))
}

pub fn machine(text: &str, start: &Path) -> Result<Machine, String> {
    if text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    {
        Ok(Machine::Hash(text.to_owned()))
    } else {
        std::fs::read(start.join(text))
            .map(Machine::Bytes)
            .map_err(|e| format!("{text}: {e}"))
    }
}

pub fn followed(
    store: &Store,
    event: Option<&str>,
    environment: Option<&str>,
) -> praxis_core::Result<Graph> {
    let here = at(store, event, None)?;
    let event = here.ahead.last().cloned().or(here.event);
    let there = at(store, event.as_deref(), None)?;
    let environment = environment
        .map(str::to_owned)
        .or_else(|| there.environments.last().cloned());
    at(store, event.as_deref(), environment.as_deref())
}

const BASE64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn person(home: &Path) -> Result<String, String> {
    let files = ["id_ed25519.pub", "id_ecdsa.pub", "id_rsa.pub"];
    let line = files
        .iter()
        .map(|name| home.join(".ssh").join(name))
        .find(|path| path.is_file())
        .map_or_else(
            || {
                Command::new("ssh-add")
                    .arg("-L")
                    .output()
                    .map_err(|e| format!("ssh-add -L: {e}"))
                    .map(|listed| String::from_utf8_lossy(&listed.stdout).into_owned())
            },
            |path| std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display())),
        )?;
    line.lines()
        .next()
        .and_then(|key| key.split_whitespace().nth(1))
        .and_then(|text| {
            text.trim_end_matches('=')
                .bytes()
                .map(|byte| {
                    BASE64
                        .iter()
                        .position(|digit| *digit == byte)
                        .and_then(|value| u32::try_from(value).ok())
                })
                .collect::<Option<Vec<u32>>>()
        })
        .map(|values| {
            praxis_core::hash(
                &values
                    .chunks(4)
                    .flat_map(|chunk| {
                        let bits = chunk.iter().fold(0_u32, |bits, value| bits << 6 | value)
                            << (6 * (4 - chunk.len()));
                        bits.to_be_bytes()
                            .get(1..chunk.len())
                            .map(<[u8]>::to_vec)
                            .unwrap_or_default()
                    })
                    .collect::<Vec<u8>>(),
            )
        })
        .ok_or_else(|| {
            format!(
                "no SSH public key: {} in {}, or one from ssh-add -L",
                files.join(", "),
                home.join(".ssh").display()
            )
        })
}
