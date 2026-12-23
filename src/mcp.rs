use crate::{Disk, Person, Trusted, manual};
use praxis_core::{Store, Term, View, last, open, query};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};
use std::ops::ControlFlow;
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
    name: Vec<String>,
    to: Vec<String>,
    args: Vec<String>,
}

#[derive(Debug)]
pub struct Working {
    q: Vec<String>,
    view: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub enum Asks {
    Person,
    Nobody,
}

#[derive(Clone, Debug)]
pub struct Work {
    view: String,
    queries: Vec<Term>,
    machines: Vec<crate::Assigned>,
    skipped: BTreeSet<(String, String)>,
    lines: Vec<String>,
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
); 14] = [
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
                r#"{"type": "string", "enum": ["0", "1", "77"]}"#,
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
        &[STORE, VIEW],
        &["--"],
        &[("query", texts, LIST)],
        WRITES,
    ),
    ("verify", "verify", &["verify"], &[], &[STORE], &[], &[], READS),
    (
        "view_trust",
        "view trust",
        &["view", "trust"],
        &[],
        &[
            STORE,
            VIEW,
            ("name", "--name", text, STRING),
            ("to", "--to", texts, LIST),
            REMOVE,
        ],
        &["--"],
        &[("key", texts, LIST)],
        WRITES,
    ),
    (
        "view_aside",
        "view aside",
        &["view", "aside"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("claim", texts, LIST)],
        WRITES,
    ),
    (
        "view_goal",
        "view goal",
        &["view", "goal"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("claim", texts, LIST)],
        WRITES,
    ),
    (
        "view_assign",
        "view assign",
        &["view", "assign"],
        &[],
        &[STORE, VIEW, REMOVE],
        &["--"],
        &[("key", texts, LIST)],
        WRITES,
    ),
    (
        "view_machine",
        "view machine",
        &["view", "machine"],
        &[],
        &[STORE, VIEW],
        &["--"],
        &[("program", text, STRING)],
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
    run: Runs<'_>,
    ended: impl FnOnce() -> R,
    failed: impl FnOnce(String) -> R,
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
                key,
                run,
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

const INSTRUCTIONS: &str = "Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: a claim that is not accepted is work to do. A machine runs on a claim and proves it or does not, and the machine's key signs the run's exit into the store's log. An agent's view is a function of the log and of the agent's choices: the keys that the agent trusts, and the claims that the agent sets aside.\n\nYou are an agent here, working for a person, and each claim you write is signed with the private key that `praxis mcp --key` named. A claim you write is accepted in an agent's view only when the agent trusts a key that signed exit 0 on it, or when it is derived from accepted claims. A wrong proposal is a claim that stays not accepted for every agent that does not trust the session's key.\n\nThe server has one tool for each command of `praxis`: `init`, `key`, `claim`, `sign`, `query`, `context`, `diff`, `work`, `verify`, `view_trust`, `view_aside`, `view_goal`, `view_assign`, and `view_machine`. A tool's description is the manual's text for its command. A tool takes the command's arguments and options under their names, and answers with what the command prints. A tool takes no key: each write of the session is signed with the private key that `praxis mcp --key` named. `view_trust` and `view_aside` ask the person before they change the keys that a named view trusts and the claims that it sets aside.";

fn changing(
    store: &Store,
    session: Session,
    call: &Value,
    asked: Change,
    base: &Path,
    spawned: &dyn Fn(&[String]) -> Value,
) -> (Session, Sent) {
    let view = asked.view.unwrap_or_else(|| session.view.clone());
    let named = |texts: &[String]| {
        texts.iter().try_fold(Trusted::default(), |named, text| {
            crate::trusting(text, |member| Ok(crate::joined(&named, &member)), Err)
        })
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
                    crate::trusting(text, |member| crate::lines(&member).join(", "), |e| e)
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
        .chain(
            asked
                .name
                .iter()
                .map(|noun| format!("Name the key: {noun}")),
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
            "praxis {verb} --view {view}{}{} {}",
            asked
                .name
                .iter()
                .fold(String::new(), |said, noun| format!(
                    "{said} --name {noun:?}"
                )),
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
            if after == before && asked.name.is_empty() && asked.to.is_empty() =>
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
            let question = json!(format!("praxis-trust-{call}"));
            let told = [listed, freed(&before, &after)].concat().join("\n");
            (
                Session {
                    asking: Some(Asking {
                        question: question.clone(),
                        call: call.clone(),
                        view: view.clone(),
                        base: base.to_owned(),
                        args: asked.args.clone(),
                    }),
                    ..session
                },
                Sent::Ask(json!({
                    "jsonrpc": "2.0",
                    "id": question,
                    "method": "elicitation/create",
                    "params": {
                        "message": format!(
                            "This session asks to change what your named view `{view}` trusts and sets aside.\n{told}\nThe keys that a named view trusts and the claims that it sets aside decide which claims read as accepted in it. Accept to change the named view, or decline to leave it as it is."
                        ),
                        "requestedSchema": {"type": "object", "properties": {}}
                    }
                })),
            )
        }
    }
}

enum Next {
    Ran(Work),
    Done(Work),
}

fn step(store: &mut Store, session: &Session, work: Work) -> Result<Next, Failure> {
    let keys: Vec<String> = work.machines.iter().map(|of| of.key.clone()).collect();
    let trusted = crate::trusted(&session.dir, &work.view)?;
    match crate::left(store, &trusted, &work.queries, &keys, &work.skipped)? {
        None => Ok(Next::Done(work)),
        Some(crate::Owed {
            read,
            claim,
            machine,
        }) => {
            let run = format!("{} {}", crate::label(&read, &claim), crate::abbrev(&machine));
            let running = work
                .machines
                .iter()
                .find(|of| of.key == machine)
                .ok_or_else(|| format!("no program of the machine {machine}"))?;
            let (ended, trace) = crate::ran(store, &read, &claim, running, None)?;
            let traced = match String::from_utf8_lossy(&trace).trim_end() {
                "" => None,
                text => Some(format!("trace of {run}:\n{text}")),
            };
            Ok(Next::Ran(Work {
                lines: work
                    .lines
                    .iter()
                    .cloned()
                    .chain([format!(
                        "{run}: {}",
                        crate::said(&read, &work.view, &machine, ended)
                    )])
                    .chain(traced)
                    .collect(),
                skipped: work
                    .skipped
                    .iter()
                    .cloned()
                    .chain([(claim, machine)])
                    .collect(),
                ..work
            }))
        }
    }
}

fn working(
    store: &mut Store,
    session: Session,
    asked: Working,
    disk: Disk<'_>,
) -> (Session, Sent) {
    let view = asked.view.clone().unwrap_or_else(|| session.view.clone());
    let planned = (|| -> Result<Work, Failure> {
        let queries = asked
            .q
            .iter()
            .map(|text| text.parse::<Term>())
            .collect::<Result<Vec<_>, _>>()?;
        let machines = crate::assigned(
            &session.dir,
            &crate::trusted(&session.dir, &view)?,
            disk,
            Ok,
            Err,
        )?;
        Ok(Work {
            view: view.clone(),
            queries,
            machines,
            skipped: BTreeSet::new(),
            lines: Vec::new(),
        })
    })();
    let ended = match planned {
        Ok(work) => match std::iter::repeat(()).try_fold(work, |work, ()| {
            match step(store, &session, work) {
                Ok(Next::Ran(work)) => ControlFlow::Continue(work),
                other => ControlFlow::Break(other),
            }
        }) {
            ControlFlow::Break(other) => other,
            ControlFlow::Continue(work) => Ok(Next::Done(work)),
        },
        Err(e) => Err(e),
    };
    let sent = match ended {
        Ok(Next::Done(work) | Next::Ran(work)) => {
            match (work.machines.as_slice(), work.lines.as_slice()) {
                ([], _) => content("", Outcome::Done),
                (_, []) => content("nothing to work\n", Outcome::Done),
                (_, lines) => content(&format!("{}\n", lines.join("\n")), Outcome::Done),
            }
        }
        Err(e) => content(&format!("praxis: {e}\n"), Outcome::Failed),
    };
    (session, Sent::Reply(Ok(sent)))
}

pub fn respond(
    start: &Path,
    stores: &[PathBuf],
    enter: &dyn Fn(Session, &Path) -> Session,
    session: Session,
    line: &str,
    disk: Disk<'_>,
    key: &str,
    run: Runs<'_>,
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
                            "instructions": INSTRUCTIONS,
                        }))),
                    )
                }
                "ping" => (session, Sent::Reply(Ok(json!({})))),
                "tools/list" => {
                    let tools: Vec<Value> = TOOLS
                        .iter()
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
                                            name: text("name", &arguments["name"]).0.concat(),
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
                                            "work" => working(
                                                Box::new(opened).as_mut(),
                                                session,
                                                Working {
                                                    q: listed("query"),
                                                    view: chosen(),
                                                },
                                                disk,
                                            ),
                                            "view_trust" => changing(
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
                                            ),
                                            "view_aside" => changing(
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
                                            ),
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
                                    TOOLS.iter().map(|(tool, ..)| *tool).collect::<Vec<_>>()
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
