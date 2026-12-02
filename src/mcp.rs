use crate::{Person, Worker};
use praxis_core::{
    Act, At, Claim, Clock, Place, Reconciliation, Revision, Store, Term, Verdict, assign, claim,
    open, query, revise,
};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::SystemTime;
use std::{env, fs};

type Failure = Box<dyn std::error::Error>;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    q: Option<String>,
    id: Option<String>,
    tag: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    statement: Option<String>,
    #[serde(default)]
    premises: Vec<String>,
    conclusion: Option<String>,
    supersedes: Option<Vec<String>>,
    id: Option<String>,
    work: Option<String>,
    machine: Option<String>,
    trust: Option<Vec<String>>,
    distrust: Option<Vec<String>>,
    withdraw: Option<Vec<String>>,
    tag: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub tag: String,
    pub person: Result<Person, String>,
    pub home: PathBuf,
    pub start: PathBuf,
    pub abbrev: String,
    pub worker: String,
    pub clock: Clock,
}

const READ: &str = "a query takes exactly one of `q` (a query: its claims and machines, one line \
                    each) or `id` (one claim, in full), and at most a `tag`";

const WRITE: &str = "a mutation is exactly one act: `statement`, or `premises` with at most one \
                     `conclusion` (claim); the same with `supersedes` (revise: a revision of \
                     those claims); `id` with `machine` (assign); `machine` with `supersedes` \
                     (revise those machines); `withdraw`; `work` (run trusted machines on the \
                     claims of a query and sign their verdicts); `trust`; or `distrust`";

fn read(store: &Store, session: &Session) -> Result<Reconciliation, Failure> {
    crate::read(
        store,
        &At::Now(session.clock),
        &crate::trusted(&session.home, &session.tag, &session.person)?,
    )
}

fn reading(read: &Reconciliation, id: &str) -> String {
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
                |(revision, _)| format!("replaced by {}", crate::label(read, revision)),
            )
    } else {
        [
            Some(if within("accepted") {
                "accepted"
            } else {
                "not accepted"
            }),
            within("contested").then_some("contested"),
            within("contradiction").then_some("in a contradiction"),
            within("unsigned").then_some("unsigned"),
            within("leased").then_some("leased"),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
    }
}

fn labels<'a>(read: &Reconciliation, ids: impl IntoIterator<Item = &'a String>) -> String {
    let labels: Vec<String> = ids
        .into_iter()
        .map(|id| (read.numbers.get(id), id))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|(_, id)| crate::label(read, id))
        .collect();
    if labels.is_empty() {
        "—".to_owned()
    } else {
        labels.join(", ")
    }
}

fn header(read: &Reconciliation, session: &Session) -> String {
    format!(
        "at {} in the tag {}, {} machines and {} keys",
        read.actions.last().map_or_else(
            || "the empty log".to_owned(),
            |action| crate::short(&action.id)
        ),
        session.tag,
        read.machines.len(),
        read.keys.len()
    )
}

fn list(read: &Reconciliation, session: &Session, members: &[String]) -> String {
    std::iter::once(header(read, session))
        .chain(if members.is_empty() {
            vec!["nothing".to_owned()]
        } else {
            members
                .iter()
                .map(|id| {
                    read.claims.get(id).map_or_else(
                        || format!("machine {id}"),
                        |entry| {
                            format!(
                                "{} [{}] {}",
                                crate::label(read, id),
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
                                        crate::label(read, conclusion)
                                    ),
                                    (false, None) => {
                                        format!(
                                            "{{{}}}, no conclusion",
                                            labels(read, &entry.premises)
                                        )
                                    }
                                }
                            )
                        },
                    )
                })
                .collect()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn ask(store: &Store, session: Session, asked: Query) -> (Session, Result<String, Failure>) {
    let session = Session {
        tag: asked.tag.clone().unwrap_or(session.tag),
        ..session
    };
    let show = |graph: &Reconciliation, claim: &String| -> String {
        let entry = graph.claims.get(claim);
        let assigns: BTreeSet<&String> = graph
            .actions
            .iter()
            .filter(|action| matches!(&action.act, Act::Assign { claim: on, .. } if on == claim))
            .map(|action| &action.id)
            .collect();
        let history: Vec<String> = graph
            .actions
            .iter()
            .filter_map(|action| {
                match &action.act {
                    Act::Claim { claim: made } => (made == claim).then(|| "claim".to_owned()),
                    Act::Revise {
                        revision,
                        supersedes,
                    } => (revision == claim)
                        .then(|| format!("revise, supersedes {}", labels(graph, supersedes)))
                        .or_else(|| {
                            supersedes.contains(claim).then(|| {
                                format!("revise, superseded by {}", crate::label(graph, revision))
                            })
                        }),
                    Act::Sign {
                        claim: on,
                        machine,
                        verdict,
                    } => (on == claim).then(|| {
                        format!(
                            "sign, {} by the machine {}{}",
                            match verdict {
                                Verdict::Accept => "accept",
                                Verdict::Reject => "reject",
                            },
                            crate::short(machine),
                            if graph.machines.contains(machine) && graph.keys.contains(&action.key)
                            {
                                ""
                            } else {
                                ", not counted in this tag"
                            }
                        )
                    }),
                    Act::Assign { claim: on, machine } => {
                        (on == claim).then(|| format!("assign, machine {}", crate::short(machine)))
                    }
                    Act::Withdraw { assigns: removed } => removed
                        .iter()
                        .any(|assign| assigns.contains(assign))
                        .then(|| "withdraw".to_owned()),
                }
                .map(|said| {
                    format!(
                        "{} {said}, signed by the key {}",
                        crate::short(&action.id),
                        crate::short(&action.key)
                    )
                })
            })
            .collect();
        let related = |pairs: &praxis_core::Relation, from: bool| -> Vec<String> {
            pairs
                .iter()
                .filter(|(x, y)| if from { x == claim } else { y == claim })
                .map(|(x, y)| if from { y.clone() } else { x.clone() })
                .collect()
        };
        let machines: Vec<String> = related(&graph.assignment, true)
            .iter()
            .map(|machine| crate::short(machine))
            .collect();
        format!(
            "{}\n{} [{}]\nid: {claim}\npremises: {}\nconclusion: {}\npremise of: {}\nconcluded by: {}\nrevision of: {}\nrevised by: {}\nassigned to: {}\nstatement:\n{}\nhistory:\n{}",
            header(graph, &session),
            crate::label(graph, claim),
            reading(graph, claim),
            labels(graph, &related(&graph.premise, true)),
            labels(graph, &related(&graph.conclusion, true)),
            labels(graph, &related(&graph.premise, false)),
            labels(graph, &related(&graph.conclusion, false)),
            labels(graph, &related(&graph.revision, true)),
            labels(graph, &related(&graph.revision, false)),
            if machines.is_empty() {
                "—".to_owned()
            } else {
                machines.join(", ")
            },
            entry.map_or_else(String::new, |entry| {
                String::from_utf8_lossy(&entry.statement).into_owned()
            }),
            history.join("\n"),
        )
    };
    let answered = read(store, &session).and_then(|graph| match (&asked.q, &asked.id) {
        (Some(q), None) => Ok(list(&graph, &session, &query(&graph, &q.parse::<Term>()?)?)),
        (None, Some(name)) => Ok(show(&graph, &crate::named(&graph, name)?)),
        (Some(_), Some(_)) | (None, None) => Err(READ.into()),
    });
    (session, answered)
}

enum Touched {
    Claim(String),
    On(String),
    Nothing,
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
        supersedes,
        id,
        work,
        machine,
        trust,
        distrust,
        withdraw: assigns,
        tag,
    } = mutation;
    let session = Session {
        tag: tag.unwrap_or(session.tag),
        ..session
    };
    let mutated = (|| -> Result<String, Failure> {
        use crate::Trusted;
        let before = read(store, &session)?;
        let stated = statement.is_some() || !premises.is_empty() || conclusion.is_some();
        let entry = Claim {
            statement: statement.unwrap_or_default().into_bytes(),
            premises: premises.into_iter().collect(),
            conclusion,
        };
        let me = || session.person.clone().map_err(Failure::from);
        let machined = |text: &String| crate::machine(text, &session.start);
        let tagged = |change: &dyn Fn(&Trusted, &Trusted) -> Trusted,
                      texts: &[String]|
         -> Result<(String, Touched), Failure> {
            let named = texts.iter().try_fold(Trusted::default(), |named, text| {
                crate::member(text, &session.start).map(|member| crate::joined(&named, &member))
            })?;
            let after = change(
                &Trusted {
                    machines: before.machines.clone(),
                    keys: before.keys.clone(),
                },
                &named,
            );
            crate::trust(&session.home, &session.tag, &after)?;
            Ok((
                format!(
                    "the tag {} trusts {} machines and {} keys",
                    session.tag,
                    after.machines.len(),
                    after.keys.len()
                ),
                Touched::Nothing,
            ))
        };
        let written = |wrote: praxis_core::Wrote| {
            wrote.action.map_or_else(
                || "nothing written: the entry is already in the log".to_owned(),
                |action| format!("action {action}"),
            )
        };
        let (said, touched) = match (
            stated, supersedes, id, work, machine, trust, distrust, assigns,
        ) {
            (true, None, None, None, None, None, None, None) => {
                let wrote = crate::by(&me()?, |by| claim(store, &entry, by))?;
                let made = wrote.id.clone();
                (written(wrote), Touched::Claim(made))
            }
            (true, Some(of), None, None, None, None, None, None) => {
                let wrote =
                    crate::by(&me()?, |by| revise(store, &Revision::Claim(entry), &of, by))?;
                let made = wrote.id.clone();
                (written(wrote), Touched::Claim(made))
            }
            (false, None, None, Some(text), None, None, None, None) => {
                let lines = crate::worked(
                    store,
                    &crate::trusted(&session.home, &session.tag, &session.person)?,
                    &text.parse::<Term>()?,
                    &Worker {
                        name: &session.worker,
                        me: &me()?,
                        terminal: None,
                        clock: session.clock,
                    },
                )?;
                (
                    if lines.is_empty() {
                        "nothing to work".to_owned()
                    } else {
                        lines.join("\n")
                    },
                    Touched::Nothing,
                )
            }
            (false, None, Some(id), None, Some(machine), None, None, None) => {
                let on = crate::named(&before, &id)?;
                let machine = machined(&machine)?;
                let wrote = crate::by(&me()?, |by| assign(store, &on, &machine, by))?;
                (written(wrote), Touched::On(on))
            }
            (false, Some(of), None, None, Some(machine), None, None, None) => {
                let command = match machined(&machine)? {
                    praxis_core::Machine::Bytes(command) => Ok(command),
                    praxis_core::Machine::Hash(_) => {
                        Err("a machine's revision is its bytes: a file")
                    }
                }?;
                let wrote = crate::by(&me()?, |by| {
                    revise(store, &Revision::Machine(command), &of, by)
                })?;
                (format!("machine {}", wrote.id), Touched::Nothing)
            }
            (false, None, None, None, None, Some(texts), None, None) => {
                tagged(&crate::joined, &texts)?
            }
            (false, None, None, None, None, None, Some(texts), None) => {
                tagged(&crate::parted, &texts)?
            }
            (false, None, None, None, None, None, None, Some(assigns)) => {
                let wrote = crate::by(&me()?, |by| praxis_core::withdraw(store, &assigns, by))?;
                (written(wrote), Touched::Nothing)
            }
            _ => Err(WRITE)?,
        };
        let after = read(store, &session)?;
        let members: Vec<String> = after
            .order
            .iter()
            .filter(|id| match &touched {
                Touched::Claim(made) => {
                    *id == made
                        || (after.claims.contains_key(*id) && !before.claims.contains_key(*id))
                }
                Touched::On(claim) => *id == claim,
                Touched::Nothing => false,
            })
            .cloned()
            .collect();
        Ok(format!("{said}\n{}", list(&after, &session, &members)))
    })();
    (session, mutated)
}

pub fn main(_: &[String]) -> ExitCode {
    let ran = (|| -> Result<(), Failure> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let mut store = open(Place::Nearest {
            start: &start,
            home: &home,
        })?;
        let first = Session {
            tag: crate::TAG.to_owned(),
            person: crate::person(&home),
            abbrev: crate::abbrev(&fs::read(env::current_exe()?)?),
            worker: format!("praxis mcp {}", std::process::id()),
            home,
            start,
            clock: SystemTime::now,
        };
        io::stdin()
            .lock()
            .lines()
            .try_fold(first, |session, line| {
                let (session, reply) = respond(&mut store, session, &line?);
                reply
                    .map_or(Ok(()), |reply| writeln!(io::stdout(), "{reply}"))
                    .map(|()| session)
                    .map_err(Failure::from)
            })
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

const QUERY: &str = "A query: an s-expression whose value is a sequence of claims and machines, read from the store as it is, with the machines and the keys this session's tag trusts. The reply's first line names the store's last action and the tag; then one line per member, in creation order unless sorted: a claim as px-N, [how it reads], and its statement's first line, or for a claim with premises `{premises} ⇒ conclusion` or `{premises}, no conclusion` (a NOT); a machine as its hash.\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (accepted S) | (match \"text\")\nrelation = name | (converse R) | (closure R) | (union R R) | (intersect R ...) | (minus R R)\n\n`*` is every claim, replaced ones too. (accepted S) is the claims of S accepted among S: a claim with an accept, which is a signed verdict of accept whose machine and whose key the tag trusts, or the conclusion of an accepted claim whose premises are all accepted. Relations: premise, conclusion, revision (claim to the claim it supersedes), each claim to claim; assignment, accept, reject, lease, each claim to machine. (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, px-N, or statement contains t, ignoring case. A sort is outermost.\n\nNamed sets, each a query already made: replaced; current, (minus * replaced); accepted, (accepted current); contested, an accept and a reject; contradiction, the premises of an accepted NOT whose premises are all accepted; unsigned, an assignment whose machine has no accept and no reject on the claim; ready, unsigned, current, and every premise accepted; leased.\n\nThe current claims: current. Not accepted: (minus current accepted). Premises of x: (image premise \"x\"). What concludes x: (image (converse conclusion) \"x\"). The machines that accepted x: (image accept \"x\"). Assigned to a machine: (image (converse assignment) \"<hash>\").";

const MUTATE: &str = "Writes to the Praxis log, after the store's last action. Each call is exactly one act, picked by the fields given; the log only grows and no entry changes. Every action is signed with your SSH key, and the log checks the signature. A reference to a claim is its px-N or its id; a machine is a file's path, read as its bytes, or a 64-hex hash.\n- {statement}: a claim that states those words.\n- {premises, conclusion}: a claim that its premises give its conclusion. It has no statement, and its conclusion has no premises of its own.\n- {premises}: a NOT, the claim that its premises are not all true.\n- any of those with {supersedes}: a revision that supersedes those claims. Each claim that names a superseded claim as a premise is built again with the revision as that premise, and every assignment of the claim it was built from applies to it.\n- {id, machine}: an assignment, a standing order that the machine judge the claim and each revision of it.\n- {withdraw: [assign actions]}: removes those assignments.\n- {work: query}: does the work of the query's claims. For each unsigned assignment of a trusted machine whose claim is current and has every premise accepted, it runs the machine once on the claim and signs the verdict, accept or reject, with your key; a run that gives neither signs nothing. The reply has one line for each assignment worked, then the machine's trace. A machine that asks a person has no terminal here and gives no verdict: a person works their own assignments with `praxis work` in a terminal. No act signs a verdict that no machine gave, and no act withdraws an accept: to say a claim c is untrue, assign and work the NOT of c, {premises: [c]}.\n- {machine, supersedes}: a revision of those machines to a file's bytes.\n- {trust: [members]} or {distrust: [members]}: adds machines and keys to this session's tag, or takes them out. A member is a machine's file or hash, a public key's file, or `key:` and a key's id. A tag is the machines and the keys whose signed verdicts count for you; it is yours and is no part of the log. Without a tag's file, the tag trusts your machine and your key.\n`tag` on any call picks the tag this session reads in from then on.\nThe same statement, premises, and conclusion are the same claim, so writing one that exists returns it.";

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
                            "description": "Reads the Praxis graph: claims, each an entry of a statement, premises, and at most one conclusion, named by the hash of that entry and numbered px-N in this store, read in a tag, the machines and the keys whose signed verdicts count. Pass exactly one of `q` or `id`.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "q": {"type": "string", "description": QUERY},
                                    "id": {
                                        "type": "string",
                                        "description": "A claim, by px-N or id. The reply is that claim in full: how it reads, its id, its premises and conclusion, the claims that name it, its revisions, the machines assigned to it, its statement, and its history (every action that names it, each with the key that signed it)."
                                    },
                                    "tag": {
                                        "type": "string",
                                        "description": "A tag's name; this session reads in it from then on. Without one, the session reads in the tag `default`."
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
                                    "supersedes": {"type": "array", "items": {"type": "string"}, "description": "The claims, or with `machine` the machines, this one supersedes."},
                                    "id": {"type": "string", "description": "The claim a machine is assigned to."},
                                    "work": {"type": "string", "description": "A query: the claims whose unsigned assignments to work."},
                                    "machine": {"type": "string", "description": "A machine: a file's path or a hash."},
                                    "trust": {"type": "array", "items": {"type": "string"}, "description": "Machines and keys to add to the tag: a machine's file or hash, a public key's file, or `key:` and a key's id."},
                                    "distrust": {"type": "array", "items": {"type": "string"}, "description": "Machines and keys to take out of the tag, named as for `trust`."},
                                    "withdraw": {"type": "array", "items": {"type": "string"}, "description": "The assign actions whose assignments to remove."},
                                    "tag": {"type": "string", "description": "A tag's name; this session reads in it from then on."}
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
