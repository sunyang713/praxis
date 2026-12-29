pub use praxis_core::VOCABULARY;
use fips205::slh_dsa_sha2_128s::PrivateKey;
use fips205::traits::{SerDes, Signer as _};
use praxis_core::{Claim, Key, Log, Name, Store, Term, View, query};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) const FIRST_VIEW: &str = "default";

pub fn machines(praxis: &Path) -> std::io::Result<PathBuf> {
    std::fs::canonicalize(praxis).map(|found| {
        found
            .ancestors()
            .nth(2)
            .map_or_else(PathBuf::new, |prefix| prefix.join("libexec").join("praxis"))
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Trusted {
    pub keys: BTreeSet<String>,
    pub limits: BTreeSet<(String, String)>,
    pub aside: BTreeSet<String>,
    pub goals: BTreeSet<String>,
    pub assigned: BTreeMap<String, String>,
    pub machines: BTreeMap<String, String>,
    pub names: BTreeMap<String, String>,
}

pub fn abbrev(id: &str) -> String {
    format!("{id:.8}")
}

pub(crate) fn label(read: &View, id: &str) -> String {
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

pub fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

pub fn first_line(statement: &[u8]) -> String {
    let text = String::from_utf8_lossy(statement);
    text.trim_end().split_once('\n').map_or_else(
        || text.trim_end().to_owned(),
        |(line, _)| format!("{line} …"),
    )
}

fn shape(
    entry: &Claim,
    numbers: &BTreeMap<String, usize>,
    name: &dyn Fn(&str) -> String,
) -> String {
    let premises = || {
        entry
            .premises
            .iter()
            .map(|id| (numbers.get(id), id))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|(_, id)| name(id.as_str()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match (entry.premises.is_empty(), &entry.conclusion) {
        (true, _) => first_line(&entry.statement),
        (false, Some(conclusion)) => format!("{{{}}} ⇒ {}", premises(), name(conclusion.as_str())),
        (false, None) => format!("{{{}}}, no conclusion", premises()),
    }
}

pub(crate) fn logged(
    log: &Log,
    id: &dyn Fn(&str) -> String,
    claim: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let numbered: BTreeMap<usize, &String> = log
        .numbers
        .iter()
        .map(|(name, number)| (*number, name))
        .collect();
    ["claims".to_owned()]
        .into_iter()
        .chain(
            numbered
                .values()
                .flat_map(|name| match log.claims.get(name.as_str()) {
                    Some(entry) => vec![format!(
                        "{} {}",
                        claim(name.as_str()),
                        shape(entry, &log.numbers, claim)
                    )],
                    None => Vec::new(),
                }),
        )
        .chain(["log".to_owned()])
        .chain(log.actions.iter().map(|action| {
            [
                id(action.id.as_str()),
                id(action.key.as_str()),
                action.exit.to_string(),
                claim(action.claim.as_str()),
            ]
            .into_iter()
            .chain(action.from.iter().map(|from| id(from.as_str())))
            .collect::<Vec<_>>()
            .join(" ")
        }))
        .collect()
}

pub fn listed(read: &View, id: &str) -> String {
    match read.claims.get(id) {
        Some(entry) => {
            let within = |set: &str| match read.sets.get(set) {
                Some(members) => members.contains(id),
                None => false,
            };
            format!(
                "{} [{}] {}",
                label(read, id),
                [
                    vec![
                        match within("accepted") {
                            true => "accepted",
                            false => "not accepted",
                        }
                        .to_owned(),
                    ],
                    without(read, id)
                        .into_iter()
                        .map(|(which, claims)| {
                            let labels: Vec<String> = claims
                                .iter()
                                .map(|id| (read.numbers.get(id), id))
                                .collect::<BTreeSet<_>>()
                                .into_iter()
                                .map(|(_, id)| label(read, id))
                                .collect();
                            format!(
                                "not accepted without {which} {}",
                                if labels.is_empty() {
                                    "—".to_owned()
                                } else {
                                    labels.join(", ")
                                }
                            )
                        })
                        .collect(),
                    [
                        (read.aside.contains(id), "set aside"),
                        (within("contested"), "contested"),
                        (within("contradiction"), "in a contradiction"),
                    ]
                    .into_iter()
                    .filter(|(holds, _)| *holds)
                    .map(|(_, said)| said.to_owned())
                    .collect(),
                ]
                .concat()
                .into_iter()
                .reduce(|states, next| format!("{states}, {next}"))
                .unwrap(),
                shape(entry, &read.numbers, &|id| label(read, id))
            )
        }
        None => format!("key {id}"),
    }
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

pub(crate) fn key_of<R>(
    dir: &Path,
    start: &Path,
    word: &str,
    disk: Disk<'_>,
    pair: &dyn Fn(&Path, &[u8]) -> (String, String),
    key: impl FnOnce(String) -> R,
    other: impl FnOnce(String) -> R,
) -> R {
    let named = dir.join(KEYS).join(word);
    let program = start.join(word);
    match (
        trusting(word, |_| vec![word.to_owned()], |_| Vec::new()).as_slice(),
        signer(dir, word, disk, |me| vec![me.key], |_| Vec::new()).as_slice(),
        disk(&program).0.as_slice(),
    ) {
        ([digits, ..], _, _) => key(digits.clone()),
        ([], [_, ..], [_, ..]) => other(format!(
            "{word:?} is both the name of a key of the store, in {}, and the path of a file, \
             {}. Name the key by its 64 hexadecimal digits, which `praxis key --public {word}` \
             prints, or name the machine's program by a path with a slash, as in ./{word}",
            named.display(),
            program.display()
        )),
        ([], [held, ..], []) => key(held.clone()),
        ([], [], [bytes, ..]) => key(pair(&dir.join(".praxis"), bytes).0),
        ([], [], []) => other(format!(
            "{word:?} is no key: it is not 64 lowercase hexadecimal digits, the store has no \
             key of that name in {}, and {} is no file. Name a key by its 64 hexadecimal \
             digits, by the name that `praxis key NAME` gave it, or by the path of a machine's \
             program, as in ./sum",
            named.display(),
            program.display()
        )),
    }
}

pub(crate) fn keys_of<R>(
    dir: &Path,
    start: &Path,
    words: &[String],
    disk: Disk<'_>,
    pair: &dyn Fn(&Path, &[u8]) -> (String, String),
    keys: impl FnOnce(Vec<String>) -> R,
    other: impl FnOnce(String) -> R,
) -> R {
    let read = words.iter().fold(
        (Vec::new(), Vec::new()),
        |(found, whys): (Vec<String>, Vec<String>), word| match whys.as_slice() {
            [] => key_of(
                dir,
                start,
                word,
                disk,
                pair,
                |key| ([found.clone(), vec![key]].concat(), Vec::new()),
                |why| (found.clone(), vec![why]),
            ),
            _ => (found, whys),
        },
    );
    match read.1.as_slice() {
        [] => keys(read.0),
        [why, ..] => other(why.clone()),
    }
}

pub(crate) fn joined(trusted: &Trusted, other: &Trusted) -> Trusted {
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
        assigned: trusted
            .assigned
            .iter()
            .chain(&other.assigned)
            .map(|(key, query)| (key.clone(), query.clone()))
            .collect(),
        names: trusted
            .names
            .iter()
            .chain(&other.names)
            .map(|(id, name)| (id.clone(), name.clone()))
            .collect(),
    }
}

pub(crate) fn parted(trusted: &Trusted, other: &Trusted) -> Trusted {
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
        assigned: trusted
            .assigned
            .iter()
            .filter(|(key, _)| !other.assigned.contains_key(*key))
            .map(|(key, query)| (key.clone(), query.clone()))
            .collect(),
        names: trusted.names.clone(),
    }
}

pub(crate) fn lines(trusted: &Trusted) -> Vec<String> {
    trusted
        .keys
        .iter()
        .map(|key| format!("trust {key}"))
        .chain(
            trusted
                .limits
                .iter()
                .map(|(key, id)| format!("to {key} {id}")),
        )
        .chain(trusted.aside.iter().map(|claim| format!("aside {claim}")))
        .chain(trusted.goals.iter().map(|claim| format!("goal {claim}")))
        .chain(
            trusted
                .assigned
                .iter()
                .map(|(key, query)| format!("assign {key} {query}")),
        )
        .chain(
            trusted
                .machines
                .iter()
                .map(|(key, hash)| format!("machine {key} {hash}")),
        )
        .chain(
            trusted
                .names
                .iter()
                .map(|(key, name)| format!("name {key} {name}")),
        )
        .collect()
}

pub(crate) fn read(
    store: &Store,
    at: &BTreeSet<String>,
    trusted: &Trusted,
) -> Result<View, Box<dyn Error>> {
    match praxis_core::view(store, at, &trusted.keys, &trusted.limits, &trusted.aside) {
        Err(e) => Err(e.into()),
        Ok(seen) => {
            let named = VOCABULARY.iter().try_fold(
                praxis_kit::within(
                    &praxis_kit::statements(&seen.claims),
                    View {
                        sets: [("goals".to_owned(), trusted.goals.clone())].into(),
                        ..seen
                    },
                ),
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
                Ok(read) => read.left(
                    &trusted.assigned,
                    &match read.sets.get("needed") {
                        Some(needed) => needed.clone(),
                        None => BTreeSet::new(),
                    },
                    |runs| {
                        Ok(View {
                            sets: read
                                .sets
                                .clone()
                                .into_iter()
                                .chain([(
                                    "work-left".to_owned(),
                                    runs.into_iter().map(|(claim, _)| claim).collect(),
                                )])
                                .collect(),
                            ..read.clone()
                        })
                    },
                    |why| Err(why.into()),
                ),
            }
        }
    }
}

const KEYS: &str = ".praxis/keys";

pub(crate) type Disk<'a> = &'a dyn Fn(&Path) -> (Vec<Vec<u8>>, String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Person {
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

pub(crate) fn signer<R>(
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

pub(crate) fn by<T>(me: &Person, write: impl FnOnce(&Key<'_>) -> T) -> T {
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Assigned {
    pub key: String,
    pub hash: String,
    pub query: String,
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
        .flat_map(|(key, hash)| match choices.assigned.get(key) {
            Some(query) => vec![(key, hash, query)],
            None => Vec::new(),
        })
        .map(|(key, hash, query)| {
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
                                    query: query.clone(),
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
        .keys()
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

fn lined<R>(
    file: &Path,
    text: &str,
    read: impl FnOnce(Trusted) -> R,
    refused: impl FnOnce(String) -> R,
) -> R {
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
                        "{}: {line:?} gives a machine's key and no hash of its program: write \
                         `machine <key> <hash>`",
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
                        "{}: {line:?} gives a key and no id of an action: write `to <key> <id>`",
                        file.display()
                    )),
                },
                Some(("trust", rest)) => match naming(rest) {
                    (id, None) => Ok(Trusted {
                        keys: &trusted.keys | &BTreeSet::from([id.to_owned()]),
                        ..trusted
                    }),
                    (_, Some(_)) => Err(format!(
                        "{}: {line:?} gives a key and more: a `trust` line is `trust <key>`, \
                         and a key's name has a line of its own, `name <key> <name>`",
                        file.display()
                    )),
                },
                Some(("name", rest)) => match naming(rest) {
                    (key, Some(_)) if trusted.names.contains_key(key) => Err(format!(
                        "{}: {line:?} gives a second name to the key {key}: a key has at most \
                         one `name` line",
                        file.display()
                    )),
                    (key, Some(name)) => Ok(Trusted {
                        names: trusted
                            .names
                            .iter()
                            .map(|(held, called)| (held.clone(), called.clone()))
                            .chain([(key.to_owned(), name.to_owned())])
                            .collect(),
                        ..trusted
                    }),
                    (_, None) => Err(format!(
                        "{}: {line:?} gives a key and no name: write `name <key> <name>`",
                        file.display()
                    )),
                },
                Some(("aside", id)) => Ok(Trusted {
                    aside: &trusted.aside | &BTreeSet::from([id.to_owned()]),
                    ..trusted
                }),
                Some(("goal", id)) => Ok(Trusted {
                    goals: &trusted.goals | &BTreeSet::from([id.to_owned()]),
                    ..trusted
                }),
                Some(("assign", rest)) => match naming(rest) {
                    (key, Some(text)) => match <Term as std::str::FromStr>::from_str(text) {
                        Ok(term) => Ok(Trusted {
                            assigned: trusted
                                .assigned
                                .iter()
                                .map(|(held, of)| (held.clone(), of.clone()))
                                .chain([(key.to_owned(), term.to_string())])
                                .collect(),
                            ..trusted
                        }),
                        Err(e) => Err(format!(
                            "{}: {line:?} gives a machine's key and no query that praxis \
                             reads: {e}",
                            file.display()
                        )),
                    },
                    (_, None) => Err(format!(
                        "{}: {line:?} gives a machine's key and no query: write `assign <key> \
                         <query>`, as `assign <key> *` assigns the machine every claim",
                        file.display()
                    )),
                },
                _ => Err(format!(
                    "{}: {line:?} is none of `trust <key>`, `to <key> <id>`, `aside <id>`, \
                     `goal <id>`, `assign <key> <query>`, `machine <key> <hash>`, and `name \
                     <key> <name>`",
                    file.display()
                )),
            }
        });
    match parsed {
        Ok(found) => consistent(found, read, |e| {
            refused(format!("{}: {e}", file.display()))
        }),
        Err(e) => refused(e),
    }
}

pub(crate) fn trusted(dir: &Path, view: &str) -> Result<Trusted, String> {
    let file = view_file(dir, view)?;
    match std::fs::read_to_string(&file) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Trusted::default()),
        Err(e) => Err(format!("{}: {e}", file.display())),
        Ok(text) => lined(&file, &text, Ok, Err),
    }
}

pub(crate) fn trust(dir: &Path, view: &str, trusted: &Trusted) -> Result<(), String> {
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

pub(crate) fn renamed<R>(
    dir: &Path,
    view: &str,
    key: &str,
    noun: &str,
    named: impl FnOnce(Trusted, Trusted) -> R,
    refused: impl FnOnce(String) -> R,
) -> R {
    match (view_file(dir, view), trusted(dir, view)) {
        (Ok(file), Ok(before)) => {
            let (read, why): (Vec<Trusted>, String) = lined(
                &file,
                &format!("name {key} {noun}\n"),
                |line| {
                    (
                        vec![line],
                        "the text is more than one `name` line".to_owned(),
                    )
                },
                |why| (Vec::new(), why),
            );
            match read.as_slice() {
                [line]
                    if line.names.len() == 1
                        && *line
                            == (Trusted {
                                names: line.names.clone(),
                                ..Trusted::default()
                            }) =>
                {
                    let after = joined(&before, line);
                    named(before, after)
                }
                _ => refused(format!(
                    "{noun:?} is no name of a key, a noun phrase on one line: {why}. Name a key \
                     as in `praxis view name KEY 'the forecaster'`"
                )),
            }
        }
        (Err(why), _) | (Ok(_), Err(why)) => refused(why),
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
