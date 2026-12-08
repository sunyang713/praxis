use crate::{Person, Worker, labels, reading};
use praxis_core::{
    Claim, Reconciliation, Revision, Store, Term, Type, Verdict, assign, claim, last, leases, open,
    query, revise,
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
    key: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub tag: String,
    pub person: Result<Person, String>,
    pub home: PathBuf,
    pub start: PathBuf,
    pub abbrev: String,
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
        &last(store)?,
        &leases(store)?,
        &crate::trusted(&session.home, &session.tag, &session.person)?,
    )
}

fn header(read: &Reconciliation, session: &Session) -> String {
    format!(
        "at {} in the tag {}, {} and {}; {}",
        read.actions.last().map_or_else(
            || "the empty log".to_owned(),
            |action| crate::abbrev(&action.id)
        ),
        session.tag,
        crate::plural(read.machines.len(), "machine"),
        crate::plural(read.keys.len(), "key"),
        session
            .person
            .as_ref()
            .map_or_else(Clone::clone, |me| format!("your machine is {}", me.id))
    )
}

fn list(read: &Reconciliation, session: &Session, members: &[String]) -> String {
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
        tag: asked.tag.clone().unwrap_or(session.tag),
        ..session
    };
    let show = |read: &Reconciliation, claim: &String| -> String {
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
                    Type::Revise {
                        revision,
                        supersedes,
                    } => (revision == claim)
                        .then(|| format!("revise, supersedes {}", labels(read, supersedes)))
                        .or_else(|| {
                            supersedes.contains(claim).then(|| {
                                format!("revise, superseded by {}", crate::label(read, revision))
                            })
                        }),
                    Type::Sign {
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
                            crate::abbrev(machine),
                            if read.machines.contains(machine) && read.keys.contains(&action.key) {
                                ""
                            } else {
                                ", not counted in this tag"
                            }
                        )
                    }),
                    Type::Assign { claim: on, machine } => {
                        (on == claim).then(|| format!("assign, machine {}", crate::abbrev(machine)))
                    }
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
        let judges: BTreeSet<&String> = held.accepts.iter().map(|(_, machine)| machine).collect();
        let provenance = format!(
            "accepted by: {}\nlongest chain of premises: {}\ncontested in its provenance: {}\nmachines in its provenance: {}",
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
                                    verdict,
                                } => (on == contested
                                    && read.machines.contains(machine)
                                    && read.keys.contains(&action.key))
                                .then(|| format!(
                                    "{} by the machine {} under the key {}",
                                    match verdict {
                                        Verdict::Accept => "accept",
                                        Verdict::Reject => "reject",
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
                judges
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
            "{}\n{} [{}]\nid: {claim}\npremises: {}\nconclusion: {}\npremise of: {}\nconcluded by: {}\nrevision of: {}\nrevised by: {}\nassigned to: {}\n{provenance}\nstatement:\n{}\nhistory:\n{}",
            header(read, &session),
            crate::label(read, claim),
            reading(read, claim),
            labels(read, &related(&read.premise, true)),
            labels(read, &related(&read.conclusion, true)),
            labels(read, &related(&read.premise, false)),
            labels(read, &related(&read.conclusion, false)),
            labels(read, &related(&read.revision, true)),
            labels(read, &related(&read.revision, false)),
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
        supersedes,
        id,
        work,
        machine,
        trust,
        distrust,
        withdraw: assigns,
        tag,
        key,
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
        let me = || {
            key.as_ref()
                .map_or_else(
                    || session.person.clone(),
                    |file| crate::holder(&session.start.join(file)),
                )
                .map_err(Failure::from)
        };
        let machined =
            |text: &String| crate::machine(store, &session.person, text, &session.start);
        let tagged = |change: &dyn Fn(&Trusted, &Trusted) -> Trusted,
                      texts: &[String]|
         -> Result<(String, BTreeSet<String>), Failure> {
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
                    "the tag {} trusts {} and {}",
                    session.tag,
                    crate::plural(after.machines.len(), "machine"),
                    crate::plural(after.keys.len(), "key")
                ),
                BTreeSet::new(),
            ))
        };
        let (said, touched) = match (
            stated, supersedes, id, work, machine, trust, distrust, assigns,
        ) {
            (true, None, None, None, None, None, None, None) => {
                let made = crate::by(&me()?, |by| claim(store, &entry, by))?;
                (format!("claim {made}"), BTreeSet::from([made]))
            }
            (true, Some(of), None, None, None, None, None, None) => {
                let made = crate::by(&me()?, |by| revise(store, &Revision::Claim(entry), &of, by))?;
                (format!("claim {made}"), BTreeSet::from([made]))
            }
            (false, None, None, Some(text), None, None, None, None) => {
                let lines = crate::worked(
                    store,
                    &crate::trusted(&session.home, &session.tag, &session.person)?,
                    &text.parse::<Term>()?,
                    &Worker {
                        me: &me()?,
                        terminal: None,
                    },
                )?;
                (
                    if lines.is_empty() {
                        "nothing to work".to_owned()
                    } else {
                        lines.join("\n")
                    },
                    BTreeSet::new(),
                )
            }
            (false, None, Some(id), None, Some(machine), None, None, None) => {
                let on = crate::named(&before, &id)?;
                let machine = machined(&machine)?;
                let assigned = crate::by(&me()?, |by| assign(store, &on, &machine, by))?;
                (format!("action {assigned}"), BTreeSet::from([on]))
            }
            (false, Some(of), None, None, Some(machine), None, None, None) => {
                let command = match machined(&machine)? {
                    praxis_core::Machine::Bytes(command) => Ok(command),
                    praxis_core::Machine::Hash(_) => {
                        Err("a machine's revision is its bytes: a file")
                    }
                }?;
                let signer = me()?;
                let revised = crate::by(&signer, |by| {
                    revise(store, &Revision::Machine(command), &of, by)
                })?;
                let moved: String =
                    crate::moved(&session.home, &session.person, &signer.key, &of, &revised)?
                        .iter()
                        .map(|tag| format!("\nthe tag {tag} trusts it"))
                        .collect();
                (format!("machine {revised}{moved}"), BTreeSet::new())
            }
            (false, None, None, None, None, Some(texts), None, None) => {
                tagged(&crate::joined, &texts)?
            }
            (false, None, None, None, None, None, Some(texts), None) => {
                tagged(&crate::parted, &texts)?
            }
            (false, None, None, None, None, None, None, Some(assigns)) => {
                let withdrawn = crate::by(&me()?, |by| praxis_core::withdraw(store, &assigns, by))?;
                (format!("action {withdrawn}"), BTreeSet::new())
            }
            _ => Err(WRITE)?,
        };
        let after = read(store, &session)?;
        let members: Vec<String> = after
            .order
            .iter()
            .filter(|id| {
                touched.contains(*id)
                    || (after.claims.contains_key(*id) && !before.claims.contains_key(*id))
            })
            .cloned()
            .collect();
        Ok(format!("{said}\n{}", list(&after, &session, &members)))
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
            tag: crate::TAG.to_owned(),
            person,
            abbrev: format!("{:.6}", praxis_core::hash(&fs::read(env::current_exe()?)?)),
            home,
            start,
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

const QUERY: &str = "A query: an s-expression whose value is a sequence of claims and machines, read from the store as it is, with the machines and the keys this session's tag trusts. The reply's first line names the store's last action, the tag, and your machine, the machine that asks you, by its hash; then one line per member, in creation order unless sorted: a claim as px-N, [how it reads], and its statement's first line, or for a claim with premises `{premises} ⇒ conclusion` or `{premises}, no conclusion` (a NOT); a machine as its hash.\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (accepted S) | (match \"text\")\nrelation = name | (converse R) | (closure R) | (union R R) | (intersect R ...) | (minus R R)\n\n`*` is every claim, replaced ones too. (accepted S) is the claims of S accepted among S: a claim with an accept, which is a signed verdict of accept whose machine and whose key the tag trusts, or the conclusion of an accepted claim whose premises are all accepted. Relations: premise, conclusion, revision (claim to the claim it supersedes), each claim to claim; assignment, accept, reject, lease, each claim to machine. (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, px-N, or statement contains t, ignoring case. A sort is outermost.\n\nNamed sets, each a query already made: replaced; current, (minus * replaced); accepted, (accepted current); contested, an accept and a reject; contradiction, the premises of an accepted NOT whose premises are all accepted; unsigned, an assignment whose machine has no accept and no reject on the claim; ready, unsigned, current, and every premise accepted; leased.\n\nThe current claims: current. Not accepted: (minus current accepted). Premises of x: (image premise \"x\"). What concludes x: (image (converse conclusion) \"x\"). The machines that accepted x: (image accept \"x\"). Assigned to a machine: (image (converse assignment) \"<hash>\").";

const MUTATE: &str = "Writes to the Praxis log, after the store's last action. Each call is exactly one act, picked by the fields given; the log only grows and no entry changes. Every action is signed with your SSH key, or with the key whose file `key` names on that call, and the log checks the signature. A revision or an assignment made for a what-if is signed by a key kept for the what-if, which only the what-if's tag trusts, so a tag without that key reads none of it. A reference to a claim is its px-N or its id; a machine is a file's path, read as its bytes, or the 64-hex hash of your machine or of a machine the store holds the bytes of.\n- {statement}: a claim that states those words.\n- {premises, conclusion}: a claim that its premises give its conclusion. It has no statement, and its conclusion has no premises of its own.\n- {premises}: a NOT, the claim that its premises are not all true.\n- any of those with {supersedes}: a revision that supersedes those claims. Each claim that names a superseded claim as a premise is built again with the revision as that premise, and every assignment of the claim it was built from applies to it.\n- {id, machine}: an assignment, a standing order that the machine judge the claim and each revision of it. A claim the person is to judge is assigned to your machine, by the hash each reply's first line names.\n- {withdraw: [assign actions]}: removes those assignments.\n- {work: query}: does the work of the query's claims. For each unsigned assignment of a trusted machine whose claim is current and has every premise accepted, it runs the machine once on the claim and signs the verdict, accept or reject, with your key; a run that gives neither signs nothing. The reply has one line for each assignment worked, then the machine's trace. A machine that asks a person has no terminal here and gives no verdict: a person works their own assignments with `praxis work` in a terminal. No act signs a verdict that no machine gave, and no act withdraws an accept: to say a claim c is untrue, assign and work the NOT of c, {premises: [c]}.\n- {machine, supersedes}: a revision of those machines to a file's bytes. Each of your tags that trusts a superseded machine and the signing key then trusts the revision too, so the earlier machine's verdicts still count and the revision owes a verdict on each claim assigned to the earlier one.\n- {trust: [members]} or {distrust: [members]}: adds machines and keys to this session's tag, or takes them out. A member is a machine's file or hash, a public key's file, or `key:` and a key's id. A tag is the machines and the keys whose signed verdicts count for you; it is yours and is no part of the log. Without a tag's file, the tag trusts your machine and your key.\n`tag` on any call picks the tag this session reads in from then on.\nThe same statement, premises, and conclusion are the same claim, so writing one that exists returns it.";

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
                            "instructions": "Praxis is the language of knowledge and work. Its graph is made of claims, and a claim is a proposition and a task at once: a claim that no machine has accepted is work to do. A machine judges a claim and gives a verdict, a key signs the verdict into a log, and every reading is a function of the log and of the machines and the keys a reader trusts.\n\nYou are an author here. You write claims and assignments and accept nothing: a claim you write is accepted only when a machine assigned to it accepts it, or when it follows from accepted claims. A wrong proposal is a claim that stays not accepted.\n\n`query` reads what is accepted, what is not yet accepted, what is contested, what is in a contradiction, and what waits for the person to judge. `mutate` writes a claim, a claim with premises, a NOT, a revision, or an assignment.",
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
                                    "tag": {"type": "string", "description": "A tag's name; this session reads in it from then on."},
                                    "key": {"type": "string", "description": "The file of the key that signs this one act in place of yours: a private key, or a public key whose private half ssh-agent holds."}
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
