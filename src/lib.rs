pub mod cli;
pub mod manual;
pub mod mcp;
pub mod strategy;
pub mod tui;
pub mod work;
pub mod wui;

pub use praxis_core::VOCABULARY;
use fips205::slh_dsa_sha2_128s::PrivateKey;
use fips205::traits::{SerDes, Signer as _};
use praxis_core::{Exit, Key, Name, Store, Term, View, context, last, query, sign};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::File;
use std::io::ErrorKind;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trusted {
    pub keys: BTreeSet<String>,
    pub limits: BTreeSet<(String, String)>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
    pub assigned: BTreeSet<String>,
    pub machines: BTreeMap<String, String>,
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
        || format!("key {id}"),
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

pub(crate) fn trusting<R>(
    text: &str,
    key: impl FnOnce(Trusted) -> R,
    other: impl FnOnce(String) -> R,
) -> R {
    if text.chars().count() == 64
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
    {
        key(Trusted {
            keys: BTreeSet::from([text.to_owned()]),
            ..Trusted::default()
        })
    } else {
        other(format!(
            "{text:?} is no key: a key is 64 lowercase hexadecimal digits, as `praxis key \
             --public NAME` prints it"
        ))
    }
}

pub fn joined(trusted: &Trusted, other: &Trusted) -> Trusted {
    let free = |side: &Trusted| -> BTreeSet<String> {
        &side.keys
            - &side
                .limits
                .iter()
                .map(|(key, _)| key.clone())
                .collect::<BTreeSet<String>>()
    };
    let unlimited = &free(trusted) | &free(other);
    Trusted {
        machines: trusted
            .machines
            .iter()
            .chain(&other.machines)
            .map(|(key, hash)| (key.clone(), hash.clone()))
            .collect(),
        keys: &trusted.keys | &other.keys,
        limits: trusted
            .limits
            .union(&other.limits)
            .filter(|(key, _)| !unlimited.contains(key))
            .cloned()
            .collect(),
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
        machines: trusted
            .machines
            .iter()
            .filter(|(key, _)| !other.machines.contains_key(*key))
            .map(|(key, hash)| (key.clone(), hash.clone()))
            .collect(),
        keys: &trusted.keys - &other.keys,
        limits: trusted
            .limits
            .iter()
            .filter(|(key, _)| !other.keys.contains(key))
            .cloned()
            .collect(),
        aside: &trusted.aside - &other.aside,
        goals: &trusted.goals - &other.goals,
        assigned: &trusted.assigned - &other.assigned,
        names: trusted
            .names
            .iter()
            .filter(|(id, _)| !other.keys.contains(*id))
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect(),
    }
}

pub fn lines(trusted: &Trusted) -> Vec<String> {
    let called = |id: &String| match trusted.names.get(id) {
        Some(name) => format!(" {name}"),
        None => String::new(),
    };
    trusted
        .keys
        .iter()
        .map(|key| format!("trust {key}{}", called(key)))
        .chain(
            trusted
                .limits
                .iter()
                .map(|(key, id)| format!("to {key} {id}")),
        )
        .chain(trusted.aside.iter().map(|claim| format!("aside {claim}")))
        .chain(trusted.goals.iter().map(|claim| format!("goal {claim}")))
        .chain(trusted.assigned.iter().map(|key| format!("assign {key}")))
        .chain(
            trusted
                .machines
                .iter()
                .map(|(key, hash)| format!("machine {key} {hash}")),
        )
        .collect()
}

pub fn read(
    store: &Store,
    at: &BTreeSet<String>,
    trusted: &Trusted,
) -> Result<View, Box<dyn Error>> {
    match praxis_core::view(store, at, &trusted.keys, &trusted.limits, &trusted.aside) {
        Err(e) => Err(e.into()),
        Ok(seen) => {
            let named = VOCABULARY.iter().try_fold(
                View {
                    sets: [("goals".to_owned(), trusted.goals.clone())].into(),
                    ..seen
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
            );
            match named {
                Err(e) => Err(e),
                Ok(read) => {
                    let owing: BTreeSet<String> = praxis_core::owed(
                        &read,
                        &read.sets.get("needed").cloned().unwrap_or_default(),
                        &trusted.assigned.iter().cloned().collect::<Vec<_>>(),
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
            }
        }
    }
}

const KEYS: &str = ".praxis/keys";

pub type Disk<'a> = &'a dyn Fn(&Path) -> (Vec<Vec<u8>>, String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub key: String,
    pub private: Vec<u8>,
}

fn keyed<R>(
    file: &Path,
    private: &[u8],
    found: impl FnOnce(Person) -> R,
    missing: impl FnOnce(String) -> R,
) -> R {
    match private.len() {
        64 => found(Person {
            key: praxis_core::hex(&private.iter().skip(32).copied().collect::<Vec<u8>>()),
            private: private.to_vec(),
        }),
        length => missing(format!(
            "{} has {length} bytes, and a private key of SLH-DSA-SHA2-128s has 64",
            file.display()
        )),
    }
}

pub fn signer<R>(
    dir: &Path,
    name: &str,
    disk: Disk<'_>,
    found: impl FnOnce(Person) -> R,
    missing: impl FnOnce(String) -> R,
) -> R {
    let file = dir.join(KEYS).join(name);
    match (
        name.chars().count(),
        name.chars().take(1).any(|c| c.is_ascii_lowercase())
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
    ) {
        (0, _) => missing(
            "no private key signs this write: name one in the store's folder with `--key \
             NAME`, as `praxis key NAME` makes it"
                .to_owned(),
        ),
        (_, true) => {
            let (privates, why) = disk(&file);
            match privates.as_slice() {
                [private] => keyed(&file, private, found, missing),
                _ => missing(format!("{why}. Make the key with `praxis key {name}`")),
            }
        }
        (_, false) => missing(format!(
            "{name:?} is no name of a private key: a name is a lowercase letter, then lowercase \
             letters, digits, and -"
        )),
    }
}

pub fn by<T>(me: &Person, write: impl FnOnce(&Key<'_>) -> T) -> T {
    write(&Key {
        id: &me.key,
        signature: &|stated| {
            PrivateKey::try_from_bytes(&<[u8; 64]>::try_from(me.private.as_slice()).unwrap())
                .unwrap()
                .try_sign(stated, &[], false)
                .unwrap()
                .to_vec()
        },
    })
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
                f.write_str("no sign: the machine's key has already signed an exit on it")
            }
        }
    }
}

pub(crate) fn ran(
    store: &mut Store,
    seen: &View,
    claim: &str,
    machine: &Assigned,
    terminal: Option<&File>,
) -> Result<(Ended, Vec<u8>), Box<dyn Error>> {
    let stated = context(seen, claim).ok_or_else(|| format!("no claim {claim}"))?;
    std::fs::create_dir_all(store.dir.join("lease"))?;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(store.dir.join("lease").join(format!("{claim}-{}", machine.key)))?;
    held.lock()?;
    let none = BTreeSet::new();
    let again = praxis_core::view(store, &last(store)?, &none, &BTreeSet::new(), &none).unwrap();
    let pair = BTreeSet::from([(claim.to_owned(), machine.key.clone())]);
    if again
        .actions
        .iter()
        .any(|action| pair.contains(&(action.claim.clone(), action.key.clone())))
    {
        Ok((Ended::Already, Vec::new()))
    } else {
        let file = store.dir.join("machines").join(&machine.hash);
        let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        (praxis_core::hash(&bytes) == machine.hash)
            .then_some(())
            .ok_or_else(|| {
                format!(
                    "{}: the file's bytes are not the program {}, so praxis runs nothing. \
                     Remove the file, and add the program with `praxis view machine <program>`",
                    file.display(),
                    machine.hash
                )
            })?;
        let ran = work::run(&file, stated, LIMIT, terminal, &held)?;
        let ended = match ran.end {
            End::Exit(code) => Exit::ALL
                .into_iter()
                .find(|exit| exit.code() == code.to_string())
                .map_or(Ended::Failed(End::Exit(code)), Ended::Signed),
            end @ (End::Signal(_) | End::Timeout) => Ended::Failed(end),
        };
        if let Ended::Signed(exit) = ended {
            by(&machine.me, |by| sign(store, claim, exit, by))?;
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

pub fn said(read: &View, view: &str, key: &str, ended: Ended) -> String {
    let bounded: BTreeSet<String> = read.limits.iter().map(|(of, _)| of.clone()).collect();
    match (ended, read.keys.contains(key), bounded.contains(key)) {
        (Ended::Failed(_) | Ended::Already, _, _) | (Ended::Signed(_), true, false) => {
            ended.to_string()
        }
        (Ended::Signed(_), true, true) => format!(
            "{ended}, and the sign does not count in the named view {view}, which limits the \
             machine's key to actions that the log had before this sign"
        ),
        (Ended::Signed(_), false, _) => format!(
            "{ended}, and the sign does not count in the named view {view}, which does not \
             trust the machine's key"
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
    skipped: &BTreeSet<(String, String)>,
) -> Result<Option<Owed>, Box<dyn Error>> {
    let read = read(store, &last(store)?, trusted)?;
    let read = View {
        claims: read
            .claims
            .clone()
            .into_iter()
            .chain(store.given.iter().map(|entry| (entry.id(), entry.clone())))
            .collect(),
        order: read
            .order
            .iter()
            .cloned()
            .chain(
                store
                    .given
                    .iter()
                    .map(praxis_core::Claim::id)
                    .filter(|id| !read.claims.contains_key(id)),
            )
            .collect(),
        ..read
    };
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
    let run = praxis_core::owed(&read, &claims, machines)
        .into_iter()
        .find(|run| !skipped.contains(run));
    Ok(run.map(|(claim, machine)| Owed {
        read,
        claim,
        machine,
    }))
}

pub(crate) fn worked(
    store: &mut Store,
    trusted: &Trusted,
    view: &str,
    queries: &[Term],
    machines: &[Assigned],
    terminal: Option<&File>,
    emit: &mut dyn FnMut(&str, &str) -> std::io::Result<()>,
) -> Result<usize, Box<dyn Error>> {
    let keys: Vec<String> = machines.iter().map(|of| of.key.clone()).collect();
    match std::iter::repeat(()).try_fold(
        BTreeSet::new(),
        |skipped: BTreeSet<(String, String)>, ()| {
            let step = (|| -> Result<Option<(String, String)>, Box<dyn Error>> {
                let Some(Owed {
                    read,
                    claim,
                    machine,
                }) = left(store, trusted, queries, &keys, &skipped)?
                else {
                    return Ok(None);
                };
                let running = machines
                    .iter()
                    .find(|of| of.key == machine)
                    .ok_or_else(|| format!("no program of the machine {machine}"))?;
                let (ended, trace) = ran(store, &read, &claim, running, terminal)?;
                told(
                    emit,
                    &format!("{} {}", label(&read, &claim), abbrev(&machine)),
                    &said(&read, view, &machine, ended),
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Assigned {
    pub key: String,
    pub hash: String,
    pub me: Person,
}

pub(crate) fn assigned<R>(
    dir: &Path,
    choices: &Trusted,
    disk: Disk<'_>,
    ready: impl FnOnce(Vec<Assigned>) -> R,
    lacking: impl FnOnce(String) -> R,
) -> R {
    let loaded: Vec<(Vec<Assigned>, Vec<String>)> = choices
        .machines
        .iter()
        .filter(|(key, _)| choices.assigned.contains(*key))
        .map(|(key, hash)| {
            let program = dir.join(".praxis/machines").join(hash);
            let private = dir.join(KEYS).join(hash);
            let ((programs, unread), (privates, unkeyed)) = (disk(&program), disk(&private));
            match (programs.as_slice(), privates.as_slice()) {
                ([_], [bytes]) => keyed(
                    &private,
                    bytes,
                    |me| {
                        if [key.clone()].contains(&me.key) {
                            (
                                vec![Assigned {
                                    key: key.clone(),
                                    hash: hash.clone(),
                                    me,
                                }],
                                Vec::new(),
                            )
                        } else {
                            (
                                Vec::new(),
                                vec![format!(
                                    "the store's folder lacks the private key of the machine \
                                     whose key is {key}: {} is the private key of {}",
                                    private.display(),
                                    me.key
                                )],
                            )
                        }
                    },
                    |e| {
                        (
                            Vec::new(),
                            vec![format!(
                                "the store's folder lacks the private key of the machine whose \
                                 key is {key}: {e}"
                            )],
                        )
                    },
                ),
                ([_], _) => (
                    Vec::new(),
                    vec![format!(
                        "the store's folder lacks the private key of the machine whose key is \
                         {key}: {unkeyed}"
                    )],
                ),
                (_, _) => (
                    Vec::new(),
                    vec![format!(
                        "the store's folder lacks the program of the machine whose key is \
                         {key}: {unread}"
                    )],
                ),
            }
        })
        .collect();
    let lacks: Vec<String> = loaded
        .iter()
        .flat_map(|(_, lacks)| lacks.clone())
        .collect();
    match lacks.as_slice() {
        [] => ready(
            loaded
                .into_iter()
                .flat_map(|(machines, _)| machines)
                .collect(),
        ),
        _ => lacking(format!(
            "{}. Add a machine's program and make its pair with `praxis view machine <program>`",
            lacks.join(". ")
        )),
    }
}

fn consistent<R>(
    choices: Trusted,
    sound: impl FnOnce(Trusted) -> R,
    lacking: impl FnOnce(String) -> R,
) -> R {
    let lacks: Vec<String> = choices
        .assigned
        .iter()
        .filter(|key| !choices.machines.contains_key(*key))
        .cloned()
        .collect();
    let unlimited: Vec<String> =
        praxis_core::limited(&choices.keys, &choices.limits, Vec::new, |why| vec![why]);
    match (unlimited.into_iter().next(), lacks.as_slice()) {
        (Some(why), _) => lacking(why),
        (None, []) => sound(choices),
        (None, [key, ..]) => lacking(format!(
            "`assign {key}` names a key with no `machine` line. Add the machine with `praxis \
             view machine <program>`, and assign the key that its `machine` line gives"
        )),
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
            .filter_map(|action| match (&action.claim, &action.key, action.exit) {
                (claim, key, exit) if claim == id => match (
                    exit,
                    read.counts.contains(&action.id),
                    read.keys.contains(key),
                ) {
                    (Exit::NotProved, true, _) => {
                        Some(format!("the key {} did not prove {this}", abbrev(key)))
                    }
                    (Exit::Declined, true, _) => Some(format!(
                        "the key {} declined {this}: its machine does not check a claim of \
                         this form",
                        abbrev(key)
                    )),
                    (Exit::Proved, true, _) | (Exit::NotProved | Exit::Declined, false, _) => None,
                    (Exit::Proved, false, true) => Some(format!(
                        "the key {} signed exit 0 on {this} outside the limit that this named \
                         view sets on the key",
                        abbrev(key)
                    )),
                    (Exit::Proved, false, false) => Some(format!(
                        "the key {} signed exit 0 on {this}, and this named view does not \
                         trust the key",
                        abbrev(key)
                    )),
                },
                _ => None,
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

fn view_file(dir: &Path, view: &str) -> Result<PathBuf, String> {
    view.parse::<Name>()
        .map(|name| dir.join(VIEWS).join(name.to_string()))
        .map_err(|e| {
            format!(
                "a named view's name is a name, and its file is in the store's folder, in {}: {e}",
                dir.join(VIEWS).display()
            )
        })
}

fn naming(rest: &str) -> (&str, Option<&str>) {
    rest.split_once(' ').map_or((rest, None), |(id, name)| {
        (id, Some(name.trim()).filter(|name| !name.is_empty()))
    })
}

pub fn trusted(dir: &Path, view: &str) -> Result<Trusted, String> {
    let file = view_file(dir, view)?;
    match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Trusted::default()),
        Err(e) => Err(format!("{}: {e}", file.display())),
        Ok(text) => {
            let parsed: Result<Trusted, String> =
                text.lines().try_fold(Trusted::default(), |trusted, line| {
                    match line.split_once(' ') {
                        Some(("machine", rest)) => match naming(rest) {
                            (key, Some(hash)) => Ok(Trusted {
                                machines: trusted
                                    .machines
                                    .iter()
                                    .map(|(held, of)| (held.clone(), of.clone()))
                                    .chain([(key.to_owned(), hash.to_owned())])
                                    .collect(),
                                ..trusted
                            }),
                            (_, None) => Err(format!(
                                "{}: {line:?} gives a machine's key and no hash of its \
                                 program: write `machine <key> <hash>`",
                                file.display()
                            )),
                        },
                        Some(("to", rest)) => match naming(rest) {
                            (key, Some(id)) => Ok(Trusted {
                                limits: &trusted.limits
                                    | &BTreeSet::from([(key.to_owned(), id.to_owned())]),
                                ..trusted
                            }),
                            (_, None) => Err(format!(
                                "{}: {line:?} gives a key and no id of an action: write `to \
                                 <key> <id>`",
                                file.display()
                            )),
                        },
                        Some(("trust", rest)) => {
                            let (id, name) = naming(rest);
                            Ok(Trusted {
                                keys: &trusted.keys | &BTreeSet::from([id.to_owned()]),
                                names: trusted
                                    .names
                                    .iter()
                                    .map(|(held, called)| (held.clone(), called.clone()))
                                    .chain(name.map(|given| (id.to_owned(), given.to_owned())))
                                    .collect(),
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
                        Some(("assign", key)) => Ok(Trusted {
                            assigned: &trusted.assigned | &BTreeSet::from([key.to_owned()]),
                            ..trusted
                        }),
                        _ => Err(format!(
                            "{}: {line:?} is none of `trust <key> [<name>]`, `to <key> <id>`, \
                             `aside <id>`, `goal <id>`, `assign <key>`, and `machine <key> \
                             <hash>`",
                            file.display()
                        )),
                    }
                });
            match parsed {
                Ok(read) => consistent(read, Ok, |e| Err(format!("{}: {e}", file.display()))),
                Err(e) => Err(e),
            }
        }
    }
}

pub fn trust(dir: &Path, view: &str, trusted: &Trusted) -> Result<(), String> {
    let file = view_file(dir, view)?;
    match consistent(trusted.clone(), Ok, Err) {
        Ok(sound) => file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                std::fs::write(
                    &file,
                    lines(&sound)
                        .iter()
                        .map(|line| format!("{line}\n"))
                        .collect::<String>(),
                )
            })
            .map_err(|e| format!("{}: {e}", file.display())),
        Err(e) => Err(e),
    }
}

pub(crate) fn entered<R>(
    dir: &Path,
    name: &str,
    disk: Disk<'_>,
    found: impl FnOnce(Person) -> R,
    missing: impl FnOnce(String) -> R,
) -> R {
    match signer(dir, name, disk, Ok, Err) {
        Ok(me) => match view_file(dir, FIRST_VIEW) {
            Ok(file) => match disk(&file).0.as_slice() {
                [] => match trust(
                    dir,
                    FIRST_VIEW,
                    &Trusted {
                        keys: BTreeSet::from([me.key.clone()]),
                        ..Trusted::default()
                    },
                ) {
                    Ok(()) => found(me),
                    Err(e) => missing(e),
                },
                _ => found(me),
            },
            Err(e) => missing(e),
        },
        Err(e) => missing(e),
    }
}

pub fn named_views(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir.join(VIEWS))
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
