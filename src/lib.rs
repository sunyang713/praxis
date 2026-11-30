pub mod cli;
pub mod mcp;
pub mod tui;

use praxis_core::{
    At, By, Clock, Executed, Machine, Name, Reconciliation, Store, Term, context, execute, query,
    reconcile, record,
};
use std::collections::BTreeSet;
use std::error::Error;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

pub const LIMIT: Duration = Duration::from_secs(90 * 60);

pub const TAG: &str = "default";

pub const VOCABULARY: [(&str, &str); 8] = [
    (
        "replaced",
        "(image (minus (closure revision) (converse (closure revision))) *)",
    ),
    ("current", "(minus * replaced)"),
    ("accepted", "(accepted current)"),
    (
        "contested",
        "(intersect (image (converse accept) (image accept *)) \
         (image (converse reject) (image reject *)))",
    ),
    (
        "contradiction",
        "(image premise (minus (intersect (minus (image (converse premise) *) \
         (image (converse conclusion) *)) accepted) \
         (image (converse premise) (minus * accepted))))",
    ),
    (
        "unexecuted",
        "(image (converse (minus assignment (union accept reject))) \
         (image (minus assignment (union accept reject)) *))",
    ),
    (
        "ready",
        "(minus (intersect unexecuted current) (image (converse premise) (minus * accepted)))",
    ),
    ("leased", "(image (converse lease) (image lease *))"),
];

pub fn abbrev(executable: &[u8]) -> String {
    praxis_core::hash(executable).chars().take(6).collect()
}

pub fn short(id: &str) -> String {
    id.chars().take(8).collect()
}

pub fn label(read: &Reconciliation, id: &str) -> String {
    read.numbers
        .get(id)
        .map_or_else(|| short(id), |n| format!("px-{n}"))
}

pub fn named(read: &Reconciliation, name: &str) -> Result<String, String> {
    read.claims
        .keys()
        .find(|id| *id == name || label(read, id) == name)
        .cloned()
        .ok_or_else(|| format!("no claim {name}"))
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

pub fn id(machine: &Machine) -> String {
    match machine {
        Machine::Hash(hash) => hash.clone(),
        Machine::Bytes(bytes) => praxis_core::hash(bytes),
    }
}

pub fn read(
    store: &Store,
    at: &At<'_>,
    machines: &BTreeSet<String>,
) -> Result<Reconciliation, Box<dyn Error>> {
    VOCABULARY
        .iter()
        .try_fold(reconcile(store, at, machines)?, |read, (name, text)| {
            let members = query(&read, &text.parse::<Term>()?)?.into_iter().collect();
            Ok(Reconciliation {
                sets: read
                    .sets
                    .clone()
                    .into_iter()
                    .chain([((*name).to_owned(), members)])
                    .collect(),
                ..read
            })
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub machine: Machine,
    pub id: String,
    pub key: PathBuf,
}

pub fn person(home: &Path) -> Result<Person, String> {
    let files = ["id_ed25519.pub", "id_ecdsa.pub", "id_rsa.pub"];
    let none = || {
        format!(
            "no SSH public key: {} in {}",
            files.join(", "),
            home.join(".ssh").display()
        )
    };
    let public = files
        .iter()
        .map(|name| home.join(".ssh").join(name))
        .find(|path| path.is_file())
        .ok_or_else(none)?;
    let line =
        std::fs::read_to_string(&public).map_err(|e| format!("{}: {e}", public.display()))?;
    let key = match line.split_whitespace().collect::<Vec<_>>().as_slice() {
        [kind, blob, ..] => Ok(format!("{kind} {blob}")),
        _ => Err(none()),
    }?;
    let command = include_str!("../machines/person")
        .replace("@KEY@", &key)
        .into_bytes();
    let private = public.with_extension("");
    Ok(Person {
        id: praxis_core::hash(&command),
        machine: Machine::Bytes(command),
        key: if private.is_file() { private } else { public },
    })
}

pub fn signed(key: &Path, about: &[u8], word: &str) -> std::io::Result<Vec<u8>> {
    let mut signer = Command::new("ssh-keygen")
        .args(["-Y", "sign", "-n", "praxis", "-f"])
        .arg(key)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    signer
        .stdin
        .take()
        .ok_or_else(|| std::io::Error::other("ssh-keygen spawned without a stdin pipe"))?
        .write_all(&[about, word.as_bytes(), b"\n"].concat())?;
    let ended = signer.wait_with_output()?;
    if ended.status.success() {
        Ok([word.as_bytes(), b"\n", ended.stdout.as_slice()].concat())
    } else {
        Err(std::io::Error::other(format!(
            "ssh-keygen -Y sign: {}",
            String::from_utf8_lossy(&ended.stderr).trim()
        )))
    }
}

pub fn by<T>(me: &Person, act: impl FnOnce(&By<'_>) -> T) -> T {
    let answer = |lines: &[u8]| signed(&me.key, &record("action", lines), "yes");
    act(&By {
        machine: &me.machine,
        answer: &answer,
        limit: LIMIT,
    })
}

pub fn judge(
    store: &mut Store,
    me: &Person,
    claim: &str,
    word: &str,
    clock: Clock,
) -> Result<Executed, Box<dyn Error>> {
    let read = reconcile(store, &At::Now(clock), &BTreeSet::new())?;
    let claim = named(&read, claim)?;
    let stated = context(&read.claims, &claim).ok_or_else(|| format!("no claim {claim}"))?;
    let answer = signed(&me.key, &stated, word)?;
    Ok(by(me, |by| {
        execute(store, &claim, &me.machine, &answer, LIMIT, Some(by))
    })?)
}

fn tagged(home: &Path, tag: &str) -> Result<PathBuf, String> {
    tag.parse::<Name>()
        .map(|name| home.join(".config/praxis/tags").join(name.to_string()))
        .map_err(|e| format!("a tag is a name: {e}"))
}

pub fn held(
    home: &Path,
    tag: &str,
    me: &Result<Person, String>,
) -> Result<BTreeSet<String>, String> {
    let file = tagged(home, tag)?;
    match std::fs::read_to_string(&file) {
        Ok(text) => Ok(text.lines().map(str::to_owned).collect()),
        Err(e) if e.kind() == ErrorKind::NotFound => me
            .as_ref()
            .map(|me| BTreeSet::from([me.id.clone()]))
            .map_err(Clone::clone),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

pub fn hold(home: &Path, tag: &str, machines: &BTreeSet<String>) -> Result<(), String> {
    let file = tagged(home, tag)?;
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::write(
                &file,
                machines
                    .iter()
                    .map(|machine| format!("{machine}\n"))
                    .collect::<String>(),
            )
        })
        .map_err(|e| format!("{}: {e}", file.display()))
}

pub fn tags(home: &Path) -> Vec<String> {
    std::fs::read_dir(home.join(".config/praxis/tags"))
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            entry
                .ok()
                .and_then(|entry| entry.file_name().into_string().ok())
        })
        .chain([TAG.to_owned()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
