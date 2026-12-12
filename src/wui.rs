mod canvas;
mod levels;
mod log;
mod source;
mod work;
mod world;

use canvas::Show;
use praxis_core::{
    Cause, Reason, Term, Type, View, Worse, diff, discover, last, leases, open, query,
};
use std::collections::{BTreeMap, BTreeSet};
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

type Word = (&'static str, &'static str, &'static str);

const WORDS: [Word; 8] = [
    ("contradiction", "⊥", "in a contradiction"),
    ("contested", "±", "contested"),
    ("accepted", "✓", "accepted"),
    ("open", "○", "not accepted"),
    ("revised", "↻", "revised"),
    ("ready", "▸", "ready"),
    ("leased", "⧗", "running"),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Lost,
    Broken,
    Gained,
    Mended,
}

const CHANGES: [(Change, &str, &str, &str); 4] = [
    (Change::Lost, "lost", "−", "no longer accepted"),
    (Change::Broken, "broken", "⊥", "newly in a contradiction"),
    (Change::Gained, "gained", "+", "newly accepted"),
    (
        Change::Mended,
        "mended",
        "✓",
        "no longer in a contradiction",
    ),
];

enum Reply {
    Page {
        status: &'static str,
        kind: &'static str,
        body: Vec<u8>,
    },
    Events,
}

struct Served {
    store: PathBuf,
    home: PathBuf,
    me: Result<crate::Person, String>,
    hosts: [String; 2],
    stores: Arc<Vec<(PathBuf, u16)>>,
}

#[derive(Clone, Debug, Default)]
struct Options {
    stores: Vec<String>,
    key: Option<String>,
    port: Option<String>,
    page: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Toggled {
    drop: BTreeSet<String>,
    add: BTreeSet<String>,
}

struct Seen {
    read: View,
    base: Option<View>,
    trusted: crate::Trusted,
    last: String,
}

enum Ended {
    Left,
    Failed(Box<dyn Error>),
}

struct Page<'a> {
    class: &'a str,
    named_view: &'a str,
    search: &'a str,
    keep: &'a str,
    toggled: &'a Toggled,
    title: String,
    body: String,
    address: &'a dyn Fn(&str) -> String,
}

fn options(args: &[String], parsed: Options) -> Result<Options, String> {
    match args {
        [flag, value, rest @ ..] if flag == "--store" => options(
            rest,
            Options {
                stores: [parsed.stores.as_slice(), std::slice::from_ref(value)].concat(),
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
        [flag, value, rest @ ..] if flag == "--page" => options(
            rest,
            Options {
                page: Some(value.clone()),
                ..parsed
            },
        ),
        [] => Ok(parsed),
        _ => Err(
            "usage: praxis wui [--store DIR]... [--key FILE] [--port PORT] [--page TARGET]"
                .to_owned(),
        ),
    }
}

pub fn main(args: &[String]) -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let options = options(args, Options::default())?;
        let first = options
            .port
            .as_deref()
            .map_or(Ok(0), str::parse::<u16>)
            .map_err(|e| format!("--port: {e}"))?;
        let folders: Vec<PathBuf> = if options.stores.is_empty() {
            vec![discover(&start, &home).to_owned()]
        } else {
            options
                .stores
                .iter()
                .map(|store| start.join(store))
                .collect()
        };
        let me = || {
            options.key.as_deref().map_or_else(
                || crate::person(&home),
                |file| crate::from_key(&start.join(file)),
            )
        };
        if let Some(target) = &options.page {
            let [store] = folders.as_slice() else {
                return Err("--page prints a page of one store: give one --store".into());
            };
            let served = Served {
                store: store.clone(),
                me: me(),
                hosts: [String::new(), String::new()],
                home: home.clone(),
                stores: Arc::new(vec![(store.clone(), 0)]),
            };
            return match reply(&served, target) {
                Reply::Page {
                    status: "200 OK",
                    body,
                    ..
                } => Ok(std::io::stdout().write_all(&body)?),
                Reply::Page { status, body, .. } => {
                    Err(format!("{target}: {status}\n{}", String::from_utf8_lossy(&body)).into())
                }
                Reply::Events => Err(format!("{target} is a stream of events, not a page").into()),
            };
        }
        let listeners = folders
            .iter()
            .zip(0u16..)
            .map(|(_, offset)| {
                let port = if first == 0 {
                    0
                } else {
                    first
                        .checked_add(offset)
                        .ok_or("--port: too large for this many stores")?
                };
                Ok(TcpListener::bind(("127.0.0.1", port))?)
            })
            .collect::<Result<Vec<TcpListener>, Box<dyn Error>>>()?;
        let stores = Arc::new(
            folders
                .into_iter()
                .zip(
                    listeners
                        .iter()
                        .map(|listener| listener.local_addr().map(|address| address.port())),
                )
                .map(|(folder, port)| Ok((folder, port?)))
                .collect::<Result<Vec<(PathBuf, u16)>, Box<dyn Error>>>()?,
        );
        let servers: Vec<thread::JoinHandle<()>> = listeners
            .into_iter()
            .zip(stores.iter())
            .map(|(listener, (store, port))| {
                let served = Arc::new(Served {
                    store: store.clone(),
                    me: me(),
                    hosts: [format!("127.0.0.1:{port}"), format!("localhost:{port}")],
                    home: home.clone(),
                    stores: Arc::clone(&stores),
                });
                println!(
                    "praxis wui: {} at http://127.0.0.1:{port}/",
                    store.display()
                );
                thread::spawn(move || {
                    listener.incoming().for_each(|stream| match stream {
                        Ok(stream) => {
                            let served = Arc::clone(&served);
                            thread::spawn(move || {
                                answer(&served, &stream)
                                    .unwrap_or_else(|e| eprintln!("praxis wui: {e}"));
                            });
                        }
                        Err(e) => eprintln!("praxis wui: {e}"),
                    });
                })
            })
            .collect();
        servers.into_iter().try_for_each(|server| {
            server
                .join()
                .map_err(|_| "a server's thread panicked".into())
        })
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
    if allowed {
        match reply(served, target) {
            Reply::Page { status, kind, body } => respond(stream, status, kind, &body),
            Reply::Events => events(served, stream),
        }
    } else {
        respond(
            stream,
            "421 Misdirected Request",
            TEXT,
            b"praxis wui answers a request to 127.0.0.1 or localhost only\n",
        )
    }
}

fn reply(served: &Served, target: &str) -> Reply {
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
    let listed = |name: &str| -> BTreeSet<String> {
        param(name)
            .unwrap_or_default()
            .split(',')
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect()
    };
    let named_view = param("view").unwrap_or_else(|| crate::FIRST_VIEW.to_owned());
    let toggled = Toggled {
        drop: listed("drop"),
        add: listed("add"),
    };
    let keep = kept(&toggled);
    match (path, path.strip_prefix("/claim/")) {
        ("/events", _) => Reply::Events,
        ("/mark.svg", _) => Reply::Page {
            status: "200 OK",
            kind: "image/svg+xml",
            body: MARK.as_bytes().to_vec(),
        },
        ("/", _) => {
            let search = param("q").filter(|q| !q.trim().is_empty());
            let asked = search.clone().unwrap_or_else(|| STATEMENTS.to_owned());
            html(
                now(served, &named_view, &toggled).and_then(|seen| {
                    let changes = changes(&seen);
                    let trust = panel(served, &seen, &named_view, &toggled, &changes, &|other| {
                        format!("/?q={}&view={}{}", encode(&asked), encode(&named_view), kept(other))
                    });
                    let body = listing(
                        &seen.read,
                        &named_view,
                        &keep,
                        &asked,
                        served.me.as_ref().ok().map(|me| me.id.as_str()),
                    )?;
                    shell(
                        served,
                        &seen,
                        &Page {
                            class: "list",
                            named_view: &named_view,
                            search: search.as_deref().unwrap_or_default(),
                            keep: &keep,
                            toggled: &toggled,
                            title: search.clone().unwrap_or_else(|| "claims".to_owned()),
                            body: format!(
                                r#"<details class="trustbox"{}><summary>Trust: the machines and the keys of the named view {}{}</summary>{trust}</details>{body}"#,
                                if keep.is_empty() { "" } else { " open" },
                                escape(&named_view),
                                if keep.is_empty() { "" } else { ", changed" }
                            ),
                            address: &|other| {
                                format!("/?q={}&view={}", encode(&asked), encode(other))
                            },
                        },
                    )
                }),
            )
        }
        ("/log", _) => html(now(served, &named_view, &toggled).and_then(|seen| {
            let total = seen.read.actions.len();
            let at = param("at")
                .and_then(|at| at.parse::<usize>().ok())
                .map_or(total, |at| at.clamp(1, total.max(1)));
            let store = open(&served.store)?;
            let trusted = crate::joined(
                &crate::parted(&seen.trusted, &members(&toggled.drop)),
                &members(&toggled.add),
            );
            let past = |count: usize| {
                crate::read(
                    &store,
                    &log::frontier(seen.read.actions.get(..count).unwrap_or_default()),
                    &BTreeSet::new(),
                    &trusted,
                )
                .and_then(named)
            };
            let moment = Seen {
                read: if at == total {
                    seen.read.clone()
                } else {
                    past(at)?
                },
                base: Some(past(at.saturating_sub(1))?),
                trusted: seen.trusted.clone(),
                last: seen.last.clone(),
            };
            let changes = changes(&moment);
            let (title, body) = log::page(&log::Moment {
                named_view: &named_view,
                keep: &keep,
                mine: served.me.as_ref().ok().map(|me| me.key.as_str()),
                world: &world::world(&seen.read),
                end: &seen.read,
                then: &moment.read,
                changes: &changes,
                at,
            });
            shell(
                served,
                &moment,
                &Page {
                    class: "log",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body,
                    address: &|other| format!("/log?view={}&at={at}", encode(other)),
                },
            )
        })),
        (_, Some(name)) => {
            let name = decode(name);
            let trail = param("trail").unwrap_or_default();
            let crumbs: Vec<String> = trail
                .split(',')
                .filter(|crumb| !crumb.is_empty())
                .take_while(|crumb| *crumb != name.as_str())
                .map(str::to_owned)
                .collect();
            let show = param("all").map_or(Show::Standing, |_| Show::All);
            html(now(served, &named_view, &toggled).and_then(|seen| {
                let changes = changes(&seen);
                let marks: BTreeMap<String, (&'static str, &'static str)> = changes
                    .iter()
                    .rev()
                    .filter_map(|(change, worse)| {
                        CHANGES
                            .iter()
                            .find(|(known, ..)| known == change)
                            .map(|(_, class, _, words)| (worse.claim.clone(), (*class, *words)))
                    })
                    .collect();
                let trust = panel(served, &seen, &named_view, &toggled, &changes, &|other| {
                    format!(
                        "/claim/{}?view={}&trail={}{}",
                        encode(&name),
                        encode(&named_view),
                        encode(&trail),
                        kept(other)
                    )
                });
                let total = seen.read.actions.len();
                let id = crate::named(&seen.read, &name)?;
                let earliest = seen
                    .read
                    .actions
                    .iter()
                    .position(
                        |action| matches!(&action.r#type, Type::Claim { claim } if *claim == id),
                    )
                    .map_or(1, |index| index + 1);
                let at = param("at")
                    .and_then(|at| at.parse::<usize>().ok())
                    .map_or(total, |at| at.clamp(earliest, total.max(earliest)));
                let moment = if at == total {
                    None
                } else {
                    let store = open(&served.store)?;
                    let trusted = crate::joined(
                        &crate::parted(&seen.trusted, &members(&toggled.drop)),
                        &members(&toggled.add),
                    );
                    Some(Seen {
                        read: named(crate::read(
                            &store,
                            &log::frontier(seen.read.actions.get(..at).unwrap_or_default()),
                            &BTreeSet::new(),
                            &trusted,
                        )?)?,
                        base: None,
                        trusted: seen.trusted.clone(),
                        last: seen.last.clone(),
                    })
                };
                let shown = moment.as_ref().unwrap_or(&seen);
                let (title, body) = canvas::timed(
                    &seen.read,
                    &shown.read,
                    &canvas::Scene {
                        named_view: &named_view,
                        keep: &keep,
                        trail: &crumbs,
                        me: served.me.as_ref().ok().map(|me| me.id.as_str()),
                        show: &show,
                        marks: &marks,
                        panel: &trust,
                        world: &world::world(&seen.read),
                    },
                    &name,
                )?;
                shell(
                    served,
                    shown,
                    &Page {
                        class: "claim",
                        named_view: &named_view,
                        search: "",
                        keep: &keep,
                        toggled: &toggled,
                        title,
                        body,
                        address: &|other| {
                            format!(
                                "/claim/{}?view={}&trail={}",
                                encode(&name),
                                encode(other),
                                encode(&trail)
                            )
                        },
                    },
                )
            }))
        }
        ("/work", _) => html(now(served, &named_view, &toggled).and_then(|seen| {
            let scope = param("mine").map_or(work::Scope::All, |_| work::Scope::Mine);
            let (title, body) = work::page(
                &seen.read,
                &named_view,
                &keep,
                served.me.as_ref().ok().map(|me| me.id.as_str()),
                scope,
            );
            shell(
                served,
                &seen,
                &Page {
                    class: "work",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body,
                    address: &|other| format!("/work?view={}", encode(other)),
                },
            )
        })),
        ("/levels", _) => html(
            now(served, &named_view, &Toggled::default()).and_then(|seen| {
                let asked: BTreeSet<usize> = params
                    .iter()
                    .filter(|(name, _)| name == "level")
                    .filter_map(|(_, value)| value.parse::<usize>().ok())
                    .filter(|k| *k > 0)
                    .collect();
                let chosen = if asked.is_empty() {
                    BTreeSet::from([levels::FIRST])
                } else {
                    asked
                };
                let (title, body) = levels::page(&seen.read, &named_view, &served.store, &chosen)?;
                shell(
                    served,
                    &seen,
                    &Page {
                        class: "levels",
                        named_view: &named_view,
                        search: "",
                        keep: "",
                        toggled: &Toggled::default(),
                        title,
                        body,
                        address: &|other| format!("/levels?view={}", encode(other)),
                    },
                )
            }),
        ),
        ("/source", _) => html(now(served, &named_view, &toggled).and_then(|seen| {
            let (title, body) = source::listing(&seen.read, &named_view, &keep);
            shell(
                served,
                &seen,
                &Page {
                    class: "sources",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body,
                    address: &|other| format!("/source?view={}", encode(other)),
                },
            )
        })),
        (_, None) => match path.strip_prefix("/source/") {
            Some(name) => {
                let name = decode(name);
                html(now(served, &named_view, &toggled).and_then(|seen| {
                    let (title, body) = source::page(&seen.read, &named_view, &keep, &name)?;
                    shell(
                        served,
                        &seen,
                        &Page {
                            class: "sources",
                            named_view: &named_view,
                            search: "",
                            keep: &keep,
                            toggled: &toggled,
                            title,
                            body,
                            address: &|other| {
                                format!("/source/{}?view={}", encode(&name), encode(other))
                            },
                        },
                    )
                }))
            }
            None => Reply::Page {
                status: "404 Not Found",
                kind: TEXT,
                body: format!("praxis wui has no page {path}\n").into_bytes(),
            },
        },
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

fn html(page: Result<String, Box<dyn Error>>) -> Reply {
    match page {
        Ok(body) => Reply::Page {
            status: "200 OK",
            kind: HTML,
            body: body.into_bytes(),
        },
        Err(e) => {
            let why = escape(&e.to_string());
            Reply::Page {
                status: "500 Internal Server Error",
                kind: HTML,
                body: format!(
                    "<!doctype html><meta charset=\"utf-8\"><title>Praxis</title><style>{CSS}</style>\
                     <main class=\"failed\"><h1>praxis wui could not read the store</h1>\
                     <pre>{why}</pre></main>"
                )
                .into_bytes(),
            }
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

fn members(entries: &BTreeSet<String>) -> crate::Trusted {
    crate::Trusted {
        machines: entries
            .iter()
            .filter_map(|entry| entry.strip_prefix("machine:"))
            .map(str::to_owned)
            .collect(),
        keys: entries
            .iter()
            .filter_map(|entry| entry.strip_prefix("key:"))
            .map(str::to_owned)
            .collect(),
    }
}

fn entries(trusted: &crate::Trusted) -> BTreeSet<String> {
    trusted
        .machines
        .iter()
        .map(|machine| format!("machine:{machine}"))
        .chain(trusted.keys.iter().map(|key| format!("key:{key}")))
        .collect()
}

fn kept(toggled: &Toggled) -> String {
    [("drop", &toggled.drop), ("add", &toggled.add)]
        .iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(name, set)| {
            format!(
                "&{name}={}",
                encode(&set.iter().cloned().collect::<Vec<_>>().join(","))
            )
        })
        .collect()
}

const SETS: [(&str, &str); 9] = [
    (
        "nots",
        "(minus (image (converse premise) *) (image (converse conclusion) *))",
    ),
    (
        "refuting",
        "(minus (intersect nots accepted) (image (converse premise) (minus * accepted)))",
    ),
    (
        "giving",
        "(minus (intersect accepted (image (converse conclusion) *)) \
         (image (converse premise) (minus * accepted)))",
    ),
    (
        "assigned",
        "(image (converse assignment) (image assignment *))",
    ),
    ("running", "(minus (intersect leased current) accepted)"),
    ("ready-now", "(minus (minus ready leased) accepted)"),
    (
        "waiting",
        "(minus (intersect unsigned current) (union ready (union leased accepted)))",
    ),
    (
        "not-proved",
        "(minus (intersect assigned current) (union unsigned (union leased accepted)))",
    ),
    (
        "no-machine",
        "(minus (minus current accepted) (union assigned leased))",
    ),
];

fn named(read: View) -> Result<View, Box<dyn Error>> {
    SETS.iter().try_fold(read, |read, (name, text)| {
        let members = query(&read, &text.parse::<Term>()?)?.into_iter().collect();
        Ok(View {
            sets: read
                .sets
                .clone()
                .into_iter()
                .chain([((*name).to_owned(), members)])
                .collect(),
            ..read
        })
    })
}

fn now(served: &Served, named_view: &str, toggled: &Toggled) -> Result<Seen, Box<dyn Error>> {
    let store = open(&served.store)?;
    let at = last(&store)?;
    let live = leases(&store)?;
    let trusted = crate::trusted(&served.home, named_view, &served.me)?;
    let changed = crate::joined(
        &crate::parted(&trusted, &members(&toggled.drop)),
        &members(&toggled.add),
    );
    let read = named(crate::read(&store, &at, &live, &changed)?)?;
    let base = if changed == trusted {
        None
    } else {
        Some(named(crate::read(&store, &at, &live, &trusted)?)?)
    };
    Ok(Seen {
        read,
        base,
        trusted,
        last: tip(&at),
    })
}

fn changes(seen: &Seen) -> Vec<(Change, Worse)> {
    seen.base.as_ref().map_or_else(Vec::new, |base| {
        diff(base, &seen.read)
            .into_iter()
            .map(|worse| match worse.reason {
                Reason::NoLongerAccepted => (Change::Lost, worse),
                Reason::Contradiction { .. } => (Change::Broken, worse),
            })
            .chain(
                diff(&seen.read, base)
                    .into_iter()
                    .map(|worse| match worse.reason {
                        Reason::NoLongerAccepted => (Change::Gained, worse),
                        Reason::Contradiction { .. } => (Change::Mended, worse),
                    }),
            )
            .collect()
    })
}

fn caused(read: &View, cause: &Cause) -> String {
    let label = |id: &str| crate::label(read, id);
    match cause {
        Cause::Revision { revision, revised } => {
            format!("{} revises {}", label(revision), label(revised))
        }
        Cause::Sign { claim, machine } => format!(
            "the run of the machine {} on {}",
            crate::abbrev(machine),
            label(claim)
        ),
        Cause::Machine { claim, machine } => format!(
            "the machine {}, which ran on {}",
            crate::abbrev(machine),
            label(claim)
        ),
        Cause::Key {
            claim,
            machine,
            key,
        } => format!(
            "the key {}, which signed the run of the machine {} on {}",
            crate::abbrev(key),
            crate::abbrev(machine),
            label(claim)
        ),
    }
}

fn panel(
    served: &Served,
    seen: &Seen,
    named_view: &str,
    toggled: &Toggled,
    changes: &[(Change, Worse)],
    here: &dyn Fn(&Toggled) -> String,
) -> String {
    let read = &seen.read;
    let trusted = entries(&seen.trusted);
    let named_views: Vec<(String, BTreeSet<String>)> = crate::named_views(&served.home)
        .into_iter()
        .filter_map(|other| {
            crate::trusted(&served.home, &other, &served.me)
                .ok()
                .map(|trusted| (other, entries(&trusted)))
        })
        .collect();
    let named: BTreeSet<String> = read
        .actions
        .iter()
        .flat_map(|action| {
            [format!("key:{}", action.key)]
                .into_iter()
                .chain(match &action.r#type {
                    Type::Assign { machine, .. } | Type::Sign { machine, .. } => {
                        Some(format!("machine:{machine}"))
                    }
                    Type::Claim { .. } | Type::Revise { .. } | Type::Withdraw { .. } => None,
                })
        })
        .collect();
    let known: BTreeSet<&String> = trusted
        .iter()
        .chain(named_views.iter().flat_map(|(_, set)| set.iter()))
        .chain(&named)
        .collect();
    let me = served.me.as_ref().ok();
    let rows: String = known
        .iter()
        .map(|entry| {
            let on = (trusted.contains(*entry) && !toggled.drop.contains(*entry))
                || toggled.add.contains(*entry);
            let flipped = |set: &BTreeSet<String>| -> BTreeSet<String> {
                if set.contains(*entry) {
                    set.iter().filter(|other| other != entry).cloned().collect()
                } else {
                    set.iter().cloned().chain([(*entry).clone()]).collect()
                }
            };
            let next = if trusted.contains(*entry) {
                Toggled {
                    drop: flipped(&toggled.drop),
                    add: toggled.add.clone(),
                }
            } else {
                Toggled {
                    drop: toggled.drop.clone(),
                    add: flipped(&toggled.add),
                }
            };
            let href = here(&next);
            let (kind, id) = entry.split_once(':').unwrap_or(("", entry));
            let abbrev = crate::abbrev(id);
            let count = read
                .actions
                .iter()
                .filter(|action| match (&action.r#type, kind) {
                    (Type::Sign { machine, .. }, "machine") => machine == id,
                    (_, "key") => action.key == id,
                    (
                        Type::Claim { .. }
                        | Type::Revise { .. }
                        | Type::Assign { .. }
                        | Type::Withdraw { .. }
                        | Type::Sign { .. },
                        _,
                    ) => false,
                })
                .count();
            let counted = match kind {
                "machine" => crate::plural(count, "action").replacen(' ', " <code>sign</code> ", 1),
                _ => crate::plural(count, "action"),
            };
            let mine = match me {
                Some(me) if me.id == id => " · your machine",
                Some(me) if me.key == id => " · your key",
                Some(_) | None => "",
            };
            let trusting: Vec<&str> = named_views
                .iter()
                .filter(|(_, set)| set.contains(*entry))
                .map(|(other, _)| other.as_str())
                .collect();
            let among = if trusting.is_empty() {
                "in no named view".to_owned()
            } else {
                format!("in the named views {}", trusting.join(", "))
            };
            let says = read
                .bytes
                .get(id)
                .filter(|bytes| bytes.len() < 600)
                .and_then(|bytes| std::str::from_utf8(bytes).ok())
                .and_then(|text| text.lines().rev().find(|line| !line.trim().is_empty()))
                .map(|line| format!(r#"<span class="says">{}</span>"#, escape(line.trim())))
                .unwrap_or_default();
            let state = if on { "on" } else { "off" };
            let mark = if on { "✓" } else { "" };
            format!(
                r#"<a class="member {state}" href="{href}"><span class="box">{mark}</span><span class="what"><span>{kind} <code>{abbrev}</code>{mine}</span><span class="note">{counted} · {among}</span>{says}</span></a>"#
            )
        })
        .collect();
    let compare: String = named_views
        .iter()
        .filter(|(other, _)| other != named_view)
        .map(|(other, set)| {
            let added: BTreeSet<String> = set.difference(&trusted).cloned().collect();
            let href = here(&Toggled {
                drop: BTreeSet::new(),
                add: added,
            });
            let name = escape(other);
            format!(r#"<a class="pill" href="{href}">+ {name}</a>"#)
        })
        .collect();
    let reset = if *toggled == Toggled::default() {
        String::new()
    } else {
        let href = here(&Toggled::default());
        let named_view = escape(named_view);
        format!(r#"<a class="pill reset" href="{href}">back to the named view {named_view}</a>"#)
    };
    let listed: String = CHANGES
        .iter()
        .map(|(change, class, icon, words)| {
            let these: Vec<&Worse> = changes
                .iter()
                .filter(|(other, _)| other == change)
                .map(|(_, worse)| worse)
                .collect();
            let items: String = these
                .iter()
                .map(|worse| {
                    let label = crate::label(read, &worse.claim);
                    let href = format!(
                        "/claim/{}?view={}{}",
                        encode(&label),
                        encode(named_view),
                        kept(toggled)
                    );
                    let text = escape(&stated(read, seen.base.as_ref(), &worse.claim));
                    let signers: BTreeSet<&String> = worse
                        .cause
                        .iter()
                        .filter_map(|cause| match cause {
                            Cause::Machine { machine, .. } => Some(machine),
                            _ => None,
                        })
                        .collect();
                    let signed = signers.iter().map(|signer| {
                        let claims: Vec<String> = worse
                            .cause
                            .iter()
                            .filter_map(|cause| match cause {
                                Cause::Machine { claim, machine } if machine == *signer => {
                                    Some(crate::label(read, claim))
                                }
                                _ => None,
                            })
                            .collect();
                        let named = claims.split_last().map_or_else(String::new, |(last, rest)| {
                            match rest {
                                [] => last.clone(),
                                _ => format!("{} and {last}", rest.join(", ")),
                            }
                        });
                        format!("the machine {}, which ran on {named}", crate::abbrev(signer))
                    });
                    let cause = escape(
                        &signed
                            .chain(
                                worse
                                    .cause
                                    .iter()
                                    .filter(|cause| !matches!(cause, Cause::Machine { .. }))
                                    .map(|cause| caused(read, cause)),
                            )
                            .collect::<Vec<_>>()
                            .join("; "),
                    );
                    format!(
                        r#"<li><a href="{href}"><b class="px">{label}</b> {text}</a><span class="cause">cause: {cause}</span></li>"#
                    )
                })
                .collect();
            if these.is_empty() {
                String::new()
            } else {
                let count = these.len();
                format!(
                    r#"<h4 class="{class}"><i>{icon}</i>{count} {words}</h4><ul class="changes {class}">{items}</ul>"#
                )
            }
        })
        .collect();
    let summary = match (seen.base.is_some(), changes.is_empty()) {
        (false, _) => format!(
            "The pages show the store in the named view {}. Uncheck a machine or a key that the named view trusts, or check one that it does not, to see which claims that change makes worse and which it makes better. The named view itself does not change.",
            escape(named_view)
        ),
        (true, true) => "This change of trust makes no claim worse or better.".to_owned(),
        (true, false) => {
            "This change of trust makes these claims worse and better, each with its cause."
                .to_owned()
        }
    };
    format!(
        r#"<section class="trust"><h3>Trust</h3><p class="summary">{summary}</p>{listed}<div class="pills">{reset}{compare}</div><div class="members">{rows}</div></section>"#
    )
}

fn stated(read: &View, base: Option<&View>, id: &str) -> String {
    if read.claims.contains_key(id) {
        line(read, id)
    } else {
        base.map_or_else(|| crate::abbrev(id), |base| line(base, id))
    }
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

fn badges(read: &View, id: &str) -> Vec<Word> {
    let member = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    WORDS
        .into_iter()
        .filter(|(set, ..)| match *set {
            "open" => !member("accepted") && !member("revised"),
            set => member(set),
        })
        .collect()
}

fn tone(marks: &[Word]) -> &'static str {
    marks.first().map_or("open", |mark| mark.0)
}

fn badge(&(set, icon, words): &Word) -> String {
    format!(r#"<span class="badge {set}"><i>{icon}</i>{words}</span>"#)
}

const FEW: usize = 8;

fn pending(read: &View, id: &str) -> String {
    let later: Vec<String> = read
        .revises
        .iter()
        .filter(|(_, earlier)| earlier == id)
        .map(|(later, _)| crate::label(read, later))
        .collect();
    let revised = read
        .sets
        .get("revised")
        .is_some_and(|members| members.contains(id));
    if later.is_empty() || revised {
        String::new()
    } else {
        format!(
            r#"<span class="badge pending" title="a revision of it that is not accepted yet: {}"><i>↻</i>revision {} not accepted</span>"#,
            escape(&later.join(", ")),
            escape(&later.join(", "))
        )
    }
}

fn status(read: &View, id: &str, me: Option<&str>) -> Word {
    let member = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    let mine = me.is_some_and(|me| {
        let pair = (id.to_owned(), me.to_owned());
        read.assignment.contains(&pair)
            && !read.accept.contains(&pair)
            && !read.reject.contains(&pair)
    });
    let within = |set: &str, claim: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(claim))
    };
    let givers: Vec<&String> = read
        .claims
        .iter()
        .filter(|(rule, entry)| entry.conclusion.as_deref() == Some(id) && !within("revised", rule))
        .map(|(rule, _)| rule)
        .collect();
    let given = givers.iter().any(|rule| !within("not-proved", rule));
    let refused = !givers.is_empty() && !given;
    [
        (member("contradiction"), WORDS[0]),
        (member("contested"), WORDS[1]),
        (member("accepted"), WORDS[2]),
        (member("revised"), WORDS[4]),
        (member("running"), ("leased", "⧗", "running")),
        (
            member("ready-now") && mine,
            ("mine", "▸", "waiting for you"),
        ),
        (member("ready-now"), ("ready", "▸", "ready to run")),
        (
            member("waiting"),
            ("waiting", "…", "waiting on its premises"),
        ),
        (member("not-proved"), ("rejected", "✗", "not proved")),
        (given, ("waiting", "…", "not derived yet")),
        (refused, ("rejected", "✗", "not derived")),
        (member("no-machine"), ("none", "∅", "no machine")),
    ]
    .into_iter()
    .find_map(|(applies, word)| applies.then_some(word))
    .unwrap_or(WORDS[3])
}

fn line(read: &View, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || crate::abbrev(id),
        |entry| {
            let premises = read
                .order
                .iter()
                .filter(|premise| entry.premises.contains(*premise))
                .map(|premise| crate::label(read, premise))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => crate::first_line(&entry.statement),
                (false, Some(conclusion)) => {
                    format!("{premises} ⇒ {}", crate::label(read, conclusion))
                }
                (false, None) => format!("{premises} ⇒ ⊥"),
            }
        },
    )
}

fn said(read: &View, id: &str) -> String {
    read.claims.get(id).map_or_else(
        || format!("machine {}", crate::abbrev(id)),
        |entry| {
            let shape = escape(&line(read, id));
            match (entry.premises.is_empty(), &entry.conclusion) {
                (true, _) => shape,
                (false, Some(conclusion)) => {
                    format!("{shape}: {}", escape(&line(read, conclusion)))
                }
                (false, None) => format!("{shape}: not all true"),
            }
        },
    )
}

fn card(read: &View, id: &str, href: &str, me: Option<&str>) -> String {
    let now = status(read, id, me);
    let tone = now.0;
    let label = crate::label(read, id);
    let shown = format!("{}{}", badge(&now), pending(read, id));
    let every = escape(
        &badges(read, id)
            .iter()
            .map(|(_, _, words)| *words)
            .collect::<Vec<_>>()
            .join(", "),
    );
    let text = said(read, id);
    format!(
        r#"<a class="item {tone}" href="{href}" data-claim title="{every}"><span class="head"><span class="px">{label}</span>{shown}</span><span class="text">{text}</span></a>"#
    )
}

fn machine(read: &View, id: &str, named_view: &str, keep: &str) -> String {
    let q = encode(&format!("(image (converse assignment) \"{id}\")"));
    let named_view = encode(named_view);
    let abbrev = crate::abbrev(id);
    let counted = escape(&crate::counted(read, id));
    format!(
        r#"<a class="item machine" href="/?q={q}&view={named_view}{keep}"><span class="head"><span class="px">machine {abbrev}</span></span><span class="text">{counted}</span></a>"#
    )
}

fn listing(
    read: &View,
    named_view: &str,
    keep: &str,
    asked: &str,
    me: Option<&str>,
) -> Result<String, Box<dyn Error>> {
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
                    r#"<p class="note">Searched as text, because the query does not parse: {}</p>"#,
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
    let narrowed = COUNTS.iter().find_map(|(set, within)| {
        term.strip_prefix("(intersect ")
            .and_then(|rest| rest.strip_suffix(&format!(" {within})")))
            .map(|base| (*set, base.to_owned()))
    });
    let base = narrowed
        .as_ref()
        .map_or_else(|| term.clone(), |(_, base)| base.clone());
    let chips: String = std::iter::once(("all", "", base.clone()))
        .chain(COUNTS.iter().map(|(set, within)| {
            let (_, icon, _) = WORDS
                .iter()
                .find(|(named, ..)| named == set)
                .copied()
                .unwrap_or((set, "", set));
            (*set, icon, format!("(intersect {base} {within})"))
        }))
        .map(|(set, icon, narrow)| {
            let words = WORDS
                .iter()
                .find(|(named, ..)| *named == set)
                .map_or(set, |(_, _, words)| words);
            let counted = narrow
                .parse::<Term>()
                .ok()
                .and_then(|term| query(read, &term).ok())
                .map_or(0, |members| members.len());
            let on = match &narrowed {
                Some((active, _)) if *active == set => " on",
                None if set == "all" => " on",
                Some(_) | None => "",
            };
            let zero = if counted == 0 { " zero" } else { "" };
            format!(
                r#"<a class="chip {set}{on}{zero}" href="/?q={}&view={}{keep}" title="{}"><i>{icon}</i>{words}<b>{counted}</b></a>"#,
                encode(&narrow),
                encode(named_view),
                escape(&narrow)
            )
        })
        .collect();
    let caption = if term == STATEMENTS {
        "The current claims without premises"
    } else {
        "The claims that the query selects"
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
                        "/claim/{}?view={}{keep}",
                        encode(&crate::label(read, id)),
                        encode(named_view)
                    ),
                    me,
                )
            } else {
                machine(read, id, named_view, keep)
            }
        })
        .collect();
    Ok(format!(
        r#"<section class="listing"><div class="above"><h1>{count}</h1><button type="button" class="order" title="the order of the list">oldest first</button></div><details class="query"><summary>{caption}</summary><code>{term}</code></details>{note}<nav class="filters" aria-label="words">{chips}</nav><div class="items">{cards}</div><p class="hint">↑ ↓ to move, Enter to open, / to search</p></section>"#
    ))
}

fn shell(served: &Served, seen: &Seen, page: &Page<'_>) -> Result<String, Box<dyn Error>> {
    let read = &seen.read;
    let named_view = escape(page.named_view);
    let named_q = encode(page.named_view);
    let keep = page.keep;
    let tiles = COUNTS
        .iter()
        .map(|(set, term)| {
            let count = query(read, &term.parse::<Term>()?)?.len();
            let (icon, words) = WORDS
                .iter()
                .find(|(named, ..)| named == set)
                .map_or(("", *set), |(_, icon, words)| (*icon, *words));
            let zero = if count == 0 { " zero" } else { "" };
            let q = encode(term);
            let term = escape(term);
            Ok(format!(
                r#"<a class="tile {set}{zero}" href="/?q={q}&view={named_q}{keep}" title="{term}"><span class="label"><i>{icon}</i>{words}</span><span class="value">{count}</span><span class="term">{term}</span></a>"#
            ))
        })
        .collect::<Result<String, Box<dyn Error>>>()?;
    let named_views: String = crate::named_views(&served.home)
        .into_iter()
        .chain([page.named_view.to_owned()])
        .collect::<BTreeSet<String>>()
        .iter()
        .map(|other| {
            let on = if other == page.named_view { "on" } else { "" };
            let href = (page.address)(other);
            let name = escape(other);
            format!(r#"<a class="{on}" href="{href}">{name}</a>"#)
        })
        .collect();
    let changed = if *page.toggled == Toggled::default() {
        String::new()
    } else {
        r#"<span class="changed" title="the pages trust a changed set of machines and keys">trust changed</span>"#
            .to_owned()
    };
    let hidden: String = [("drop", &page.toggled.drop), ("add", &page.toggled.add)]
        .iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(name, set)| {
            let value = escape(&set.iter().cloned().collect::<Vec<_>>().join(","));
            format!(r#"<input type="hidden" name="{name}" value="{value}">"#)
        })
        .collect();
    let class = page.class;
    let pages = [
        ("/", ["list", "claim"], "claims"),
        ("/source", ["sources", "sources"], "sources"),
        ("/log", ["log", "log"], "the graph"),
        ("/work", ["work", "work"], "the work"),
        ("/levels", ["levels", "levels"], "levels"),
    ];
    let here = pages
        .iter()
        .find(|(_, classes, _)| classes.contains(&class))
        .map_or("/", |(path, ..)| *path);
    let named = |folder: &PathBuf| {
        folder.strip_prefix(&served.home).map_or_else(
            |_| folder.display().to_string(),
            |rest| format!("~/{}", rest.display()),
        )
    };
    let short = |folder: &PathBuf| {
        folder
            .file_name()
            .map_or_else(|| named(folder), |name| name.to_string_lossy().into_owned())
    };
    let store = match served.stores.as_slice() {
        [_] => {
            let path = escape(&named(&served.store));
            format!(r#"<span class="store" title="{path}"><bdi dir="ltr">{path}</bdi></span>"#)
        }
        all => {
            let items: String = all
                .iter()
                .map(|(folder, port)| {
                    let on = if *folder == served.store { "on" } else { "" };
                    let path = escape(&named(folder));
                    let name = escape(&short(folder));
                    format!(
                        r#"<a class="{on}" href="http://127.0.0.1:{port}{here}?view={named_q}" title="{path}">{name}</a>"#
                    )
                })
                .collect();
            let path = escape(&named(&served.store));
            let name = escape(&short(&served.store));
            format!(
                r#"<details class="named-views stores"><summary title="{path}"><span>store</span><b>{name}</b></summary><nav aria-label="stores">{items}</nav></details>"#
            )
        }
    };
    let tabs: String = pages
        .iter()
        .map(|(path, classes, words)| {
            let on = if classes.contains(&class) { "on" } else { "" };
            format!(r#"<a class="{on}" href="{path}?view={named_q}{keep}">{words}</a>"#)
        })
        .collect();
    let title = escape(&page.title);
    let search = escape(page.search);
    let body = &page.body;
    let last = &seen.last;
    Ok(format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Praxis</title><link rel="icon" href="/mark.svg"><style>{CSS}</style></head>
<body class="{class}" data-last="{last}">
<header><a class="brand" href="/?view={named_q}"><span class="mark light">{MARK}</span><span class="mark dark">{MARK_DARK}</span>Praxis</a><nav class="tabs" aria-label="tabs">{tabs}</nav>{store}
<details class="named-views"><summary title="the named view whose machines and keys the pages trust"><span>named view</span><b>{named_view}</b>{changed}</summary><nav aria-label="named views">{named_views}</nav></details>
<form class="search" action="/" method="get"><input name="q" value="{search}" placeholder="Search the claims, or write a query  ·  press /" autocomplete="off"><input type="hidden" name="view" value="{named_view}">{hidden}</form></header>
<nav class="tiles" aria-label="counts">{tiles}</nav>
<main>{body}</main>
<script>{SCRIPT}</script></body></html>"#
    ))
}

const SCRIPT: &str = r#"
const MOVE = 1100;
const EASE = "cubic-bezier(.62, 0, .22, 1)";
const GRID = 22;
const PAD = 40;
const FAR = 0.4;
const NEAR = 2;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const canvas = document.querySelector(".canvas");
const span = (ms) => (still ? 0 : ms);
const smooth = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);

const box = (node) => ({ x: node.offsetLeft, y: node.offsetTop, w: node.offsetWidth, h: node.offsetHeight });
const middle = (b) => [b.x + b.w / 2, b.y + b.h / 2];
const rim = (b, [tx, ty]) => {
  const [cx, cy] = middle(b);
  const dx = tx - cx;
  const dy = ty - cy;
  const across = (half, delta) => (delta === 0 ? Infinity : half / Math.abs(delta));
  const t = Math.min(across(b.w / 2, dx), across(b.h / 2, dy), 1);
  return [cx + dx * t, cy + dy * t];
};
const segment = (a, b) => {
  const [x1, y1] = rim(a, middle(b));
  const [x2, y2] = rim(b, middle(a));
  return `M${x1} ${y1} L${x2} ${y2}`;
};
const follow = (plane, until) => {
  const wires = [...plane.querySelectorAll(".line")]
    .map((line) => ({
      line,
      a: plane.querySelector(`.node[data-key="${line.dataset.a}"]`),
      b: plane.querySelector(`.node[data-key="${line.dataset.b}"]`),
    }))
    .filter(({ a, b }) => a !== null && b !== null);
  const frame = () => {
    wires.forEach(({ line, a, b }) => line.setAttribute("d", segment(box(a), box(b))));
    if (performance.now() < until) requestAnimationFrame(frame);
  };
  frame();
};
const place = ({ x, y, w, h }) => ({ left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${h}px` });
const travel = (node, from) => node.animate([place(from), place(box(node))], { duration: span(MOVE), easing: EASE });
const appear = (node, delay) =>
  node.animate([{ opacity: 0, transform: "scale(.8)" }, { opacity: 1, transform: "scale(1)" }], {
    duration: span(600),
    delay: span(delay),
    easing: EASE,
    fill: "backwards",
  });
const vanish = (plane, ghost, from) => {
  Object.assign(ghost.style, place(from), { pointerEvents: "none" });
  ghost.classList.add("ghost");
  plane.append(ghost);
  ghost
    .animate([{ opacity: 1, transform: "scale(1)" }, { opacity: 0, transform: "scale(.85)" }], {
      duration: span(500),
      easing: EASE,
      fill: "forwards",
    })
    .finished.then(() => ghost.remove());
};
const clamp = (low, high, value) => Math.min(high, Math.max(low, value));
const camera = (plane) => ({ x: Number(plane.dataset.x), y: Number(plane.dataset.y), s: Number(plane.dataset.s) });
const show = (plane, { x, y, s }) => {
  const dx = canvas.clientWidth / 2 - x * s;
  const dy = canvas.clientHeight / 2 - y * s;
  const grid = GRID * s * Math.pow(2, Math.max(0, Math.ceil(Math.log2(11 / (GRID * s)))));
  const scale = String(Math.pow(2, Math.round(Math.log2(s) * 8) / 8));
  Object.assign(plane.dataset, { x: String(x), y: String(y), s: String(s) });
  plane.style.transform = `translate(${dx}px, ${dy}px) scale(${s})`;
  if (plane.style.getPropertyValue("--s") !== scale) plane.style.setProperty("--s", scale);
  plane.classList.toggle("far", s < FAR + 0.05);
  canvas.style.backgroundSize = `${grid}px ${grid}px`;
  canvas.style.backgroundPosition = `${dx}px ${dy}px`;
};
const frame = (plane) => {
  const boxes = [...plane.querySelectorAll(".node:not(.ghost)")].map(box);
  const focus = box(plane.querySelector("[data-focus]"));
  const left = Math.min(...boxes.map((b) => b.x));
  const right = Math.max(...boxes.map((b) => b.x + b.w));
  const top = Math.min(...boxes.map((b) => b.y));
  const bottom = Math.max(...boxes.map((b) => b.y + b.h));
  const s = clamp(
    FAR,
    1,
    Math.min((canvas.clientWidth - 2 * PAD) / (right - left), (canvas.clientHeight - 2 * PAD) / (bottom - top)),
  );
  const reach = { x: (canvas.clientWidth / 2 - PAD) / s, y: (canvas.clientHeight / 2 - PAD) / s };
  return {
    x: clamp(focus.x + focus.w - reach.x, focus.x + reach.x, (left + right) / 2),
    y: clamp(focus.y + focus.h - reach.y, focus.y + reach.y, (top + bottom) / 2),
    s,
  };
};
const fly = (plane, from, to) => {
  const low = Math.min(from.s, to.s);
  const apart = Math.max(
    (Math.abs(to.x - from.x) * low) / canvas.clientWidth,
    (Math.abs(to.y - from.y) * low) / canvas.clientHeight,
  );
  const rise = Math.max(0, apart - 0.5) / low;
  const duration = span(Math.min(2400, MOVE + 350 * apart));
  const start = performance.now();
  canvas.dataset.flight = String(start);
  const step = (now) => {
    const t = duration === 0 ? 1 : Math.min(1, (now - start) / duration);
    const eased = smooth(t);
    show(plane, {
      x: from.x + (to.x - from.x) * eased,
      y: from.y + (to.y - from.y) * eased,
      s: 1 / ((1 - eased) / from.s + eased / to.s + rise * Math.sin(Math.PI * t)),
    });
    if (t < 1 && canvas.dataset.flight === String(start)) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
};
const swap = (next, selector) => {
  const now = document.querySelector(selector);
  const then = next.querySelector(selector);
  if (now !== null && then !== null) now.replaceWith(document.adoptNode(then));
};

const go = (url, push) =>
  fetch(url)
    .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
    .then((text) => {
      const next = new DOMParser().parseFromString(text, "text/html");
      const plane = document.querySelector(".plane");
      const fresh = next.querySelector(".plane");
      if (plane === null || fresh === null) return location.assign(url);
      document
        .getAnimations()
        .filter((animation) => Number.isFinite(animation.effect.getComputedTiming().endTime))
        .forEach((animation) => animation.finish());
      plane.querySelectorAll(".ghost").forEach((ghost) => ghost.remove());
      const was = new Map([...plane.querySelectorAll(".node, .spot")].map((node) => [node.dataset.key, { node, from: box(node) }]));
      const drawn = new Set([...plane.querySelectorAll(".line")].map((line) => `${line.dataset.a} ${line.dataset.b}`));
      const sized = plane.style.width === fresh.style.width && plane.style.height === fresh.style.height;
      const before = camera(plane);
      const playing = button() !== null && button().dataset.on === "1";
      ["header .tabs", "header .named-views", ".tiles", ".trail", ".inspector", "main > .strip"].forEach((selector) => swap(next, selector));
      if (playing && button() !== null) {
        button().dataset.on = "1";
        button().textContent = "❚❚ pause";
      }
      document.body.className = next.body.className;
      document.title = next.title;
      document.body.dataset.last = next.body.dataset.last;
      plane.style.width = fresh.style.width;
      plane.style.height = fresh.style.height;
      plane.replaceChildren(...[...fresh.childNodes].map((child) => document.adoptNode(child)));
      plane.dataset.spread = "";
      if (push) history.pushState(null, "", url);
      else history.replaceState(null, "", url);
      const target = home(plane);
      plane.querySelectorAll(".node, .spot").forEach((node) => {
        const old = was.get(node.dataset.key);
        if (old === undefined) appear(node, MOVE * 0.45);
        else {
          was.delete(node.dataset.key);
          const now = box(node);
          if (now.x !== old.from.x || now.y !== old.from.y || now.w !== old.from.w || now.h !== old.from.h) travel(node, old.from);
        }
      });
      was.forEach(({ node, from }) => vanish(plane, node, from));
      const fresher = [...plane.querySelectorAll(".line")].filter((line) => !drawn.has(`${line.dataset.a} ${line.dataset.b}`));
      const reveal = { duration: span(500), delay: span(MOVE * 0.5), fill: "backwards" };
      if (fresher.length > 120) plane.querySelector(".lines").animate([{ opacity: 0 }, { opacity: 1 }], reveal);
      else fresher.forEach((line) => line.animate([{ opacity: 0 }, { opacity: 1 }], reveal));
      if (sized) fly(plane, before, target);
      else show(plane, target);
      follow(plane, performance.now() + span(MOVE + 900) + 50);
      if (range() !== null) scrubbing(plane);
    })
    .catch(() => location.assign(url));

const mode = () => (document.body.classList.contains("log") ? "log" : "claim");
const plain = (event) => event.button === 0 && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;
const whole = (plane) => {
  const boxes = [...plane.querySelectorAll(".spot")].map(box);
  const left = Math.min(...boxes.map((b) => b.x));
  const right = Math.max(...boxes.map((b) => b.x + b.w));
  const top = Math.min(...boxes.map((b) => b.y));
  const bottom = Math.max(...boxes.map((b) => b.y + b.h));
  return boxes.length === 0
    ? { x: plane.offsetWidth / 2, y: plane.offsetHeight / 2, s: 1 }
    : {
        x: (left + right) / 2,
        y: (top + bottom) / 2,
        s: Math.min(1, (canvas.clientWidth - 2 * PAD) / (right - left), (canvas.clientHeight - 2 * PAD) / (bottom - top)),
      };
};
const home = (plane) => (mode() === "log" ? whole(plane) : frame(plane));

const range = () => document.querySelector(".scrub input");
const button = () => document.querySelector(".scrub .play");
const address = (at) => {
  const url = new URL(location.href);
  url.searchParams.set("at", at);
  return url.pathname + url.search;
};
const pick = () => {
  const plane = document.querySelector(".plane");
  const set = plane.dataset.pick === undefined ? "" : plane.dataset.pick;
  plane.classList.toggle("picking", set !== "");
  plane.querySelectorAll(".spot").forEach((spot) => {
    spot.classList.toggle("picked", set !== "" && spot.dataset.sets.split(" ").includes(set));
  });
  const lit = new Set([...plane.querySelectorAll(".spot.picked")].map((spot) => spot.dataset.key));
  const lines = [...plane.querySelectorAll(".line")].map((line) => {
    const ends = [lit.has(line.dataset.a), lit.has(line.dataset.b)];
    const refuting = line.classList.contains("contradiction") && (ends[0] || ends[1]);
    line.classList.toggle("lit", (ends[0] && ends[1]) || refuting);
    return line;
  });
  const near = new Set(lines.filter((line) => line.classList.contains("lit")).flatMap((line) => [line.dataset.a, line.dataset.b]));
  plane.querySelectorAll(".spot").forEach((spot) => spot.classList.toggle("near", near.has(spot.dataset.key) && !lit.has(spot.dataset.key)));
  document.querySelectorAll(".tile").forEach((tile) => tile.classList.toggle("picked", tile.classList.contains(set)));
};
const spread = (plane) => {
  const bundle = plane.querySelector(`.bundle[data-key="${CSS.escape(String(plane.dataset.spread))}"]`);
  const keys = new Set(bundle === null ? [] : [bundle.dataset.key, ...bundle.dataset.members.split(" ")]);
  plane.querySelectorAll(".bundle, .bundled, .tie").forEach((node) => {
    node.classList.toggle("spread", keys.has(node.dataset.key) || keys.has(node.dataset.bundle));
  });
  return keys;
};
const stop = () => {
  const play = button();
  if (play !== null) {
    play.dataset.on = "";
    play.textContent = "▶ play";
  }
};
const advance = () => {
  const plane = document.querySelector(".plane");
  const slider = range();
  const play = button();
  if (slider !== null && play.dataset.on === "1" && slider.value === plane.dataset.drawn) {
    if (Number(slider.value) < Number(slider.max)) {
      const stride = Math.max(1, Math.round((Number(slider.max) - Number(slider.min)) / (mode() === "log" ? 240 : 60)));
      slider.value = String(Math.min(Number(slider.max), Number(slider.value) + stride));
      sync();
    } else stop();
  }
};
const sync = () => {
  const plane = document.querySelector(".plane");
  const slider = range();
  const at = slider === null ? plane.dataset.drawn : slider.value;
  const idle = plane.dataset.drawing === plane.dataset.drawn && at !== plane.dataset.drawn;
  if (mode() === "claim" && idle) {
    plane.dataset.drawing = at;
    go(address(at), false).then(() => setTimeout(advance, span(MOVE)));
  }
  if (mode() === "log" && idle) {
    plane.dataset.drawing = at;
    fetch(address(at))
      .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
      .then((text) => {
        const next = new DOMParser().parseFromString(text, "text/html");
        const keyed = new Map([...plane.querySelectorAll("[data-key]")].map((node) => [node.dataset.key, node]));
        next.querySelectorAll(".plane [data-key]").forEach((fresh) => {
          const old = keyed.get(fresh.dataset.key);
          if (old !== undefined) {
            old.setAttribute("class", fresh.getAttribute("class"));
            if (fresh.dataset.sets !== undefined) old.dataset.sets = fresh.dataset.sets;
            if (fresh.classList.contains("bundle")) old.replaceChildren(...[...fresh.childNodes].map((child) => document.adoptNode(child)));
          }
        });
        spread(plane);
        ["header .named-views", ".tiles", ".inspector", ".scrub .at"].forEach((selector) => swap(next, selector));
        pick();
        document.title = next.title;
        history.replaceState(null, "", address(at));
        plane.dataset.drawn = at;
        setTimeout(advance, span(150));
        sync();
      })
      .catch(() => location.assign(address(at)));
  }
};
const start = () => {
  const slider = range();
  if (slider.value === slider.max) slider.value = slider.min;
  button().dataset.on = "1";
  button().textContent = "❚❚ pause";
  sync();
  advance();
};
const step = (by) => {
  const slider = range();
  stop();
  slider.value = String(clamp(Number(slider.min), Number(slider.max), Number(slider.value) + by));
  sync();
};
const scrubbing = (plane) => {
  const slider = range();
  Object.assign(plane.dataset, { drawn: slider.value, drawing: slider.value });
  button().addEventListener("click", () => (button().dataset.on === "1" ? stop() : start()));
  slider.addEventListener("input", () => {
    stop();
    sync();
  });
  document.querySelectorAll(".scrub [data-step]").forEach((stepper) =>
    stepper.addEventListener("click", () => step(Number(stepper.dataset.step))),
  );
  pick();
};

const light = (key) => {
  const plane = document.querySelector(".plane");
  if (plane !== null) {
    const wires = plane.querySelector(".lines");
    plane.querySelectorAll(".beacon").forEach((node) => node.classList.remove("beacon"));
    plane.querySelectorAll(`[data-key="${CSS.escape(key)}"]`).forEach((node) => node.classList.add("beacon"));
    if (wires !== null) {
      wires.classList.toggle("hovering", key !== "");
      wires.querySelectorAll(".line").forEach((line) => line.classList.toggle("lit", line.dataset.a === key || line.dataset.b === key));
    }
  }
};
document.addEventListener("click", (event) => {
  document.querySelectorAll("details.named-views[open]").forEach((menu) => {
    if (!menu.contains(event.target)) menu.open = false;
  });
});

document.querySelectorAll("section.levels input[name=level]").forEach((box) => {
  box.addEventListener("change", () => box.form.requestSubmit());
});

const search = document.querySelector(".search input[name=q]");
const found = document.createElement("div");
found.className = "found";
search.after(found);
const hits = () => [...found.querySelectorAll(".hit")];
const choose = (index) => hits().forEach((hit, at) => hit.classList.toggle("on", at === index));
const open = (href) => {
  found.replaceChildren();
  search.blur();
  if (canvas === null) location.assign(href);
  else go(href, true);
};
const suggest = () => {
  const text = search.value.trim();
  const named = document.querySelector(".search input[name=view]").value;
  if (text === "") found.replaceChildren();
  else
    fetch(`/?q=${encodeURIComponent(text)}&view=${encodeURIComponent(named)}`)
      .then((response) => (response.ok ? response.text() : Promise.reject(new Error(String(response.status)))))
      .then((html) => {
        const next = new DOMParser().parseFromString(html, "text/html");
        const cards = [...next.querySelectorAll(".listing .items a.item")];
        const heading = next.querySelector(".listing h1");
        const all = document.createElement("div");
        all.className = "all";
        all.textContent = `${heading === null ? "" : heading.textContent} · Enter opens the first, and the search lists them all`;
        if (search.value.trim() === text)
          found.replaceChildren(
            ...cards.slice(0, 8).map((card) => {
              const hit = document.createElement("a");
              hit.className = card.className.replace("item", "hit");
              hit.href = card.getAttribute("href");
              hit.innerHTML = card.innerHTML;
              return hit;
            }),
            all,
          );
        choose(0);
      })
      .catch((error) => found.replaceChildren(Object.assign(document.createElement("div"), { className: "all", textContent: error.message })));
};
search.addEventListener("input", () => {
  clearTimeout(Number(search.dataset.timer));
  search.dataset.timer = String(setTimeout(suggest, 140));
});
search.addEventListener("keydown", (event) => {
  const list = hits();
  const at = list.findIndex((hit) => hit.classList.contains("on"));
  const by = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  if (by !== undefined && list.length > 0) {
    event.preventDefault();
    choose(clamp(0, list.length - 1, at + by));
  } else if (event.key === "Enter" && at >= 0 && list.length > 0) {
    event.preventDefault();
    open(list[at].getAttribute("href"));
  } else if (event.key === "Escape") {
    found.replaceChildren();
    search.blur();
  }
});
search.addEventListener("blur", () => setTimeout(() => found.replaceChildren(), 200));
found.addEventListener("pointerdown", (event) => {
  const hit = event.target.closest(".hit");
  if (hit !== null && plain(event)) {
    event.preventDefault();
    open(hit.getAttribute("href"));
  }
});
document.addEventListener("keydown", (event) => {
  if (event.key === "/" && event.target === document.body) {
    event.preventDefault();
    search.focus();
    search.select();
  }
});

document.addEventListener("pointerover", (event) => {
  const row = event.target.closest(".inspector [data-key]");
  if (row !== null) light(row.dataset.key);
});
document.addEventListener("pointerout", (event) => {
  const row = event.target.closest(".inspector [data-key]");
  if (row !== null) light("");
});

new EventSource("/events").addEventListener("message", (event) => {
  if (event.data !== document.body.dataset.last) {
    document.body.dataset.last = event.data;
    const slider = range();
    const following = slider === null || slider.value === slider.max;
    if (canvas === null) location.reload();
    else if (following) go(location.pathname + location.search, false);
  }
});

if (canvas === null) {
  document.addEventListener("click", (event) => {
    const link = event.target.closest("a[data-claim]");
    if (link !== null) link.style.viewTransitionName = "focus";
  });
  const items = document.querySelector(".items");
  const order = document.querySelector(".order");
  if (items !== null && order !== null) {
    order.addEventListener("click", () => {
      items.classList.toggle("newest");
      order.textContent = items.classList.contains("newest") ? "newest first" : "oldest first";
    });
    document.addEventListener("keydown", (event) => {
      const by = { ArrowDown: 1, ArrowUp: -1, j: 1, k: -1 }[event.key];
      const rows = [...items.querySelectorAll(".item")];
      const shown = items.classList.contains("newest") ? rows.toReversed() : rows;
      const at = shown.findIndex((row) => row.classList.contains("on"));
      if (event.target === document.body && by !== undefined && shown.length > 0) {
        event.preventDefault();
        const next = shown[clamp(0, shown.length - 1, at + by)];
        shown.forEach((row) => row.classList.toggle("on", row === next));
        next.scrollIntoView({ block: "nearest" });
      } else if (event.target === document.body && event.key === "Enter" && at >= 0) {
        location.assign(shown[at].getAttribute("href"));
      }
    });
  }
} else {
  const plane = canvas.querySelector(".plane");
  const peek = document.createElement("div");
  peek.className = "peek";
  peek.hidden = true;
  canvas.append(peek);
  show(plane, home(plane));
  plane.dataset.pick = "";
  if (range() !== null) scrubbing(plane);
  if (mode() === "claim") {
    plane.querySelectorAll(".node:not([data-focus])").forEach((node) => appear(node, 150));
    const lines = plane.querySelector(".lines");
    if (lines !== null) lines.animate([{ opacity: 0 }, { opacity: 1 }], { duration: span(500), delay: span(300), fill: "backwards" });
    follow(plane, performance.now() + span(900) + 50);
  }
  document.addEventListener("click", (event) => {
    const tile = event.target.closest(".tile");
    const link = event.target.closest("a[href^='/claim/'], a[href^='/log']");
    const url = link === null ? undefined : new URL(link.href);
    const scrubbed = url !== undefined && mode() === "log" && url.pathname === "/log" && url.searchParams.has("at");
    if (plain(event) && tile !== null && mode() === "log") {
      event.preventDefault();
      const set = tile.classList[1];
      plane.dataset.pick = plane.dataset.pick === set ? "" : set;
      pick();
    } else if (plain(event) && scrubbed) {
      event.preventDefault();
      stop();
      range().value = url.searchParams.get("at");
      sync();
    } else if (plain(event) && link !== null) {
      event.preventDefault();
      const slider = range();
      const behind = slider !== null && slider.value !== slider.max && !url.searchParams.has("at");
      if (behind) url.searchParams.set("at", slider.value);
      stop();
      go(url.pathname + url.search, true);
    }
  });
  document.addEventListener("keydown", (event) => {
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (range() !== null && event.target === document.body && by !== undefined) step(by);
  });
  window.addEventListener("popstate", () => {
    stop();
    go(location.pathname + location.search, false);
  });
  document.addEventListener("keydown", (event) => {
    const by = { j: 1, k: -1 }[event.key];
    const rows = [...document.querySelectorAll(".inspector .row, .inspector .tree .twig[data-key]")].filter(
      (row) => row.offsetParent !== null,
    );
    const at = rows.findIndex((row) => row.classList.contains("on"));
    if (event.target === document.body && by !== undefined && rows.length > 0) {
      const next = rows[clamp(0, rows.length - 1, at + by)];
      rows.forEach((row) => row.classList.toggle("on", row === next));
      next.scrollIntoView({ block: "nearest" });
      light(next.dataset.key);
    } else if (event.target === document.body && event.key === "Enter" && at >= 0) {
      stop();
      go(rows[at].getAttribute("href"), true);
    }
  });
  canvas.addEventListener("pointerdown", (down) => {
    if (down.target.closest("a") !== null) return;
    canvas.dataset.flight = "";
    const start = camera(plane);
    const move = (event) =>
      show(plane, {
        x: start.x - (event.clientX - down.clientX) / start.s,
        y: start.y - (event.clientY - down.clientY) / start.s,
        s: start.s,
      });
    canvas.setPointerCapture(down.pointerId);
    canvas.addEventListener("pointermove", move);
    canvas.addEventListener("lostpointercapture", () => canvas.removeEventListener("pointermove", move), { once: true });
  });
  canvas.addEventListener(
    "wheel",
    (event) => {
      event.preventDefault();
      canvas.dataset.flight = "";
      const now = camera(plane);
      const unit = [1, 16, canvas.clientHeight][event.deltaMode];
      const bounds = canvas.getBoundingClientRect();
      const px = event.clientX - bounds.left - canvas.clientWidth / 2;
      const py = event.clientY - bounds.top - canvas.clientHeight / 2;
      const s = event.ctrlKey
        ? clamp(Math.min(FAR / 2, whole(plane).s * 0.8), NEAR, now.s * Math.exp(-clamp(-25, 25, event.deltaY * unit) * 0.01))
        : now.s;
      show(
        plane,
        event.ctrlKey
          ? { x: now.x + px / now.s - px / s, y: now.y + py / now.s - py / s, s }
          : { x: now.x + (event.deltaX * unit) / s, y: now.y + (event.deltaY * unit) / s, s },
      );
    },
    { passive: false },
  );
  canvas.addEventListener("dblclick", (event) => {
    if (event.target.closest("a") === null) fly(plane, camera(plane), home(plane));
  });
  window.addEventListener("resize", () => show(plane, camera(plane)));
  canvas.addEventListener("pointerover", (event) => {
    const node = event.target.closest(".node[data-key], .spot[data-key]");
    const wires = canvas.querySelector(".lines");
    const said = event.target.closest(".spot[data-peek]");
    peek.hidden = said === null;
    if (said !== null) {
      const at = said.getBoundingClientRect();
      const room = canvas.getBoundingClientRect();
      peek.textContent = said.dataset.peek;
      peek.style.left = `${clamp(0, room.width - 320, at.left - room.left)}px`;
      peek.style.top = `${at.bottom - room.top + 6}px`;
    }
    clearTimeout(Number(plane.dataset.closing));
    if (node !== null && node.classList.contains("bundle")) plane.dataset.spread = node.dataset.key;
    const keys = spread(plane);
    if (keys.size > 0 && (node === null || !keys.has(node.dataset.key))) {
      plane.dataset.closing = String(
        setTimeout(() => {
          plane.dataset.spread = "";
          spread(plane);
        }, 900),
      );
    }
    if (node !== null && wires !== null) {
      const lit = node.classList.contains("bundle") ? keys : new Set([node.dataset.key]);
      wires.classList.add("hovering");
      wires.querySelectorAll(".line").forEach((line) => {
        line.classList.toggle("lit", lit.has(line.dataset.a) || lit.has(line.dataset.b));
      });
    }
  });
  canvas.addEventListener("pointerout", (event) => {
    const wires = canvas.querySelector(".lines");
    if (event.target.closest(".spot") !== null) peek.hidden = true;
    if (event.target.closest(".node, .spot") !== null && wires !== null) wires.classList.remove("hovering");
  });
}
"#;

const CSS: &str = r#"
:root {
  --paper: #F3F2EE; --ink: #16181D; --surface: #FFFFFF; --muted: #5E626B;
  --hair: rgba(22, 24, 29, .13); --faint: rgba(22, 24, 29, .30); --dot: rgba(22, 24, 29, .11);
  --lift: rgba(22, 24, 29, .08);
  --good: #0aac23; --warning: #fbb315; --critical: #dc3c3d; --you: #2f7de1;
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
::view-transition-group(*) { animation-duration: .45s; }
* { box-sizing: border-box; }
body { margin: 0; background: var(--paper); color: var(--ink); font: 13px/1.45 var(--sans); }
a { color: inherit; text-decoration: none; }
i { font-style: normal; }
code, .px, .term, .id { font-family: var(--mono); }
.accepted { --tone: var(--good); }
.contested { --tone: var(--warning); }
.contradiction { --tone: var(--critical); }
.lost, .broken { --tone: var(--critical); }
.gained, .mended { --tone: var(--good); }
.m-lost, .m-broken { --mark: var(--critical); }
.m-gained, .m-mended { --mark: var(--good); }
header { display: flex; gap: 16px; align-items: center; padding: 10px 22px; border-bottom: 1px solid var(--hair);
  position: sticky; top: 0; z-index: 3; background: var(--paper); }
.brand { display: flex; gap: 8px; align-items: center; font: 700 18px var(--serif); }
.mark svg { width: 20px; height: 20px; display: block; }
.mark.dark { display: none; }
@media (prefers-color-scheme: dark) { .mark.light { display: none; } .mark.dark { display: block; } }
.store { flex: 0 1 auto; min-width: 0; max-width: 26ch; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
  direction: rtl; color: var(--muted); font: 11px var(--mono); }
.tabs { display: flex; gap: 2px; flex: none; padding: 2px; border-radius: 9px; background: var(--surface); border: 1px solid var(--hair); }
.tabs a { padding: 2px 10px; border-radius: 7px; color: var(--muted); font-size: 12px; white-space: nowrap; }
.tabs a:hover { color: var(--ink); }
.tabs a.on { background: var(--ink); color: var(--paper); }
.named-views { position: relative; flex: none; }
.named-views summary { display: flex; gap: 6px; align-items: center; padding: 3px 10px; border-radius: 8px; border: 1px solid var(--hair);
  background: var(--surface); cursor: pointer; list-style: none; font-size: 12px; }
.named-views summary::-webkit-details-marker { display: none; }
.named-views summary::after { content: "▾"; color: var(--muted); font-size: 10px; }
.named-views summary span { color: var(--muted); }
.named-views summary:hover, .named-views[open] summary { border-color: var(--ink); }
.named-views nav { position: absolute; top: calc(100% + 6px); left: 0; z-index: 10; display: grid; min-width: 180px; padding: 5px;
  border-radius: 10px; background: var(--surface); border: 1px solid var(--hair); box-shadow: 0 12px 30px var(--lift); }
.named-views nav a { padding: 4px 10px; border-radius: 6px; color: var(--ink); font-size: 12.5px; }
.named-views nav a:hover { background: var(--paper); }
.named-views nav a.on { background: var(--ink); color: var(--paper); }
.changed { margin-left: 4px; padding: 1px 9px; border-radius: 999px; font-size: 11px; color: var(--ink);
  background: color-mix(in srgb, var(--ink) 8%, transparent); border: 1px solid var(--ink); }
.search { position: relative; margin-left: auto; flex: 0 1 440px; }
.found { position: absolute; top: calc(100% + 6px); left: 0; right: 0; z-index: 10; display: grid; gap: 2px; padding: 5px;
  border-radius: 10px; background: var(--surface); border: 1px solid var(--hair); box-shadow: 0 14px 34px var(--lift); }
.found:empty { display: none; }
.found .hit { display: grid; gap: 2px; padding: 6px 9px; border-radius: 7px; border-left: 3px solid var(--tone, var(--hair)); }
.found .hit.on, .found .hit:hover { background: var(--paper); }
.found .hit .text { font: 13px/1.3 var(--serif); -webkit-line-clamp: 1; }
.found .all { padding: 4px 9px 2px; color: var(--muted); font-size: 11px; }
.search input { width: 100%; padding: 6px 11px; border-radius: 8px; border: 1px solid var(--hair);
  background: var(--surface); color: var(--ink); font: 12px var(--sans); }
.tiles { flex: none; display: flex; gap: 8px; padding: 10px 22px; overflow-x: auto; border-bottom: 1px solid var(--hair); }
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
body.list main { max-width: 1240px; margin: 0 auto; padding-top: 12px; }
body.list .trustbox { margin: 0 0 6px; }
.listing h1 { font: 600 17px var(--sans); margin: 10px 0 2px; }
.above { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; }
.order { padding: 2px 10px; border-radius: 999px; border: 1px solid var(--hair); background: var(--surface); color: var(--muted);
  font: 11.5px var(--sans); cursor: pointer; }
.order:hover { border-color: var(--ink); color: var(--ink); }
.filters { display: flex; flex-wrap: wrap; gap: 6px; margin: 8px 0 4px; }
.chip { display: inline-flex; gap: 5px; align-items: center; padding: 3px 10px; border-radius: 999px; border: 1px solid var(--hair);
  background: var(--surface); color: var(--muted); font-size: 12px; }
.chip i { color: var(--tone, var(--muted)); }
.chip b { color: var(--ink); font-weight: 600; font-variant-numeric: tabular-nums; }
.chip.zero { opacity: .5; }
.chip:hover { border-color: var(--ink); color: var(--ink); }
.chip.on { background: var(--ink); border-color: var(--ink); color: var(--paper); }
.chip.on b, .chip.on i { color: var(--paper); }
.items { display: flex; flex-direction: column; margin-top: 10px; border-top: 1px solid var(--hair); }
.items.newest { flex-direction: column-reverse; }
.item { display: grid; grid-template-columns: minmax(180px, 250px) minmax(0, 1fr); gap: 14px; align-items: baseline;
  padding: 8px 12px; border-bottom: 1px solid var(--hair); border-left: 3px solid var(--tone, transparent); }
.item:hover, .item.on { background: var(--surface); }
.item.on { outline: 1px solid var(--ink); outline-offset: -1px; }
.item .text { font: 14.5px/1.4 var(--serif); -webkit-line-clamp: 1; }
.hint { margin: 10px 0 0; color: var(--muted); font-size: 11px; }
.query { margin: 0 0 6px; color: var(--muted); font-size: 12px; }
.query summary { cursor: pointer; }
.query code { display: block; margin-top: 3px; font-size: 11px; }
.mine { --tone: var(--you); }
.pending { --tone: var(--muted); border-style: dashed; }
.plane .dot { position: absolute; width: 7px; height: 7px; margin: -3.5px 0 0 -3.5px; border-radius: 50%; background: var(--faint); opacity: .5; }
.plane .dot:hover { opacity: 1; background: var(--ink); }
.rejected, .waiting, .none, .ready, .leased { --tone: var(--muted); }
.tree, .tree ul { list-style: none; margin: 0; padding: 0; }
.tree ul { margin-left: 9px; padding-left: 12px; border-left: 1px solid var(--hair); }
.tree li { margin: 3px 0; }
.tree summary { list-style: none; cursor: pointer; display: block; }
.tree summary::-webkit-details-marker { display: none; }
.tree summary::before { content: "▸"; display: inline-block; width: 12px; margin-left: -12px; color: var(--muted); font-size: 10px; }
.tree details[open] > summary::before { content: "▾"; }
.twig { display: inline; line-height: 1.5; }
.twig .badge { margin-right: 6px; }
.twig .px { margin-right: 6px; }
.twig .said { font: 13.5px/1.4 var(--serif); }
.twig.given .said { color: var(--muted); font: italic 12.5px var(--sans); }
.twig:hover .said { text-decoration: underline; }
.tree .folded { color: var(--muted); font-size: 12px; }
.tree .clash { color: var(--muted); font-size: 12px; }
.tree .clash .twig { display: block; margin-top: 2px; }
.twig.on { outline: 2px solid var(--ink); outline-offset: 2px; border-radius: 4px; }
.inspector details.drawer > summary { margin: 18px 0 6px; color: var(--muted); font: 600 10.5px var(--sans);
  letter-spacing: .06em; text-transform: uppercase; cursor: pointer; }
.inspector details.drawer > summary:hover { color: var(--ink); }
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
.failed { padding: 40px; }
.failed pre { white-space: pre-wrap; font: 13px var(--mono); }
body.claim, body.log { height: 100vh; overflow: hidden; display: flex; flex-direction: column; }
body:not(.log) .tiles { display: none; }
body.claim main, body.log main { flex: 1 1 auto; min-height: 0; padding: 0; display: grid;
  grid-template-columns: minmax(0, 1fr) 370px; grid-template-rows: auto minmax(0, 1fr) auto; }
body.claim .canvas, body.log .canvas { grid-column: 1; grid-row: 2; }
body.claim main { grid-template-columns: minmax(0, 1fr) minmax(400px, 36%); }
body.claim .inspector, body.log .inspector { grid-column: 2; grid-row: 2 / 4; }
.scrub { grid-column: 1; grid-row: 3; display: flex; align-items: center; gap: 8px; padding: 7px 22px; border-top: 1px solid var(--hair); }
.scrub input { flex: 1 1 auto; min-width: 0; accent-color: var(--ink); }
.scrub button { padding: 2px 10px; border-radius: 999px; border: 1px solid var(--hair); background: var(--surface); color: var(--ink);
  font: 11.5px var(--sans); cursor: pointer; }
.scrub button:hover { border-color: var(--ink); }
.scrub .play { min-width: 76px; }
.scrub .at { min-width: 92px; text-align: right; color: var(--muted); font: 11px var(--mono); }
.spot { position: absolute; display: flex; align-items: center; justify-content: center; gap: 3px; white-space: nowrap;
  border-radius: 6px; border: 1px solid color-mix(in srgb, var(--tone, var(--faint)) 70%, transparent);
  background: color-mix(in srgb, var(--tone, var(--faint)) 18%, var(--surface)); color: var(--ink); font: 600 11px var(--mono);
  transition: opacity .4s, background-color .4s, border-color .4s, box-shadow .4s, color .35s; }
.spot:hover { z-index: 3; border-color: var(--ink); }
.peek { position: absolute; z-index: 6; max-width: 320px; padding: 7px 10px; border-radius: 8px; pointer-events: none;
  background: var(--surface); border: 1px solid var(--hair); box-shadow: 0 6px 18px var(--lift); font: 13px/1.4 var(--serif); }
.peek[hidden] { display: none; }
.spot.rule { border-radius: 999px; border-width: 1.5px; font-size: 10px; color: var(--muted); }
.spot.rule.not { border-radius: 4px; }
.spot.revised { opacity: .45; border-style: dashed; }
.spot.bundle { gap: 2px; cursor: default; }
.spot.bundle b { font-weight: 700; color: var(--muted); }
.spot.bundle b.accepted { color: var(--good); }
.spot.bundle b.contested { color: var(--warning); }
.spot.bundle b.contradiction { color: var(--critical); }
.spot.bundle b.unborn { opacity: .3; }
.plane.far .spot.bundle b { color: transparent; }
.spot.bundle.spread { opacity: .35; }
.spot.bundled:not(.spread), .line.bundled:not(.spread), .line.tie.spread { visibility: hidden; }
.spot.unborn, .line.unborn { opacity: 0; pointer-events: none; }
.spot.now { z-index: 2; box-shadow: 0 0 0 4px var(--paper), 0 0 0 7px var(--ink); }
.spot.now::after { content: ""; position: absolute; inset: -22px -16px; border: 3px solid var(--ink); border-radius: 999px;
  animation: ring 1.4s cubic-bezier(.2, .6, .3, 1) infinite; pointer-events: none; }
@keyframes ring { from { opacity: .9; transform: scale(.7); } to { opacity: 0; transform: scale(1.6); } }
@media (prefers-reduced-motion: reduce) { .spot.now::after { animation: none; opacity: .6; } }
.plane.far.dense .spot { transform: scale(calc(0.45 / var(--s))); color: transparent; }
.plane.far:not(.dense) .spot { transform: scale(calc(0.8 / var(--s))); }
.plane.picking .spot:not(.picked) { opacity: .12; }
.plane.picking .spot.unborn { opacity: 0; }
.plane.picking .lines .line:not(.lit) { stroke-opacity: .03; marker-end: none; }
.plane.picking .spot.near { opacity: .85; z-index: 1; }
.plane.picking .lines .line.lit { stroke-opacity: 1; }
.plane.picking .spot.picked { z-index: 2; box-shadow: 0 0 0 3px var(--paper), 0 0 0 5px var(--tone, var(--ink)); }
.plane.far.picking .spot.picked { transform: scale(calc(0.7 / var(--s))); }
body.log .tile { cursor: pointer; }
.tile.picked { outline: 2px solid var(--ink); outline-offset: 2px; }
.plane.far .line { vector-effect: non-scaling-stroke; stroke-width: .8; }
.plane.far .line.accepted, .plane.far .line.contested { stroke-width: 1; stroke-opacity: .75; }
.plane.far .line.contradiction { stroke-width: 1.6; }
body.log .plane.far.dense .lines .line:not(.lit) { opacity: 0; }
.spot.m-lost, .spot.m-broken, .spot.m-gained, .spot.m-mended { outline: 3px solid var(--mark); outline-offset: 4px; }
body.log .line { transition: stroke .4s; }
body.log .line.accepted { marker-end: url(#m-accepted); }
body.log .line.contested { marker-end: url(#m-contested); }
body.log .line.contradiction { marker-end: url(#m-contradiction); }
body.log .line.open { marker-end: url(#m-open); }
body.log .line.tie { marker-end: none; }
.told { display: flex; gap: 8px; align-items: baseline; margin: 6px 0; font: 15px/1.45 var(--serif); }
.told i { flex: none; display: grid; place-items: center; width: 20px; height: 20px; border-radius: 999px; font: 12px var(--sans);
  border: 1px solid var(--hair); }
.told.proved i { border-color: var(--good); color: var(--good); }
.told.rejected i { border-color: var(--ink); color: var(--ink); }
.told code, .act code { font-size: .85em; }
.by { margin: 4px 0; color: var(--muted); font-size: 11.5px; }
.tally { color: var(--muted); font-size: 11px; }
body.sources main { padding: 10px 22px 30px; }
.beside { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 26px; align-items: start; }
.document { position: sticky; top: 64px; max-height: calc(100vh - 90px); overflow: auto; padding: 16px 22px 22px;
  border-radius: 12px; background: var(--surface); border: 1px solid var(--hair); border-top: 4px solid var(--tone, var(--hair)); }
.document .head { gap: 6px; }
.document .map { margin-left: auto; color: var(--muted); font-size: 11px; }
.document .map:hover { color: var(--ink); }
.document .body { margin-top: 12px; white-space: pre-wrap; font: 15px/1.6 var(--serif); }
.propositions h2 { margin: 4px 0 2px; font: 600 17px var(--sans); }
.prop { margin-top: 10px; padding: 10px 13px; border-radius: 10px; background: var(--surface); border: 1px solid var(--hair);
  border-left: 3px solid var(--tone, var(--hair)); }
.prop .head { gap: 6px; }
.prop .px a:hover, .states a:hover, .whole a:hover, .nots a:hover { text-decoration: underline; }
.prop .text { margin: 6px 0; font: 14.5px/1.45 var(--serif); }
.states, .whole { display: flex; gap: 7px; align-items: baseline; margin: 4px 0 0; color: var(--muted); font-size: 11.5px; }
.states i, .whole i { flex: none; color: var(--tone, var(--muted)); font-weight: 700; }
.whole { margin-top: 10px; padding: 8px 12px; border-radius: 10px; border: 1px dashed var(--tone, var(--faint)); color: var(--ink); }
.nots { display: grid; gap: 3px; margin: 7px 0 0; padding: 0; list-style: none; font-size: 11.5px; }
.nots:empty { display: none; }
.nots li.open, .states.open, .whole.open { --tone: var(--faint); }
.nots li.open { color: var(--muted); }
.nots li { padding: 3px 8px; border-radius: 6px; border-left: 3px solid var(--tone, var(--faint));
  background: color-mix(in srgb, var(--tone, var(--faint)) 8%, transparent); }
.card .tally { margin-top: 2px; }
body.work main { padding: 0 22px 24px; }
body.work .trail { padding: 6px 0; margin-bottom: 4px; }
section.levels { max-width: 820px; }
section.levels .level { display: flex; gap: 8px; align-items: center; margin: 6px 0; font-size: 13px; }
section.levels .level input { accent-color: var(--ink); }
section.levels .level b { font-variant-numeric: tabular-nums; }
section.levels pre { padding: 8px 10px; border-radius: 8px; background: var(--surface); border: 1px solid var(--hair); white-space: pre-wrap; word-break: break-all; font-size: 12px; }
.trail .toggle { margin: 0 0 0 auto; font-family: var(--sans); }
.board { display: grid; grid-template-columns: repeat(5, minmax(230px, 1fr)); gap: 14px; overflow-x: auto; align-items: start; }
.lane { display: flex; flex-direction: column; min-height: 0; max-height: calc(100vh - 230px); padding: 10px 10px 4px;
  border-radius: 12px; background: color-mix(in srgb, var(--ink) 4%, var(--paper)); border: 1px solid var(--hair);
  border-top: 4px solid var(--faint); }
.lane h2[title] { cursor: help; }
.lane h2 { display: flex; justify-content: space-between; align-items: baseline; margin: 0 2px 8px; font: 600 13px var(--sans); }
.lane h2 b { font: 600 15px var(--sans); font-variant-numeric: tabular-nums; }
.lane > .note { margin: 4px 2px 8px; font-size: 11px; }
.jobs { display: grid; gap: 6px; overflow: auto; padding-bottom: 8px; }
.jobs:empty::before { content: "None at present."; padding: 2px 4px 6px; color: var(--muted); font-size: 11.5px; font-style: italic; }
.job { padding: 7px 9px; border-radius: 8px; background: var(--surface); border: 1px solid var(--hair); }
.job .head { justify-content: space-between; gap: 6px; }
.job .px:hover, .waits a:hover { text-decoration: underline; }
.job .text { margin: 4px 0 0; font: 12.5px/1.35 var(--serif); display: -webkit-box; -webkit-line-clamp: 3;
  -webkit-box-orient: vertical; overflow: hidden; }
.job .machines { display: flex; flex-wrap: wrap; gap: 3px; justify-content: flex-end; }
.machine { display: inline-flex; gap: 2px; align-items: center; padding: 0 5px; border-radius: 999px; font: 9.5px var(--mono);
  color: var(--muted); border: 1px solid var(--hair); }
.machine.accepted { color: var(--good); border-color: color-mix(in srgb, var(--good) 45%, transparent); }
.machine.rejected { color: var(--ink); border-color: var(--ink); }
.machine.leased { color: var(--ink); border-color: var(--ink); }
.machine.yours { background: var(--you); color: var(--surface); border-color: var(--you); }
.waits { margin: 4px 0 0; color: var(--muted); font: 10.5px var(--mono); }
.untrusted { padding: 6px 9px; border-radius: 7px; border-left: 3px solid var(--ink);
  background: color-mix(in srgb, var(--ink) 5%, transparent); color: var(--ink); }
.claims { display: flex; flex-wrap: wrap; gap: 4px 10px; margin: 2px 0 8px; font: 11.5px var(--mono); }
.claims a:hover { text-decoration: underline; }
.acts { display: grid; gap: 2px; }
.act { display: grid; grid-template-columns: 38px 16px minmax(0, 1fr); gap: 6px; align-items: baseline; padding: 3px 6px;
  border-radius: 6px; font-size: 11.5px; color: var(--muted); }
.act:hover { background: var(--paper); color: var(--ink); }
.act.current { background: var(--paper); color: var(--ink); outline: 1px solid var(--ink); }
.act .n { font: 10.5px var(--mono); text-align: right; }
.act .said { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.inspector .key { margin-top: 18px; padding: 10px 0 0; }
.inspector .key .how { margin-left: 0; }
.trail { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 4px; align-items: center; padding: 6px 22px;
  border-bottom: 1px solid var(--hair); color: var(--muted); font-size: 11px; }
.trail a { font-family: var(--mono); }
.trail a:hover { color: var(--ink); }
.trail b { font-family: var(--mono); color: var(--ink); }
.canvas { position: relative; overflow: hidden; cursor: grab; touch-action: none; user-select: none;
  background-color: var(--paper); background-image: radial-gradient(var(--dot) 1.1px, transparent 1.3px); background-size: 22px 22px; }
.canvas:active { cursor: grabbing; }
.plane { position: absolute; left: 0; top: 0; transform-origin: 0 0; will-change: transform; }
.lines { position: absolute; left: 0; top: 0; overflow: visible; pointer-events: none; }
.line { fill: none; stroke: var(--faint); stroke-width: 1.4; stroke-dasharray: 3 5; }
.line.accepted { stroke: var(--good); stroke-dasharray: none; stroke-width: 2; }
.line.contested { stroke: var(--warning); stroke-dasharray: none; stroke-width: 2; }
.line.contradiction { stroke: var(--critical); stroke-dasharray: none; stroke-width: 2.6; }
.line.version { stroke: var(--muted); stroke-dasharray: 1 6; stroke-linecap: round; stroke-width: 2; }
.lines.hovering .line:not(.lit) { stroke-opacity: .15; marker-end: none; }
.lines.hovering .line.lit { stroke-opacity: 1; stroke-width: 3; }
.tip { fill: var(--faint); }
.tip.accepted { fill: var(--good); } .tip.contested { fill: var(--warning); }
.tip.contradiction { fill: var(--critical); } .tip.version { fill: var(--muted); }
.node { position: absolute; display: flex; flex-direction: column; gap: 3px; overflow: hidden; background: var(--surface);
  border: 1px solid var(--hair); border-radius: 10px; box-shadow: 0 1px 3px var(--lift); transition: box-shadow .12s; }
.node:hover { box-shadow: 0 10px 26px var(--lift); z-index: 2; }
.node.ghost { z-index: 0; }
.node.card { padding: 7px 10px; border-left: 3px solid var(--tone, var(--hair)); }
.node.card.revised { opacity: .65; border-style: dashed; }
.node .head { flex-wrap: nowrap; gap: 6px; white-space: nowrap; }
.state { display: inline-flex; gap: 3px; color: var(--muted); font-size: 10.5px; }
.more-state { color: var(--muted); font-size: 11px; }
.caption { margin-left: auto; color: var(--muted); font-size: 9.5px; letter-spacing: .06em; text-transform: uppercase; }
.node.marked { outline: 2.5px solid var(--mark); outline-offset: 3px; overflow: visible; }
.node .change { position: absolute; top: -13px; right: 10px; padding: 0 7px; border-radius: 999px; font-size: 10px; color: var(--ink);
  white-space: nowrap; background: color-mix(in srgb, var(--mark) 22%, var(--surface)); border: 1px solid var(--mark); }
.node.focus { padding: 12px 14px; gap: 6px; border: 1.5px solid var(--ink); border-top: 5px solid var(--tone, var(--ink));
  box-shadow: 0 18px 44px var(--lift); view-transition-name: focus; cursor: default; z-index: 1; }
.node.focus .head { flex-wrap: wrap; }
.node.focus .text { font-size: 16px; -webkit-line-clamp: 3; }
.node.rule { flex-direction: row; align-items: center; justify-content: center; gap: 6px; padding: 0 12px; border-radius: 999px;
  border: 1.5px solid var(--tone, var(--faint)); font-size: 11px; }
.node.rule .glyph { color: var(--muted); font-size: 13px; }
.node.rule.not { border-radius: 5px; }
.node.rule.not .glyph { color: var(--ink); font-weight: 700; }
.strip { grid-column: 1; grid-row: 3; min-width: 0; }
body.claim .plane:not(.far) .spot { transform: scale(.5); opacity: .55; color: transparent; }
body.claim .plane:not(.far) .spot:hover { transform: none; opacity: 1; color: var(--ink); }
.folds { display: flex; flex-wrap: wrap; gap: 5px; margin-top: auto; }
.fold { padding: 0 8px; border-radius: 999px; border: 1px dashed var(--faint); color: var(--muted); font-size: 10.5px; }
.fold:hover { border-color: var(--ink); color: var(--ink); }
.inspector { overflow: auto; padding: 16px 18px 30px; background: var(--surface); border-left: 1px solid var(--hair);
  border-top: 4px solid var(--tone, var(--hair)); }
.inspector .statement { margin: 10px 0 14px; white-space: pre-wrap; font: 20px/1.45 var(--serif); }
.inspector .statement.shape { font-size: 17px; }
.inspector.doc { padding: 18px 24px 34px; }
.inspector .title { position: sticky; top: -18px; z-index: 2; display: flex; flex-wrap: wrap; gap: 6px; align-items: center;
  margin: -6px -24px 0; padding: 10px 24px; background: var(--surface); border-bottom: 1px solid var(--hair); }
.machines .none { text-align: left; }
.act.foreign { opacity: .55; }
.act.foreign i { text-decoration: line-through; }
.inspector .title .px { font-size: 13px; }
.reads { margin: 4px 0; color: var(--muted); font-size: 12px; }
.because { padding: 10px 14px; border-radius: 10px; background: color-mix(in srgb, var(--tone, var(--faint)) 7%, var(--surface));
  border: 1px solid color-mix(in srgb, var(--tone, var(--faint)) 35%, transparent); }
.inspector .because h3 { margin-top: 0; }
.because ul { margin: 6px 0 0; padding-left: 18px; display: grid; gap: 4px; font-size: 13px; line-height: 1.45; }
.because ul:empty { display: none; }
.because a, .links h4 a, .details a { text-decoration: underline; text-decoration-color: var(--faint); }
.links { margin-top: 10px; }
.links h4 { display: flex; gap: 8px; align-items: baseline; margin: 0 0 5px; font: 600 12.5px var(--sans); }
.links h4 b { color: var(--muted); font-weight: 600; }
.links h4 .term { margin-left: auto; color: var(--muted); font: 10.5px var(--sans); }
.rows { display: grid; gap: 5px; }
.row { display: grid; gap: 3px; padding: 7px 10px; border-radius: 8px; background: var(--paper); border: 1px solid var(--hair);
  border-left: 3px solid var(--tone, var(--hair)); }
.row:hover { border-color: var(--ink); border-left-color: var(--tone, var(--ink)); }
.row.on { outline: 2px solid var(--ink); outline-offset: -1px; }
.row .head { gap: 6px; }
.row .said { font: 13.5px/1.38 var(--serif); display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden; }
.folded { margin: 5px 0 0; color: var(--muted); font-size: 11px; }
.details { display: grid; grid-template-columns: 76px minmax(0, 1fr); gap: 4px 10px; margin: 0; font-size: 12px; }
.details dt { color: var(--muted); }
.details dd { margin: 0; word-break: break-all; }
.details code { font-size: 10.5px; }
.trustbox { margin: 14px 0 0; padding: 8px 12px; border-radius: 10px; border: 1px solid var(--hair); background: var(--paper); }
.trustbox summary { cursor: pointer; color: var(--muted); font: 600 11px var(--sans); letter-spacing: .04em; }
.trustbox[open] summary { margin-bottom: 8px; color: var(--ink); }
.trustbox .trust { border-bottom: none; }
.node.beacon, .spot.beacon { z-index: 4; opacity: 1; color: var(--ink); box-shadow: 0 0 0 3px var(--paper), 0 0 0 6px var(--ink); }
body.claim .plane:not(.far) .spot.beacon { transform: none; }
.inspector h3, .trust h3 { margin: 18px 0 6px; color: var(--muted); font: 600 10.5px var(--sans); letter-spacing: .06em; text-transform: uppercase; }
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
.trust { padding-bottom: 8px; border-bottom: 1px solid var(--hair); }
.inspector > .trust:first-child h3:first-child { margin-top: 0; }
.why + .trust { margin-top: 14px; border-top: 1px solid var(--hair); }
.trust .changes { margin-bottom: 10px; }
.key { grid-column: 1; grid-row: 3; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 16px; padding: 6px 22px;
  border-top: 1px solid var(--hair); color: var(--muted); font-size: 11px; }
.key > span { display: inline-flex; align-items: center; gap: 6px; }
.key b { color: var(--ink); font-size: 10px; letter-spacing: .06em; text-transform: uppercase; }
.key .how { margin-left: auto; font-size: 10.5px; }
.key svg { width: 24px; height: 8px; overflow: visible; }
.k { display: grid; place-items: center; height: 14px; color: var(--ink); background: var(--surface); font-size: 9px; }
.k.card { width: 24px; border: 1px solid var(--faint); border-radius: 3px; }
.k.rule { width: 28px; border: 1.5px solid var(--faint); border-radius: 999px; }
.k.rule.not { border-radius: 3px; font-weight: 700; }
.k.rule.bundle { width: 40px; border-color: var(--faint); letter-spacing: 1px; }
.trust .summary { margin: 0 0 8px; color: var(--muted); font-size: 11.5px; }
.pills { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
.pill { padding: 2px 10px; border-radius: 999px; border: 1px solid var(--hair); font-size: 11px; color: var(--muted); }
.pill:hover { border-color: var(--ink); color: var(--ink); }
.pill.reset { border-color: var(--ink); color: var(--ink); }
.members { display: grid; gap: 4px; }
.member { display: grid; grid-template-columns: 18px minmax(0, 1fr); gap: 8px; align-items: start; padding: 6px 8px;
  border-radius: 8px; border: 1px solid var(--hair); font-size: 11.5px; transition: border-color .12s, opacity .12s; }
.member:hover { border-color: var(--ink); opacity: 1; }
.member.off { opacity: .62; }
.member .box { width: 16px; height: 16px; margin-top: 1px; border-radius: 4px; border: 1.5px solid var(--ink);
  display: grid; place-items: center; font-size: 11px; line-height: 1; }
.member.on .box { background: var(--ink); color: var(--paper); }
.member .what { display: grid; gap: 1px; min-width: 0; }
.member .note { color: var(--muted); font-size: 10.5px; }
.member .says { color: var(--muted); font: 10px var(--mono); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.trust h4 { display: flex; gap: 6px; align-items: center; margin: 14px 0 4px; font-size: 12px; }
.trust h4 i { display: grid; place-items: center; width: 18px; height: 18px; border-radius: 999px; font-size: 11px;
  background: color-mix(in srgb, var(--tone) 22%, transparent); border: 1px solid var(--tone); }
.changes { margin: 0; padding: 0; list-style: none; display: grid; gap: 4px; }
.changes li { display: grid; gap: 1px; padding: 5px 8px; border-radius: 7px; border-left: 3px solid var(--tone);
  background: color-mix(in srgb, var(--tone) 7%, transparent); font-size: 11.5px; }
.changes a { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.changes .cause { color: var(--muted); font-size: 10.5px; }
@media (max-width: 1200px) { body.log main { grid-template-columns: minmax(0, 1fr) 300px; }
  body.claim main { grid-template-columns: minmax(0, 1fr) 360px; } .key .how { display: none; } }
@media (max-width: 900px) { body.claim main, body.log main { grid-template-columns: 1fr; grid-template-rows: auto minmax(0, 1fr) auto auto; }
  body.claim .inspector, body.log .inspector { grid-column: 1; grid-row: 4; max-height: 40vh; border-left: none;
    border-top: 1px solid var(--hair); }
  .item { grid-template-columns: 1fr; gap: 3px; }
  .beside { grid-template-columns: 1fr; } .document { position: static; max-height: none; } }
"#;
