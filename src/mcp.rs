use crate::{Disk, Person, Trusted, manual};
use praxis_core::{Store, Term, View, last, open, query};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

type Failure = Box<dyn std::error::Error>;

#[derive(Debug)]
pub struct Query {
    q: String,
    view: String,
}

#[derive(Debug)]
pub struct Change {
    view: Option<String>,
    trust: Vec<String>,
    distrust: Vec<String>,
    aside: Vec<String>,
    restore: Vec<String>,
    to: Vec<String>,
    args: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Asks {
    Person,
    Nobody,
}

#[derive(Clone, Debug)]
pub struct Asking {
    question: Value,
    call: Value,
    view: String,
    base: PathBuf,
    args: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub view: String,
    pub person: Result<Person, String>,
    pub dir: PathBuf,
    pub abbrev: String,
    pub asks: Asks,
    pub asking: Option<Asking>,
}

type Runs<'a> = &'a dyn Fn(&Path, &[String]) -> (Vec<u8>, Vec<u8>);

type Read = fn(&str, &Value) -> (Vec<Vec<String>>, Vec<String>);

fn text(name: &str, value: &Value) -> (Vec<Vec<String>>, Vec<String>) {
    match value {
        Value::Null => (Vec::new(), Vec::new()),
        Value::String(given) => (vec![vec![given.clone()]], Vec::new()),
        Value::Bool(_) | Value::Number(_) | Value::Array(_) | Value::Object(_) => (
            Vec::new(),
            vec![format!("the argument `{name}` is a string")],
        ),
    }
}

fn texts(name: &str, value: &Value) -> (Vec<Vec<String>>, Vec<String>) {
    match value {
        Value::Null => (Vec::new(), Vec::new()),
        Value::Array(items) => items
            .iter()
            .map(|item| match item {
                Value::String(given) => (vec![vec![given.clone()]], Vec::new()),
                Value::Null
                | Value::Bool(_)
                | Value::Number(_)
                | Value::Array(_)
                | Value::Object(_) => (
                    Vec::new(),
                    vec![format!("the argument `{name}` is a list of strings")],
                ),
            })
            .fold(
                (Vec::new(), Vec::new()),
                |(values, refusals), (value, refused)| {
                    ([values, value].concat(), [refusals, refused].concat())
                },
            ),
        Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Object(_) => (
            Vec::new(),
            vec![format!("the argument `{name}` is a list of strings")],
        ),
    }
}

fn flag(name: &str, value: &Value) -> (Vec<Vec<String>>, Vec<String>) {
    match value {
        Value::Null | Value::Bool(false) => (Vec::new(), Vec::new()),
        Value::Bool(true) => (vec![Vec::new()], Vec::new()),
        Value::Number(_) | Value::String(_) | Value::Array(_) | Value::Object(_) => (
            Vec::new(),
            vec![format!("the argument `{name}` is true or false")],
        ),
    }
}

const STRING: &str = r#"{"type": "string"}"#;
const LIST: &str = r#"{"type": "array", "items": {"type": "string"}}"#;
const TRUTH: &str = r#"{"type": "boolean"}"#;
const READS: &str = r#"{"readOnlyHint": true}"#;
const WRITES: &str = r#"{"readOnlyHint": false, "destructiveHint": false}"#;
const STORE: (&str, &str, Read, &str) = ("store", "--store", text, STRING);
const VIEW: (&str, &str, Read, &str) = ("view", "--view", text, STRING);
const REMOVE: (&str, &str, Read, &str) = ("remove", "--remove", flag, TRUTH);

const TOOLS: [(
    &str,
    &str,
    &[&str],
    &[&str],
    &[(&str, &str, Read, &str)],
    &[&str],
    &[(&str, Read, &str)],
    &str,
); 16] = [
    ("init", "init", &["init"], &[], &[STORE], &["--"], &[], WRITES),
    (
        "key",
        "key",
        &["key"],
        &[],
        &[("public", "--public", flag, TRUTH)],
        &[],
        &[("name", text, STRING)],
        WRITES,
    ),
    (
        "claim",
        "claim",
        &["claim"],
        &["--key"],
        &[
            STORE,
            ("premise", "--premise", texts, LIST),
            ("conclusion", "--conclusion", text, STRING),
        ],
        &["--"],
        &[("statement", text, STRING)],
        WRITES,
    ),
    (
        "sign",
        "sign",
        &["sign"],
        &["--key"],
        &[STORE, VIEW],
        &["--"],
        &[
            ("claim", text, STRING),
            (
                "exit",
                text,
                r#"{"type": "string", "enum": ["0", "1"]}"#,
            ),
        ],
        WRITES,
    ),
    (
        "query",
        "query",
        &["query"],
        &[],
        &[STORE, VIEW],
        &["--"],
        &[("query", text, STRING)],
        READS,
    ),
    (
        "log",
        "log",
        &["log"],
        &[],
        &[STORE, ("full", "--full", flag, TRUTH)],
        &[],
        &[],
        READS,
    ),
    (
        "context",
        "context",
        &["context"],
        &[],
        &[STORE, VIEW],
        &["--"],
        &[("claim", text, STRING)],
        READS,
    ),
    (
        "diff",
        "diff",
        &["diff"],
        &[],
        &[
            STORE,
            VIEW,
            ("with", "--with", text, STRING),
            ("narrow", "--narrow", text, STRING),
        ],
        &["--"],
        &[
            ("first_action", text, STRING),
            ("second_action", text, STRING),
        ],
        READS,
    ),
    (
        "work",
        "work",
        &["work"],
        &[],
        &[
            STORE,
            VIEW,
            (
                "limit",
                "--limit",
                |name: &str, value: &Value| match (value, value.as_u64()) {
                    (Value::Null, _) => (Vec::new(), Vec::new()),
                    (_, Some(seconds)) => (vec![vec![seconds.to_string()]], Vec::new()),
                    (_, None) => (
                        Vec::new(),
                        vec![format!(
                            "the argument `{name}` is a count of seconds, a whole number"
                        )],
                    ),
                },
                r#"{"type": "integer", "minimum": 0}"#,
            ),
        ],
        &["--"],
        &[("query", texts, LIST)],
        WRITES,
    ),
    ("verify", "verify", &["verify"], &[], &[STORE], &[], &[], READS),
    (
        "trust",
        "view trust",
        &["view", "trust"],
        &[],
        &[
            STORE,
            VIEW,
            ("to", "--to", texts, LIST),
            REMOVE,
        ],
        &["--"],
        &[("key", texts, LIST)],
        WRITES,
    ),
    (
        "aside",
        "view aside",
        &["view", "aside"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("claim", texts, LIST)],
        WRITES,
    ),
    (
        "goal",
        "view goal",
        &["view", "goal"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("claim", texts, LIST)],
        WRITES,
    ),
    (
        "assign",
        "view assign",
        &["view", "assign"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("key", texts, LIST), ("query", text, STRING)],
        WRITES,
    ),
    (
        "machine",
        "view machine",
        &["view", "machine"],
        &[],
        &[STORE, VIEW],
        &["--"],
        &[("program", text, STRING)],
        WRITES,
    ),
    (
        "name",
        "view name",
        &["view", "name"],
        &[],
        &[STORE, VIEW],
        &["--"],
        &[("key", text, STRING), ("name", text, STRING)],
        WRITES,
    ),
];

fn read(store: &Store, session: &Session) -> Result<View, Failure> {
    crate::read(
        store,
        &last(store)?,
        &crate::trusted(&session.dir, &session.view)?,
    )
}

fn list(read: &View, members: &[String]) -> String {
    members
        .iter()
        .map(|id| crate::listed(read, id))
        .fold(String::new(), |shown, line| format!("{shown}{line}\n"))
}

pub fn ask(store: &Store, session: Session, asked: Query) -> (Session, Result<String, Failure>) {
    let viewed = Session {
        view: asked.view.clone(),
        ..session.clone()
    };
    let q = &asked.q;
    let answered = match read(store, &viewed) {
        Ok(read) => match <Term as std::str::FromStr>::from_str(q) {
            Ok(term) => match query(&read, &term) {
                Ok(members) => Ok(list(&read, &members)),
                Err(e) => Err(Failure::from(e)),
            },
            Err(e) => Err(Failure::from(e)),
        },
        Err(e) => Err(e),
    };
    (session, answered)
}

fn printed(ran: (Vec<u8>, Vec<u8>)) -> Value {
    match ran.1.as_slice() {
        [] => content(&String::from_utf8_lossy(&ran.0), Outcome::Done),
        _ => content(&String::from_utf8_lossy(&ran.1), Outcome::Failed),
    }
}

pub fn main<R>(
    start: &Path,
    stores: &[PathBuf],
    key: &str,
    program: &[u8],
    disk: Disk<'_>,
    lease: crate::run::Lease<'_>,
    pair: &dyn Fn(&Path, &[u8]) -> (String, String),
    run: Runs<'_>,
    ended: impl FnOnce() -> R,
    failed: impl FnOnce(String) -> R,
    level: usize,
    said: &str,
) -> R {
    let served: io::Result<Session> = io::stdin().lock().lines().try_fold(
        Session {
            view: crate::FIRST_VIEW.to_owned(),
            person: Err(String::new()),
            abbrev: format!("{:.6}", praxis_core::hash(program)),
            dir: PathBuf::new(),
            asks: Asks::Nobody,
            asking: None,
        },
        |session, line| match line {
            Ok(line) => match respond(
                start,
                stores,
                &|session, dir| Session {
                    person: crate::entered(dir, key, disk, Ok, Err),
                    dir: dir.to_owned(),
                    ..session
                },
                session,
                &line,
                disk,
                lease,
                pair,
                key,
                run,
                level,
                said,
            ) {
                (session, Some(reply)) => match writeln!(io::stdout(), "{reply}") {
                    Ok(()) => Ok(session),
                    Err(e) => Err(e),
                },
                (session, None) => Ok(session),
            },
            Err(e) => Err(e),
        },
    );
    match served {
        Ok(_) => ended(),
        Err(e) => failed(e.to_string()),
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Message {
    Request {
        id: Value,
        method: String,
        #[serde(default)]
        params: Value,
    },
    Answer {
        id: Value,
        #[serde(default)]
        result: Value,
    },
    Notification {
        #[serde(rename = "method")]
        _method: String,
    },
}

enum Sent {
    Reply(Result<Value, (i64, String)>),
    Ask(Value),
}

#[derive(Deserialize)]
struct Call {
    name: String,
    arguments: Value,
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

#[derive(Clone, Copy)]
enum Outcome {
    Done,
    Failed,
}

fn content(text: &str, outcome: Outcome) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": matches!(outcome, Outcome::Failed)})
}

fn put(
    session: Session,
    call: &Value,
    word: &str,
    view: &str,
    base: &Path,
    args: &[String],
    message: &str,
) -> (Session, Sent) {
    let question = json!(format!("praxis-{word}-{call}"));
    (
        Session {
            asking: Some(Asking {
                question: question.clone(),
                call: call.clone(),
                view: view.to_owned(),
                base: base.to_owned(),
                args: args.to_vec(),
            }),
            ..session
        },
        Sent::Ask(json!({
            "jsonrpc": "2.0",
            "id": question,
            "method": "elicitation/create",
            "params": {
                "message": message,
                "requestedSchema": {"type": "object", "properties": {}}
            }
        })),
    )
}

const INSTRUCTIONS: &str = "Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: a claim that is not accepted is work to do. A machine runs on a claim and proves it or does not, and the machine's key signs the run's exit into the store's log. An agent's view is a function of the log and of the agent's choices: the keys that the agent trusts, and the claims that the agent sets aside.";

fn changing(
    store: &Store,
    session: Session,
    call: &Value,
    asked: Change,
    base: &Path,
    spawned: &dyn Fn(&[String]) -> Value,
    disk: Disk<'_>,
    pair: &dyn Fn(&Path, &[u8]) -> (String, String),
) -> (Session, Sent) {
    let view = asked.view.unwrap_or_else(|| session.view.clone());
    let place: &Path = &session.dir;
    let named = |texts: &[String]| {
        crate::keys_of(
            place,
            base,
            texts,
            disk,
            pair,
            |keys| {
                Ok(Trusted {
                    keys: keys.into_iter().collect(),
                    ..Trusted::default()
                })
            },
            Err,
        )
    };
    let claims = |names: &[String]| -> Result<Trusted, String> {
        match names {
            [] => Ok(Trusted::default()),
            names => read(store, &session)
                .map_err(|e| e.to_string())
                .and_then(|read| {
                    names
                        .iter()
                        .map(|name| crate::named(&read, name))
                        .collect::<Result<BTreeSet<String>, String>>()
                })
                .map(|aside| Trusted {
                    aside,
                    ..Trusted::default()
                }),
        }
    };
    let planned = named(&asked.trust).and_then(|trust| {
        named(&asked.distrust).and_then(|distrust| {
            claims(&asked.aside).and_then(|aside| {
                claims(&asked.restore).and_then(|restore| {
                    crate::trusted(&session.dir, &view).map(|before| {
                        let after = crate::parted(
                            &crate::joined(&crate::joined(&before, &trust), &aside),
                            &crate::joined(&distrust, &restore),
                        );
                        (before, after)
                    })
                })
            })
        })
    });
    let listed: Vec<String> = [("Trust", &asked.trust), ("Stop trusting", &asked.distrust)]
        .iter()
        .flat_map(|(verb, texts)| {
            texts.iter().map(move |text| {
                format!(
                    "{verb} {text}: {}",
                    crate::key_of(
                        place,
                        base,
                        text,
                        disk,
                        pair,
                        |key| format!("trust {key}"),
                        |e| e
                    )
                )
            })
        })
        .chain(
            [
                ("Set aside", &asked.aside),
                ("Stop setting aside", &asked.restore),
            ]
            .iter()
            .flat_map(|(verb, names)| {
                names
                    .iter()
                    .map(move |name| format!("{verb} the claim {name}"))
            }),
        )
        .chain(asked.to.iter().map(|id| {
            format!("Limit the key to the action {id} and to the actions that it lists")
        }))
        .collect();
    let commands: Vec<String> = [
        ("view trust", &asked.trust),
        ("view trust --remove", &asked.distrust),
        ("view aside", &asked.aside),
        ("view aside --remove", &asked.restore),
    ]
    .iter()
    .filter(|(_, texts)| !texts.is_empty())
    .map(|(verb, texts)| {
        format!(
            "praxis {verb} --view {view}{} {}",
            asked
                .to
                .iter()
                .fold(String::new(), |said, id| format!("{said} --to {id}")),
            texts.join(" ")
        )
    })
    .collect();
    let freed = |before: &Trusted, after: &Trusted| -> Vec<String> {
        let bounded = |side: &Trusted| -> BTreeSet<String> {
            side.limits.iter().map(|(key, _)| key.clone()).collect()
        };
        bounded(before)
            .difference(&bounded(after))
            .filter(|key| after.keys.contains(*key) && asked.to.is_empty())
            .map(|key| {
                format!(
                    "Trusting the key {key} with no limit removes the limit that the named view `{view}` has on the key, so each `sign` of the key outside the limit counts too."
                )
            })
            .collect()
    };
    match (planned, session.asks) {
        (Err(e), _) => (
            session,
            Sent::Reply(Ok(content(&format!("praxis: {e}\n"), Outcome::Failed))),
        ),
        (Ok((before, after)), _)
            if after == before && asked.to.is_empty() =>
        {
            (session, Sent::Reply(Ok(spawned(&asked.args))))
        }
        (Ok((before, after)), Asks::Nobody) => (
            session,
            Sent::Reply(Ok(content(
                &format!(
                    "This client cannot put a question to the person, so the named view `{view}` is unchanged. The person changes it in a shell:\n{}",
                    [commands, freed(&before, &after)].concat().join("\n")
                ),
                Outcome::Failed,
            ))),
        ),
        (Ok((before, after)), Asks::Person) => {
            let told = [listed, freed(&before, &after)].concat().join("\n");
            put(
                session,
                call,
                "trust",
                &view,
                base,
                &asked.args,
                &format!(
                    "This session asks to change what your named view `{view}` trusts and sets aside.\n{told}\nThe keys that a named view trusts and the claims that it sets aside decide which claims read as accepted in it. Accept to change the named view, or decline to leave it as it is."
                ),
            )
        }
    }
}

pub fn respond(
    start: &Path,
    stores: &[PathBuf],
    enter: &dyn Fn(Session, &Path) -> Session,
    session: Session,
    line: &str,
    disk: Disk<'_>,
    lease: crate::run::Lease<'_>,
    pair: &dyn Fn(&Path, &[u8]) -> (String, String),
    key: &str,
    run: Runs<'_>,
    level: usize,
    said: &str,
) -> (Session, Option<Value>) {
    match Some(line)
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str::<Message>)
    {
        None | Some(Ok(Message::Notification { .. })) => (session, None),
        Some(Err(e)) => (
            session,
            Some(failure(
                &Value::Null,
                match e.classify() {
                    Category::Data => -32600,
                    Category::Io | Category::Syntax | Category::Eof => -32700,
                },
                &e.to_string(),
            )),
        ),
        Some(Ok(Message::Answer { id, result })) => match session.asking.clone() {
            Some(Asking {
                question,
                call,
                view,
                base,
                args,
            }) if question == id => {
                let reply = match result["action"].as_str() {
                    Some("accept") => printed(run(&base, &args)),
                    Some(action) => content(
                        &format!(
                            "The person's answer was {action}, so the named view `{view}` is unchanged."
                        ),
                        Outcome::Done,
                    ),
                    None => content(
                        &format!(
                            "The client returned no answer, so the named view `{view}` is unchanged."
                        ),
                        Outcome::Done,
                    ),
                };
                (
                    Session {
                        asking: None,
                        ..session
                    },
                    Some(json!({"jsonrpc": "2.0", "id": call, "result": reply})),
                )
            }
            Some(_) | None => (session, None),
        },
        Some(Ok(Message::Request { id, method, params })) => {
            let (session, sent) = match method.as_str() {
                "initialize" => {
                    let protocol = match params["protocolVersion"].as_str() {
                        Some(asked @ ("2025-03-26" | "2025-06-18" | "2025-11-25")) => asked,
                        Some(_) | None => "2025-11-25",
                    };
                    let asks = match (protocol, params["capabilities"]["elicitation"].is_object()) {
                        ("2025-06-18" | "2025-11-25", true) => Asks::Person,
                        _ => Asks::Nobody,
                    };
                    let version = session.abbrev.clone();
                    (
                        Session { asks, ..session },
                        Sent::Reply(Ok(json!({
                            "protocolVersion": protocol,
                            "capabilities": {"tools": {}},
                            "serverInfo": {"name": "praxis", "version": version},
                            "instructions": format!("{INSTRUCTIONS}\n\n{said}"),
                        }))),
                    )
                }
                "ping" => (session, Sent::Reply(Ok(json!({})))),
                "tools/list" => {
                    let tools: Vec<Value> = TOOLS
                        .iter()
                        .filter(|(_, _, words, ..)| words.len() == level)
                        .map(|(name, command, _, _, options, _, positions, hints)| {
                            let description = manual::COMMANDS
                                .iter()
                                .filter(|(of, ..)| [*of].contains(command))
                                .fold(String::new(), |said, (_, _, text)| format!("{said}{text}"));
                            let properties: serde_json::Map<String, Value> = options
                                .iter()
                                .map(|(field, _, _, schema)| (*field, *schema))
                                .chain(positions.iter().map(|(field, _, schema)| (*field, *schema)))
                                .map(|(field, schema)| {
                                    (
                                        field.to_owned(),
                                        serde_json::from_str::<Value>(schema).unwrap(),
                                    )
                                })
                                .collect();
                            json!({
                                "name": name,
                                "description": description,
                                "inputSchema": {
                                    "type": "object",
                                    "properties": properties,
                                    "additionalProperties": false
                                },
                                "annotations": serde_json::from_str::<Value>(hints).unwrap()
                            })
                        })
                        .collect();
                    (session, Sent::Reply(Ok(json!({"tools": tools}))))
                }
                "tools/call" => match serde_json::from_value::<Call>(params) {
                    Ok(Call { name, arguments }) => match TOOLS
                        .iter()
                        .filter(|(_, _, words, ..)| words.len() == level)
                        .filter(|(tool, ..)| [(*tool).to_owned()].contains(&name))
                        .collect::<Vec<_>>()
                        .as_slice()
                    {
                        [(_, _, words, signs, options, fixed, positions, _)] => {
                            let known: Vec<String> = options
                                .iter()
                                .map(|(field, ..)| (*field).to_owned())
                                .chain(positions.iter().map(|(field, ..)| (*field).to_owned()))
                                .collect();
                            let strange: Vec<String> = match &arguments {
                                Value::Object(given) => given
                                    .keys()
                                    .filter(|field| !known.contains(*field))
                                    .map(|field| {
                                        format!(
                                            "the tool {name} has no argument `{field}`: its \
                                             arguments are {known:?}"
                                        )
                                    })
                                    .collect(),
                                Value::Null => Vec::new(),
                                Value::Bool(_)
                                | Value::Number(_)
                                | Value::String(_)
                                | Value::Array(_) => {
                                    vec![format!("the arguments of the tool {name} are an object")]
                                }
                            };
                            let read: Vec<(Vec<String>, Vec<String>)> = options
                                .iter()
                                .map(|(field, option, reader, _)| {
                                    let (values, refused) = reader(field, &arguments[*field]);
                                    (
                                        values
                                            .into_iter()
                                            .flat_map(|value| {
                                                [vec![(*option).to_owned()], value].concat()
                                            })
                                            .collect(),
                                        refused,
                                    )
                                })
                                .chain([(
                                    fixed.iter().map(|arg| (*arg).to_owned()).collect(),
                                    Vec::new(),
                                )])
                                .chain(positions.iter().map(|(field, reader, _)| {
                                    let (values, refused) = reader(field, &arguments[*field]);
                                    (values.concat(), refused)
                                }))
                                .collect();
                            let args: Vec<String> = words
                                .iter()
                                .map(|word| (*word).to_owned())
                                .chain(
                                    signs
                                        .iter()
                                        .flat_map(|sign| [(*sign).to_owned(), key.to_owned()]),
                                )
                                .chain(read.iter().flat_map(|(args, _)| args.clone()))
                                .collect();
                            let refusals: Vec<String> = strange
                                .into_iter()
                                .chain(read.iter().flat_map(|(_, refused)| refused.clone()))
                                .collect();
                            let listed = |field: &str| -> Vec<String> {
                                texts(field, &arguments[field]).0.concat()
                            };
                            let named: Vec<PathBuf> = match arguments["store"].as_str() {
                                Some(dir) => vec![start.join(dir)],
                                None => stores.to_vec(),
                            };
                            let base: &Path = match (arguments["store"].as_str(), stores) {
                                (None, [.., dir]) => dir.as_path(),
                                _ => start,
                            };
                            let spawned = |args: &[String]| printed(run(base, args));
                            let (found, said) = praxis_core::discover(
                                start,
                                &named,
                                |dir| match open(dir) {
                                    Ok(store) => (vec![(dir.to_owned(), store)], String::new()),
                                    Err(e) => (Vec::new(), e.to_string()),
                                },
                                |said| (Vec::new(), said),
                            );
                            match (refusals.as_slice(), *words, found.into_iter().next()) {
                                ([], _, Some((dir, opened))) => {
                                        let session = enter(session, &dir);
                                        let told = |(session, replied): (
                                            Session,
                                            Result<String, Failure>,
                                        )| {
                                            let (text, outcome) = match replied {
                                                Ok(text) => (text, Outcome::Done),
                                                Err(e) => {
                                                    (format!("praxis: {e}\n"), Outcome::Failed)
                                                }
                                            };
                                            (session, Sent::Reply(Ok(content(&text, outcome))))
                                        };
                                        let viewed: Vec<String> =
                                            text("view", &arguments["view"]).0.concat();
                                        let chosen = || match viewed.as_slice() {
                                            [view, ..] => Some(view.clone()),
                                            [] => None,
                                        };
                                        let blank = || Change {
                                            view: chosen(),
                                            trust: Vec::new(),
                                            distrust: Vec::new(),
                                            aside: Vec::new(),
                                            restore: Vec::new(),
                                            to: listed("to"),
                                            args: args.clone(),
                                        };
                                        match name.as_str() {
                                            "query" => match arguments["query"].as_str() {
                                                Some(q) => {
                                                    let asked = Query {
                                                        q: q.to_owned(),
                                                        view: match viewed.as_slice() {
                                                            [view, ..] => view.clone(),
                                                            [] => session.view.clone(),
                                                        },
                                                    };
                                                    told(ask(&opened, session, asked))
                                                }
                                                None => {
                                                    (session, Sent::Reply(Ok(spawned(&args))))
                                                }
                                            },
                                            "work" => {
                                                let refused = |why: &dyn std::fmt::Display| {
                                                    content(
                                                        &format!("praxis: {why}\n"),
                                                        Outcome::Failed,
                                                    )
                                                };
                                                let view = match chosen() {
                                                    Some(view) => view,
                                                    None => session.view.clone(),
                                                };
                                                let piped =
                                                    std::sync::mpsc::channel::<(String, String)>();
                                                let sent = match listed("query")
                                                    .iter()
                                                    .map(|text| {
                                                        <Term as std::str::FromStr>::from_str(text)
                                                    })
                                                    .collect::<Result<Vec<Term>, _>>()
                                                {
                                                    Ok(queries) => match crate::choices::trusted(
                                                        &session.dir,
                                                        &view,
                                                    ) {
                                                        Ok(choices) => crate::choices::assigned(
                                                            &session.dir,
                                                            &choices,
                                                            disk,
                                                            |machines| {
                                                                crate::run::worked(
                                                                    opened,
                                                                    &|| match crate::choices::trusted(
                                                                        &session.dir,
                                                                        &view,
                                                                    ) {
                                                                        Ok(choices) => {
                                                                            (vec![choices], String::new())
                                                                        }
                                                                        Err(e) => (Vec::new(), e),
                                                                    },
                                                                    &view,
                                                                    &queries,
                                                                    &machines,
                                                                    &[],
                                                                    match arguments["limit"].as_u64() {
                                                                        Some(count) => std::time::Duration::from_secs(count),
                                                                        None => crate::run::LIMIT,
                                                                    },
                                                                    disk,
                                                                    lease,
                                                                    &|line, traced| match piped.0.send((
                                                                        line.to_owned(),
                                                                        traced.to_owned(),
                                                                    )) {
                                                                        Ok(()) => Vec::new(),
                                                                        Err(e) => vec![e.to_string()],
                                                                    },
                                                                    |count| match (machines.as_slice(), count) {
                                                                        ([], _) => content("", Outcome::Done),
                                                                        (_, 0) => content(
                                                                            "nothing to work\n",
                                                                            Outcome::Done,
                                                                        ),
                                                                        (_, _) => content(
                                                                            &piped
                                                                                .1
                                                                                .try_iter()
                                                                                .flat_map(|(line, traced)| {
                                                                                    match traced.as_str() {
                                                                                        "" => vec![line.clone()],
                                                                                        _ => vec![
                                                                                            line.clone(),
                                                                                            traced.clone(),
                                                                                        ],
                                                                                    }
                                                                                })
                                                                                .map(|line| format!("{line}\n"))
                                                                                .collect::<String>(),
                                                                            Outcome::Done,
                                                                        ),
                                                                    },
                                                                    |why| refused(&why),
                                                                )
                                                            },
                                                            |why| refused(&why),
                                                        ),
                                                        Err(e) => refused(&e),
                                                    },
                                                    Err(e) => refused(&e),
                                                };
                                                (session, Sent::Reply(Ok(sent)))
                                            }
                                            "trust" => changing(
                                                &opened,
                                                session,
                                                &id,
                                                match &arguments["remove"] {
                                                    Value::Bool(true) => Change {
                                                        distrust: listed("key"),
                                                        ..blank()
                                                    },
                                                    _ => Change {
                                                        trust: listed("key"),
                                                        ..blank()
                                                    },
                                                },
                                                base,
                                                &spawned,
                                                disk,
                                                pair,
                                            ),
                                            "aside" => changing(
                                                &opened,
                                                session,
                                                &id,
                                                match &arguments["remove"] {
                                                    Value::Bool(true) => Change {
                                                        restore: listed("claim"),
                                                        ..blank()
                                                    },
                                                    _ => Change {
                                                        aside: listed("claim"),
                                                        ..blank()
                                                    },
                                                },
                                                base,
                                                &spawned,
                                                disk,
                                                pair,
                                            ),
                                            "name" => match (
                                                text("key", &arguments["key"]).0.concat().as_slice(),
                                                text("name", &arguments["name"]).0.concat().as_slice(),
                                            ) {
                                                ([word, ..], [noun, ..]) => {
                                                    let view = match viewed.as_slice() {
                                                        [view, ..] => view.clone(),
                                                        [] => session.view.clone(),
                                                    };
                                                    let (changed, refusals): (
                                                        Vec<(String, String)>,
                                                        Vec<String>,
                                                    ) = crate::key_of(
                                                        &session.dir,
                                                        base,
                                                        word,
                                                        disk,
                                                        pair,
                                                        |key| {
                                                            crate::choices::renamed(
                                                                &session.dir,
                                                                &view,
                                                                &key,
                                                                noun,
                                                                |before, after| {
                                                                    let was: BTreeSet<(&String, &String)> =
                                                                        before.names.iter().collect();
                                                                    (
                                                                        after
                                                                            .names
                                                                            .iter()
                                                                            .filter(|named| !was.contains(named))
                                                                            .map(|(id, name)| (id.clone(), name.clone()))
                                                                            .collect(),
                                                                        Vec::new(),
                                                                    )
                                                                },
                                                                |why| (Vec::new(), vec![why]),
                                                            )
                                                        },
                                                        |why| (Vec::new(), vec![why]),
                                                    );
                                                    match (
                                                        changed.as_slice(),
                                                        refusals.as_slice(),
                                                        session.asks,
                                                    ) {
                                                        (_, [why, ..], _) => (
                                                            session,
                                                            Sent::Reply(Ok(content(
                                                                &format!("praxis: {why}\n"),
                                                                Outcome::Failed,
                                                            ))),
                                                        ),
                                                        ([], [], _) => {
                                                            (session, Sent::Reply(Ok(spawned(&args))))
                                                        }
                                                        ([(_, name), ..], [], Asks::Nobody) => (
                                                            session,
                                                            Sent::Reply(Ok(content(
                                                                &format!(
                                                                    "This client cannot put a question to the person, so the named view `{view}` is unchanged. The person changes it in a shell:\npraxis view name --view {view} {word} {name:?}"
                                                                ),
                                                                Outcome::Failed,
                                                            ))),
                                                        ),
                                                        ([(key, name), ..], [], Asks::Person) => put(
                                                            session,
                                                            &id,
                                                            "name",
                                                            &view,
                                                            base,
                                                            &args,
                                                            &format!(
                                                                "This session asks to name a key in your named view `{view}`.\nName the key {key}: {name}\nAn interface shows a key's name in place of the key, and a name changes nothing that is accepted. Accept to change the named view, or decline to leave it as it is."
                                                            ),
                                                        ),
                                                    }
                                                }
                                                _ => (session, Sent::Reply(Ok(spawned(&args)))),
                                            },
                                            "claim" => match (
                                                &arguments["statement"],
                                                listed("premise").as_slice(),
                                                &arguments["conclusion"],
                                            ) {
                                                (Value::Null, [], Value::Null) => (
                                                    session,
                                                    Sent::Reply(Ok(content(
                                                        "praxis: the tool claim reads no \
                                                         standard input: pass `statement`, or \
                                                         `premise` with at most one \
                                                         `conclusion`\n",
                                                        Outcome::Failed,
                                                    ))),
                                                ),
                                                _ => (session, Sent::Reply(Ok(spawned(&args)))),
                                            },
                                            _ => (session, Sent::Reply(Ok(spawned(&args)))),
                                        }
                                    }
                                ([], ["init"], None) => {
                                    (session, Sent::Reply(Ok(spawned(&args))))
                                }
                                ([], _, None) => (
                                    session,
                                    Sent::Reply(Ok(content(&said, Outcome::Failed))),
                                ),
                                ([first, ..], _, _) => (
                                    session,
                                    Sent::Reply(Ok(content(
                                        &format!("praxis: {first}\n"),
                                        Outcome::Failed,
                                    ))),
                                ),
                            }
                        }
                        _ => (
                            session,
                            Sent::Reply(Ok(content(
                                &format!(
                                    "praxis: no tool {name}: the tools are {:?}\n",
                                    TOOLS
                                        .iter()
                                        .filter(|(_, _, words, ..)| words.len() == level)
                                        .map(|(tool, ..)| *tool)
                                        .collect::<Vec<_>>()
                                ),
                                Outcome::Failed,
                            ))),
                        ),
                    },
                    Err(e) => (session, Sent::Reply(Err((-32602, e.to_string())))),
                },
                other => (
                    session,
                    Sent::Reply(Err((-32601, format!("no method {other}")))),
                ),
            };
            (
                session,
                Some(match sent {
                    Sent::Reply(result) => result.map_or_else(
                        |(code, message)| failure(&id, code, &message),
                        |result| json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    ),
                    Sent::Ask(question) => question,
                }),
            )
        }
    }
}
