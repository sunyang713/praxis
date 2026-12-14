use crate::{Person, Trusted, labels};
use praxis_core::{
    Claim, Revision, Store, Term, Type, View, assign, claim, last, leases, open, query, revise,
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
    view: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    statement: Option<String>,
    #[serde(default)]
    premises: Vec<String>,
    conclusion: Option<String>,
    revises: Option<Vec<String>>,
    id: Option<String>,
    machine: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Change {
    view: Option<String>,
    #[serde(default)]
    trust: Vec<String>,
    #[serde(default)]
    distrust: Vec<String>,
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
    after: Trusted,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub view: String,
    pub person: Result<Person, String>,
    pub home: PathBuf,
    pub start: PathBuf,
    pub abbrev: String,
    pub asks: Asks,
    pub asking: Option<Asking>,
}

const READ: &str = "`q` and `id` both passed or both missing: pass exactly one, `q` for a query \
                    whose claims and machines print one line each, or `id` for one claim in full, \
                    and at most one `view`, the name of a named view";

const WRITE: &str = "pass `statement`, or `premises` with at most one `conclusion`, for a claim; \
                     `id` and `revises` for a revision, where `id` is a claim in the store that \
                     revises those claims; or `id` and `machine` for an assignment. In a shell, `praxis work` runs machines, \
                     `praxis withdraw` ends an assignment, and `--key` names the key that a \
                     command signs with; the tool `trust` asks the person to change the machines \
                     and the keys of a named view";

const CHANGE: &str = "pass `trust`, `distrust`, or both, each a list of machines and keys: a \
                      machine's file path or hash, a public key's file path, or `key:` and a \
                      key's id; and at most one `view`, the session's named view when omitted";

fn read(store: &Store, session: &Session) -> Result<View, Failure> {
    crate::read(
        store,
        &last(store)?,
        &leases(store)?,
        &crate::trusted(&session.home, &session.view, &session.person)?,
    )
}

fn header(read: &View, session: &Session) -> String {
    format!(
        "at {} in the named view {}, of {} and {}; {}",
        read.actions.last().map_or_else(
            || "the empty log".to_owned(),
            |action| crate::abbrev(&action.id)
        ),
        session.view,
        crate::plural(read.machines.len(), "machine"),
        crate::plural(read.keys.len(), "key"),
        session
            .person
            .as_ref()
            .map_or_else(Clone::clone, |me| format!("your machine is {}", me.id))
    )
}

fn list(read: &View, session: &Session, members: &[String]) -> String {
    std::iter::once(header(read, session))
        .chain(if members.is_empty() {
            vec!["nothing".to_owned()]
        } else {
            members.iter().map(|id| crate::listed(read, id)).collect()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn ask(store: &Store, session: Session, asked: Query) -> (Session, Result<String, Failure>) {
    let session = Session {
        view: asked.view.clone().unwrap_or(session.view),
        ..session
    };
    let show = |read: &View, claim: &String| -> String {
        let entry = read.claims.get(claim);
        let assigns: BTreeSet<&String> = read
            .actions
            .iter()
            .filter(
                |action| matches!(&action.r#type, Type::Assign { claim: on, .. } if on == claim),
            )
            .map(|action| &action.id)
            .collect();
        let history: Vec<String> = read
            .actions
            .iter()
            .filter_map(|action| {
                match &action.r#type {
                    Type::Claim { claim: made } => (made == claim).then(|| "claim".to_owned()),
                    Type::Revise { revision, revises } => (revision.named() == claim)
                        .then(|| format!("revise, revises {}", labels(read, revises)))
                        .or_else(|| {
                            revises.contains(claim).then(|| {
                                format!(
                                    "revise, revised by {}",
                                    crate::label(read, revision.named())
                                )
                            })
                        }),
                    Type::Sign {
                        claim: on,
                        machine,
                        exit,
                    } => (on == claim).then(|| {
                        format!(
                            "sign, the machine {} {} it{}",
                            crate::abbrev(machine),
                            match exit {
                                praxis_core::Exit::Proved => "proved",
                                praxis_core::Exit::NotProved => "did not prove",
                            },
                            if read.machines.contains(machine) && read.keys.contains(&action.key) {
                                ""
                            } else {
                                ", not counted in this named view"
                            }
                        )
                    }),
                    Type::Assign { claim: on, machine } => (on == claim)
                        .then(|| format!("assign, the machine {}", crate::abbrev(machine))),
                    Type::Withdraw { assigns: removed } => removed
                        .iter()
                        .any(|assign| assigns.contains(assign))
                        .then(|| "withdraw".to_owned()),
                }
                .map(|said| {
                    format!(
                        "{} {said}, signed by the key {}",
                        crate::abbrev(&action.id),
                        crate::abbrev(&action.key)
                    )
                })
            })
            .collect();
        let related = |pairs: &BTreeSet<(String, String)>, from: bool| -> Vec<String> {
            pairs
                .iter()
                .filter(|(x, y)| if from { x == claim } else { y == claim })
                .map(|(x, y)| if from { y.clone() } else { x.clone() })
                .collect()
        };
        let machines: Vec<String> = related(&read.assignment, true)
            .iter()
            .map(|machine| crate::abbrev(machine))
            .collect();
        let held = praxis_core::provenance(
            read,
            &read.sets.get("accepted").cloned().unwrap_or_default(),
            claim,
        );
        let listed = |lines: Vec<String>| {
            if lines.is_empty() {
                "—".to_owned()
            } else {
                lines.join("; ")
            }
        };
        let provers: BTreeSet<&String> = held.accepts.iter().map(|(_, machine)| machine).collect();
        let provenance = format!(
            "accepts in its provenance: {}\nlongest chain of premises: {}\ncontested in its provenance: {}\nmachines in its provenance: {}",
            listed(
                held.keys
                    .iter()
                    .map(|(on, machine, key)| format!(
                        "{} by the machine {} under the key {}",
                        crate::label(read, on),
                        crate::abbrev(machine),
                        crate::abbrev(key)
                    ))
                    .collect()
            ),
            held.chain,
            listed(
                held.contested
                    .iter()
                    .map(|contested| format!(
                        "{} ({})",
                        crate::label(read, contested),
                        read.actions
                            .iter()
                            .filter_map(|action| match &action.r#type {
                                Type::Sign {
                                    claim: on,
                                    machine,
                                    exit,
                                } => (on == contested
                                    && read.machines.contains(machine)
                                    && read.keys.contains(&action.key))
                                .then(|| format!(
                                    "{} by the machine {} under the key {}",
                                    match exit {
                                        praxis_core::Exit::Proved => "accept",
                                        praxis_core::Exit::NotProved => "reject",
                                    },
                                    crate::abbrev(machine),
                                    crate::abbrev(&action.key)
                                )),
                                Type::Claim { .. }
                                | Type::Revise { .. }
                                | Type::Assign { .. }
                                | Type::Withdraw { .. } => None,
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                    .collect()
            ),
            listed(
                provers
                    .iter()
                    .map(|machine| format!(
                        "{}, {}",
                        crate::abbrev(machine),
                        crate::counted(read, machine)
                    ))
                    .collect()
            ),
        );
        format!(
            "{}\n{} [{}]{}\nid: {claim}\npremises: {}\nconclusion: {}\npremise of: {}\nconcluded by: {}\nrevision of: {}\nrevised by: {}\nassigned to: {}\n{provenance}\nstatement:\n{}\nhistory:\n{}",
            header(read, &session),
            crate::label(read, claim),
            crate::state(read, claim),
            crate::unaccepted(read, &session.view, claim)
                .iter()
                .map(|line| format!("\n  {line}"))
                .collect::<String>(),
            labels(read, &related(&read.premise, true)),
            labels(read, &related(&read.conclusion, true)),
            labels(read, &related(&read.premise, false)),
            labels(read, &related(&read.conclusion, false)),
            labels(read, &related(&read.revises, true)),
            labels(read, &related(&read.revises, false)),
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
    let answered = read(store, &session).and_then(|read| match (&asked.q, &asked.id) {
        (Some(q), None) => Ok(list(&read, &session, &query(&read, &q.parse::<Term>()?)?)),
        (None, Some(name)) => Ok(show(&read, &crate::named(&read, name)?)),
        (Some(_), Some(_)) | (None, None) => Err(READ.into()),
    });
    (session, answered)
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
        revises,
        id,
        machine,
    } = mutation;
    let mutated = (|| -> Result<String, Failure> {
        let before = read(store, &session)?;
        let stated = statement.is_some() || !premises.is_empty() || conclusion.is_some();
        let entry = Claim {
            statement: statement.unwrap_or_default().into_bytes(),
            premises: premises.into_iter().collect(),
            conclusion,
        };
        let me = || session.person.clone().map_err(Failure::from);
        let (said, touched) = match (stated, revises, id, machine) {
            (true, None, None, None) => {
                let made = crate::by(&me()?, |by| claim(store, &entry, by))?;
                (format!("claim {made}"), BTreeSet::from([made]))
            }
            (false, Some(of), Some(id), None) => {
                let made = crate::by(&me()?, |by| revise(store, &Revision::Claim(id), &of, by))?;
                (format!("claim {made}"), BTreeSet::from([made]))
            }
            (false, None, Some(id), Some(machine)) => {
                let on = crate::named(&before, &id)?;
                let machine = crate::machine(store, &session.person, &machine, &session.start)?;
                let assigned = crate::by(&me()?, |by| assign(store, &on, &machine, by))?;
                (format!("action {assigned}"), BTreeSet::from([on]))
            }
            _ => Err(format!("the fields passed match no write: {WRITE}"))?,
        };
        let after = read(store, &session)?;
        Ok(std::iter::once(said)
            .chain([header(&after, &session)])
            .chain(
                after
                    .order
                    .iter()
                    .filter(|id| {
                        touched.contains(*id)
                            || (after.claims.contains_key(*id) && !before.claims.contains_key(*id))
                    })
                    .flat_map(|id| {
                        std::iter::once(crate::listed(&after, id)).chain(
                            crate::unaccepted(&after, &session.view, id)
                                .into_iter()
                                .map(|line| format!("  {line}")),
                        )
                    }),
            )
            .collect::<Vec<_>>()
            .join("\n"))
    })();
    (session, mutated)
}

pub fn main(args: &[String]) -> ExitCode {
    let ran = (|| -> Result<(), Failure> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let (dir, person) = crate::started("mcp", args, &home, &start)?;
        let mut store = open(&dir)?;
        let first = Session {
            view: crate::FIRST_VIEW.to_owned(),
            person,
            abbrev: format!("{:.6}", praxis_core::hash(&fs::read(env::current_exe()?)?)),
            home,
            start,
            asks: Asks::Nobody,
            asking: None,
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

const QUERY: &str = "A query: an s-expression whose value is a sequence of claims and machines, read from the store as it is, with the machines and the keys of this session's named view. The reply's first line names the store's last action, the named view, and the hash of your machine, the machine that asks the person; then one line per member, in creation order unless sorted: a claim as px-N, [how it reads], and its statement's first line, or for a claim with premises `{premises} ⇒ conclusion` or `{premises}, no conclusion` (a NOT); a machine as its hash.\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (accepted S) | (match \"text\")\nrelation = name | (converse R) | (closure R) | (union R R) | (intersect R ...) | (minus R R)\n\n`*` is every claim, revised ones too. (accepted S) is the claims of S accepted among S: each claim with an accept, a `sign` of exit 0 whose machine and key the named view has, and each conclusion of an accepted claim whose premises are all accepted. Relations: premise, conclusion, revises (claim to each claim it revises), each claim to claim; assignment, accept, reject, lease, each claim to machine. (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, px-N, or statement contains t, ignoring case. A sort is outermost.\n\nNamed sets, each a query already made: revised, each claim with a counted revision that the claim does not revise in turn; current, (minus * revised); accepted, (accepted current); contested, the claims with an accept and a reject; contradiction, the premises of an accepted NOT whose premises are all accepted; unsigned, the claims with an assignment whose machine has neither an accept nor a reject on the claim; ready, the unsigned current claims whose premises are all accepted; leased, the claims with a live lease.\n\nThe current claims: current. Not accepted: (minus current accepted). Premises of x: (image premise \"x\"). The claims that conclude x: (image (converse conclusion) \"x\"). The machines that accepted x: (image accept \"x\"). Assigned to a machine: (image (converse assignment) \"<hash>\").";

const MUTATE: &str = "Writes to the Praxis log, after the store's last action. Each call is one write, chosen by the fields passed. The log only grows, so a correction is a new write, such as a revision. Every action you write is signed with the session's key, and the log checks the signature. Name a claim by its px-N or its id.\n- {statement}: a claim that states those words.\n- {premises, conclusion}: a claim that its premises imply its conclusion. It has no statement, and its conclusion is a claim with no premises: write {a} ⇒ ({b} ⇒ c) as {a, b} ⇒ c.\n- {premises}: a NOT, the claim that its premises are not all true.\n- {id, revises}: a revision, one `revise` action: the claim `id`, which a claim write already made, revises those claims. Write the revision as a claim first, then revise with its id. Every assignment of a revised claim applies to its revision. The write writes no other action: a claim that names a revised claim keeps naming it until an agent writes the claim's propagated revision, a new claim with the revision in that place, and then revises the claim with it. The programs `propagate-claim` and `propagate-revise` write those claims and those revisions in a shell.\n- {id, machine}: an assignment, which asks that the machine run on the claim and on each revision of the claim. Name the machine by a file's path, whose bytes the store takes as the machine, or by the 64-hex hash of your machine or of a machine whose bytes are in the store. Assign a claim that the person is to prove to your machine, the machine that asks the person, by the hash that each reply's first line states after \"your machine is\".\nA write accepts no claim: a claim is accepted in a named view when a machine of the named view proves it under a key of the named view, or when it is derived from accepted claims. In a shell, `praxis work` runs the machines, and the tool `trust` asks the person to change the machines and the keys of a named view. The reply lists each claim that the write made or touched, with how the claim reads, and under each claim that is not accepted, what the claim waits for.\nWriting a claim already in the store returns that claim, since the same statement, premises, and conclusion are the same claim.";

#[derive(Clone, Copy)]
enum Outcome {
    Done,
    Failed,
}

fn content(text: &str, outcome: Outcome) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": matches!(outcome, Outcome::Failed)})
}

const INSTRUCTIONS: &str = "Praxis is the language of knowledge and work. Its graph is made of claims. A claim is a proposition and a task at once: a claim that is not accepted is work to do. A machine runs on a claim and proves it or does not, and an agent signs the run's exit with its key into the store's log. An agent's view is a function of the log and of the machines and the keys that the agent trusts.\n\nYou are an agent here, working for a person, and your actions are signed with the person's SSH key unless `praxis mcp --key` named another key. Your writing accepts nothing: a claim you write is accepted in an agent's view only when a machine that the agent trusts proves it under a key that the agent trusts, or when it is derived from accepted claims. A wrong proposal is a claim that stays not accepted.\n\n`query` reads what is accepted, what is not yet accepted, what is contested, what is in a contradiction, and what waits for the person to prove. `mutate` writes a claim, a claim with premises, a NOT, a revision, or an assignment. A machine runs on a claim when an agent runs `praxis work` in a shell, and `trust` asks the person whether to change the machines and the keys of a named view.";

const TRUST: &str = "Asks the person whether to change the machines and the keys of a named view, in a question that the client shows the person or answers by a hook that the person set up, and changes the named view only on an accept. The machines and the keys of a named view decide which claims read as accepted in it, so the named view is the person's to change. The reply says whether the person accepted, and lists the named view's machines and keys after the answer. Where the client cannot put a question to the person, the named view stays as it is and the reply names the `praxis trust` command for the person to run.";

fn changing(session: Session, call: &Value, asked: Change) -> (Session, Sent) {
    let view = asked.view.unwrap_or_else(|| session.view.clone());
    let start = &session.start;
    let named = |texts: &[String]| {
        texts.iter().try_fold(Trusted::default(), |named, text| {
            crate::member(text, start).map(|member| crate::joined(&named, &member))
        })
    };
    let planned = named(&asked.trust).and_then(|trust| {
        named(&asked.distrust).and_then(|distrust| {
            crate::trusted(&session.home, &view, &session.person).map(|before| {
                let after = crate::parted(&crate::joined(&before, &trust), &distrust);
                (before, after)
            })
        })
    });
    let listed: Vec<String> = [("Trust", &asked.trust), ("Stop trusting", &asked.distrust)]
        .iter()
        .flat_map(|(verb, texts)| {
            texts.iter().map(move |text| {
                format!(
                    "{verb} {text}: {}",
                    crate::member(text, start)
                        .map_or_else(|e| e, |member| crate::lines(&member).join(", "))
                )
            })
        })
        .collect();
    let commands: Vec<String> = [("trust", &asked.trust), ("distrust", &asked.distrust)]
        .iter()
        .filter(|(_, texts)| !texts.is_empty())
        .map(|(verb, texts)| format!("praxis {verb} --view {view} {}", texts.join(" ")))
        .collect();
    match (planned, session.asks) {
        (Err(e), _) => (session, Sent::Reply(Ok(content(&e, Outcome::Failed)))),
        (Ok((before, after)), _) if after == before => (
            session,
            Sent::Reply(Ok(content(
                &format!(
                    "The named view `{view}` already includes what was asked, so the person was not asked."
                ),
                Outcome::Done,
            ))),
        ),
        (Ok(_), Asks::Nobody) => (
            session,
            Sent::Reply(Ok(content(
                &format!(
                    "This client cannot put a question to the person, so the named view `{view}` is unchanged. The person changes it in a shell:\n{}",
                    commands.join("\n")
                ),
                Outcome::Failed,
            ))),
        ),
        (Ok((_, after)), Asks::Person) => {
            let question = json!(format!("praxis-trust-{call}"));
            (
                Session {
                    asking: Some(Asking {
                        question: question.clone(),
                        call: call.clone(),
                        view: view.clone(),
                        after,
                    }),
                    ..session
                },
                Sent::Ask(json!({
                    "jsonrpc": "2.0",
                    "id": question,
                    "method": "elicitation/create",
                    "params": {
                        "message": format!(
                            "This session asks to change the machines and the keys of your named view `{view}`.\n{}\nThe machines and the keys of a named view decide which claims read as accepted in it. Accept to change the named view, or decline to leave it as it is.",
                            listed.join("\n")
                        ),
                        "requestedSchema": {"type": "object", "properties": {}}
                    }
                })),
            )
        }
    }
}

pub fn respond(store: &mut Store, session: Session, line: &str) -> (Session, Option<Value>) {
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
            Some(asking) if asking.question == id => {
                let (text, outcome) = match result["action"].as_str() {
                    Some("accept") => {
                        crate::trust(&session.home, &asking.view, &asking.after).map(|()| {
                            format!(
                                "The person accepted. The named view `{}` has:\n{}",
                                asking.view,
                                crate::lines(&asking.after).join("\n")
                            )
                        })
                    }
                    Some(action) => Ok(format!(
                        "The person's answer was {action}, so the named view `{}` is unchanged.",
                        asking.view
                    )),
                    None => Ok(format!(
                        "The client returned no answer, so the named view `{}` is unchanged.",
                        asking.view
                    )),
                }
                .map_or_else(|e| (e, Outcome::Failed), |text| (text, Outcome::Done));
                (
                    Session {
                        asking: None,
                        ..session
                    },
                    Some(
                        json!({"jsonrpc": "2.0", "id": asking.call, "result": content(&text, outcome)}),
                    ),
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
                "tools/list" => (
                    session,
                    Sent::Reply(Ok(json!({"tools": [
                        {
                            "name": "query",
                            "description": "Reads the Praxis graph in a named view. A claim is a statement, or premises with at most one conclusion, named by the hash of those bytes and numbered px-N in this store. A named view is a name for a set of machines and keys that the person trusts, and a `sign` counts in it when the set has the machine that the `sign` names and the key that signed it. Pass exactly one of `q` or `id`.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "q": {"type": "string", "description": QUERY},
                                    "id": {
                                        "type": "string",
                                        "description": "A claim, by px-N or id. The reply is that claim in full: how it reads, its id, its premises and conclusion, the claims that name it, its revisions, the machines assigned to it, its provenance, its statement, and its history (every action that names the claim, each with the key that signed the action)."
                                    },
                                    "view": {
                                        "type": "string",
                                        "description": "A named view's name. The session reads in that named view from this call on, and starts in the named view `default`."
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
                                    "statement": {"type": "string", "description": "What the claim states. Omit for a claim with premises."},
                                    "premises": {"type": "array", "items": {"type": "string"}, "description": "The claims that this claim names as its premises."},
                                    "conclusion": {"type": "string", "description": "The claim that the premises imply. Omit for a NOT."},
                                    "revises": {"type": "array", "items": {"type": "string"}, "description": "The claims that the claim `id` revises."},
                                    "id": {"type": "string", "description": "With `revises`, the revision, a claim in the store; with `machine`, the claim to assign the machine to."},
                                    "machine": {"type": "string", "description": "The machine to assign: a file's path, or the hash of your machine or of a machine whose bytes are in the store."}
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": false, "destructiveHint": false}
                        },
                        {
                            "name": "trust",
                            "description": TRUST,
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "trust": {"type": "array", "items": {"type": "string"}, "description": "The machines and the keys to add to the named view: a machine's file path or hash, a public key's file path, or `key:` and a key's id."},
                                    "distrust": {"type": "array", "items": {"type": "string"}, "description": "The machines and the keys to take out of the named view, named as for `trust`."},
                                    "view": {"type": "string", "description": "The named view to change. The session's named view when omitted."}
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": false, "destructiveHint": false, "idempotentHint": true}
                        }
                    ]}))),
                ),
                "tools/call" => match serde_json::from_value::<Call>(params) {
                    Err(e) => (session, Sent::Reply(Err((-32602, e.to_string())))),
                    Ok(Call { name, arguments }) => match name.as_str() {
                        "trust" => match serde_json::from_value::<Change>(arguments) {
                            Ok(asked) => changing(session, &id, asked),
                            Err(e) => (
                                session,
                                Sent::Reply(Ok(content(
                                    &format!("{e}: {CHANGE}"),
                                    Outcome::Failed,
                                ))),
                            ),
                        },
                        tool => {
                            let (session, replied) = match tool {
                                "query" => match serde_json::from_value(arguments) {
                                    Ok(asked) => ask(store, session, asked),
                                    Err(e) => (session, Err(Failure::from(e))),
                                },
                                "mutate" => match serde_json::from_value(arguments) {
                                    Ok(mutation) => mutate(store, session, mutation),
                                    Err(e) => (session, Err(format!("{e}: {WRITE}").into())),
                                },
                                other => (
                                    session,
                                    Err(format!(
                                        "no tool {other}: the tools are query, mutate, and trust"
                                    )
                                    .into()),
                                ),
                            };
                            let (text, outcome) = match replied {
                                Ok(text) => (text, Outcome::Done),
                                Err(e) => (e.to_string(), Outcome::Failed),
                            };
                            (session, Sent::Reply(Ok(content(&text, outcome))))
                        }
                    },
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
