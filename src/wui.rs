mod canvas;
mod levels;
mod log;
mod part;
mod source;
mod work;
mod world;

use crate::tui::Basis;
use canvas::Show;
use leptos::prelude::*;
use praxis_core::{
    Cause, Reason, Store, Term, Type, View, Worse, diff, discover, last, leases, open, query,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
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
    kept: Sender<Kept>,
}

enum Kept {
    Find(Box<Basis>, Sender<Option<Arc<View>>>),
    Keep(Box<Basis>, Arc<View>),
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
    read: Arc<View>,
    base: Option<Arc<View>>,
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
    body: AnyView,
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
                kept: keeper(),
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
                    kept: keeper(),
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
            html(now(served, &named_view, &toggled).and_then(|seen| {
                let changes = changes(&seen);
                let trust = panel(served, &seen, &named_view, &toggled, &changes, &|other| {
                    format!(
                        "/?q={}&view={}{}",
                        encode(&asked),
                        encode(&named_view),
                        kept(other)
                    )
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
                    Page {
                        class: "list",
                        named_view: &named_view,
                        search: search.as_deref().unwrap_or_default(),
                        keep: &keep,
                        toggled: &toggled,
                        title: search.clone().unwrap_or_else(|| "claims".to_owned()),
                        body: view! {
                            {trust}
                            {body}
                        }
                        .into_any(),
                        address: &|other| format!("/?q={}&view={}", encode(&asked), encode(other)),
                    },
                )
            }))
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
                folded(
                    served,
                    &store,
                    &log::frontier(seen.read.actions.get(..count).unwrap_or_default()),
                    &BTreeSet::new(),
                    &trusted,
                )
            };
            let moment = Seen {
                read: if at == total {
                    Arc::clone(&seen.read)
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
                Page {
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
                        read: folded(
                            served,
                            &store,
                            &log::frontier(seen.read.actions.get(..at).unwrap_or_default()),
                            &BTreeSet::new(),
                            &trusted,
                        )?,
                        base: None,
                        trusted: seen.trusted.clone(),
                        last: seen.last.clone(),
                    })
                };
                let shown = moment.as_ref().unwrap_or(&seen);
                let (title, body) = canvas::timed(
                    &seen.read,
                    &shown.read,
                    canvas::Scene {
                        named_view: &named_view,
                        keep: &keep,
                        trail: &crumbs,
                        me: served.me.as_ref().ok().map(|me| me.id.as_str()),
                        show: &show,
                        marks: &marks,
                        world: &world::world(&seen.read),
                    },
                    &name,
                    trust,
                )?;
                shell(
                    served,
                    shown,
                    Page {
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
                Page {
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
                    Page {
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
                Page {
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
                        Page {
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
            let failed = view! {
                <meta charset="utf-8"/>
                <title>"Praxis"</title>
                <style inner_html=CSS></style>
                <main class="failed">
                    <h1>"praxis wui could not read the store"</h1>
                    <pre>{part::visible(&e.to_string())}</pre>
                </main>
            };
            Reply::Page {
                status: "500 Internal Server Error",
                kind: HTML,
                body: format!("<!doctype html>{}", Owner::new().with(|| failed.to_html()))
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

const KEPT: usize = 16;

fn keeper() -> Sender<Kept> {
    let (asks, asked) = channel();
    thread::spawn(move || {
        asked
            .iter()
            .try_fold(
                Vec::new(),
                |kept: Vec<(Box<Basis>, Arc<View>)>, message| match message {
                    Kept::Find(basis, answer) => answer
                        .send(
                            kept.iter()
                                .find(|(known, _)| *known == basis)
                                .map(|(_, view)| Arc::clone(view)),
                        )
                        .map(|()| kept),
                    Kept::Keep(basis, view) => {
                        let rest: Vec<(Box<Basis>, Arc<View>)> = kept
                            .into_iter()
                            .filter(|(known, _)| *known != basis)
                            .take(KEPT - 1)
                            .collect();
                        Ok(std::iter::once((basis, view)).chain(rest).collect())
                    }
                },
            )
    });
    asks
}

fn folded(
    served: &Served,
    store: &Store,
    at: &BTreeSet<String>,
    leased: &BTreeSet<(String, String)>,
    trusted: &crate::Trusted,
) -> Result<Arc<View>, Box<dyn Error>> {
    let basis = Box::new(Basis {
        at: at.clone(),
        leased: leased.clone(),
        trusted: trusted.clone(),
        named_views: crate::named_views(&served.home),
    });
    let (answer, answered) = channel();
    served
        .kept
        .send(Kept::Find(basis.clone(), answer))
        .map_err(|e| e.to_string())?;
    let view = answered.recv()?.map_or_else(
        || named(crate::read(store, at, leased, trusted)?).map(Arc::new),
        Ok,
    )?;
    served
        .kept
        .send(Kept::Keep(basis, Arc::clone(&view)))
        .map_err(|e| e.to_string())?;
    Ok(view)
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
    let read = folded(served, &store, &at, &live, &changed)?;
    let base = if changed == trusted {
        None
    } else {
        Some(folded(served, &store, &at, &live, &trusted)?)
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
) -> AnyView {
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
    let rows: Vec<AnyView> = known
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
            let counted = crate::plural(count, "action");
            let signs = match (kind, counted.split_once(' ')) {
                ("machine", Some((number, noun))) => view! {
                    {number.to_owned()}
                    " "
                    <code>"sign"</code>
                    " "
                    {noun.to_owned()}
                }
                .into_any(),
                (_, _) => counted.clone().into_any(),
            };
            let mine = match me {
                Some(me) if me.id == id => Some(" · your machine"),
                Some(me) if me.key == id => Some(" · your key"),
                Some(_) | None => None,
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
                .map(|line| view! { <span class="says">{part::visible(line.trim())}</span> });
            let state = if on { "on" } else { "off" };
            let mark = on.then_some("✓");
            view! {
                <a class=format!("member {state}") href=href>
                    <span class="box">{mark}</span>
                    <span class="what">
                        <span>{format!("{kind} ")}<code>{abbrev}</code>{mine}</span>
                        <span class="note">{signs}{format!(" · {among}")}</span>
                        {says}
                    </span>
                </a>
            }
            .into_any()
        })
        .collect();
    let compare: Vec<AnyView> = named_views
        .iter()
        .filter(|(other, _)| other != named_view)
        .map(|(other, set)| {
            let added: BTreeSet<String> = set.difference(&trusted).cloned().collect();
            let href = here(&Toggled {
                drop: BTreeSet::new(),
                add: added,
            });
            view! {
                <a class="pill" href=href>
                    {format!("+ {}", part::visible(other))}
                </a>
            }
            .into_any()
        })
        .collect();
    let reset = (*toggled != Toggled::default()).then(|| {
        view! {
            <a class="pill reset" href=here(&Toggled::default())>
                {format!("back to the named view {}", part::visible(named_view))}
            </a>
        }
    });
    let listed: Vec<AnyView> = CHANGES
        .iter()
        .filter_map(|(change, class, icon, words)| {
            let these: Vec<&Worse> = changes
                .iter()
                .filter(|(other, _)| other == change)
                .map(|(_, worse)| worse)
                .collect();
            let items: Vec<AnyView> = these
                .iter()
                .map(|worse| {
                    let label = crate::label(read, &worse.claim);
                    let href = format!(
                        "/claim/{}?view={}{}",
                        encode(&label),
                        encode(named_view),
                        kept(toggled)
                    );
                    let text = part::visible(&stated(read, seen.base.as_deref(), &worse.claim));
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
                        let named = claims
                            .split_last()
                            .map_or_else(String::new, |(last, rest)| match rest {
                                [] => last.clone(),
                                _ => format!("{} and {last}", rest.join(", ")),
                            });
                        format!(
                            "the machine {}, which ran on {named}",
                            crate::abbrev(signer)
                        )
                    });
                    let cause = part::visible(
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
                    view! {
                        <li>
                            <a href=href>
                                <b class="px">{label}</b>
                                {format!(" {text}")}
                            </a>
                            <span class="cause">{format!("cause: {cause}")}</span>
                        </li>
                    }
                    .into_any()
                })
                .collect();
            (!these.is_empty()).then(|| {
                view! {
                    <h4 class=*class>
                        <i>{*icon}</i>
                        {format!("{} {words}", these.len())}
                    </h4>
                    <ul class=format!("changes {class}")>{items}</ul>
                }
                .into_any()
            })
        })
        .collect();
    let shown = part::visible(named_view);
    let summary = match (seen.base.is_some(), changes.is_empty()) {
        (false, _) => format!(
            "The pages show the store in the named view {shown}. Uncheck a machine or a key that the named view trusts, or check one that it does not, to see which claims that change makes worse and which it makes better. The named view itself does not change."
        ),
        (true, true) => "This change of trust makes no claim worse or better.".to_owned(),
        (true, false) => {
            "This change of trust makes these claims worse and better, each with its cause."
                .to_owned()
        }
    };
    let changed = *toggled != Toggled::default();
    view! {
        <details class="trustbox" open=changed>
            <summary>
                {format!(
                    "Trust: the machines and the keys of the named view {shown}{}",
                    if changed { ", changed" } else { "" },
                )}
            </summary>
            <section class="trust">
                <h3>"Trust"</h3>
                <p class="summary">{summary}</p>
                {listed}
                <div class="pills">{reset}{compare}</div>
                <div class="members">{rows}</div>
            </section>
        </details>
    }
    .into_any()
}

fn stated(read: &View, base: Option<&View>, id: &str) -> String {
    if read.claims.contains_key(id) {
        line(read, id)
    } else {
        base.map_or_else(|| crate::abbrev(id), |base| line(base, id))
    }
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

const FEW: usize = 8;

fn pending(read: &View, id: &str) -> Option<AnyView> {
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
    (!later.is_empty() && !revised).then(|| {
        let named = part::visible(&later.join(", "));
        view! {
            <span
                class="badge pending"
                title=format!("a revision of it that is not accepted yet: {named}")
            >
                <i>"↻"</i>
                {format!("revision {named} not accepted")}
            </span>
        }
        .into_any()
    })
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

fn card(read: &View, id: &str, href: String, me: Option<&str>) -> AnyView {
    let now = status(read, id, me);
    let every = badges(read, id)
        .iter()
        .map(|(_, _, words)| *words)
        .collect::<Vec<_>>()
        .join(", ");
    view! {
        <a class=format!("item {}", now.0) href=href data-claim title=every>
            <span class="head">
                <span class="px">{crate::label(read, id)}</span>
                {part::badge(now)}
                {pending(read, id)}
            </span>
            <span class="text">{part::said(read, id)}</span>
        </a>
    }
    .into_any()
}

fn machine(read: &View, id: &str, named_view: &str, keep: &str) -> AnyView {
    let q = encode(&format!("(image (converse assignment) \"{id}\")"));
    view! {
        <a class="item machine" href=format!("/?q={q}&view={}{keep}", encode(named_view))>
            <span class="head">
                <span class="px">{format!("machine {}", crate::abbrev(id))}</span>
            </span>
            <span class="text">{part::visible(&crate::counted(read, id))}</span>
        </a>
    }
    .into_any()
}

fn listing(
    read: &View,
    named_view: &str,
    keep: &str,
    asked: &str,
    me: Option<&str>,
) -> Result<AnyView, Box<dyn Error>> {
    let found = asked
        .parse::<Term>()
        .map_err(|e| e.to_string())
        .and_then(|term| {
            query(read, &term)
                .map(|members| (term.to_string(), members))
                .map_err(|e| e.to_string())
        });
    let (term, members, note) = match found {
        Ok((term, members)) => (term, members, None),
        Err(why) => {
            let term = format!(
                "(match \"{}\")",
                asked.replace('\\', "\\\\").replace('"', "\\\"")
            );
            let members = query(read, &term.parse::<Term>()?)?;
            let note = asked.trim_start().starts_with('(').then(|| {
                view! {
                    <p class="note">
                        {format!(
                            "Searched as text, because the query does not parse: {}",
                            part::visible(&why),
                        )}
                    </p>
                }
            });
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
    let chips: Vec<AnyView> = std::iter::once(("all", "", base.clone()))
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
            view! {
                <a
                    class=format!("chip {set}{on}{zero}")
                    href=format!("/?q={}&view={}{keep}", encode(&narrow), encode(named_view))
                    title=part::visible(&narrow)
                >
                    <i>{(!icon.is_empty()).then_some(icon)}</i>
                    {words}
                    <b>{counted}</b>
                </a>
            }
            .into_any()
        })
        .collect();
    let caption = if term == STATEMENTS {
        "The current claims without premises"
    } else {
        "The claims that the query selects"
    };
    let cards: Vec<AnyView> = members
        .iter()
        .map(|id| {
            if read.claims.contains_key(id) {
                card(
                    read,
                    id,
                    format!(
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
    Ok(view! {
        <section class="listing">
            <div class="above">
                <h1>{count}</h1>
                <button type="button" class="order" title="the order of the list">
                    "oldest first"
                </button>
            </div>
            <details class="query">
                <summary>{caption}</summary>
                <code>{part::visible(&term)}</code>
            </details>
            {note}
            <nav class="filters" aria-label="words">
                {chips}
            </nav>
            <div class="items">{cards}</div>
            <p class="hint">"↑ ↓ to move, Enter to open, / to search"</p>
        </section>
    }
    .into_any())
}

fn shell(served: &Served, seen: &Seen, page: Page<'_>) -> Result<String, Box<dyn Error>> {
    let read = &seen.read;
    let named_view = part::visible(page.named_view);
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
            Ok(view! {
                <a
                    class=format!("tile {set}{zero}")
                    href=format!("/?q={}&view={named_q}{keep}", encode(term))
                    title=*term
                >
                    <span class="label"><i>{icon}</i>{words}</span>
                    <span class="value">{count}</span>
                    <span class="term">{*term}</span>
                </a>
            }
            .into_any())
        })
        .collect::<Result<Vec<AnyView>, Box<dyn Error>>>()?;
    let named_views: Vec<AnyView> = crate::named_views(&served.home)
        .into_iter()
        .chain([page.named_view.to_owned()])
        .collect::<BTreeSet<String>>()
        .iter()
        .map(|other| {
            let on = if other == page.named_view { "on" } else { "" };
            view! {
                <a class=on href=(page.address)(other)>
                    {part::visible(other)}
                </a>
            }
            .into_any()
        })
        .collect();
    let changed = (*page.toggled != Toggled::default()).then(|| {
        view! {
            <span class="changed" title="the pages trust a changed set of machines and keys">
                "trust changed"
            </span>
        }
    });
    let hidden: Vec<AnyView> = [("drop", &page.toggled.drop), ("add", &page.toggled.add)]
        .into_iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(name, set)| {
            let value = part::visible(&set.iter().cloned().collect::<Vec<_>>().join(","));
            view! { <input type="hidden" name=name value=value/> }.into_any()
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
            let path = part::visible(&named(&served.store));
            view! {
                <span class="store" title=path.clone()>
                    <bdi dir="ltr">{path.clone()}</bdi>
                </span>
            }
            .into_any()
        }
        all => {
            let items: Vec<AnyView> = all
                .iter()
                .map(|(folder, port)| {
                    let on = if *folder == served.store { "on" } else { "" };
                    view! {
                        <a
                            class=on
                            href=format!("http://127.0.0.1:{port}{here}?view={named_q}")
                            title=part::visible(&named(folder))
                        >
                            {part::visible(&short(folder))}
                        </a>
                    }
                    .into_any()
                })
                .collect();
            view! {
                <details class="named-views stores">
                    <summary title=part::visible(&named(&served.store))>
                        <span>"store"</span>
                        <b>{part::visible(&short(&served.store))}</b>
                    </summary>
                    <nav aria-label="stores">{items}</nav>
                </details>
            }
            .into_any()
        }
    };
    let tabs: Vec<AnyView> = pages
        .iter()
        .map(|(path, classes, words)| {
            let on = if classes.contains(&class) { "on" } else { "" };
            view! {
                <a class=on href=format!("{path}?view={named_q}{keep}")>
                    {*words}
                </a>
            }
            .into_any()
        })
        .collect();
    let document = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                "\n"
                <title>{format!("{} · Praxis", part::visible(&page.title))}</title>
                <link rel="icon" href="/mark.svg"/>
                <style inner_html=CSS></style>
            </head>
            "\n"
            <body class=class.to_owned() data-last=seen.last.clone()>
                "\n"
                <header>
                    <a class="brand" href=format!("/?view={named_q}")>
                        <span class="mark light" inner_html=MARK></span>
                        <span class="mark dark" inner_html=MARK_DARK></span>
                        "Praxis"
                    </a>
                    <nav class="tabs" aria-label="tabs">
                        {tabs}
                    </nav>
                    {store}
                    "\n"
                    <details class="named-views">
                        <summary title="the named view whose machines and keys the pages trust">
                            <span>"named view"</span>
                            <b>{named_view.clone()}</b>
                            {changed}
                        </summary>
                        <nav aria-label="named views">{named_views}</nav>
                    </details>
                    "\n"
                    <form class="search" action="/" method="get">
                        <input
                            name="q"
                            value=part::visible(page.search)
                            placeholder="Search the claims, or write a query  ·  press /"
                            autocomplete="off"
                        />
                        <input type="hidden" name="view" value=named_view.clone()/>
                        {hidden}
                    </form>
                </header>
                "\n"
                <nav class="tiles" aria-label="counts">
                    {tiles}
                </nav>
                "\n"
                <main>{page.body}</main>
                "\n"
                <script inner_html=SCRIPT></script>
            </body>
        </html>
    };
    Ok(format!(
        "<!doctype html>\n{}",
        Owner::new().with(|| document.to_html())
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
  const [[x1, y1], [x2, y2]] =
    b.y > a.y + a.h ? [[a.x + a.w / 2, a.y + a.h], [b.x + b.w / 2, b.y]]
    : a.y > b.y + b.h ? [[a.x + a.w / 2, a.y], [b.x + b.w / 2, b.y + b.h]]
    : [rim(a, middle(b)), rim(b, middle(a))];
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

const CSS: &str = include_str!("wui/style.css");
