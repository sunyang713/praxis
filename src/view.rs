use praxis_core::{Reconciliation, Term, discover, last, leases, open, query};
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const MARK: &str = include_str!("../brand/mark.svg");
const MARK_DARK: &str = include_str!("../brand/mark-dark.svg");
const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const STATEMENTS: &str = "(minus current (image (converse premise) *))";
const WITH_CONCLUSION: &str = "(image (converse conclusion) *)";
const TRAIL: usize = 12;

type Reading = (&'static str, &'static str, &'static str);

const READINGS: [Reading; 8] = [
    ("contradiction", "⊥", "in a contradiction"),
    ("contested", "±", "contested"),
    ("accepted", "✓", "accepted"),
    ("open", "○", "not accepted"),
    ("revised", "↻", "revised"),
    ("ready", "▸", "ready"),
    ("leased", "⧗", "leased"),
    ("unsigned", "◌", "unsigned"),
];

const COUNTS: [(&str, &str); 8] = [
    ("accepted", "accepted"),
    ("open", "(minus current accepted)"),
    ("contested", "contested"),
    ("contradiction", "contradiction"),
    ("ready", "ready"),
    ("unsigned", "unsigned"),
    ("leased", "leased"),
    ("revised", "revised"),
];

struct Served {
    store: PathBuf,
    home: PathBuf,
    me: Result<crate::Person, String>,
    hosts: [String; 2],
}

#[derive(Clone, Debug, Default)]
struct Options {
    store: Option<String>,
    key: Option<String>,
    port: Option<String>,
}

enum Fold {
    Unaccepted,
    Nothing,
}

enum Ended {
    Left,
    Failed(Box<dyn Error>),
}

struct Page<'a> {
    tag: &'a str,
    search: &'a str,
    title: String,
    body: String,
    tagged: &'a dyn Fn(&str) -> String,
}

fn options(args: &[String], parsed: Options) -> Result<Options, String> {
    match args {
        [flag, value, rest @ ..] if flag == "--store" => options(
            rest,
            Options {
                store: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--key" => options(
            rest,
            Options {
                key: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--port" => options(
            rest,
            Options {
                port: Some(value.clone()),
                ..parsed
            },
        ),
        [] => Ok(parsed),
        _ => Err("usage: praxis view [--store DIR] [--key FILE] [--port PORT]".to_owned()),
    }
}

pub fn main(args: &[String]) -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let options = options(args, Options::default())?;
        let listener = TcpListener::bind((
            "127.0.0.1",
            options
                .port
                .as_deref()
                .map_or(Ok(0), str::parse::<u16>)
                .map_err(|e| format!("--port: {e}"))?,
        ))?;
        let port = listener.local_addr()?.port();
        let served = Arc::new(Served {
            store: options
                .store
                .as_deref()
                .map_or_else(|| discover(&start, &home).to_owned(), PathBuf::from),
            me: options.key.as_deref().map_or_else(
                || crate::person(&home),
                |file| crate::from_key(&start.join(file)),
            ),
            hosts: [format!("127.0.0.1:{port}"), format!("localhost:{port}")],
            home,
        });
        println!(
            "praxis view: {} at http://127.0.0.1:{port}/",
            served.store.display()
        );
        listener.incoming().for_each(|stream| match stream {
            Ok(stream) => {
                let served = Arc::clone(&served);
                thread::spawn(move || {
                    answer(&served, &stream).unwrap_or_else(|e| eprintln!("praxis view: {e}"));
                });
            }
            Err(e) => eprintln!("praxis view: {e}"),
        });
        Ok(())
    })();
    ran.map_or_else(
        |e| {
            eprintln!("praxis: {e}");
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}

fn answer(served: &Served, stream: &TcpStream) -> Result<(), Box<dyn Error>> {
    let lines: Vec<String> = BufReader::new(stream)
        .lines()
        .map_while(Result::ok)
        .take_while(|line| !line.is_empty())
        .collect();
    let target = lines
        .first()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let allowed = lines.iter().any(|line| {
        line.split_once(':').is_some_and(|(name, value)| {
            name.eq_ignore_ascii_case("host")
                && served.hosts.iter().any(|host| host == value.trim())
        })
    });
    let (path, asked) = target.split_once('?').unwrap_or((target, ""));
    let params: Vec<(String, String)> = asked
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (decode(name), decode(value)))
        .collect();
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
    };
    let tag = param("tag").unwrap_or_else(|| crate::TAG.to_owned());
    match (allowed, path, path.strip_prefix("/claim/")) {
        (false, ..) => respond(
            stream,
            "421 Misdirected Request",
            TEXT,
            b"praxis view answers a request to 127.0.0.1 or localhost only\n",
        ),
        (true, "/events", _) => events(served, stream),
        (true, "/mark.svg", _) => respond(stream, "200 OK", "image/svg+xml", MARK.as_bytes()),
        (true, "/", _) => {
            let search = param("q").filter(|q| !q.trim().is_empty());
            let asked = search.clone().unwrap_or_else(|| STATEMENTS.to_owned());
            html(
                stream,
                now(served, &tag).and_then(|(read, last)| {
                    shell(
                        served,
                        &read,
                        &last,
                        &Page {
                            tag: &tag,
                            search: search.as_deref().unwrap_or_default(),
                            title: asked.clone(),
                            body: listing(&read, &tag, &asked)?,
                            tagged: &|other| {
                                format!("/?q={}&tag={}", encode(&asked), encode(other))
                            },
                        },
                    )
                }),
            )
        }
        (true, _, Some(name)) => {
            let name = decode(name);
            let trail = param("trail").unwrap_or_default();
            let crumbs: Vec<String> = trail
                .split(',')
                .filter(|crumb| !crumb.is_empty())
                .map(str::to_owned)
                .collect();
            html(
                stream,
                now(served, &tag).and_then(|(read, last)| {
                    let (title, body) = focused(
                        &read,
                        &tag,
                        &crumbs,
                        &name,
                        served.me.as_ref().ok().map(|me| me.id.as_str()),
                    )?;
                    shell(
                        served,
                        &read,
                        &last,
                        &Page {
                            tag: &tag,
                            search: "",
                            title,
                            body,
                            tagged: &|other| {
                                format!(
                                    "/claim/{}?tag={}&trail={}",
                                    encode(&name),
                                    encode(other),
                                    encode(&trail)
                                )
                            },
                        },
                    )
                }),
            )
        }
        (true, _, None) => respond(
            stream,
            "404 Not Found",
            TEXT,
            format!("praxis view has no page {path}\n").as_bytes(),
        ),
    }
}

fn respond(
    stream: &TcpStream,
    status: &str,
    kind: &str,
    body: &[u8],
) -> Result<(), Box<dyn Error>> {
    let length = body.len();
    { stream }.write_all(
        &[
            format!(
                "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {length}\r\n\
                 Cache-Control: no-store\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
            body,
        ]
        .concat(),
    )?;
    Ok(())
}

fn html(stream: &TcpStream, page: Result<String, Box<dyn Error>>) -> Result<(), Box<dyn Error>> {
    match page {
        Ok(body) => respond(stream, "200 OK", HTML, body.as_bytes()),
        Err(e) => {
            let why = escape(&e.to_string());
            respond(
                stream,
                "500 Internal Server Error",
                HTML,
                format!(
                    "<!doctype html><meta charset=\"utf-8\"><title>Praxis</title><style>{CSS}</style>\
                     <main class=\"failed\"><h1>praxis view could not read the store</h1>\
                     <pre>{why}</pre></main>"
                )
                .as_bytes(),
            )
        }
    }
}

fn events(served: &Served, stream: &TcpStream) -> Result<(), Box<dyn Error>> {
    let store = open(&served.store)?;
    { stream }.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n",
    )?;
    match std::iter::repeat(()).try_for_each(|()| -> Result<(), Ended> {
        let at = last(&store).map_err(|e| Ended::Failed(e.into()))?;
        { stream }
            .write_all(format!("data: {}\n\n", tip(&at)).as_bytes())
            .map_err(|_| Ended::Left)?;
        thread::sleep(Duration::from_secs(1));
        Ok(())
    }) {
        Ok(()) | Err(Ended::Left) => Ok(()),
        Err(Ended::Failed(e)) => Err(e),
    }
}

fn tip(at: &BTreeSet<String>) -> String {
    at.iter().cloned().collect::<Vec<_>>().join(",")
}

fn now(served: &Served, tag: &str) -> Result<(Reconciliation, String), Box<dyn Error>> {
    let store = open(&served.store)?;
    let at = last(&store)?;
    Ok((
        crate::read(
            &store,
            &at,
            &leases(&store)?,
            &crate::trusted(&served.home, tag, &served.me)?,
        )?,
        tip(&at),
    ))
}

fn escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_owned(),
            '<' => "&lt;".to_owned(),
            '>' => "&gt;".to_owned(),
            '"' => "&quot;".to_owned(),
            '\'' => "&#39;".to_owned(),
            '\n' | '\t' => c.to_string(),
            c if c < ' ' => {
                char::from_u32(0x2400 + u32::from(c)).map_or_else(String::new, String::from)
            }
            c => c.to_string(),
        })
        .collect()
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

fn decode(text: &str) -> String {
    let bytes: Vec<u8> = text
        .replace('+', " ")
        .split('%')
        .enumerate()
        .flat_map(|(at, part)| {
            match (
                at,
                part.get(..2)
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok()),
            ) {
                (0, _) => part.as_bytes().to_vec(),
                (_, None) => [b"%", part.as_bytes()].concat(),
                (_, Some(byte)) => [&[byte], part.as_bytes().get(2..).unwrap_or_default()].concat(),
            }
        })
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn badges(read: &Reconciliation, id: &str) -> Vec<Reading> {
    let member = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    READINGS
        .into_iter()
        .filter(|(set, ..)| match *set {
            "open" => !member("accepted") && !member("revised"),
            set => member(set),
        })
        .collect()
}

fn tone(marks: &[Reading]) -> &'static str {
    marks.first().map_or("open", |mark| mark.0)
}

fn badge(&(set, icon, words): &Reading) -> String {
    format!(r#"<span class="badge {set}"><i>{icon}</i>{words}</span>"#)
}

fn line(read: &Reconciliation, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || crate::abbrev(id),
        |entry| {
            if entry.premises.is_empty() {
                crate::first_line(&entry.statement)
            } else {
                crate::label(read, id)
            }
        },
    )
}

fn said(read: &Reconciliation, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {}", crate::abbrev(id)),
        |entry| {
            let premises = read
                .order
                .iter()
                .filter(|premise| entry.premises.contains(*premise))
                .map(|premise| crate::label(read, premise))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => escape(&crate::first_line(&entry.statement)),
                (false, Some(conclusion)) => format!(
                    "{premises} ⇒ {}: {}",
                    crate::label(read, conclusion),
                    escape(&line(read, conclusion))
                ),
                (false, None) => format!("{premises} ⇒ ⊥: not all true"),
            }
        },
    )
}

fn card(read: &Reconciliation, id: &str, href: &str) -> String {
    let marks = badges(read, id);
    let tone = tone(&marks);
    let label = crate::label(read, id);
    let shown: String = marks.iter().map(badge).collect();
    let text = said(read, id);
    format!(
        r#"<a class="card {tone}" href="{href}" data-claim><span class="head"><span class="px">{label}</span>{shown}</span><span class="text">{text}</span></a>"#
    )
}

fn chip(read: &Reconciliation, id: &str, href: &str) -> String {
    let tone = tone(&badges(read, id));
    let label = crate::label(read, id);
    let text = escape(&line(read, id));
    format!(
        r#"<a class="chip {tone}" href="{href}" data-claim title="{text}"><b>{label}</b><span>{text}</span></a>"#
    )
}

fn machine(read: &Reconciliation, id: &str, tag: &str) -> String {
    let q = encode(&format!("(image (converse assignment) \"{id}\")"));
    let tag = encode(tag);
    let abbrev = crate::abbrev(id);
    let counted = escape(&crate::counted(read, id));
    format!(
        r#"<a class="card machine" href="/?q={q}&tag={tag}"><span class="head"><span class="px">machine {abbrev}</span></span><span class="text">{counted}</span></a>"#
    )
}

fn group(read: &Reconciliation, id: &str, focus: &str, href: &dyn Fn(&str) -> String) -> String {
    read.claims.get(id).map_or_else(String::new, |entry| {
        let marks = badges(read, id);
        let tone = tone(&marks);
        let premises: String = read
            .order
            .iter()
            .filter(|premise| entry.premises.contains(*premise))
            .map(|premise| {
                if premise == focus {
                    r#"<span class="self">this claim</span>"#.to_owned()
                } else {
                    chip(read, premise, &href(premise))
                }
            })
            .collect();
        let link = href(id);
        let label = crate::label(read, id);
        let shown: String = marks.iter().map(badge).collect();
        let end = match &entry.conclusion {
            Some(conclusion) if conclusion == focus => {
                r#"<span class="self">⇒ this claim</span>"#.to_owned()
            }
            Some(conclusion) => format!("⇒ {}", chip(read, conclusion, &href(conclusion))),
            None => r#"<span class="self">⇒ ⊥: not all true</span>"#.to_owned(),
        };
        format!(
            r#"<div class="group {tone}"><div class="premises">{premises}</div><a class="rule" href="{link}" data-claim><span class="px">{label}</span>{shown}</a><div class="ends">{end}</div></div>"#
        )
    })
}

fn section(
    read: &Reconciliation,
    (title, term, empty): (&str, &str, &str),
    tag: &str,
    fold: &Fold,
    render: &dyn Fn(&str) -> String,
) -> Result<String, Box<dyn Error>> {
    let members = query(read, &term.parse::<Term>()?)?;
    let (shown, folded): (Vec<&String>, Vec<&String>) = members.iter().partition(|id| match fold {
        Fold::Nothing => true,
        Fold::Unaccepted => badges(read, id)
            .iter()
            .any(|(set, ..)| ["accepted", "contested"].contains(set)),
    });
    let q = encode(term);
    let tag = encode(tag);
    let term = escape(term);
    let shown = if members.is_empty() {
        format!(r#"<p class="none">{empty}</p>"#)
    } else {
        shown.iter().map(|id| render(id)).collect()
    };
    let folded = if folded.is_empty() {
        String::new()
    } else {
        format!(
            "<details><summary>{} not accepted</summary>{}</details>",
            folded.len(),
            folded.iter().map(|id| render(id)).collect::<String>()
        )
    };
    Ok(format!(
        r#"<h2>{title} <a class="term" href="/?q={q}&tag={tag}" title="list these claims">{term}</a></h2>{shown}{folded}"#
    ))
}

fn focused(
    read: &Reconciliation,
    tag: &str,
    trail: &[String],
    name: &str,
    me: Option<&str>,
) -> Result<(String, String), Box<dyn Error>> {
    let id = crate::named(read, name)?;
    let entry = read
        .claims
        .get(&id)
        .ok_or_else(|| format!("no claim {name}"))?;
    let label = crate::label(read, &id);
    let hop = trail
        .iter()
        .chain([&label])
        .skip((trail.len() + 1).saturating_sub(TRAIL))
        .cloned()
        .collect::<Vec<_>>()
        .join(",");
    let href = |to: &str| {
        format!(
            "/claim/{}?tag={}&trail={}",
            encode(&crate::label(read, to)),
            encode(tag),
            encode(&hop)
        )
    };
    let grouped = |to: &str| group(read, to, &id, &href);
    let carded = |to: &str| card(read, to, &href(to));
    let named = format!("\"{label}\"");
    let (above, below) = if entry.premises.is_empty() {
        (
            section(
                read,
                (
                    "What gives it",
                    &format!("(image (converse conclusion) {named})"),
                    "no claim concludes it",
                ),
                tag,
                &Fold::Unaccepted,
                &grouped,
            )?,
            section(
                read,
                (
                    "What it gives",
                    &format!("(intersect (image (converse premise) {named}) {WITH_CONCLUSION})"),
                    "no claim with a conclusion names it as a premise",
                ),
                tag,
                &Fold::Unaccepted,
                &grouped,
            )?,
        )
    } else {
        (
            section(
                read,
                ("Its premises", &format!("(image premise {named})"), "none"),
                tag,
                &Fold::Nothing,
                &carded,
            )?,
            section(
                read,
                (
                    "Its conclusion",
                    &format!("(image conclusion {named})"),
                    "none: it is a NOT, which states that its premises are not all true",
                ),
                tag,
                &Fold::Nothing,
                &carded,
            )?,
        )
    };
    let aside = section(
        read,
        (
            "What it cannot stand with",
            &format!("(minus (image (converse premise) {named}) {WITH_CONCLUSION})"),
            "no NOT names it",
        ),
        tag,
        &Fold::Unaccepted,
        &grouped,
    )?;
    let earlier = section(
        read,
        (
            "Earlier versions",
            &format!("(image revises {named})"),
            "none",
        ),
        tag,
        &Fold::Nothing,
        &carded,
    )?;
    let later = section(
        read,
        (
            "Later versions",
            &format!("(image (converse revises) {named})"),
            "none",
        ),
        tag,
        &Fold::Nothing,
        &carded,
    )?;
    let marks = badges(read, &id);
    let tone = tone(&marks);
    let shown: String = marks.iter().map(badge).collect();
    let stated = if entry.premises.is_empty() {
        format!(
            r#"<div class="statement">{}</div>"#,
            escape(&String::from_utf8_lossy(&entry.statement))
        )
    } else {
        format!(r#"<p class="shape">{}</p>"#, said(read, &id))
    };
    let reading = escape(&crate::reading(read, &id));
    let why: String = crate::unaccepted(read, tag, &id)
        .iter()
        .map(|line| format!("<li>{}</li>", escape(line)))
        .collect();
    let assigned: BTreeSet<&String> = [&read.assignment, &read.accept, &read.reject]
        .into_iter()
        .flat_map(|pairs| {
            pairs
                .iter()
                .filter(|(on, _)| *on == id)
                .map(|(_, machine)| machine)
        })
        .collect();
    let machines: String = if assigned.is_empty() {
        r#"<li class="none">no machine that the tag trusts is assigned to it</li>"#.to_owned()
    } else {
        assigned
            .iter()
            .map(|machine| {
                let pair = (id.clone(), (*machine).clone());
                let (icon, words) = match (
                    read.accept.contains(&pair),
                    read.reject.contains(&pair),
                    read.lease.contains(&pair),
                ) {
                    (true, true, _) => ("±", "proved it under one key, not under another"),
                    (true, false, _) => ("✓", "proved it"),
                    (false, true, _) => ("✗", "did not prove it"),
                    (false, false, true) => ("⧗", "is running on it"),
                    (false, false, false) => ("◌", "has not run on it"),
                };
                let q = encode(&format!("(image (converse assignment) \"{machine}\")"));
                let tag = encode(tag);
                let bytes = read
                    .bytes
                    .get(*machine)
                    .filter(|bytes| bytes.len() < 600)
                    .and_then(|bytes| std::str::from_utf8(bytes).ok())
                    .map(escape)
                    .unwrap_or_default();
                let abbrev = crate::abbrev(machine);
                let mine = if me == Some(machine.as_str()) {
                    " your machine"
                } else {
                    ""
                };
                format!(
                    r#"<li><a href="/?q={q}&tag={tag}" title="{bytes}"><code>{abbrev}</code>{mine}</a> <span class="badge"><i>{icon}</i>{words}</span></li>"#
                )
            })
            .collect()
    };
    let crumbs: String = trail
        .iter()
        .enumerate()
        .map(|(at, crumb)| {
            format!(
                r#"<a href="/claim/{}?tag={}&trail={}">{}</a> › "#,
                encode(crumb),
                encode(tag),
                encode(&trail.get(..at).unwrap_or_default().join(",")),
                escape(crumb)
            )
        })
        .collect();
    let home = encode(tag);
    Ok((
        format!("{label} {}", line(read, &id)),
        format!(
            r#"<nav class="trail"><a href="/?tag={home}">the store</a> › {crumbs}<b>{label}</b></nav><div class="traverse"><section class="above direction">{above}</section><section class="left direction">{earlier}{later}</section><article class="focus {tone}" data-focus><div class="head"><span class="px">{label}</span>{shown}</div>{stated}<p class="reading">{reading}</p><ul class="why">{why}</ul><h3>Machines</h3><ul class="machines">{machines}</ul><p class="id">{id}</p></article><section class="aside direction">{aside}</section><section class="below direction">{below}</section></div>"#
        ),
    ))
}

fn listing(read: &Reconciliation, tag: &str, asked: &str) -> Result<String, Box<dyn Error>> {
    let found = asked
        .parse::<Term>()
        .map_err(|e| e.to_string())
        .and_then(|term| {
            query(read, &term)
                .map(|members| (term.to_string(), members))
                .map_err(|e| e.to_string())
        });
    let (term, members, note) = match found {
        Ok((term, members)) => (term, members, String::new()),
        Err(why) => {
            let term = format!(
                "(match \"{}\")",
                asked.replace('\\', "\\\\").replace('"', "\\\"")
            );
            let members = query(read, &term.parse::<Term>()?)?;
            let note = if asked.trim_start().starts_with('(') {
                format!(
                    r#"<p class="note">Searched as text, since the query reads: {}</p>"#,
                    escape(&why)
                )
            } else {
                String::new()
            };
            (term, members, note)
        }
    };
    let claims = members
        .iter()
        .filter(|id| read.claims.contains_key(*id))
        .count();
    let count = if claims == members.len() {
        crate::plural(claims, "claim")
    } else {
        format!(
            "{} and {}",
            crate::plural(claims, "claim"),
            crate::plural(members.len() - claims, "machine")
        )
    };
    let term = escape(&term);
    let cards: String = members
        .iter()
        .map(|id| {
            if read.claims.contains_key(id) {
                card(
                    read,
                    id,
                    &format!(
                        "/claim/{}?tag={}",
                        encode(&crate::label(read, id)),
                        encode(tag)
                    ),
                )
            } else {
                machine(read, id, tag)
            }
        })
        .collect();
    Ok(format!(
        r#"<section class="listing"><h1>{count}</h1><p class="query"><code>{term}</code></p>{note}<div class="grid">{cards}</div></section>"#
    ))
}

fn shell(
    served: &Served,
    read: &Reconciliation,
    last: &str,
    page: &Page<'_>,
) -> Result<String, Box<dyn Error>> {
    let tag = escape(page.tag);
    let tag_q = encode(page.tag);
    let tiles = COUNTS
        .iter()
        .map(|(set, term)| {
            let count = query(read, &term.parse::<Term>()?)?.len();
            let (icon, words) = READINGS
                .iter()
                .find(|(named, ..)| named == set)
                .map_or(("", *set), |(_, icon, words)| (*icon, *words));
            let zero = if count == 0 { " zero" } else { "" };
            let q = encode(term);
            let term = escape(term);
            Ok(format!(
                r#"<a class="tile {set}{zero}" href="/?q={q}&tag={tag_q}" title="{term}"><span class="label"><i>{icon}</i>{words}</span><span class="value">{count}</span><span class="term">{term}</span></a>"#
            ))
        })
        .collect::<Result<String, Box<dyn Error>>>()?;
    let tags: String = crate::tags(&served.home)
        .into_iter()
        .chain([page.tag.to_owned()])
        .collect::<BTreeSet<String>>()
        .iter()
        .map(|other| {
            let on = if other == page.tag { "on" } else { "" };
            let href = (page.tagged)(other);
            let name = escape(other);
            format!(r#"<a class="{on}" href="{href}">{name}</a>"#)
        })
        .collect();
    let title = escape(&page.title);
    let store = escape(&served.store.strip_prefix(&served.home).map_or_else(
        |_| served.store.display().to_string(),
        |rest| format!("~/{}", rest.display()),
    ));
    let search = escape(page.search);
    let body = &page.body;
    let legend: String = READINGS.iter().map(badge).collect();
    Ok(format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Praxis</title><link rel="icon" href="/mark.svg"><style>{CSS}</style></head>
<body data-last="{last}">
<header><a class="brand" href="/?tag={tag_q}"><span class="mark light">{MARK}</span><span class="mark dark">{MARK_DARK}</span>Praxis</a><span class="store">{store}</span>
<nav class="tags" aria-label="tags">{tags}</nav>
<form class="search" action="/" method="get"><input name="q" value="{search}" placeholder="Search the statements, or write a query: (image premise &quot;px-3&quot;)" autocomplete="off"><input type="hidden" name="tag" value="{tag}"></form></header>
<nav class="tiles" aria-label="counts">{tiles}</nav>
<main>{body}</main>
<footer><p class="legend">{legend}</p><p>The tag {tag} reads this store. Each count is a query: point at a count to read its query, and click it to list its claims. Each claim links to its own page, and the page reloads when the store changes.</p></footer>
<script>{SCRIPT}</script></body></html>"#
    ))
}

const SCRIPT: &str = r#"
const last = document.body.dataset.last;
new EventSource("/events").addEventListener("message", (event) => {
  if (event.data !== last) location.reload();
});
document.addEventListener("click", (event) => {
  const link = event.target.closest("a[data-claim]");
  const focus = document.querySelector("[data-focus]");
  if (link !== null && focus !== null) focus.style.viewTransitionName = "none";
  if (link !== null) link.style.viewTransitionName = "focus";
});
"#;

const CSS: &str = r#"
:root {
  --paper: #F3F2EE; --ink: #16181D; --surface: #FFFFFF; --muted: #5E626B;
  --hair: rgba(22, 24, 29, .13); --lift: rgba(22, 24, 29, .08);
  --good: #0aac23; --warning: #fbb315; --critical: #dc3c3d;
  --serif: Domitian, "Palatino Linotype", Palatino, "Book Antiqua", Georgia, serif;
  --sans: ui-sans-serif, -apple-system, "Segoe UI", system-ui, sans-serif;
  --mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
  color-scheme: light dark;
}
@media (prefers-color-scheme: dark) {
  :root { --paper: #16181D; --ink: #F3F2EE; --surface: #1F2228; --muted: #A3A7AF;
    --hair: rgba(243, 242, 238, .14); --lift: rgba(0, 0, 0, .35); }
}
@view-transition { navigation: auto; }
::view-transition-group(*) { animation-duration: .32s; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--paper); color: var(--ink); font: 14px/1.45 var(--sans); }
a { color: inherit; text-decoration: none; }
code, .px, .term, .id { font-family: var(--mono); }
.accepted { --tone: var(--good); }
.contested { --tone: var(--warning); }
.contradiction { --tone: var(--critical); }
header { display: flex; gap: 16px; align-items: center; padding: 12px 24px; border-bottom: 1px solid var(--hair);
  position: sticky; top: 0; z-index: 2; background: var(--paper); }
.brand { display: flex; gap: 8px; align-items: center; font: 700 19px var(--serif); }
.mark svg { width: 22px; height: 22px; display: block; }
.mark.dark { display: none; }
@media (prefers-color-scheme: dark) { .mark.light { display: none; } .mark.dark { display: block; } }
.store { color: var(--muted); font: 12px var(--mono); }
.tags { display: flex; gap: 4px; flex-wrap: wrap; }
.tags a { padding: 2px 10px; border-radius: 999px; border: 1px solid var(--hair); color: var(--muted); font-size: 12px; }
.tags a.on { background: var(--ink); color: var(--paper); border-color: var(--ink); }
.search { margin-left: auto; flex: 0 1 480px; }
.search input { width: 100%; padding: 8px 12px; border-radius: 8px; border: 1px solid var(--hair);
  background: var(--surface); color: var(--ink); font: 13px var(--sans); }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(128px, 1fr)); gap: 10px; padding: 16px 24px 4px; }
.tile { display: flex; flex-direction: column; gap: 2px; padding: 10px 12px; border-radius: 10px; background: var(--surface);
  border: 1px solid var(--hair); border-top: 3px solid var(--tone, var(--hair)); transition: transform .12s, box-shadow .12s; }
.tile:hover { transform: translateY(-1px); box-shadow: 0 6px 18px var(--lift); }
.tile .label { display: flex; gap: 6px; color: var(--muted); font-size: 12px; }
.tile .value { font-size: 26px; font-weight: 600; font-variant-numeric: tabular-nums; }
.tile.zero .value { color: var(--muted); font-weight: 400; }
.tile .term { font-size: 10px; color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  opacity: 0; transition: opacity .15s; }
.tile:hover .term { opacity: 1; }
i { font-style: normal; }
main { padding: 8px 24px 32px; }
.listing h1 { font: 600 20px var(--sans); margin: 12px 0 2px; }
.query { margin: 0 0 6px; color: var(--muted); font-size: 12px; }
.note { color: var(--muted); font-size: 12px; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 10px; margin-top: 12px; }
.card { display: flex; flex-direction: column; gap: 6px; padding: 10px 12px; border-radius: 10px; background: var(--surface);
  border: 1px solid var(--hair); border-left: 4px solid var(--tone, var(--hair)); transition: transform .12s, box-shadow .12s; }
.card:hover, .chip:hover, .rule:hover { transform: translateY(-1px); box-shadow: 0 6px 18px var(--lift); }
.card.revised, .chip.revised { opacity: .65; border-style: dashed; }
.head { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; }
.px { font-size: 12px; font-weight: 600; }
.text { font: 15px/1.35 var(--serif); display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
.badge { display: inline-flex; gap: 4px; align-items: center; padding: 0 7px; border-radius: 999px; font-size: 11px;
  border: 1px solid color-mix(in srgb, var(--tone, var(--muted)) 50%, transparent);
  background: color-mix(in srgb, var(--tone, var(--muted)) 13%, transparent); }
.trail { display: flex; flex-wrap: wrap; gap: 4px; align-items: center; padding-top: 10px; color: var(--muted); font-size: 12px; }
.trail a { font-family: var(--mono); }
.trail a:hover { color: var(--ink); }
.trail b { font-family: var(--mono); color: var(--ink); }
.traverse { display: grid; gap: 18px 22px; padding-top: 14px; align-items: start;
  grid-template-columns: minmax(180px, .9fr) minmax(380px, 2.2fr) minmax(240px, 1.2fr);
  grid-template-areas: "left above aside" "left focus aside" "left below aside"; }
.above { grid-area: above; } .below { grid-area: below; } .left { grid-area: left; } .aside { grid-area: aside; } .focus { grid-area: focus; }
@media (max-width: 1050px) { .traverse { grid-template-columns: 1fr; grid-template-areas: "above" "focus" "below" "aside" "left"; } }
.direction h2 { display: flex; flex-wrap: wrap; gap: 4px 8px; align-items: baseline; margin: 0 0 8px; color: var(--muted);
  font: 600 11px var(--sans); letter-spacing: .06em; text-transform: uppercase; }
.direction h2:not(:first-child) { margin-top: 20px; }
.direction h2 .term { font-size: 10px; font-weight: 400; letter-spacing: 0; text-transform: none; opacity: .75; }
.direction h2 .term:hover { opacity: 1; text-decoration: underline; }
.direction > .card { margin-bottom: 8px; }
.none { color: var(--muted); font-size: 12px; font-style: italic; margin: 0 0 8px; }
details { margin: 2px 0 8px; }
summary { cursor: pointer; color: var(--muted); font-size: 12px; padding: 4px 0; }
.group { padding: 8px 10px; margin-bottom: 8px; border-radius: 10px; background: var(--surface); border: 1px solid var(--hair); }
.group .premises { display: flex; flex-wrap: wrap; gap: 6px; }
.rule { display: flex; flex-wrap: wrap; gap: 6px; align-items: center; margin: 7px 0 5px; padding-top: 6px;
  border-top: 2px solid var(--ink); transition: transform .12s; }
.ends { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; font-size: 12px; }
.self { color: var(--muted); font-size: 12px; font-style: italic; padding: 3px 0; }
.chip { display: inline-flex; gap: 6px; align-items: baseline; max-width: 100%; padding: 3px 8px; border-radius: 6px;
  background: var(--paper); border: 1px solid var(--hair); border-left: 3px solid var(--tone, var(--hair)); font-size: 12px;
  transition: transform .12s, box-shadow .12s; }
.chip b { font-family: var(--mono); font-size: 11px; }
.chip span { font: 13px var(--serif); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 300px; }
.focus { view-transition-name: focus; padding: 18px 20px; border-radius: 14px; background: var(--surface);
  border: 1px solid var(--hair); border-top: 5px solid var(--tone, var(--ink)); box-shadow: 0 14px 34px var(--lift); }
.focus .px { font-size: 14px; }
.statement { margin: 12px 0; max-height: 46vh; overflow: auto; white-space: pre-wrap; font: 18px/1.5 var(--serif); }
.shape { margin: 12px 0; font: 17px/1.5 var(--serif); }
.reading { margin: 6px 0; color: var(--muted); font-size: 13px; }
.why { margin: 6px 0 0; padding-left: 18px; color: var(--muted); font-size: 12px; }
.why:empty { display: none; }
.focus h3 { margin: 14px 0 6px; color: var(--muted); font: 600 11px var(--sans); letter-spacing: .06em; text-transform: uppercase; }
.machines { margin: 0; padding: 0; list-style: none; display: grid; gap: 4px; font-size: 12px; }
.machines a code { padding: 1px 6px; border-radius: 4px; background: var(--paper); border: 1px solid var(--hair); }
.machines a:hover code { border-color: var(--ink); }
.id { margin: 12px 0 0; color: var(--muted); font-size: 10px; word-break: break-all; }
footer { padding: 18px 24px 30px; border-top: 1px solid var(--hair); color: var(--muted); font-size: 12px; }
.legend { display: flex; flex-wrap: wrap; gap: 6px; }
.failed { padding: 40px; }
.failed pre { white-space: pre-wrap; font: 13px var(--mono); }
"#;
