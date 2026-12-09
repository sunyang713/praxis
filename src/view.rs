mod canvas;

use canvas::Show;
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

enum Ended {
    Left,
    Failed(Box<dyn Error>),
}

struct Page<'a> {
    class: &'a str,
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
                            class: "list",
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
            let show = param("all").map_or(Show::Standing, |_| Show::All);
            html(
                stream,
                now(served, &tag).and_then(|(read, last)| {
                    let (title, body) = canvas::page(
                        &read,
                        &tag,
                        &crumbs,
                        &name,
                        served.me.as_ref().ok().map(|me| me.id.as_str()),
                        &show,
                    )?;
                    shell(
                        served,
                        &read,
                        &last,
                        &Page {
                            class: "claim",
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

fn machine(read: &Reconciliation, id: &str, tag: &str) -> String {
    let q = encode(&format!("(image (converse assignment) \"{id}\")"));
    let tag = encode(tag);
    let abbrev = crate::abbrev(id);
    let counted = escape(&crate::counted(read, id));
    format!(
        r#"<a class="card machine" href="/?q={q}&tag={tag}"><span class="head"><span class="px">machine {abbrev}</span></span><span class="text">{counted}</span></a>"#
    )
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
    let class = page.class;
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
<body class="{class}" data-last="{last}">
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
const canvas = document.querySelector(".canvas");
const lines = document.querySelector(".lines");
const focus = document.querySelector("[data-focus]");
if (canvas !== null && lines !== null && focus !== null) {
  focus.scrollIntoView({ block: "center", inline: "center", behavior: "instant" });
  canvas.addEventListener("pointerdown", (down) => {
    if (down.target.closest("a") !== null) return;
    const start = { x: down.clientX, y: down.clientY, left: canvas.scrollLeft, top: canvas.scrollTop };
    const move = (event) => canvas.scrollTo(start.left - event.clientX + start.x, start.top - event.clientY + start.y);
    canvas.setPointerCapture(down.pointerId);
    canvas.addEventListener("pointermove", move);
    canvas.addEventListener("pointerup", () => canvas.removeEventListener("pointermove", move), { once: true });
  });
  document.querySelectorAll(".node[data-key]").forEach((node) => {
    node.addEventListener("mouseenter", () => {
      lines.classList.add("hovering");
      lines.querySelectorAll(".line").forEach((line) => {
        line.classList.toggle("lit", line.dataset.a === node.dataset.key || line.dataset.b === node.dataset.key);
      });
    });
    node.addEventListener("mouseleave", () => lines.classList.remove("hovering"));
  });
}
"#;

const CSS: &str = r#"
:root {
  --paper: #F3F2EE; --ink: #16181D; --surface: #FFFFFF; --muted: #5E626B;
  --hair: rgba(22, 24, 29, .13); --faint: rgba(22, 24, 29, .30); --dot: rgba(22, 24, 29, .11);
  --lift: rgba(22, 24, 29, .08);
  --good: #0aac23; --warning: #fbb315; --critical: #dc3c3d;
  --serif: Domitian, "Palatino Linotype", Palatino, "Book Antiqua", Georgia, serif;
  --sans: ui-sans-serif, -apple-system, "Segoe UI", system-ui, sans-serif;
  --mono: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
  color-scheme: light dark;
}
@media (prefers-color-scheme: dark) {
  :root { --paper: #16181D; --ink: #F3F2EE; --surface: #1F2228; --muted: #A3A7AF;
    --hair: rgba(243, 242, 238, .14); --faint: rgba(243, 242, 238, .32); --dot: rgba(243, 242, 238, .09);
    --lift: rgba(0, 0, 0, .35); }
}
@view-transition { navigation: auto; }
::view-transition-group(*) { animation-duration: .32s; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--paper); color: var(--ink); font: 13px/1.45 var(--sans); }
a { color: inherit; text-decoration: none; }
i { font-style: normal; }
code, .px, .term, .id { font-family: var(--mono); }
.accepted { --tone: var(--good); }
.contested { --tone: var(--warning); }
.contradiction { --tone: var(--critical); }
header { display: flex; gap: 16px; align-items: center; padding: 10px 22px; border-bottom: 1px solid var(--hair);
  position: sticky; top: 0; z-index: 3; background: var(--paper); }
.brand { display: flex; gap: 8px; align-items: center; font: 700 18px var(--serif); }
.mark svg { width: 20px; height: 20px; display: block; }
.mark.dark { display: none; }
@media (prefers-color-scheme: dark) { .mark.light { display: none; } .mark.dark { display: block; } }
.store { color: var(--muted); font: 11px var(--mono); }
.tags { display: flex; gap: 4px; flex-wrap: wrap; }
.tags a { padding: 1px 9px; border-radius: 999px; border: 1px solid var(--hair); color: var(--muted); font-size: 11px; }
.tags a.on { background: var(--ink); color: var(--paper); border-color: var(--ink); }
.search { margin-left: auto; flex: 0 1 440px; }
.search input { width: 100%; padding: 6px 11px; border-radius: 8px; border: 1px solid var(--hair);
  background: var(--surface); color: var(--ink); font: 12px var(--sans); }
.tiles { display: flex; gap: 8px; padding: 10px 22px; overflow-x: auto; border-bottom: 1px solid var(--hair); }
.tile { flex: 0 0 auto; display: grid; grid-template-columns: auto auto; column-gap: 8px; align-items: baseline;
  padding: 5px 11px; border-radius: 8px; background: var(--surface); border: 1px solid var(--hair);
  border-left: 3px solid var(--tone, var(--hair)); transition: transform .12s, box-shadow .12s; position: relative; }
.tile:hover { transform: translateY(-1px); box-shadow: 0 6px 18px var(--lift); }
.tile .label { display: flex; gap: 5px; color: var(--muted); font-size: 11px; }
.tile .value { font-size: 16px; font-weight: 600; font-variant-numeric: tabular-nums; }
.tile.zero .value { color: var(--muted); font-weight: 400; }
.tile .term { position: absolute; left: 0; top: calc(100% + 6px); z-index: 4; padding: 4px 8px; border-radius: 6px;
  background: var(--ink); color: var(--paper); font-size: 10px; white-space: nowrap; opacity: 0; pointer-events: none;
  transition: opacity .15s; }
.tile:hover .term { opacity: 1; }
main { padding: 6px 22px 28px; }
.listing h1 { font: 600 17px var(--sans); margin: 10px 0 2px; }
.query { margin: 0 0 6px; color: var(--muted); font-size: 11px; }
.note { color: var(--muted); font-size: 12px; }
.grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 12px 14px; margin-top: 12px; }
.card { display: flex; flex-direction: column; gap: 4px; padding: 8px 10px; border-radius: 9px; background: var(--surface);
  border: 1px solid var(--hair); border-left: 3px solid var(--tone, var(--hair)); transition: transform .12s, box-shadow .12s; }
.card:hover { transform: translateY(-1px); box-shadow: 0 6px 18px var(--lift); }
.card.revised { opacity: .65; border-style: dashed; }
.head { display: flex; flex-wrap: wrap; gap: 5px; align-items: center; }
.px { font-size: 11px; font-weight: 600; }
.text { font: 13.5px/1.32 var(--serif); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
.badge { display: inline-flex; gap: 3px; align-items: center; padding: 0 6px; border-radius: 999px; font-size: 10.5px;
  border: 1px solid color-mix(in srgb, var(--tone, var(--muted)) 50%, transparent);
  background: color-mix(in srgb, var(--tone, var(--muted)) 13%, transparent); }
footer { padding: 16px 22px 26px; border-top: 1px solid var(--hair); color: var(--muted); font-size: 11px; }
.legend { display: flex; flex-wrap: wrap; gap: 6px; }
.failed { padding: 40px; }
.failed pre { white-space: pre-wrap; font: 13px var(--mono); }
body.claim { height: 100vh; overflow: hidden; display: flex; flex-direction: column; }
body.claim footer { display: none; }
body.claim main { flex: 1 1 auto; min-height: 0; padding: 0; display: grid;
  grid-template-columns: minmax(0, 1fr) 360px; grid-template-rows: auto minmax(0, 1fr); }
.trail { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 4px; align-items: center; padding: 6px 22px;
  border-bottom: 1px solid var(--hair); color: var(--muted); font-size: 11px; }
.trail a { font-family: var(--mono); }
.trail a:hover { color: var(--ink); }
.trail b { font-family: var(--mono); color: var(--ink); }
.canvas { position: relative; overflow: auto; cursor: grab; background-color: var(--paper);
  background-image: radial-gradient(var(--dot) 1.1px, transparent 1.3px); background-size: 22px 22px; }
.canvas:active { cursor: grabbing; }
.plane { position: relative; margin: 0 auto; }
.lines { position: absolute; left: 0; top: 0; overflow: visible; pointer-events: none; }
.line { fill: none; stroke: var(--faint); stroke-width: 1.4; stroke-dasharray: 3 5; transition: opacity .15s, stroke-width .15s; }
.line.accepted { stroke: var(--good); stroke-dasharray: none; stroke-width: 2; }
.line.contested { stroke: var(--warning); stroke-dasharray: none; stroke-width: 2; }
.line.contradiction { stroke: var(--critical); stroke-dasharray: none; stroke-width: 2.6; }
.line.version { stroke: var(--muted); stroke-dasharray: 1 6; stroke-linecap: round; stroke-width: 2; }
.lines.hovering .line { opacity: .15; }
.lines.hovering .line.lit { opacity: 1; stroke-width: 3; }
.tip { fill: var(--faint); }
.tip.accepted { fill: var(--good); } .tip.contested { fill: var(--warning); }
.tip.contradiction { fill: var(--critical); } .tip.version { fill: var(--muted); }
.node { position: absolute; display: flex; flex-direction: column; gap: 3px; overflow: hidden; background: var(--surface);
  border: 1px solid var(--hair); border-radius: 10px; box-shadow: 0 1px 3px var(--lift); transition: transform .12s, box-shadow .12s; }
.node:hover { transform: translateY(-2px); box-shadow: 0 10px 26px var(--lift); z-index: 2; }
.node.card { padding: 7px 10px; border-left: 3px solid var(--tone, var(--hair)); }
.node.card.revised { opacity: .65; border-style: dashed; }
.node .head { flex-wrap: nowrap; gap: 6px; white-space: nowrap; }
.state { display: inline-flex; gap: 3px; color: var(--muted); font-size: 10.5px; }
.more-state { color: var(--muted); font-size: 11px; }
.caption { margin-left: auto; color: var(--muted); font-size: 9.5px; letter-spacing: .06em; text-transform: uppercase; }
.node.focus { padding: 12px 14px; gap: 6px; border: 1.5px solid var(--ink); border-top: 5px solid var(--tone, var(--ink));
  box-shadow: 0 18px 44px var(--lift); view-transition-name: focus; cursor: default; }
.node.focus .head { flex-wrap: wrap; }
.node.focus .text { font-size: 16px; -webkit-line-clamp: 3; }
.node.rule { flex-direction: row; align-items: center; justify-content: center; gap: 6px; padding: 0 12px; border-radius: 999px;
  border: 1.5px solid var(--tone, var(--faint)); font-size: 11px; }
.node.rule .glyph { color: var(--muted); font-size: 13px; }
.node.more { flex-direction: row; align-items: center; justify-content: center; border-style: dashed; border-radius: 999px;
  color: var(--muted); font-size: 11px; }
.node.more:hover { color: var(--ink); }
.inspector { overflow: auto; padding: 16px 18px 30px; background: var(--surface); border-left: 1px solid var(--hair);
  border-top: 4px solid var(--tone, var(--hair)); }
.inspector .statement { margin: 10px 0; max-height: 40vh; overflow: auto; white-space: pre-wrap; font: 16px/1.5 var(--serif); }
.inspector .shape { margin: 10px 0; font: 15px/1.5 var(--serif); }
.reading { margin: 6px 0; color: var(--muted); font-size: 12px; }
.why { margin: 6px 0 0; padding-left: 16px; color: var(--muted); font-size: 11.5px; }
.why:empty { display: none; }
.inspector h3 { margin: 16px 0 6px; color: var(--muted); font: 600 10.5px var(--sans); letter-spacing: .06em; text-transform: uppercase; }
.machines { margin: 0; padding: 0; list-style: none; display: grid; gap: 4px; font-size: 11.5px; }
.machines a code { padding: 1px 6px; border-radius: 4px; background: var(--paper); border: 1px solid var(--hair); }
.machines a:hover code { border-color: var(--ink); }
.around { margin: 0; font-size: 11.5px; }
.around dt { font-weight: 600; margin-top: 8px; }
.around dd { margin: 1px 0 0; color: var(--muted); }
.around .term { display: block; font-size: 10px; opacity: .8; word-break: break-word; }
.around .term:hover { opacity: 1; text-decoration: underline; }
.toggle { display: inline-block; margin-top: 12px; padding: 4px 10px; border-radius: 999px; border: 1px solid var(--hair); font-size: 11.5px; }
.toggle:hover { border-color: var(--ink); }
.none { color: var(--muted); font-style: italic; }
.id { margin: 14px 0 0; color: var(--muted); font-size: 10px; word-break: break-all; }
@media (max-width: 900px) { body.claim main { grid-template-columns: 1fr; grid-template-rows: auto minmax(0, 1fr) auto; }
  .inspector { max-height: 40vh; border-left: none; border-top: 1px solid var(--hair); } }
"#;
