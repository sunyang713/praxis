//! The MCP interface (PD27): JSON-RPC 2.0 over stdio, one message per line,
//! carrying two tools over `core::api`, `query` and `mutate`
//! (`on-llm-tool-ergonomics.md:13`: "The structural pattern is two tools per
//! domain: `query` for all reads, `mutate` for all writes."). A tool's
//! arguments are `api::Query` or `api::Mutation` as they arrive; this crate's
//! own work is the protocol, the text a reply reads as, and the session: what
//! `initialize` told it of its client.

use praxis_core::api::{self, Detail, Listing, Reply};
use praxis_core::store::{self, Connection, Event, Snapshot};
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::{Value, json};
use std::borrow::Borrow;
use std::collections::BTreeSet;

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

// The part of `initialize`'s params the session keeps: the client's
// `Implementation`, all the server learns of its caller.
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

/// What the server knows of itself and its caller: its executable's abbrev
/// (PD47), and the machine a proof through it records (PD44), the server's
/// name and abbrev, then the client's once `initialize` names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    abbrev: String,
    machine: Vec<u8>,
}

impl Session {
    /// A session before `initialize`, for a server whose executable's abbrev
    /// is `abbrev`.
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

fn joined<S: Borrow<str>>(items: &[S]) -> String {
    if items.is_empty() {
        "—".to_owned()
    } else {
        items.join(", ")
    }
}

// A text's first line, marked when more follow.
fn first(text: &str) -> String {
    text.trim_end().split_once('\n').map_or_else(
        || text.trim_end().to_owned(),
        |(line, _)| format!("{line} …"),
    )
}

// The other ends of the edges of `relation` at `id`: of those that leave it,
// then of those that arrive at it.
fn ends<'a>(relation: &'a BTreeSet<(String, String)>, id: &str) -> (Vec<&'a str>, Vec<&'a str>) {
    (
        relation
            .iter()
            .filter(|(a, _)| a == id)
            .map(|(_, b)| b.as_str())
            .collect(),
        relation
            .iter()
            .filter(|(_, b)| b == id)
            .map(|(a, _)| a.as_str())
            .collect(),
    )
}

// A claim's states in words: open, proved, or true, then whichever of
// stale, leased, superseded hold.
fn states(snapshot: &Snapshot, id: &str) -> String {
    std::iter::once(
        match (snapshot.truth.contains(id), snapshot.proof.contains_key(id)) {
            (true, _) => "true",
            (false, true) => "proved",
            (false, false) => "open",
        },
    )
    .chain(
        [("stale", &snapshot.stale), ("leased", &snapshot.leased)]
            .into_iter()
            .filter(|(_, set)| set.contains(id))
            .map(|(word, _)| word),
    )
    .chain(
        snapshot
            .supersede
            .iter()
            .any(|(_, of)| of == id)
            .then_some("superseded"),
    )
    .collect::<Vec<_>>()
    .join(", ")
}

// One line per claim: its id, its states, its request's first line, and the
// edges it starts.
fn list(listing: &Listing) -> String {
    let Listing { snapshot, claims } = listing;
    if claims.is_empty() {
        "no claims".to_owned()
    } else {
        claims
            .iter()
            .map(|claim| {
                let edges: Vec<String> = [
                    ("part of", &snapshot.part),
                    ("depends on", &snapshot.dependency),
                    ("supersedes", &snapshot.supersede),
                ]
                .into_iter()
                .map(|(label, relation)| (label, ends(relation, &claim.id).0))
                .filter(|(_, others)| !others.is_empty())
                .map(|(label, others)| format!("{label} {}", others.join(", ")))
                .collect();
                format!(
                    "{} [{}] {}{}",
                    claim.id,
                    states(snapshot, &claim.id),
                    first(&claim.request),
                    if edges.is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", edges.join("; "))
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// The session after one line of input, and the reply to it, or none for a
/// notification or a blank line.
pub fn respond(conn: &mut Connection, session: Session, line: &str) -> (Session, Option<Value>) {
    // A blank line is no message, so it is never parsed.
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
                            // The MCP revision whose `initialize`, `tools/list`, and
                            // `tools/call` this answers.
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
                            "description": "Reads the Praxis graph: claims, each a proposition and a task at once, with an id (px-N), a request (text), states, and edges. Pass exactly one of `q` or `id`.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "q": {
                                        "type": "string",
                                        "description": "A query: an s-expression whose value is a set of claims. The reply is one line per claim, in creation order unless sorted: id, [states], the request's first line, and the edges it starts.\n\nquery = S | (sort created S) | (sort (topo R) S)\nset = * | \"px-N\" | name | (union S S) | (intersect S ...) | (minus S S) | (image R S) | (match \"text\")\nrelation = name | (converse R) | (closure R)\n\n(intersect S ...) takes any number of sets; (intersect) is *. A sort is outermost: (sort (topo R) S) lists each claim of S before every claim of S that (closure R) reaches from it, ties in creation order; (sort (topo (converse dep)) S) is S in the order its dependencies allow. Sets: true (accepted), proved (has a proof), stale (proved, and its request or a dependency's proof changed since), leased (a machine is running on it). Relations, each read claim to other: part (claim is a part of other), dep (claim depends on other), supersede (claim replaces other). (image R S) is one step of R from S; (closure R) is R one or more times; (match \"t\") is the claims whose id, request, or proof contains t, ignoring case.\n\nChildren of x: (image (converse part) \"x\"). Parent: (image part \"x\"). Descendants: (image (closure (converse part)) \"x\"). What depends on x: (image (converse dep) \"x\"). Roots: (minus * (image (converse part) *)). Open leaves whose dependencies are all true: (minus (minus (minus * true) (image part *)) (image (converse dep) (minus * true)))."
                                    },
                                    "id": {
                                        "type": "string",
                                        "description": "A claim id, px-N. The reply is that claim in full: states, creation time, edges both ways, the request, its history (every event that names it), and its proof."
                                    }
                                },
                                "additionalProperties": false
                            },
                            "annotations": {"readOnlyHint": true}
                        },
                        {
                            "name": "mutate",
                            "description": "Writes to the Praxis graph. Each call is exactly one event, picked by the fields given; the log only grows. The reply lists every claim the event touched, as `query` lists them.\n- {request}: a new claim on its own.\n- {id, request}: the claim's request replaced; its proof goes stale, and its truth clears, with every truth that rests on it.\n- {id, proof}: the claim proved, the text its proof.\n- {id, action: accept}: the claim true; refused while a part or a dependency is not true.\n- {id, action: reject}: the claim's truth cleared, with every truth that rests on it.\n- {id, and any of parts, part_of, depends_on, supersedes}: one compose on the claim. `parts` are new claims, each a part of it, nested to any depth; `part_of`, `depends_on`, and `supersedes` are edges the claim starts. No edge may close a cycle; a claim is a part of at most one claim, supersedes at most one, and is superseded by at most one.\nA reference (in part_of, depends_on, supersedes, at any depth) is the key of a new claim in the same call, or else the id of a claim that exists.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "id": {"type": "string", "description": "The claim the event is written on, px-N. Absent only for a new claim on its own."},
                                    "request": {"type": "string", "description": "What the claim proposes and asks to be done."},
                                    "proof": {"type": "string", "description": "The claim's proof, text."},
                                    "action": {"type": "string", "enum": ["accept", "reject"]},
                                    "parts": {
                                        "type": "array",
                                        "description": "New claims, each a part of `id`.",
                                        "items": {
                                            "type": "object",
                                            "properties": {
                                                "request": {"type": "string"},
                                                "key": {"type": "string", "description": "A name for this new claim, which the other references in this call may use."},
                                                "parts": {"type": "array", "items": {"type": "object"}, "description": "New claims of this same shape, each a part of this one."},
                                                "depends_on": {"type": "array", "items": {"type": "string"}},
                                                "supersedes": {"type": "string"}
                                            },
                                            "required": ["request"],
                                            "additionalProperties": false
                                        }
                                    },
                                    "part_of": {"type": "string", "description": "The claim `id` becomes a part of."},
                                    "depends_on": {"type": "array", "items": {"type": "string"}, "description": "Claims `id` depends on."},
                                    "supersedes": {"type": "string", "description": "The claim `id` replaces."}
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
                                .and_then(|query| api::read(conn, query).map_err(|e| e.to_string()))
                                .map(|reply| match reply {
                                    Reply::List(listing) => list(&listing),
                                    Reply::Show(Detail {
                                        snapshot,
                                        claim,
                                        history,
                                        proof,
                                    }) => {
                                        let arrows = |edges: &[(String, String)]| {
                                            joined(
                                                &edges
                                                    .iter()
                                                    .map(|(a, b)| format!("{a}→{b}"))
                                                    .collect::<Vec<_>>(),
                                            )
                                        };
                                        format!(
                                            "{} [{}]\ncreated: {}\n{}\nrequest:\n{}\nhistory:\n{}\nproof:\n{}",
                                            claim.id,
                                            states(&snapshot, &claim.id),
                                            claim.created,
                                            [
                                                ("part of", "parts", &snapshot.part),
                                                ("depends on", "depended on by", &snapshot.dependency),
                                                ("supersedes", "superseded by", &snapshot.supersede),
                                            ]
                                            .into_iter()
                                            .flat_map(|(leaving, arriving, relation)| {
                                                let (to, from) = ends(relation, &claim.id);
                                                [
                                                    format!("{leaving}: {}", joined(&to)),
                                                    format!("{arriving}: {}", joined(&from)),
                                                ]
                                            })
                                            .collect::<Vec<_>>()
                                            .join("\n"),
                                            claim.request,
                                            history
                                                .iter()
                                                .map(|entry| format!(
                                                    "#{} {} on {}: {}",
                                                    entry.seq,
                                                    entry.ts,
                                                    entry.claim,
                                                    match &entry.event {
                                                        Event::Claim { request } => format!("claim {}", first(request)),
                                                        Event::Compose { claims, parts, deps, supersedes } => format!(
                                                            "compose; new {}; part {}; dep {}; supersede {}",
                                                            joined(&claims.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>()),
                                                            arrows(parts),
                                                            arrows(deps),
                                                            arrows(supersedes),
                                                        ),
                                                        Event::Revise { request } => format!("revise to {}", first(request)),
                                                        Event::Prove(work) => format!("prove {}", work.answer),
                                                        Event::Accept => "accept".to_owned(),
                                                        Event::Reject => "reject".to_owned(),
                                                    }
                                                ))
                                                .collect::<Vec<_>>()
                                                .join("\n"),
                                            proof.map_or_else(
                                                || "—".to_owned(),
                                                |bytes| String::from_utf8_lossy(&bytes).into_owned()
                                            ),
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
                            other => Err(format!("no tool {other}: the tools are query and mutate")),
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
