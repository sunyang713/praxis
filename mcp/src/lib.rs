use praxis_core::api::{self, Listing, Reply, Show};
use praxis_core::standing::{self, Graph, Standing};
use praxis_core::store::{self, Connection, Detail, Live};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::collections::BTreeMap;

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

#[derive(Deserialize)]
struct Initialize {
    #[serde(rename = "clientInfo")]
    client: Option<Client>,
}

#[derive(Deserialize)]
struct Client {
    name: String,
    version: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    abbrev: String,
    machine: Vec<u8>,
}

impl Session {
    pub fn new(abbrev: String) -> Self {
        Self {
            machine: store::interface(&server(&abbrev), None),
            abbrev,
        }
    }
}

fn server(abbrev: &str) -> String {
    format!("{} {abbrev}", env!("CARGO_PKG_NAME"))
}

fn failure(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn label(graph: &Graph, id: &str) -> String {
    standing::number(graph, id).map_or_else(|| id.to_owned(), |n| format!("px-{n}"))
}

fn labels<'a>(graph: &Graph, ids: impl IntoIterator<Item = &'a String>) -> String {
    let labels: Vec<String> = ids
        .into_iter()
        .map(|id| (standing::number(graph, id), id))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|(_, id)| label(graph, id))
        .collect();
    if labels.is_empty() {
        "—".to_owned()
    } else {
        labels.join(", ")
    }
}

fn states(graph: &Graph, standings: &BTreeMap<String, Standing>, live: &Live, id: &str) -> String {
    standings.get(id).map_or_else(
        || {
            graph
                .revisions
                .iter()
                .rev()
                .find(|(_, of)| of == id)
                .map_or_else(
                    || "replaced".to_owned(),
                    |(revision, _)| format!("replaced by {}", label(graph, revision)),
                )
        },
        |standing| {
            [
                Some(if standing.accepted {
                    "accepted"
                } else {
                    "not accepted"
                }),
                standing.contested.then_some("contested"),
                standing.contradiction.then_some("in a contradiction"),
                live.queued
                    .iter()
                    .any(|(claim, _)| claim == id)
                    .then_some("queued"),
                live.leased
                    .iter()
                    .any(|(claim, _)| claim == id)
                    .then_some("leased"),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ")
        },
    )
}

fn list(listing: &Listing) -> String {
    let Listing {
        graph,
        live,
        claims,
    } = listing;
    let standings = standing::standing(graph);
    if claims.is_empty() {
        "no claims".to_owned()
    } else {
        claims
            .iter()
            .map(|id| {
                format!(
                    "{} [{}] {}",
                    label(graph, id),
                    states(graph, &standings, live, id),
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
                                label(graph, conclusion)
                            ),
                            (false, None) => {
                                format!("{{{}}}, no conclusion", labels(graph, &parts.premises))
                            }
                        }
                    })
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

const QUERY: &str = "A query: an s-expression whose value is a set of claims. It reads the current claims: a claim that a revision replaced is not listed, and `id` still shows it. The reply is one line per claim, in creation order unless sorted: px-N, [its standing], and its statement's first line, or for a claim with premises `{premises} ⇒ conclusion` or `{premises}, no conclusion` (a NOT).\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (match \"text\")\nrelation = name | (converse R) | (closure R)\n\n(intersect S ...) takes any number of sets; (intersect) is *. A sort is outermost: (sort (topo R) S) lists each claim of S before every claim of S that (closure R) reaches from it, ties in creation order. Sets: accepted (an execution exited 0 on the claim, or it is the conclusion of an accepted claim whose premises are all accepted), contested (one execution on it exited 0 and another did not), contradiction (a premise of an accepted NOT whose premises are all accepted), queued, leased (a machine is running on it). Relations, each read claim to other: premise (claim names other as a premise), conclusion (claim names other as its conclusion), revision (claim is a revision of other). (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, px-N, or statement contains t, ignoring case.\n\nPremises of x: (image premise \"x\"). What concludes x: (image (converse conclusion) \"x\"). Claims that name x as a premise: (image (converse premise) \"x\"). Not accepted: (minus * accepted).";

const MUTATE: &str = "Writes to the Praxis graph. Each call is exactly one act, picked by the fields given; the log only grows and no claim changes. The reply lists the claim the act names and every claim it made, as `query` lists them. A reference to a claim is its px-N or its id.\n- {statement}: a claim that states those words.\n- {premises, conclusion}: a claim that its premises give its conclusion. It has no statement, and its conclusion has no premises of its own.\n- {premises}: a NOT, the claim that its premises are not all true.\n- any of those with {of}: a revision of the claim `of`. Each claim that names `of` as a premise is built again with the revision as that premise, and queued for the machines that accepted it.\n- {id, exit} with at most {answer}: this session's execution on the claim. Exit 0 accepts the claim; any other exit does not. No act withdraws an accept: to say a claim c is untrue, accept the NOT of c, {premises: [c]}.\nThe same statement, premises, and conclusion are the same claim, so writing one that exists returns it.";

pub fn respond(conn: &mut Connection, session: Session, line: &str) -> (Session, Option<Value>) {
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
                "initialize" => match serde_json::from_value::<Initialize>(params) {
                    Ok(Initialize { client }) => (
                        Session {
                            machine: store::interface(
                                &server(&session.abbrev),
                                client
                                    .map(|Client { name, version }| format!("{name} {version}"))
                                    .as_deref(),
                            ),
                            abbrev: session.abbrev.clone(),
                        },
                        Ok(json!({
                            "protocolVersion": "2025-03-26",
                            "capabilities": {"tools": {}},
                            "serverInfo": {"name": "praxis", "version": session.abbrev},
                        })),
                    ),
                    Err(e) => (session, Err((-32602, e.to_string()))),
                },
                "ping" => (session, Ok(json!({}))),
                "tools/list" => (
                    session,
                    Ok(json!({"tools": [
                        {
                            "name": "query",
                            "description": "Reads the Praxis graph: claims, each an entry of a statement, premises, and at most one conclusion, named by the hash of that entry and numbered px-N in this store. Pass exactly one of `q` or `id`.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "q": {"type": "string", "description": QUERY},
                                    "id": {
                                        "type": "string",
                                        "description": "A claim, by px-N or id. The reply is that claim in full: its standing, its id, its premises and conclusion, the claims that name it, its revisions, its statement, and its history (every event that names it, each execution with its machine and exit)."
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
                                    "of": {"type": "string", "description": "The claim this one is a revision of."},
                                    "id": {"type": "string", "description": "The claim this session's execution is on."},
                                    "exit": {"type": "integer", "description": "The execution's exit code: 0 accepts the claim."},
                                    "answer": {"type": "string", "description": "The execution's answer, text."}
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": false, "destructiveHint": false}
                        }
                    ]})),
                ),
                "tools/call" => {
                    let result = serde_json::from_value::<Call>(params)
                        .map_err(|e| (-32602, e.to_string()))
                        .map(|Call { name, arguments }| {
                            let replied = match name.as_str() {
                                "query" => serde_json::from_value(arguments)
                                    .map_err(|e| e.to_string())
                                    .and_then(|query| {
                                        api::read(conn, query).map_err(|e| e.to_string())
                                    })
                                    .map(|reply| match reply {
                                        Reply::List(listing) => list(&listing),
                                        Reply::Show(Show {
                                            graph,
                                            live,
                                            claim,
                                            history,
                                        }) => {
                                            let graph = &graph;
                                            let parts = graph.claims.get(&claim);
                                            format!(
                                                "{} [{}]\nid: {claim}\npremises: {}\nconclusion: {}\npremise of: {}\nconcluded by: {}\nrevision of: {}\nrevised by: {}\nstatement:\n{}\nhistory:\n{}",
                                                label(graph, &claim),
                                                states(graph, &standing::standing(graph), &live, &claim),
                                                labels(graph, parts.iter().flat_map(|parts| &parts.premises)),
                                                labels(graph, parts.iter().filter_map(|parts| parts.conclusion.as_ref())),
                                                labels(
                                                    graph,
                                                    graph
                                                        .claims
                                                        .iter()
                                                        .filter(|(_, other)| other.premises.contains(&claim))
                                                        .map(|(id, _)| id)
                                                ),
                                                labels(
                                                    graph,
                                                    graph
                                                        .claims
                                                        .iter()
                                                        .filter(|(_, other)| other.conclusion.as_ref() == Some(&claim))
                                                        .map(|(id, _)| id)
                                                ),
                                                labels(
                                                    graph,
                                                    graph
                                                        .revisions
                                                        .iter()
                                                        .filter(|(revision, _)| *revision == claim)
                                                        .map(|(_, of)| of)
                                                ),
                                                labels(
                                                    graph,
                                                    graph
                                                        .revisions
                                                        .iter()
                                                        .filter(|(_, of)| *of == claim)
                                                        .map(|(revision, _)| revision)
                                                ),
                                                parts.map_or_else(String::new, |parts| {
                                                    String::from_utf8_lossy(&parts.statement).into_owned()
                                                }),
                                                history
                                                    .iter()
                                                    .map(|event| {
                                                        format!(
                                                            "#{} {} on {}: {}",
                                                            event.seq,
                                                            event.ts,
                                                            label(graph, &event.claim),
                                                            match &event.detail {
                                                                Detail::Claim(_) => "claim".to_owned(),
                                                                Detail::Revise { of } => {
                                                                    format!("revise, of {}", label(graph, of))
                                                                }
                                                                Detail::Execute(execution) => format!(
                                                                    "execute, machine {}, exit {}",
                                                                    execution.work.machine.chars().take(6).collect::<String>(),
                                                                    execution.code
                                                                ),
                                                            }
                                                        )
                                                    })
                                                    .collect::<Vec<_>>()
                                                    .join("\n"),
                                            )
                                        }
                                    }),
                                "mutate" => serde_json::from_value(arguments)
                                    .map_err(|e| e.to_string())
                                    .and_then(|mutation| {
                                        api::mutate(conn, mutation, &session.machine)
                                            .map_err(|e| e.to_string())
                                    })
                                    .map(|listing| list(&listing)),
                                other => {
                                    Err(format!("no tool {other}: the tools are query and mutate"))
                                }
                            };
                            let (text, failed) = match replied {
                                Ok(text) => (text, false),
                                Err(text) => (text, true),
                            };
                            json!({"content": [{"type": "text", "text": text}], "isError": failed})
                        });
                    (session, result)
                }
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
