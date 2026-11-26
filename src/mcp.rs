use praxis_core::{
    Act, Graph, Machine, Parts, Place, Revision, Store, Term, Wrote, assign, claim, declare,
    execute, open, query, revise, unassign,
};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

type Failure = Box<dyn std::error::Error>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    q: Option<String>,
    id: Option<String>,
    environment: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    statement: Option<String>,
    #[serde(default)]
    premises: Vec<String>,
    conclusion: Option<String>,
    of: Option<String>,
    id: Option<String>,
    exit: Option<i32>,
    answer: Option<String>,
    machine: Option<String>,
    machines: Option<Vec<String>>,
    #[serde(default)]
    person: bool,
    unassign: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub event: Option<String>,
    pub environment: Option<String>,
    pub person: Result<String, String>,
    pub start: PathBuf,
    pub abbrev: String,
}

impl Session {
    pub fn new(abbrev: String, person: Result<String, String>, start: PathBuf) -> Self {
        Self {
            event: None,
            environment: None,
            person,
            start,
            abbrev,
        }
    }
}

const READ: &str = "a query takes exactly one of `q` (a query: its claims, one line each) \
                    or `id` (one claim, in full), and at most an `environment`";

const WRITE: &str = "a mutation is exactly one act: `statement`, or `premises` with at most \
                     one `conclusion` (claim); the same with `of` (revise: a revision of that \
                     claim); `id` with `exit` and at most an `answer` (execute: your execution \
                     on that claim); `id` with `machine` (assign); `machines`, with at most \
                     `person` (declare), or with `of` (revise that environment); `machine` with \
                     `of` (revise that machine); or `unassign`";

fn read(store: &Store, session: &Session) -> Result<Graph, Failure> {
    Ok(crate::followed(
        store,
        session.event.as_deref(),
        session.environment.as_deref(),
    )?)
}

fn reading(graph: &Graph, id: &str) -> String {
    graph.reading.get(id).map_or_else(
        || {
            graph
                .revisions
                .iter()
                .rev()
                .find(|(_, of)| of == id)
                .map_or_else(
                    || "replaced".to_owned(),
                    |(revision, _)| format!("replaced by {}", crate::label(graph, revision)),
                )
        },
        |read| {
            [
                Some(if read.accepted {
                    "accepted"
                } else {
                    "not accepted"
                }),
                read.contested.then_some("contested"),
                read.contradiction.then_some("in a contradiction"),
                graph
                    .sets
                    .get("pending")
                    .is_some_and(|pending| pending.contains(id))
                    .then_some("pending"),
                graph
                    .sets
                    .get("leased")
                    .is_some_and(|leased| leased.contains(id))
                    .then_some("leased"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ")
        },
    )
}

fn labels<'a>(graph: &Graph, ids: impl IntoIterator<Item = &'a String>) -> String {
    let labels: Vec<String> = ids
        .into_iter()
        .map(|id| (graph.numbers.get(id), id))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|(_, id)| crate::label(graph, id))
        .collect();
    if labels.is_empty() {
        "—".to_owned()
    } else {
        labels.join(", ")
    }
}

fn header(graph: &Graph) -> String {
    format!(
        "at {} in {}",
        graph
            .event
            .as_deref()
            .map_or_else(|| "the empty log".to_owned(), crate::short),
        graph.environment.as_deref().map_or_else(
            || "no environment (a mutation with `machines` declares one)".to_owned(),
            |environment| format!("environment {}", crate::short(environment))
        )
    )
}

fn list(graph: &Graph, claims: &[String]) -> String {
    std::iter::once(header(graph))
        .chain(if claims.is_empty() {
            vec!["no claims".to_owned()]
        } else {
            claims
                .iter()
                .map(|id| {
                    format!(
                        "{} [{}] {}",
                        crate::label(graph, id),
                        reading(graph, id),
                        graph.claims.get(id).map_or_else(String::new, |parts| {
                            match (parts.premises.is_empty(), &parts.conclusion) {
                                (true, _) => {
                                    let text = String::from_utf8_lossy(&parts.statement);
                                    text.trim_end().split_once('\n').map_or_else(
                                        || text.trim_end().to_owned(),
                                        |(line, _)| format!("{line} …"),
                                    )
                                }
                                (false, Some(conclusion)) => format!(
                                    "{{{}}} ⇒ {}",
                                    labels(graph, &parts.premises),
                                    crate::label(graph, conclusion)
                                ),
                                (false, None) => {
                                    format!("{{{}}}, no conclusion", labels(graph, &parts.premises))
                                }
                            }
                        })
                    )
                })
                .collect()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn named(graph: &Graph, name: &str) -> Result<String, Failure> {
    graph
        .numbers
        .iter()
        .find(|(id, n)| format!("px-{n}") == name || *id == name)
        .map(|(id, _)| id.clone())
        .filter(|id| graph.claims.contains_key(id))
        .ok_or_else(|| format!("no claim {name}").into())
}

pub fn ask(store: &Store, session: Session, asked: Query) -> (Session, Result<String, Failure>) {
    let show = |graph: &Graph, claim: &str| -> String {
        let parts = graph.claims.get(claim);
        let executions: Vec<&praxis_core::Execution> = graph
            .executions
            .iter()
            .filter(|execution| execution.claim == claim)
            .collect();
        let assigns: BTreeSet<&String> = graph
            .events
            .iter()
            .filter(|event| matches!(&event.act, Act::Assign { claim: on, .. } if on == claim))
            .map(|event| &event.id)
            .collect();
        let history: Vec<String> = graph
            .events
            .iter()
            .filter_map(|event| {
                let said = match &event.act {
                    Act::Claim { claim: made } => (made == claim).then(|| "claim".to_owned()),
                    Act::Revise { revision, of } => (revision == claim)
                        .then(|| format!("revise, of {}", crate::label(graph, of))),
                    Act::Execute { execution, .. } => executions
                        .iter()
                        .find(|done| done.id == *execution)
                        .map(|done| {
                            format!(
                                "execute, machine {}, exit {}, {}",
                                crate::short(&done.machine),
                                done.code,
                                done.time
                            )
                        }),
                    Act::Assign { claim: on, machine } => {
                        (on == claim).then(|| format!("assign, machine {}", crate::short(machine)))
                    }
                    Act::Unassign { assigns: removed } => removed
                        .iter()
                        .any(|assign| assigns.contains(assign))
                        .then(|| "unassign".to_owned()),
                    Act::Declare { .. } => None,
                };
                said.map(|said| format!("{} {said}", crate::short(&event.id)))
            })
            .collect();
        let pairs: Vec<String> = graph
            .pairs
            .iter()
            .filter(|pair| pair.claim == claim)
            .map(|pair| {
                format!(
                    "{} (assign {})",
                    crate::short(&pair.machine),
                    crate::short(&pair.assign)
                )
            })
            .collect();
        format!(
            "{}\n{} [{}]\nid: {claim}\npremises: {}\nconclusion: {}\npremise of: {}\nconcluded by: {}\nrevision of: {}\nrevised by: {}\npairs: {}\nstatement:\n{}\nhistory:\n{}",
            header(graph),
            crate::label(graph, claim),
            reading(graph, claim),
            labels(graph, parts.iter().flat_map(|parts| &parts.premises)),
            labels(
                graph,
                parts.iter().filter_map(|parts| parts.conclusion.as_ref())
            ),
            labels(
                graph,
                graph
                    .claims
                    .iter()
                    .filter(|(_, other)| other.premises.contains(claim))
                    .map(|(id, _)| id)
            ),
            labels(
                graph,
                graph
                    .claims
                    .iter()
                    .filter(|(_, other)| other.conclusion.as_deref() == Some(claim))
                    .map(|(id, _)| id)
            ),
            labels(
                graph,
                graph
                    .revisions
                    .iter()
                    .filter(|(revision, _)| revision == claim)
                    .map(|(_, of)| of)
            ),
            labels(
                graph,
                graph
                    .revisions
                    .iter()
                    .filter(|(_, of)| of == claim)
                    .map(|(revision, _)| revision)
            ),
            if pairs.is_empty() {
                "—".to_owned()
            } else {
                pairs.join(", ")
            },
            parts.map_or_else(String::new, |parts| {
                String::from_utf8_lossy(&parts.statement).into_owned()
            }),
            history.join("\n"),
        )
    };
    let session = Session {
        environment: asked.environment.clone().or(session.environment),
        ..session
    };
    let answered = read(store, &session).and_then(|graph| match (&asked.q, &asked.id) {
        (Some(q), None) => Ok((list(&graph, &query(&graph, &q.parse::<Term>()?)?), graph)),
        (None, Some(name)) => named(&graph, name).map(|id| (show(&graph, &id), graph)),
        (Some(_), Some(_)) | (None, None) => Err(READ.into()),
    });
    match answered {
        Ok((text, graph)) => (
            Session {
                event: graph.event,
                ..session
            },
            Ok(text),
        ),
        Err(e) => (session, Err(e)),
    }
}

fn person(session: &Session) -> Result<String, Failure> {
    session.person.clone().map_err(Failure::from)
}

pub fn mutate(
    store: &mut Store,
    session: Session,
    mutation: Mutation,
) -> (Session, Result<String, Failure>) {
    let Mutation {
        statement,
        premises,
        conclusion,
        of,
        id,
        exit,
        answer,
        machine,
        machines,
        person: with_person,
        unassign: assigns,
    } = mutation;
    let mutated = (|| -> Result<(Graph, Wrote, Touched), Failure> {
        let before = read(store, &session)?;
        let parents: Vec<String> = before.event.iter().cloned().collect();
        let stated = statement.is_some() || !premises.is_empty() || conclusion.is_some();
        let parts = Parts {
            statement: statement.unwrap_or_default().into_bytes(),
            premises: premises.into_iter().collect(),
            conclusion,
        };
        let machined = |text: &String| crate::machine(text, &session.start);
        let declared = |machines: &[String]| -> Result<Vec<Machine>, Failure> {
            Ok(machines
                .iter()
                .map(machined)
                .chain(with_person.then(|| {
                    person(&session)
                        .map(Machine::Hash)
                        .map_err(|e| e.to_string())
                }))
                .collect::<Result<Vec<_>, String>>()?)
        };
        let (wrote, touched) = match (stated, of, id, exit, machine, machines, assigns) {
            (true, None, None, None, None, None, None) => {
                (claim(store, &parents, &parts)?, Touched::Claim)
            }
            (true, Some(of), None, None, None, None, None) => (
                revise(store, &parents, &Revision::Claim(parts), &of)?,
                Touched::Claim,
            ),
            (false, None, Some(id), Some(code), None, None, None) => (
                execute(
                    store,
                    &parents,
                    &id,
                    &person(&session)?,
                    code,
                    answer.unwrap_or_default().as_bytes(),
                )?,
                Touched::On(named(&before, &id)?),
            ),
            (false, None, Some(id), None, Some(machine), None, None) => (
                assign(store, &parents, &id, &machined(&machine)?)?,
                Touched::On(named(&before, &id)?),
            ),
            (false, Some(of), None, None, Some(machine), None, None) => {
                let bytes = match machined(&machine)? {
                    Machine::Bytes(bytes) => Ok(bytes),
                    Machine::Hash(_) => Err("a machine's revision is its bytes: a file"),
                }?;
                (
                    revise(store, &parents, &Revision::Machine(bytes), &of)?,
                    Touched::Machine,
                )
            }
            (false, None, None, None, None, Some(machines), None) => (
                declare(store, &parents, &declared(&machines)?)?,
                Touched::Environment,
            ),
            (false, Some(of), None, None, None, Some(machines), None) => (
                revise(
                    store,
                    &parents,
                    &Revision::Environment(declared(&machines)?),
                    &of,
                )?,
                Touched::Environment,
            ),
            (false, None, None, None, None, None, Some(assigns)) => {
                (unassign(store, &parents, &assigns)?, Touched::Nothing)
            }
            _ => Err(WRITE)?,
        };
        Ok((before, wrote, touched))
    })();
    match mutated {
        Err(e) => (session, Err(e)),
        Ok((before, wrote, touched)) => {
            let session = Session {
                event: wrote.event.clone().or_else(|| before.event.clone()),
                environment: match touched {
                    Touched::Environment => Some(wrote.id.clone()),
                    Touched::Claim | Touched::On(_) | Touched::Machine | Touched::Nothing => {
                        session.environment
                    }
                },
                ..session
            };
            let replied = read(store, &session).map(|graph| {
                let claims: Vec<String> = graph
                    .order
                    .iter()
                    .filter(|id| match &touched {
                        Touched::Claim => **id == wrote.id || !before.claims.contains_key(*id),
                        Touched::On(claim) => *id == claim,
                        Touched::Machine | Touched::Environment | Touched::Nothing => false,
                    })
                    .cloned()
                    .collect();
                let said = match &touched {
                    Touched::Environment => format!("environment {}", wrote.id),
                    Touched::Machine => format!("machine {}", wrote.id),
                    Touched::Claim | Touched::On(_) | Touched::Nothing => {
                        wrote.event.as_deref().map_or_else(
                            || "nothing written: the entry is already in the log".to_owned(),
                            |event| format!("event {event}"),
                        )
                    }
                };
                format!("{said}\n{}", list(&graph, &claims))
            });
            (session, replied)
        }
    }
}

enum Touched {
    Claim,
    On(String),
    Machine,
    Environment,
    Nothing,
}

pub fn main(_: &[String]) -> ExitCode {
    let ran = (|| -> Result<(), Failure> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let mut store = open(Place::Nearest {
            start: &start,
            home: &home,
        })?;
        let abbrev = crate::abbrev(&fs::read(env::current_exe()?)?);
        io::stdin()
            .lock()
            .lines()
            .try_fold(
                Session::new(abbrev, crate::person(&home), start.clone()),
                |session, line| {
                    let (session, reply) = respond(&mut store, session, &line?);
                    reply
                        .map_or(Ok(()), |reply| writeln!(io::stdout(), "{reply}"))
                        .map(|()| session)
                        .map_err(Failure::from)
                },
            )
            .map(drop)
    })();
    let (code, line) = ran.map_or_else(
        |e| (ExitCode::FAILURE, format!("praxis mcp: {e}\n")),
        |()| (ExitCode::SUCCESS, String::new()),
    );
    eprint!("{line}");
    code
}

#[derive(Deserialize)]
struct Request {
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Value,
}

#[derive(Deserialize)]
struct Call {
    name: String,
    arguments: Value,
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

const QUERY: &str = "A query: an s-expression whose value is a set of claims. It reads the current claims at the event this session last read, in its environment: a claim that a revision replaced is not listed, and `id` still shows it. The reply's first line names the event and the environment; then one line per claim, in creation order unless sorted: px-N, [how it reads], and its statement's first line, or for a claim with premises `{premises} ⇒ conclusion` or `{premises}, no conclusion` (a NOT).\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (match \"text\")\nrelation = name | (converse R) | (closure R)\n\n(intersect S ...) takes any number of sets; (intersect) is *. A sort is outermost: (sort (topo R) S) lists each claim of S before every claim of S that (closure R) reaches from it, ties in creation order. Sets: accepted (an execution that counts in the environment exited 0 on the claim, or it is the conclusion of an accepted claim whose premises are all accepted), contested (one execution on it exited 0 and another did not), contradiction (a premise of an accepted NOT whose premises are all accepted), pending (a pair of the claim and a machine the environment holds, its premises accepted, and the machine not yet run on it), leased (a pending pair a worker is running). Relations, each read claim to other: premise, conclusion, revision (claim is a revision of other). (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, px-N, or statement contains t, ignoring case.\n\nPremises of x: (image premise \"x\"). What concludes x: (image (converse conclusion) \"x\"). Claims that name x as a premise: (image (converse premise) \"x\"). Not accepted: (minus * accepted).";

const MUTATE: &str = "Writes to the Praxis log, after the event this session last read. Each call is exactly one act, picked by the fields given; the log only grows and no entry changes. A reference to a claim is its px-N or its id; a machine is a file's path, read as its bytes, or a 64-hex hash.\n- {statement}: a claim that states those words.\n- {premises, conclusion}: a claim that its premises give its conclusion. It has no statement, and its conclusion has no premises of its own.\n- {premises}: a NOT, the claim that its premises are not all true.\n- any of those with {of}: a revision of the claim `of`. Each claim that names `of` as a premise is built again with the revision as that premise, and every pair of the claim it was built from applies to it.\n- {id, exit} with at most {answer}: your execution on the claim, as the person your SSH key names. Exit 0 accepts the claim; any other exit does not. No act withdraws an accept: to say a claim c is untrue, accept the NOT of c, {premises: [c]}.\n- {id, machine}: a pair, so that reconciliation runs the machine on the claim and each revision of it.\n- {unassign: [assign events]}: removes those pairs.\n- {machines} with at most {person: true}: declares an environment of those machines, and you among them with `person`; this session then reads in it.\n- {machines, of}: a revision of the environment `of`. {machine, of}: a revision of the machine `of` to a file's bytes.\nThe same statement, premises, and conclusion are the same claim, so writing one that exists returns it.";

pub fn respond(store: &mut Store, session: Session, line: &str) -> (Session, Option<Value>) {
    match Some(line)
        .filter(|line| !line.trim().is_empty())
        .map(serde_json::from_str::<Request>)
    {
        None => (session, None),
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
        Some(Ok(Request { id: None, .. })) => (session, None),
        Some(Ok(Request {
            id: Some(id),
            method,
            params,
        })) => {
            let (session, result) = match method.as_str() {
                "initialize" => {
                    let version = session.abbrev.clone();
                    (
                        session,
                        Ok(json!({
                            "protocolVersion": "2025-03-26",
                            "capabilities": {"tools": {}},
                            "serverInfo": {"name": "praxis", "version": version},
                        })),
                    )
                }
                "ping" => (session, Ok(json!({}))),
                "tools/list" => (
                    session,
                    Ok(json!({"tools": [
                        {
                            "name": "query",
                            "description": "Reads the Praxis graph: claims, each an entry of a statement, premises, and at most one conclusion, named by the hash of that entry and numbered px-N in this store, read in an environment, a set of machines whose executions count. Pass exactly one of `q` or `id`.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "q": {"type": "string", "description": QUERY},
                                    "id": {
                                        "type": "string",
                                        "description": "A claim, by px-N or id. The reply is that claim in full: how it reads, its id, its premises and conclusion, the claims that name it, its revisions, its pairs, its statement, and its history (every event that names it, each execution with its machine and exit)."
                                    },
                                    "environment": {
                                        "type": "string",
                                        "description": "An environment's id, or a unique prefix of it; this session reads in it from then on. Without one, the session reads in the environment last declared."
                                    }
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": true}
                        },
                        {
                            "name": "mutate",
                            "description": MUTATE,
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "statement": {"type": "string", "description": "What the claim states. Absent for a claim with premises."},
                                    "premises": {"type": "array", "items": {"type": "string"}, "description": "The claims this claim names as its premises."},
                                    "conclusion": {"type": "string", "description": "The claim the premises give. Absent for a NOT."},
                                    "of": {"type": "string", "description": "The claim, environment, or machine this one is a revision of."},
                                    "id": {"type": "string", "description": "The claim your execution is on, or the claim a machine is assigned to."},
                                    "exit": {"type": "integer", "description": "Your execution's exit code: 0 accepts the claim."},
                                    "answer": {"type": "string", "description": "Your execution's answer, text."},
                                    "machine": {"type": "string", "description": "A machine: a file's path or a hash."},
                                    "machines": {"type": "array", "items": {"type": "string"}, "description": "An environment's machines: files' paths or hashes."},
                                    "person": {"type": "boolean", "description": "With `machines`: you among them."},
                                    "unassign": {"type": "array", "items": {"type": "string"}, "description": "The assign events whose pairs to remove."}
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": false, "destructiveHint": false}
                        }
                    ]})),
                ),
                "tools/call" => match serde_json::from_value::<Call>(params) {
                    Err(e) => (session, Err((-32602, e.to_string()))),
                    Ok(Call { name, arguments }) => {
                        let (session, replied) = match name.as_str() {
                            "query" => match serde_json::from_value(arguments) {
                                Ok(asked) => ask(store, session, asked),
                                Err(e) => (session, Err(Failure::from(e))),
                            },
                            "mutate" => match serde_json::from_value(arguments) {
                                Ok(mutation) => mutate(store, session, mutation),
                                Err(e) => (session, Err(Failure::from(e))),
                            },
                            other => (
                                session,
                                Err(format!("no tool {other}: the tools are query and mutate")
                                    .into()),
                            ),
                        };
                        let (text, failed) = match replied {
                            Ok(text) => (text, false),
                            Err(e) => (e.to_string(), true),
                        };
                        (
                            session,
                            Ok(
                                json!({"content": [{"type": "text", "text": text}], "isError": failed}),
                            ),
                        )
                    }
                },
                other => (session, Err((-32601, format!("no method {other}")))),
            };
            (
                session,
                Some(result.map_or_else(
                    |(code, message)| failure(&id, code, &message),
                    |result| json!({"jsonrpc": "2.0", "id": id, "result": result}),
                )),
            )
        }
    }
}
