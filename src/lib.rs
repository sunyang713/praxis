pub mod cli;
pub mod mcp;
pub mod tui;
pub mod work;

use praxis_core::{
    Cause, Key, Machine, Name, Reason, Reconciliation, Store, Term, Verdict, context, diff, last,
    lease, leases, query, reconcile, sign,
};
use ssh_key::{HashAlg, PublicKey};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use work::End;

pub const LIMIT: Duration = Duration::from_secs(90 * 60);

pub const TAG: &str = "default";

pub const UNCHANGED: &str = "nothing made worse";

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
pub struct Trusted {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
}

pub fn abbrev(id: &str) -> String {
    format!("{id:.8}")
}

pub fn label(read: &Reconciliation, id: &str) -> String {
    read.numbers
        .get(id)
        .map_or_else(|| abbrev(id), |n| format!("px-{n}"))
}

pub fn named(read: &Reconciliation, name: &str) -> Result<String, String> {
    read.claims
        .keys()
        .find(|id| *id == name || label(read, id) == name)
        .cloned()
        .ok_or_else(|| format!("no claim {name}"))
}

pub fn reading(read: &Reconciliation, id: &str) -> String {
    let within = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    if within("replaced") {
        read.revision
            .iter()
            .find(|(revision, superseded)| {
                superseded == id
                    && !read
                        .revision
                        .contains(&(superseded.clone(), revision.clone()))
            })
            .map_or_else(
                || "replaced".to_owned(),
                |(revision, _)| format!("replaced by {}", label(read, revision)),
            )
    } else {
        std::iter::once(Some(
            if within("accepted") {
                "accepted"
            } else {
                "not accepted"
            }
            .to_owned(),
        ))
        .chain(without(read, id).into_iter().map(|(which, claims)| {
            Some(format!(
                "not accepted without {which} {}",
                labels(read, &claims)
            ))
        }))
        .chain([
            within("contested").then(|| "contested".to_owned()),
            within("contradiction").then(|| "in a contradiction".to_owned()),
            within("unsigned").then(|| "unsigned".to_owned()),
            within("leased").then(|| "leased".to_owned()),
        ])
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

pub fn without(read: &Reconciliation, id: &str) -> Vec<(&'static str, BTreeSet<String>)> {
    let set = |name: &str| read.sets.get(name).cloned().unwrap_or_default();
    let accepted = set("accepted");
    let held = praxis_core::provenance(read, &accepted, id);
    let itself = BTreeSet::from([id.to_owned()]);
    let reached: BTreeSet<String> = held
        .rests
        .iter()
        .flat_map(|(at, to)| [at.clone(), to.clone()])
        .collect();
    [
        ("the contested", &held.contested - &itself),
        (
            "the contradiction's",
            &(&reached & &set("contradiction")) - &itself,
        ),
    ]
    .into_iter()
    .filter(|(_, claims)| {
        accepted.contains(id)
            && !claims.is_empty()
            && !praxis_core::accepted(read, &(&set("current") - claims)).contains(id)
    })
    .collect()
}

pub fn counted(read: &Reconciliation, machine: &str) -> String {
    let contested = read.sets.get("contested").cloned().unwrap_or_default();
    let by = |verdicts: &BTreeSet<(String, String)>| -> BTreeSet<String> {
        verdicts
            .iter()
            .filter(|(_, judge)| judge == machine)
            .map(|(claim, _)| claim.clone())
            .collect()
    };
    let (accepts, rejects) = (by(&read.accept), by(&read.reject));
    format!(
        "{}, {}, and {} on contested claims",
        plural(accepts.len(), "accept"),
        plural(rejects.len(), "reject"),
        plural(
            accepts.intersection(&contested).count() + rejects.intersection(&contested).count(),
            "verdict"
        )
    )
}

pub fn worse(first: &Reconciliation, second: &Reconciliation) -> Vec<String> {
    let worse = diff(first, second);
    let stated = |claim: &String| {
        let read = if second.claims.contains_key(claim) {
            second
        } else {
            first
        };
        read.claims.get(claim).map_or_else(
            || abbrev(claim),
            |entry| {
                if entry.premises.is_empty() {
                    String::from_utf8_lossy(&entry.statement).into_owned()
                } else {
                    label(read, claim)
                }
            },
        )
    };
    worse
        .iter()
        .filter(|one| match &one.reason {
            Reason::NoLongerAccepted => true,
            Reason::Contradiction { not, .. } => worse
                .iter()
                .filter(|other| {
                    matches!(&other.reason, Reason::Contradiction { not: same, .. } if same == not)
                })
                .max_by_key(|other| {
                    second.order.iter().position(|id| *id == other.claim)
                })
                .is_some_and(|shown| shown.claim == one.claim),
        })
        .flat_map(|one| {
            let causes: BTreeMap<String, BTreeSet<String>> = one
                .cause
                .iter()
                .map(|cause| match cause {
                    Cause::Revision { revision, .. } => (stated(revision), None),
                    Cause::Verdict { claim, machine }
                    | Cause::Machine { claim, machine }
                    | Cause::Key { claim, machine, .. } => {
                        (stated(claim), Some(abbrev(machine)))
                    }
                })
                .fold(BTreeMap::new(), |causes, (claim, machine)| {
                    let machines: BTreeSet<String> = causes
                        .get(&claim)
                        .into_iter()
                        .flatten()
                        .cloned()
                        .chain(machine)
                        .collect();
                    causes.into_iter().chain([(claim, machines)]).collect()
                });
            [
                stated(&one.claim),
                match &one.reason {
                    Reason::NoLongerAccepted => "  no longer follows".to_owned(),
                    Reason::Contradiction { with, .. } => format!(
                        "  cannot stand with: {}",
                        with.iter().map(stated).collect::<Vec<_>>().join(" · ")
                    ),
                },
                format!(
                    "  cause: {}",
                    causes
                        .iter()
                        .map(|(claim, machines)| if machines.is_empty() {
                            claim.clone()
                        } else {
                            format!(
                                "{claim} (accepted by {})",
                                machines.iter().cloned().collect::<Vec<_>>().join(", ")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" · ")
                ),
            ]
        })
        .collect()
}

pub fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

pub fn labels<'a>(read: &Reconciliation, ids: impl IntoIterator<Item = &'a String>) -> String {
    let labels: Vec<String> = ids
        .into_iter()
        .map(|id| (read.numbers.get(id), id))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|(_, id)| label(read, id))
        .collect();
    if labels.is_empty() {
        "—".to_owned()
    } else {
        labels.join(", ")
    }
}

pub fn listed(read: &Reconciliation, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {id}"),
        |entry| {
            format!(
                "{} [{}] {}",
                label(read, id),
                reading(read, id),
                match (entry.premises.is_empty(), &entry.conclusion) {
                    (true, _) => {
                        let text = String::from_utf8_lossy(&entry.statement);
                        text.trim_end().split_once('\n').map_or_else(
                            || text.trim_end().to_owned(),
                            |(line, _)| format!("{line} …"),
                        )
                    }
                    (false, Some(conclusion)) => format!(
                        "{{{}}} ⇒ {}",
                        labels(read, &entry.premises),
                        label(read, conclusion)
                    ),
                    (false, None) => {
                        format!("{{{}}}, no conclusion", labels(read, &entry.premises))
                    }
                }
            )
        },
    )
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

pub fn member(text: &str, start: &Path) -> Result<Trusted, String> {
    let machine = |hash: String| Trusted {
        machines: BTreeSet::from([hash]),
        ..Trusted::default()
    };
    let key = |id: String| Trusted {
        keys: BTreeSet::from([id]),
        ..Trusted::default()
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

pub fn joined(trusted: &Trusted, other: &Trusted) -> Trusted {
    Trusted {
        machines: &trusted.machines | &other.machines,
        keys: &trusted.keys | &other.keys,
    }
}

pub fn parted(trusted: &Trusted, other: &Trusted) -> Trusted {
    Trusted {
        machines: &trusted.machines - &other.machines,
        keys: &trusted.keys - &other.keys,
    }
}

pub fn lines(trusted: &Trusted) -> Vec<String> {
    trusted
        .machines
        .iter()
        .map(|machine| format!("machine {machine}"))
        .chain(trusted.keys.iter().map(|key| format!("key {key}")))
        .collect()
}

pub fn read(
    store: &Store,
    at: &BTreeSet<String>,
    leases: &BTreeSet<(String, String)>,
    trusted: &Trusted,
) -> Result<Reconciliation, Box<dyn Error>> {
    VOCABULARY.iter().try_fold(
        reconcile(store, at, leases, &trusted.machines, &trusted.keys)?,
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
    pub file: PathBuf,
    pub machine: Machine,
    pub id: String,
}

pub fn person(home: &Path) -> Result<Person, String> {
    let files = [
        "id_mldsa44_ed25519.pub",
        "id_ed25519.pub",
        "id_ecdsa.pub",
        "id_rsa.pub",
    ];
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
        file: if private.is_file() { private } else { public },
        key,
    })
}

pub fn by<T>(me: &Person, act: impl FnOnce(&Key<'_>) -> T) -> T {
    act(&Key {
        id: &me.key,
        signature: &|lines| {
            let mut keygen = Command::new("ssh-keygen")
                .args(["-Y", "sign", "-n", "praxis", "-P", "", "-f"])
                .arg(&me.file)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            keygen
                .stdin
                .take()
                .ok_or_else(|| std::io::Error::other("ssh-keygen spawned without a stdin pipe"))?
                .write_all(lines)?;
            let ended = keygen.wait_with_output()?;
            if ended.status.success() {
                Ok(ended.stdout)
            } else {
                Err(std::io::Error::other(format!(
                    "ssh-keygen -Y sign: {}. A key with a passphrase signs through ssh-agent, after `ssh-add {}`",
                    String::from_utf8_lossy(&ended.stderr).trim(),
                    me.file.display()
                )))
            }
        },
    })
}

#[derive(Clone, Copy)]
pub struct Worker<'a> {
    pub me: &'a Person,
    pub terminal: Option<&'a File>,
}

type Worked = (String, String, String);

pub fn worked(
    store: &mut Store,
    trusted: &Trusted,
    term: &Term,
    worker: &Worker<'_>,
) -> Result<Vec<String>, Box<dyn Error>> {
    let trusted = joined(
        trusted,
        &Trusted {
            keys: BTreeSet::from([worker.me.key.clone()]),
            ..Trusted::default()
        },
    );
    match std::iter::repeat(()).try_fold(Vec::new(), |done: Vec<Worked>, ()| {
        let step = (|| -> Result<Option<Worked>, Box<dyn Error>> {
            let read = read(store, &last(store)?, &leases(store)?, &trusted)?;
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
                Some(bytes) => {
                    let held = lease(store, &claim, &machine)?;
                    let again = crate::read(store, &last(store)?, &BTreeSet::new(), &trusted)?;
                    let pair = (claim.clone(), machine.clone());
                    if again.accept.contains(&pair) || again.reject.contains(&pair) {
                        "signed while it waited for its lease".to_owned()
                    } else {
                        let ran = work::run(
                            &store.dir,
                            bytes,
                            stated,
                            LIMIT,
                            worker.terminal,
                            &held.file,
                        )?;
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
                }
            };
            let line = format!("{} {}: {outcome}", label(&read, &claim), abbrev(&machine));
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

pub fn trusted(home: &Path, tag: &str, me: &Result<Person, String>) -> Result<Trusted, String> {
    let file = tagged(home, tag)?;
    match std::fs::read_to_string(&file) {
        Ok(text) => text.lines().try_fold(Trusted::default(), |trusted, line| {
            match line.split_once(' ') {
                Some(("machine", hash)) => Ok(Trusted {
                    machines: &trusted.machines | &BTreeSet::from([hash.to_owned()]),
                    ..trusted
                }),
                Some(("key", id)) => Ok(Trusted {
                    keys: &trusted.keys | &BTreeSet::from([id.to_owned()]),
                    ..trusted
                }),
                _ => Err(format!(
                    "{}: {line:?} is neither `machine <hash>` nor `key <id>`",
                    file.display()
                )),
            }
        }),
        Err(e) if e.kind() == ErrorKind::NotFound => me
            .as_ref()
            .map(|me| Trusted {
                machines: BTreeSet::from([me.id.clone()]),
                keys: BTreeSet::from([me.key.clone()]),
            })
            .map_err(Clone::clone),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}

pub fn trust(home: &Path, tag: &str, trusted: &Trusted) -> Result<(), String> {
    let file = tagged(home, tag)?;
    file.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::write(
                &file,
                lines(trusted)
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
