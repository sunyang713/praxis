pub mod cli;
pub mod manual;
pub mod mcp;
pub mod strategy;
pub mod tui;
pub mod work;
pub mod wui;

pub use praxis_core::VOCABULARY;
use praxis_core::{Exit, Key, Name, Store, Term, Type, View, context, last, query, sign};
use ssh_key::{HashAlg, PublicKey};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::ops::ControlFlow;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;
use work::End;

pub const LIMIT: Duration = Duration::from_secs(90 * 60);

pub const FIRST_VIEW: &str = "default";

pub fn machines(praxis: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(praxis).map(|found| {
        found
            .ancestors()
            .nth(2)
            .map_or_else(PathBuf::new, |prefix| prefix.join("libexec").join("praxis"))
    })
}

const PERSON: &[u8] = include_bytes!(env!("PRAXIS_PERSON"));

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trusted {
    pub machines: BTreeSet<String>,
    pub keys: BTreeSet<String>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
    pub assigned: BTreeSet<String>,
    pub names: BTreeMap<String, String>,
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
    ])
    .flatten()
    .collect::<Vec<_>>()
    .join(", ")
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
            && !praxis_core::accepted(
                read,
                &(&read.claims.keys().cloned().collect::<BTreeSet<String>>() - claims),
            )
            .contains(id)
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

fn hashed(text: &str) -> Option<String> {
    (text.len() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)))
    .then(|| text.to_owned())
}

fn key_id(line: &str) -> Result<String, ssh_key::Error> {
    PublicKey::from_openssh(line)
        .map(|key| praxis_core::hex(key.fingerprint(HashAlg::Sha256).as_bytes()))
}

pub fn member(text: &str, home: &Path, start: &Path) -> Result<Trusted, String> {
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
                    .map_err(|e| format!("{text}: {e}"))
                    .and_then(|bytes| {
                        match String::from_utf8(bytes.clone())
                            .map_err(|e| e.to_string())
                            .and_then(|line| key_id(&line).map_err(|e| e.to_string()))
                        {
                            Ok(id) => Ok(key(id)),
                            Err(_) => keep(home, &bytes).map(|(hash, _)| machine(hash)),
                        }
                    })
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
        assigned: &trusted.assigned | &other.assigned,
        names: trusted
            .names
            .iter()
            .chain(&other.names)
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect(),
    }
}

pub fn parted(trusted: &Trusted, other: &Trusted) -> Trusted {
    Trusted {
        machines: &trusted.machines - &other.machines,
        keys: &trusted.keys - &other.keys,
        aside: &trusted.aside - &other.aside,
        goals: &trusted.goals - &other.goals,
        assigned: &trusted.assigned - &other.assigned,
        names: trusted
            .names
            .iter()
            .filter(|(id, _)| !other.machines.contains(*id) && !other.keys.contains(*id))
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect(),
    }
}

pub fn lines(trusted: &Trusted) -> Vec<String> {
    let called = |id: &String| {
        trusted
            .names
            .get(id)
            .map_or_else(String::new, |name| format!(" {name}"))
    };
    trusted
        .machines
        .iter()
        .map(|machine| format!("machine {machine}{}", called(machine)))
        .chain(
            trusted
                .keys
                .iter()
                .map(|key| format!("key {key}{}", called(key))),
        )
        .chain(trusted.aside.iter().map(|claim| format!("aside {claim}")))
        .chain(trusted.goals.iter().map(|claim| format!("goal {claim}")))
        .chain(
            trusted
                .assigned
                .iter()
                .map(|machine| format!("assign {machine}")),
        )
        .collect()
}

pub fn read(
    store: &Store,
    at: &BTreeSet<String>,
    trusted: &Trusted,
    key: Option<&str>,
) -> Result<View, Box<dyn Error>> {
    let read = VOCABULARY.iter().try_fold(
        View {
            sets: [("goals".to_owned(), trusted.goals.clone())].into(),
            ..praxis_core::view(
                store,
                at,
                &trusted.machines,
                &trusted.keys,
                &trusted.aside,
            )?
        },
        |read, (name, text)| -> Result<View, Box<dyn Error>> {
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
    )?;
    let owing: BTreeSet<String> = praxis_core::owed(
        &read,
        &read.sets.get("needed").cloned().unwrap_or_default(),
        &trusted.assigned.iter().cloned().collect::<Vec<_>>(),
        key,
    )
    .into_iter()
    .map(|(claim, _)| claim)
    .collect();
    Ok(View {
        sets: read
            .sets
            .clone()
            .into_iter()
            .chain([("work-left".to_owned(), owing)])
            .collect(),
        ..read
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub key: String,
    pub file: PathBuf,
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
        bytes: machine,
        file: if private.is_file() { private } else { public },
        key,
    })
}

pub fn own(me: &Result<Person, String>) -> Option<&str> {
    me.as_ref().ok().map(|me| me.key.as_str())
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
    Failed(End),
    Already,
}

impl std::fmt::Display for Ended {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Signed(Exit::Proved) => f.write_str("proved"),
            Self::Signed(Exit::NotProved) => f.write_str("not proved"),
            Self::Signed(Exit::Declined) => {
                f.write_str("declined, exit 77: the machine does not check a claim of this form")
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
    seen: &View,
    claim: &str,
    (machine, file): (&str, &Path),
    agent: &Agent<'_>,
) -> Result<(Ended, Vec<u8>), Box<dyn Error>> {
    let stated = context(seen, claim).ok_or_else(|| format!("no claim {claim}"))?;
    std::fs::create_dir_all(store.dir.join("lease"))?;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(store.dir.join("lease").join(format!("{claim}-{machine}")))?;
    held.lock()?;
    let none = BTreeSet::new();
    let again = praxis_core::view(store, &last(store)?, &none, &none, &none)?;
    if let Some(ended) = signed(&again, claim, machine, &agent.me.key) {
        Ok((ended, Vec::new()))
    } else {
        let bytes = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        (praxis_core::hash(&bytes) == machine)
            .then_some(())
            .ok_or_else(|| {
                format!(
                    "{}: the file's bytes are not the machine {machine}, so praxis runs nothing. \
                     Remove the file, and name the machine by its file again",
                    file.display()
                )
            })?;
        let ran = work::run(file, stated, LIMIT, agent.terminal, &held)?;
        let ended = match ran.end {
            End::Exit(code) => Exit::ALL
                .into_iter()
                .find(|exit| exit.code() == code.to_string())
                .map_or(Ended::Failed(End::Exit(code)), Ended::Signed),
            end @ (End::Signal(_) | End::Timeout) => Ended::Failed(end),
        };
        if let Ended::Signed(exit) = ended {
            by(agent.me, |by| sign(store, claim, machine, exit, by))?;
        }
        Ok((ended, ran.trace))
    }
}

pub fn told(
    emit: &mut dyn FnMut(&str, &str) -> std::io::Result<()>,
    run: &str,
    said: &str,
    trace: &[u8],
) -> std::io::Result<()> {
    emit(
        &format!("{run}: {said}"),
        &match String::from_utf8_lossy(trace).trim_end() {
            "" => String::new(),
            text => format!("trace of {run}:\n{text}"),
        },
    )
}

pub fn said(read: &View, view: &str, machine: &str, key: &str, ended: Ended) -> String {
    match (
        ended,
        read.machines.contains(machine),
        read.keys.contains(key),
    ) {
        (Ended::Failed(_) | Ended::Already, _, _) | (Ended::Signed(_), true, true) => {
            ended.to_string()
        }
        (Ended::Signed(_), false, true) => format!(
            "{ended}, and the sign does not count in the named view {view}, which does not \
             trust the machine"
        ),
        (Ended::Signed(_), true, false) => format!(
            "{ended}, and the sign does not count in the named view {view}, which does not \
             trust your key"
        ),
        (Ended::Signed(_), false, false) => format!(
            "{ended}, and the sign does not count in the named view {view}, which trusts \
             neither the machine nor your key"
        ),
    }
}

pub struct Owed {
    pub read: View,
    pub claim: String,
    pub machine: String,
}

pub fn left(
    store: &Store,
    trusted: &Trusted,
    queries: &[Term],
    machines: &[String],
    key: &str,
    skipped: &BTreeSet<(String, String)>,
) -> Result<Option<Owed>, Box<dyn Error>> {
    let read = read(store, &last(store)?, trusted, Some(key))?;
    let claims: BTreeSet<String> = if queries.is_empty() {
        read.sets.get("needed").cloned().unwrap_or_default()
    } else {
        queries
            .iter()
            .map(|term| query(&read, term))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .flatten()
            .collect()
    };
    let run = praxis_core::owed(&read, &claims, machines, Some(key))
        .into_iter()
        .find(|run| !skipped.contains(run));
    Ok(run.map(|(claim, machine)| Owed {
        read,
        claim,
        machine,
    }))
}

pub fn worked(
    store: &mut Store,
    trusted: &Trusted,
    view: &str,
    queries: &[Term],
    machines: &[(String, PathBuf)],
    agent: &Agent<'_>,
    emit: &mut dyn FnMut(&str, &str) -> std::io::Result<()>,
) -> Result<usize, Box<dyn Error>> {
    let hashes: Vec<String> = machines.iter().map(|(hash, _)| hash.clone()).collect();
    match std::iter::repeat(()).try_fold(
        BTreeSet::new(),
        |skipped: BTreeSet<(String, String)>, ()| {
            let step = (|| -> Result<Option<(String, String)>, Box<dyn Error>> {
                let Some(Owed {
                    read,
                    claim,
                    machine,
                }) =
                    left(store, trusted, queries, &hashes, &agent.me.key, &skipped)?
                else {
                    return Ok(None);
                };
                let file = machines
                    .iter()
                    .find(|(hash, _)| *hash == machine)
                    .map(|(_, file)| file.clone())
                    .ok_or_else(|| format!("no file of the machine {machine}"))?;
                let (ended, trace) = ran(store, &read, &claim, (&machine, &file), agent)?;
                told(
                    emit,
                    &format!("{} {}", label(&read, &claim), abbrev(&machine)),
                    &said(&read, view, &machine, &agent.me.key, ended),
                    &trace,
                )?;
                Ok(Some((claim, machine)))
            })();
            match step {
                Err(e) => ControlFlow::Break(Err(e)),
                Ok(None) => ControlFlow::Break(Ok(skipped.len())),
                Ok(Some(run)) => ControlFlow::Continue(skipped.into_iter().chain([run]).collect()),
            }
        },
    ) {
        ControlFlow::Break(worked) => worked,
        ControlFlow::Continue(skipped) => Ok(skipped.len()),
    }
}

const MACHINES: &str = ".praxis/machines";

pub const INSTALLED: [&str; 3] = ["solver", "git-entails", "entails"];

pub const ME: &str = "me";

pub fn keep(home: &Path, bytes: &[u8]) -> Result<(String, PathBuf), String> {
    let hash = praxis_core::hash(bytes);
    let folder = home.join(MACHINES);
    let file = folder.join(&hash);
    if file.is_file() {
        Ok((hash, file))
    } else {
        std::fs::create_dir_all(&folder)
            .and_then(|()| {
                std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o555)
                    .open(&file)
            })
            .and_then(|mut written| written.write_all(bytes))
            .or_else(|e| match e.kind() {
                ErrorKind::AlreadyExists => Ok(()),
                _ => Err(e),
            })
            .map(|()| (hash, file.clone()))
            .map_err(|e| format!("{}: {e}", file.display()))
    }
}

fn kept(
    home: &Path,
    me: &Result<Person, String>,
    hash: &str,
) -> Result<(String, PathBuf), String> {
    match me.as_ref().ok().filter(|me| me.id == hash) {
        Some(me) => keep(home, &me.bytes),
        None => {
            let file = home.join(MACHINES).join(hash);
            if file.is_file() {
                Ok((hash.to_owned(), file))
            } else {
                Err(format!(
                    "{}: no such file. Name the machine once by its file, as in `praxis view \
                     assign <file>`, and praxis keeps its bytes there",
                    file.display()
                ))
            }
        }
    }
}

pub fn identified(
    home: &Path,
    me: &Result<Person, String>,
    text: &str,
    start: &Path,
) -> Result<String, String> {
    match (text == ME, hashed(text)) {
        (true, _) => me
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|me| keep(home, &me.bytes))
            .map(|(hash, _)| hash),
        (false, Some(hash)) => Ok(hash),
        (false, None) => std::fs::read(start.join(text))
            .map_err(|e| {
                format!(
                    "{}: {e}. Name a machine by its file, by the 64 digits of its hash, or as \
                     me, your own machine",
                    start.join(text).display()
                )
            })
            .and_then(|bytes| keep(home, &bytes))
            .map(|(hash, _)| hash),
    }
}

pub fn machine(
    home: &Path,
    me: &Result<Person, String>,
    text: &str,
    start: &Path,
) -> Result<(String, PathBuf), String> {
    identified(home, me, text, start).and_then(|hash| kept(home, me, &hash))
}

pub fn assigned(
    home: &Path,
    me: &Result<Person, String>,
    choices: &Trusted,
    installed: &Path,
) -> Result<Vec<(String, PathBuf)>, String> {
    if choices.assigned.is_empty() {
        INSTALLED
            .iter()
            .map(|name| installed.join(name))
            .filter(|file| file.is_file())
            .map(|file| {
                std::fs::read(&file)
                    .map_err(|e| format!("{}: {e}", file.display()))
                    .and_then(|bytes| keep(home, &bytes))
            })
            .collect()
    } else {
        choices
            .assigned
            .iter()
            .map(|hash| kept(home, me, hash))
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
                    (Exit::Declined, true, true) => Some(format!(
                        "the machine {} declined {this}: it does not check a claim of this form",
                        abbrev(machine)
                    )),
                    (Exit::Proved, true, true) | (Exit::NotProved | Exit::Declined, _, _) => None,
                    (Exit::Proved, trusts, _) => Some(format!(
                        "the machine {} proved {this} under the key {}, and this named view \
                         does not trust the {}",
                        abbrev(machine),
                        abbrev(&action.key),
                        if trusts { "key" } else { "machine" }
                    )),
                },
                Type::Sign { .. } | Type::Claim { .. } => None,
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
                "no goal needs {this}, so `praxis work` runs a machine on it only when a query \
                 names it"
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

const VIEWS: &str = ".praxis/views";

fn view_file(home: &Path, view: &str) -> Result<PathBuf, String> {
    if view.contains('/') {
        Ok(PathBuf::from(view))
    } else {
        view.parse::<Name>()
            .map(|name| home.join(VIEWS).join(name.to_string()))
            .map_err(|e| format!("a named view's name is a name: {e}"))
    }
}

fn naming(rest: &str) -> (&str, Option<&str>) {
    rest.split_once(' ').map_or((rest, None), |(id, name)| {
        (id, Some(name.trim()).filter(|name| !name.is_empty()))
    })
}

fn renamed(
    names: &BTreeMap<String, String>,
    id: &str,
    name: Option<&str>,
) -> BTreeMap<String, String> {
    names
        .iter()
        .map(|(held, called)| (held.clone(), called.clone()))
        .chain(name.map(|given| (id.to_owned(), given.to_owned())))
        .collect()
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
                        Some(("machine", rest)) => {
                            let (hash, name) = naming(rest);
                            Ok(Trusted {
                                machines: &trusted.machines | &BTreeSet::from([hash.to_owned()]),
                                names: renamed(&trusted.names, hash, name),
                                ..trusted
                            })
                        }
                        Some(("key", rest)) => {
                            let (id, name) = naming(rest);
                            Ok(Trusted {
                                keys: &trusted.keys | &BTreeSet::from([id.to_owned()]),
                                names: renamed(&trusted.names, id, name),
                                ..trusted
                            })
                        }
                        Some(("aside", id)) => Ok(Trusted {
                            aside: &trusted.aside | &BTreeSet::from([id.to_owned()]),
                            ..trusted
                        }),
                        Some(("goal", id)) => Ok(Trusted {
                            goals: &trusted.goals | &BTreeSet::from([id.to_owned()]),
                            ..trusted
                        }),
                        Some(("assign", hash)) => Ok(Trusted {
                            assigned: &trusted.assigned | &BTreeSet::from([hash.to_owned()]),
                            ..trusted
                        }),
                        _ => Err(format!(
                            "{}: {line:?} is none of `machine <hash> [<name>]`, \
                             `key <id> [<name>]`, `aside <id>`, `goal <id>`, and `assign <hash>`",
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
