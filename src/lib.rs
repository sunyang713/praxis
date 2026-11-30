pub mod cli;
pub mod mcp;
pub mod tui;
pub mod work;

use praxis_core::{
    At, Clock, Leased, Machine, Name, Reconciliation, Signer, Store, Term, Verdict, context, lease,
    query, reconcile, sign,
};
use ssh_key::{HashAlg, PublicKey};
use std::collections::BTreeSet;
use std::error::Error;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use work::{End, GRACE};

pub const LIMIT: Duration = Duration::from_secs(90 * 60);

pub const TAG: &str = "default";

const PERSON: &[u8] = include_bytes!(env!("PRAXIS_PERSON"));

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
        "unsigned",
        "(image (converse (minus assignment (union accept reject))) \
         (image (minus assignment (union accept reject)) *))",
    ),
    (
        "ready",
        "(minus (intersect unsigned current) (image (converse premise) (minus * accepted)))",
    ),
    ("leased", "(image (converse lease) (image lease *))"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
}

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

fn hashed(text: &str) -> Option<String> {
    (text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
    .then(|| text.to_owned())
}

pub fn machine(text: &str, start: &Path) -> Result<Machine, String> {
    hashed(text).map_or_else(
        || {
            std::fs::read(start.join(text))
                .map(Machine::Bytes)
                .map_err(|e| format!("{text}: {e}"))
        },
        |hash| Ok(Machine::Hash(hash)),
    )
}

pub fn id(machine: &Machine) -> String {
    match machine {
        Machine::Hash(hash) => hash.clone(),
        Machine::Bytes(bytes) => praxis_core::hash(bytes),
    }
}

fn key_id(line: &str) -> Result<String, ssh_key::Error> {
    PublicKey::from_openssh(line)
        .map(|key| praxis_core::hex(key.fingerprint(HashAlg::Sha256).as_bytes()))
}

pub fn member(text: &str, start: &Path) -> Result<Held, String> {
    let machine = |hash: String| Held {
        machines: BTreeSet::from([hash]),
        ..Held::default()
    };
    let key = |id: String| Held {
        keys: BTreeSet::from([id]),
        ..Held::default()
    };
    match text.strip_prefix("key:") {
        Some(id) => hashed(id)
            .map(key)
            .ok_or_else(|| format!("{id:?} is no key's id: 64 lowercase hex digits")),
        None => hashed(text).map_or_else(
            || {
                std::fs::read(start.join(text))
                    .map(|bytes| {
                        match String::from_utf8(bytes.clone())
                            .map_err(|e| e.to_string())
                            .and_then(|line| key_id(&line).map_err(|e| e.to_string()))
                        {
                            Ok(id) => key(id),
                            Err(_) => machine(praxis_core::hash(&bytes)),
                        }
                    })
                    .map_err(|e| format!("{text}: {e}"))
            },
            |hash| Ok(machine(hash)),
        ),
    }
}

pub fn joined(held: &Held, other: &Held) -> Held {
    Held {
        machines: &held.machines | &other.machines,
        keys: &held.keys | &other.keys,
    }
}

pub fn parted(held: &Held, other: &Held) -> Held {
    Held {
        machines: &held.machines - &other.machines,
        keys: &held.keys - &other.keys,
    }
}

pub fn lines(held: &Held) -> Vec<String> {
    held.machines
        .iter()
        .map(|machine| format!("machine {machine}"))
        .chain(held.keys.iter().map(|key| format!("key {key}")))
        .collect()
}

pub fn read(store: &Store, at: &At<'_>, held: &Held) -> Result<Reconciliation, Box<dyn Error>> {
    VOCABULARY.iter().try_fold(
        reconcile(store, at, &held.machines, &held.keys)?,
        |read, (name, text)| {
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
        },
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub key: String,
    pub signer: PathBuf,
    pub machine: Machine,
    pub id: String,
}

pub fn person(home: &Path) -> Result<Person, String> {
    let files = ["id_ed25519.pub", "id_ecdsa.pub", "id_rsa.pub"];
    let public = files
        .iter()
        .map(|name| home.join(".ssh").join(name))
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "no SSH public key: {} in {}",
                files.join(", "),
                home.join(".ssh").display()
            )
        })?;
    let key = std::fs::read_to_string(&public)
        .map_err(|e| e.to_string())
        .and_then(|line| key_id(&line).map_err(|e| e.to_string()))
        .map_err(|e| format!("{}: {e}", public.display()))?;
    let machine = [PERSON, key.as_bytes()].concat();
    let private = public.with_extension("");
    Ok(Person {
        id: praxis_core::hash(&machine),
        machine: Machine::Bytes(machine),
        signer: if private.is_file() { private } else { public },
        key,
    })
}

pub fn by<T>(me: &Person, act: impl FnOnce(&Signer<'_>) -> T) -> T {
    act(&Signer {
        key: &me.key,
        sign: &|lines| {
            let mut signer = Command::new("ssh-keygen")
                .args(["-Y", "sign", "-n", "praxis", "-f"])
                .arg(&me.signer)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            signer
                .stdin
                .take()
                .ok_or_else(|| std::io::Error::other("ssh-keygen spawned without a stdin pipe"))?
                .write_all(lines)?;
            let ended = signer.wait_with_output()?;
            if ended.status.success() {
                Ok(ended.stdout)
            } else {
                Err(std::io::Error::other(format!(
                    "ssh-keygen -Y sign: {}",
                    String::from_utf8_lossy(&ended.stderr).trim()
                )))
            }
        },
    })
}

#[derive(Clone, Copy)]
pub struct Worker<'a> {
    pub name: &'a str,
    pub me: &'a Person,
    pub terminal: Option<&'a File>,
    pub clock: Clock,
}

type Worked = (String, String, String);

pub fn worked(
    store: &mut Store,
    held: &Held,
    term: &Term,
    worker: &Worker<'_>,
) -> Result<Vec<String>, Box<dyn Error>> {
    let held = joined(
        held,
        &Held {
            keys: BTreeSet::from([worker.me.key.clone()]),
            ..Held::default()
        },
    );
    match std::iter::repeat(()).try_fold(Vec::new(), |done: Vec<Worked>, ()| {
        let step = (|| -> Result<Option<Worked>, Box<dyn Error>> {
            let read = read(store, &At::Now(worker.clock), &held)?;
            let named: BTreeSet<String> = query(&read, term)?.into_iter().collect();
            let ready = read.sets.get("ready");
            let next = read
                .order
                .iter()
                .filter(|claim| {
                    named.contains(*claim) && ready.is_some_and(|ready| ready.contains(*claim))
                })
                .flat_map(|claim| {
                    read.assignment
                        .iter()
                        .filter(move |(on, _)| on == claim)
                        .cloned()
                })
                .find(|pair| {
                    !read.accept.contains(pair)
                        && !read.reject.contains(pair)
                        && !read.lease.contains(pair)
                        && !done
                            .iter()
                            .any(|(claim, machine, _)| (claim, machine) == (&pair.0, &pair.1))
                });
            let Some((claim, machine)) = next else {
                return Ok(None);
            };
            let stated =
                context(&read.claims, &claim).ok_or_else(|| format!("no claim {claim}"))?;
            let outcome = match read.bytes.get(&machine) {
                None => "no verdict, the store holds no bytes of the machine".to_owned(),
                Some(bytes) => match lease(
                    store,
                    &claim,
                    &machine,
                    worker.name,
                    (LIMIT + GRACE) * 2,
                    worker.clock,
                )? {
                    Leased::Held(other) => format!("leased by {other}"),
                    Leased::Token(_) => {
                        let ran = work::run(&store.dir, bytes, stated, LIMIT, worker.terminal)?;
                        let signed = |store: &mut Store, verdict: Verdict| {
                            by(worker.me, |by| {
                                sign(store, &claim, &Machine::Hash(machine.clone()), verdict, by)
                            })
                        };
                        let said = match ran.end {
                            End::Exit(0) => {
                                signed(store, Verdict::Accept).map(|_| "accepted".to_owned())?
                            }
                            End::Exit(1) => {
                                signed(store, Verdict::Reject).map(|_| "rejected".to_owned())?
                            }
                            end @ (End::Exit(_) | End::Signal(_) | End::Timeout) => {
                                format!("no verdict, {end}")
                            }
                        };
                        let trace = String::from_utf8_lossy(&ran.trace);
                        if trace.trim().is_empty() {
                            said
                        } else {
                            format!("{said}\n{}", trace.trim_end())
                        }
                    }
                },
            };
            let line = format!("{} {}: {outcome}", label(&read, &claim), short(&machine));
            Ok(Some((claim, machine, line)))
        })();
        match step {
            Err(e) => ControlFlow::Break(Err(e)),
            Ok(None) => ControlFlow::Break(Ok(done)),
            Ok(Some(worked)) => ControlFlow::Continue(done.into_iter().chain([worked]).collect()),
        }
    }) {
        ControlFlow::Break(worked) => worked,
        ControlFlow::Continue(done) => Ok(done),
    }
    .map(|done| done.into_iter().map(|(_, _, line)| line).collect())
}

fn tagged(home: &Path, tag: &str) -> Result<PathBuf, String> {
    tag.parse::<Name>()
        .map(|name| home.join(".config/praxis/tags").join(name.to_string()))
        .map_err(|e| format!("a tag is a name: {e}"))
}

pub fn held(home: &Path, tag: &str, me: &Result<Person, String>) -> Result<Held, String> {
    let file = tagged(home, tag)?;
    match std::fs::read_to_string(&file) {
        Ok(text) => {
            text.lines()
                .try_fold(Held::default(), |held, line| match line.split_once(' ') {
                    Some(("machine", hash)) => Ok(Held {
                        machines: &held.machines | &BTreeSet::from([hash.to_owned()]),
                        ..held
                    }),
                    Some(("key", id)) => Ok(Held {
                        keys: &held.keys | &BTreeSet::from([id.to_owned()]),
                        ..held
                    }),
                    _ => Err(format!(
                        "{}: {line:?} is neither `machine <hash>` nor `key <id>`",
                        file.display()
                    )),
                })
        }
        Err(e) if e.kind() == ErrorKind::NotFound => me
            .as_ref()
            .map(|me| Held {
                machines: BTreeSet::from([me.id.clone()]),
                keys: BTreeSet::from([me.key.clone()]),
            })
            .map_err(Clone::clone),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

pub fn hold(home: &Path, tag: &str, held: &Held) -> Result<(), String> {
    let file = tagged(home, tag)?;
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::write(
                &file,
                lines(held)
                    .iter()
                    .map(|line| format!("{line}\n"))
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
