pub mod cli;
pub mod manual;
pub mod mcp;
pub mod strategy;
pub mod tui;
pub mod work;
pub mod wui;

use praxis_core::{
    Claim, Exit, Key, Machine, Name, Store, Term, Type, View, context, last, lease, leases, query,
    sign,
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

pub const FIRST_VIEW: &str = "default";

const PERSON: &[u8] = include_bytes!(env!("PRAXIS_PERSON"));

pub const VOCABULARY: [(&str, &str); 10] = [
    (
        "revised",
        "(union (intersect (accepted *) \
         (image (minus (closure revises) (converse (closure revises))) (accepted *))) \
         (intersect (minus * (accepted *)) \
         (union (image (minus (closure revises) (converse (closure revises))) *) \
         (image (closure revises) (accepted *)))))",
    ),
    ("current", "(minus * revised)"),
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
    (
        "needed",
        "(union goals (image (closure (union (converse conclusion) premise)) \
         (minus goals (image (converse premise) *))))",
    ),
    ("work-left", "(minus needed (union accepted aside))"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trusted {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
    pub order: Vec<String>,
}

pub fn abbrev(id: &str) -> String {
    format!("{id:.8}")
}

pub fn label(read: &View, id: &str) -> String {
    read.numbers
        .get(id)
        .map_or_else(|| abbrev(id), |n| format!("px-{n}"))
}

pub fn named(read: &View, name: &str) -> Result<String, String> {
    read.claims
        .keys()
        .find(|id| *id == name || label(read, id) == name)
        .cloned()
        .ok_or_else(|| format!("no claim {name}"))
}

pub fn state(read: &View, id: &str) -> String {
    let within = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    if within("revised") {
        let revisions = praxis_core::revisions(read);
        revisions
            .iter()
            .find(|(revision, revised)| {
                revised == id && !revisions.contains(&(revised.clone(), revision.clone()))
            })
            .map_or_else(
                || "revised".to_owned(),
                |(revision, _)| format!("revised by {}", label(read, revision)),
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
            read.aside.contains(id).then(|| "set aside".to_owned()),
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

pub fn without(read: &View, id: &str) -> Vec<(&'static str, BTreeSet<String>)> {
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

pub fn counted(read: &View, machine: &str) -> String {
    let contested = read.sets.get("contested").cloned().unwrap_or_default();
    let by = |signed: &BTreeSet<(String, String)>| -> BTreeSet<String> {
        signed
            .iter()
            .filter(|(_, of)| of == machine)
            .map(|(claim, _)| claim.clone())
            .collect()
    };
    let (accepts, rejects) = (by(&read.accept), by(&read.reject));
    format!(
        "{} and {}, {} of them on contested claims",
        plural(accepts.len(), "accept"),
        plural(rejects.len(), "reject"),
        accepts.intersection(&contested).count() + rejects.intersection(&contested).count()
    )
}

pub fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

pub fn labels<'a>(read: &View, ids: impl IntoIterator<Item = &'a String>) -> String {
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

pub fn first_line(statement: &[u8]) -> String {
    let text = String::from_utf8_lossy(statement);
    text.trim_end().split_once('\n').map_or_else(
        || text.trim_end().to_owned(),
        |(line, _)| format!("{line} …"),
    )
}

pub fn listed(read: &View, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {id}"),
        |entry| {
            format!(
                "{} [{}] {}",
                label(read, id),
                state(read, id),
                match (entry.premises.is_empty(), &entry.conclusion) {
                    (true, _) => first_line(&entry.statement),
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

pub fn unaccepted(read: &View, named: &str, id: &str) -> Vec<String> {
    let within = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let awaited = |ids: Vec<&String>| {
        let missing: Vec<&String> = ids
            .into_iter()
            .filter(|id| !within("accepted", id))
            .collect();
        (!missing.is_empty()).then(|| {
            format!(
                "{} {} accepted",
                labels(read, missing.iter().copied()),
                if missing.len() == 1 { "is" } else { "are" }
            )
        })
    };
    let Some(entry) = read
        .claims
        .get(id)
        .filter(|_| !within("accepted", id) && !within("revised", id))
    else {
        return Vec::new();
    };
    let removed: BTreeSet<&String> = read
        .actions
        .iter()
        .flat_map(|action| match &action.r#type {
            Type::Withdraw { assigns } => assigns.iter().collect(),
            Type::Claim { .. } | Type::Revise { .. } | Type::Assign { .. } | Type::Sign { .. } => {
                Vec::new()
            }
        })
        .collect();
    let this = label(read, id);
    let assigned: Vec<String> = read
        .assignment
        .iter()
        .filter(|(on, _)| on == id)
        .map(|pair| {
            format!(
                "the machine {} {} {this}",
                abbrev(&pair.1),
                if read.reject.contains(pair) {
                    "did not prove"
                } else {
                    "has not run on"
                }
            )
        })
        .chain(
            read.actions
                .iter()
                .filter(|action| !removed.contains(&action.id))
                .filter_map(|action| match &action.r#type {
                    Type::Assign { claim, machine } => {
                        (claim == id && !read.machines.contains(machine)).then_some(machine)
                    }
                    Type::Claim { .. }
                    | Type::Revise { .. }
                    | Type::Withdraw { .. }
                    | Type::Sign { .. } => None,
                })
                .collect::<BTreeSet<&String>>()
                .into_iter()
                .map(|machine| {
                    format!(
                        "the machine {} is assigned to {this}, but the named view {named} does \
                         not include that machine; to add the machine, the person runs \
                         `praxis trust{} {machine}`",
                        abbrev(machine),
                        if named == FIRST_VIEW {
                            String::new()
                        } else {
                            format!(" --view {named}")
                        }
                    )
                }),
        )
        .collect();
    let derived: Vec<String> = if entry.premises.is_empty() {
        let concluding: Vec<String> = read
            .conclusion
            .iter()
            .filter(|(claim, concluded)| concluded == id && !within("revised", claim))
            .filter_map(|(claim, _)| {
                awaited(
                    std::iter::once(claim)
                        .chain(
                            read.premise
                                .iter()
                                .filter(|(of, _)| of == claim)
                                .map(|(_, premise)| premise),
                        )
                        .collect(),
                )
                .map(|awaited| format!("derived from {} once {awaited}", label(read, claim)))
            })
            .collect();
        if concluding.is_empty() {
            vec![format!("no claim concludes {this}")]
        } else {
            concluding
        }
    } else {
        awaited(entry.premises.iter().collect())
            .filter(|_| !assigned.is_empty())
            .map(|awaited| format!("`praxis work` runs {this} once {awaited}"))
            .into_iter()
            .collect()
    };
    if assigned.is_empty() {
        vec![format!("no machine is assigned to {this}")]
    } else {
        assigned
    }
    .into_iter()
    .chain(derived)
    .collect()
}

fn hashed(text: &str) -> Option<String> {
    (text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
    .then(|| text.to_owned())
}

pub fn machine(
    store: &Store,
    me: &Result<Person, String>,
    text: &str,
    start: &Path,
) -> Result<Machine, Box<dyn Error>> {
    match hashed(text) {
        None => std::fs::read(start.join(text))
            .map(Machine::Bytes)
            .map_err(|e| {
                format!(
                    "{}: {e}. Name a machine by its file, or by the 64-digit hash of your own \
                     machine or of a machine whose bytes are in the store",
                    start.join(text).display()
                )
                .into()
            }),
        Some(hash) => match me.as_ref().ok().filter(|me| me.id == hash) {
            Some(me) => Ok(me.machine.clone()),
            None => {
                if praxis_core::view(
                    store,
                    &last(store)?,
                    &BTreeSet::new(),
                    &BTreeSet::from([hash.clone()]),
                    &BTreeSet::new(),
                    &BTreeSet::new(),
                )?
                .bytes
                .contains_key(&hash)
                {
                    Ok(Machine::Hash(hash))
                } else {
                    Err(format!(
                        "no bytes of the machine {hash} in the store: name the machine's file"
                    )
                    .into())
                }
            }
        },
    }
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
        aside: &trusted.aside | &other.aside,
        goals: &trusted.goals | &other.goals,
        order: trusted
            .order
            .iter()
            .chain(
                other
                    .order
                    .iter()
                    .filter(|machine| !trusted.order.contains(machine)),
            )
            .cloned()
            .collect(),
    }
}

pub fn parted(trusted: &Trusted, other: &Trusted) -> Trusted {
    Trusted {
        machines: &trusted.machines - &other.machines,
        keys: &trusted.keys - &other.keys,
        aside: &trusted.aside - &other.aside,
        goals: &trusted.goals - &other.goals,
        order: trusted
            .order
            .iter()
            .filter(|machine| !other.order.contains(machine))
            .cloned()
            .collect(),
    }
}

pub fn lines(trusted: &Trusted) -> Vec<String> {
    trusted
        .machines
        .iter()
        .map(|machine| format!("machine {machine}"))
        .chain(trusted.keys.iter().map(|key| format!("key {key}")))
        .chain(trusted.aside.iter().map(|claim| format!("aside {claim}")))
        .chain(trusted.goals.iter().map(|claim| format!("goal {claim}")))
        .chain(
            trusted
                .order
                .iter()
                .map(|machine| format!("order {machine}")),
        )
        .collect()
}

pub fn read(
    store: &Store,
    at: &BTreeSet<String>,
    leases: &BTreeSet<(String, String)>,
    trusted: &Trusted,
) -> Result<View, Box<dyn Error>> {
    VOCABULARY.iter().try_fold(
        View {
            sets: [("goals".to_owned(), trusted.goals.clone())].into(),
            ..praxis_core::view(
                store,
                at,
                leases,
                &trusted.machines,
                &trusted.keys,
                &trusted.aside,
            )?
        },
        |read, (name, text)| {
            let members = query(&read, &text.parse::<Term>()?)?.into_iter().collect();
            Ok(View {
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
    pub bytes: Vec<u8>,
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
                "no SSH key to sign with: {} holds none of {}. Make one with \
                 `ssh-keygen -t ed25519`, or name one kept elsewhere with `--key FILE`",
                home.join(".ssh").display(),
                files.join(", ")
            )
        })?;
    from_key(&public)
}

pub fn from_key(file: &Path) -> Result<Person, String> {
    let public = if file.extension().is_some_and(|extension| extension == "pub") {
        file.to_owned()
    } else {
        PathBuf::from(
            [file.as_os_str(), std::ffi::OsStr::new(".pub")].join(std::ffi::OsStr::new("")),
        )
    };
    let key = std::fs::read_to_string(&public)
        .map_err(|e| e.to_string())
        .and_then(|line| key_id(&line).map_err(|e| e.to_string()))
        .map_err(|e| format!("{}: {e}", public.display()))?;
    let machine = [PERSON, key.as_bytes()].concat();
    let private = public.with_extension("");
    Ok(Person {
        id: praxis_core::hash(&machine),
        bytes: machine.clone(),
        machine: Machine::Bytes(machine),
        file: if private.is_file() { private } else { public },
        key,
    })
}

pub fn started(
    verb: &str,
    args: &[String],
    home: &Path,
    start: &Path,
) -> Result<(PathBuf, Result<Person, String>), String> {
    args.chunks(2).try_fold(
        (praxis_core::discover(start, home).to_owned(), person(home)),
        |(dir, me), pair| match pair {
            [flag, dir] if flag == "--store" => Ok((PathBuf::from(dir), me)),
            [flag, file] if flag == "--key" => Ok((dir, from_key(&start.join(file)))),
            _ => Err(format!("usage: praxis {verb} [--store DIR] [--key FILE]")),
        },
    )
}

pub fn by<T>(me: &Person, write: impl FnOnce(&Key<'_>) -> T) -> T {
    write(&Key {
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
                    "ssh-keygen -Y sign: {}. If the key has a passphrase, add the key to ssh-agent with `ssh-add {}`",
                    String::from_utf8_lossy(&ended.stderr).trim(),
                    me.file.display()
                )))
            }
        },
    })
}

#[derive(Clone, Copy)]
pub struct Agent<'a> {
    pub me: &'a Person,
    pub terminal: Option<&'a File>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ended {
    Signed(Exit),
    Unchecked,
    Failed(End),
    Already,
}

impl std::fmt::Display for Ended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Signed(Exit::Proved) => f.write_str("proved"),
            Self::Signed(Exit::NotProved) => f.write_str("not proved"),
            Self::Unchecked => {
                f.write_str("no sign, exit 77: the machine does not check a claim of this form")
            }
            Self::Failed(end) => write!(f, "no sign, {end}"),
            Self::Already => {
                f.write_str("no sign: your key has already signed an exit of this machine on it")
            }
        }
    }
}

fn signed(read: &View, claim: &str, machine: &str, key: &str) -> Option<Ended> {
    read.actions
        .iter()
        .any(|action| {
            matches!(
                &action.r#type,
                Type::Sign { claim: on, machine: of, .. } if on == claim && of == machine
            ) && (action.key == key
                || (read.machines.contains(machine) && read.keys.contains(&action.key)))
        })
        .then_some(Ended::Already)
}

pub fn ran(
    store: &mut Store,
    claims: &BTreeMap<String, Claim>,
    claim: &str,
    (machine, bytes): (&str, &[u8]),
    agent: &Agent<'_>,
) -> Result<(Ended, Vec<u8>), Box<dyn Error>> {
    let stated = context(claims, claim).ok_or_else(|| format!("no claim {claim}"))?;
    let held = lease(store, claim, machine)?;
    let none = BTreeSet::new();
    let again = praxis_core::view(store, &last(store)?, &BTreeSet::new(), &none, &none, &none)?;
    if let Some(ended) = signed(&again, claim, machine, &agent.me.key) {
        Ok((ended, Vec::new()))
    } else {
        let ran = work::run(
            &store.dir,
            bytes,
            stated,
            LIMIT,
            agent.terminal,
            &held.file,
        )?;
        let exit = |store: &mut Store, exit: Exit| {
            by(agent.me, |by| {
                sign(store, claim, &Machine::Hash(machine.to_owned()), exit, by)
            })
            .map(|_| Ended::Signed(exit))
        };
        let ended = match ran.end {
            End::Exit(0) => exit(store, Exit::Proved)?,
            End::Exit(1) => exit(store, Exit::NotProved)?,
            End::Exit(77) => Ended::Unchecked,
            end @ (End::Exit(_) | End::Signal(_) | End::Timeout) => Ended::Failed(end),
        };
        Ok((ended, ran.trace))
    }
}

pub fn told(
    emit: &mut dyn FnMut(&str, &str) -> std::io::Result<()>,
    run: &str,
    ended: Ended,
    trace: &[u8],
) -> std::io::Result<()> {
    emit(
        &format!("{run}: {ended}"),
        &match String::from_utf8_lossy(trace).trim_end() {
            "" => String::new(),
            text => format!("trace of {run}:\n{text}"),
        },
    )
}

pub fn worked(
    store: &mut Store,
    trusted: &Trusted,
    order: &[(String, Vec<u8>)],
    term: &Term,
    agent: &Agent<'_>,
    emit: &mut dyn FnMut(&str, &str) -> std::io::Result<()>,
) -> Result<usize, Box<dyn Error>> {
    match std::iter::repeat(()).try_fold(
        (BTreeSet::new(), 0_usize),
        |(done, runs): (BTreeSet<String>, usize), ()| {
            let step = (|| -> Result<Option<(String, usize)>, Box<dyn Error>> {
                let read = read(store, &last(store)?, &leases(store)?, trusted)?;
                let named: BTreeSet<String> = query(&read, term)?.into_iter().collect();
                let Some(claim) = read
                    .order
                    .iter()
                    .find(|claim| {
                        named.contains(*claim)
                            && !done.contains(*claim)
                            && read
                                .sets
                                .get("work-left")
                                .is_some_and(|left| left.contains(*claim))
                    })
                    .cloned()
                else {
                    return Ok(None);
                };
                let this = label(&read, &claim);
                let checked = order.iter().try_fold(0_usize, |count, (machine, bytes)| {
                    if signed(&read, &claim, machine, &agent.me.key).is_some() {
                        ControlFlow::Break(Ok(count))
                    } else {
                        match ran(store, &read.claims, &claim, (machine, bytes), agent) {
                            Err(e) => ControlFlow::Break(Err(e)),
                            Ok((Ended::Unchecked, _)) => ControlFlow::Continue(count),
                            Ok((ended, trace)) => ControlFlow::Break(
                                told(
                                    emit,
                                    &format!("{this} {}", abbrev(machine)),
                                    ended,
                                    &trace,
                                )
                                .map(|()| count + 1)
                                .map_err(Box::<dyn Error>::from),
                            ),
                        }
                    }
                });
                match checked {
                    ControlFlow::Break(count) => count,
                    ControlFlow::Continue(count) => emit(
                        &format!("{this}: no machine of the order checks a claim of this form"),
                        "",
                    )
                    .map(|()| count)
                    .map_err(Box::<dyn Error>::from),
                }
                .map(|count| Some((claim, count)))
            })();
            match step {
                Err(e) => ControlFlow::Break(Err(e)),
                Ok(None) => ControlFlow::Break(Ok(runs)),
                Ok(Some((claim, count))) => ControlFlow::Continue((
                    done.into_iter().chain([claim]).collect(),
                    runs + count,
                )),
            }
        },
    ) {
        ControlFlow::Break(worked) => worked,
        ControlFlow::Continue((_, runs)) => Ok(runs),
    }
}

const MACHINES: &str = ".local/share/praxis/machines";

pub const ORDER: [&str; 3] = ["solver", "git-entails", "entails"];

pub fn keep(home: &Path, bytes: &[u8]) -> Result<String, String> {
    let hash = praxis_core::hash(bytes);
    let file = home.join(MACHINES).join(&hash);
    if file.is_file() {
        Ok(hash)
    } else {
        std::fs::create_dir_all(home.join(MACHINES))
            .and_then(|()| std::fs::write(&file, bytes))
            .map(|()| hash)
            .map_err(|e| format!("{}: {e}", file.display()))
    }
}

fn kept(home: &Path, me: &Result<Person, String>, hash: &str) -> Result<Vec<u8>, String> {
    match me.as_ref().ok().filter(|me| me.id == hash) {
        Some(me) => Ok(me.bytes.clone()),
        None => {
            let file = home.join(MACHINES).join(hash);
            std::fs::read(&file)
                .map_err(|e| {
                    format!(
                        "{}: {e}. Name the machine by its file: `praxis order` keeps the bytes \
                         of each machine of a machine order there",
                        file.display()
                    )
                })
                .and_then(|bytes| {
                    if praxis_core::hash(&bytes) == hash {
                        Ok(bytes)
                    } else {
                        Err(format!(
                            "{}: the file's bytes are not the machine {hash}",
                            file.display()
                        ))
                    }
                })
        }
    }
}

pub fn chosen(
    home: &Path,
    me: &Result<Person, String>,
    text: &str,
    start: &Path,
) -> Result<(String, Vec<u8>), String> {
    match hashed(text) {
        Some(hash) => kept(home, me, &hash).map(|bytes| (hash, bytes)),
        None => std::fs::read(start.join(text))
            .map(|bytes| (praxis_core::hash(&bytes), bytes))
            .map_err(|e| {
                format!(
                    "{}: {e}. Name a machine by its file, or by the 64-digit hash of your own \
                     machine or of a machine of a machine order",
                    start.join(text).display()
                )
            }),
    }
}

pub fn ordered(
    home: &Path,
    me: &Result<Person, String>,
    choices: &Trusted,
    installed: &Path,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    if choices.order.is_empty() {
        ORDER
            .iter()
            .map(|name| installed.join(name))
            .filter(|file| file.is_file())
            .map(|file| {
                std::fs::read(&file)
                    .map(|bytes| (praxis_core::hash(&bytes), bytes))
                    .map_err(|e| format!("{}: {e}", file.display()))
            })
            .collect()
    } else {
        choices
            .order
            .iter()
            .map(|hash| kept(home, me, hash).map(|bytes| (hash.clone(), bytes)))
            .collect()
    }
}

pub fn waits(read: &View, id: &str) -> Vec<String> {
    let within = |set: &str, id: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let this = label(read, id);
    if within("accepted", id) || !read.claims.contains_key(id) {
        Vec::new()
    } else {
        let aside: Vec<String> = read
            .aside
            .contains(id)
            .then(|| format!("{this} is set aside in this named view"))
            .into_iter()
            .collect();
        let signs: Vec<String> = read
            .actions
            .iter()
            .filter_map(|action| match &action.r#type {
                Type::Sign {
                    claim,
                    machine,
                    exit,
                } if claim == id => match (
                    exit,
                    read.machines.contains(machine),
                    read.keys.contains(&action.key),
                ) {
                    (Exit::NotProved, true, true) => {
                        Some(format!("the machine {} did not prove {this}", abbrev(machine)))
                    }
                    (Exit::Proved, true, true) | (Exit::NotProved, _, _) => None,
                    (Exit::Proved, trusts, _) => Some(format!(
                        "the machine {} proved {this} under the key {}, and this named view \
                         does not trust the {}",
                        abbrev(machine),
                        abbrev(&action.key),
                        if trusts { "key" } else { "machine" }
                    )),
                },
                Type::Sign { .. }
                | Type::Claim { .. }
                | Type::Revise { .. }
                | Type::Assign { .. }
                | Type::Withdraw { .. } => None,
            })
            .collect();
        let derived: Vec<String> = read
            .conclusion
            .iter()
            .filter(|(_, concluded)| concluded == id)
            .map(|(claim, _)| {
                let missing: Vec<&String> = std::iter::once(claim)
                    .chain(
                        read.premise
                            .iter()
                            .filter(|(of, _)| of == claim)
                            .map(|(_, premise)| premise),
                    )
                    .filter(|needed| !within("accepted", needed))
                    .collect();
                format!(
                    "derived from {} once {} {} accepted",
                    label(read, claim),
                    labels(read, missing.iter().copied()),
                    if missing.len() == 1 { "is" } else { "are" }
                )
            })
            .collect();
        let needed = if within("needed", id) {
            Vec::new()
        } else {
            vec![format!(
                "no goal needs {this}, so `praxis work` does not run a machine on it"
            )]
        };
        aside
            .into_iter()
            .chain(signs)
            .chain(derived)
            .chain(needed)
            .collect()
    }
}

const VIEWS: &str = ".config/praxis/views";

fn view_file(home: &Path, view: &str) -> Result<PathBuf, String> {
    if view.contains('/') {
        Ok(PathBuf::from(view))
    } else {
        view.parse::<Name>()
            .map(|name| home.join(VIEWS).join(name.to_string()))
            .map_err(|e| format!("a named view's name is a name: {e}"))
    }
}

pub fn trusted(home: &Path, view: &str, me: &Result<Person, String>) -> Result<Trusted, String> {
    let file = view_file(home, view)?;
    match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound && !view.contains('/') => me
            .as_ref()
            .map(|me| Trusted {
                machines: BTreeSet::from([me.id.clone()]),
                keys: BTreeSet::from([me.key.clone()]),
                ..Trusted::default()
            })
            .map_err(Clone::clone),
        read => read
            .map_err(|e| format!("{}: {e}", file.display()))
            .and_then(|text| {
                text.lines().try_fold(Trusted::default(), |trusted, line| {
                    match line.split_once(' ') {
                        Some(("machine", hash)) => Ok(Trusted {
                            machines: &trusted.machines | &BTreeSet::from([hash.to_owned()]),
                            ..trusted
                        }),
                        Some(("key", id)) => Ok(Trusted {
                            keys: &trusted.keys | &BTreeSet::from([id.to_owned()]),
                            ..trusted
                        }),
                        Some(("aside", id)) => Ok(Trusted {
                            aside: &trusted.aside | &BTreeSet::from([id.to_owned()]),
                            ..trusted
                        }),
                        Some(("goal", id)) => Ok(Trusted {
                            goals: &trusted.goals | &BTreeSet::from([id.to_owned()]),
                            ..trusted
                        }),
                        Some(("order", hash)) => Ok(Trusted {
                            order: trusted
                                .order
                                .iter()
                                .cloned()
                                .chain([hash.to_owned()])
                                .collect(),
                            ..trusted
                        }),
                        _ => Err(format!(
                            "{}: {line:?} is none of `machine <hash>`, `key <id>`, \
                             `aside <id>`, `goal <id>`, and `order <hash>`",
                            file.display()
                        )),
                    }
                })
            }),
    }
}

pub fn trust(home: &Path, view: &str, trusted: &Trusted) -> Result<(), String> {
    let file = view_file(home, view)?;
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

pub fn moved(
    home: &Path,
    person: &Result<Person, String>,
    key: &str,
    revised: &[String],
    revision: &str,
) -> Result<Vec<String>, String> {
    named_views(home)
        .into_iter()
        .try_fold(Vec::new(), |moved, named| {
            let before = trusted(home, &named, person)?;
            if before.keys.contains(key)
                && revised.iter().any(|prefix| {
                    before
                        .machines
                        .iter()
                        .any(|machine| machine.starts_with(prefix.as_str()))
                })
            {
                trust(
                    home,
                    &named,
                    &joined(
                        &before,
                        &Trusted {
                            machines: BTreeSet::from([revision.to_owned()]),
                            ..Trusted::default()
                        },
                    ),
                )?;
                Ok(moved.into_iter().chain([named]).collect())
            } else {
                Ok(moved)
            }
        })
}

pub fn named_views(home: &Path) -> Vec<String> {
    std::fs::read_dir(home.join(VIEWS))
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            entry
                .ok()
                .and_then(|entry| entry.file_name().into_string().ok())
        })
        .chain([FIRST_VIEW.to_owned()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
