mod canvas;
mod design;
mod focus;
mod grid;
mod levels;
mod log;
mod maps;
mod part;
mod reading;
mod source;
mod text;
mod timeline;
mod theme;
mod tree;
mod work;
mod world;

use leptos::prelude::*;
use praxis_core::{Cause, Reason, Store, Term, Type, View, Worse, diff, discover, last, open, query};
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread;

const MARK: &str = include_str!("../brand/mark.svg");
const MARK_DARK: &str = include_str!("../brand/mark-dark.svg");
const HTML: &str = "text/html; charset=utf-8";
const TEXT: &str = "text/plain; charset=utf-8";
const STATEMENTS: &str = "(minus (minus * aside) (image (converse premise) *))";

type Word = (&'static str, &'static str, &'static str);

const WORDS: [Word; 7] = [
    ("contradiction", "⊥", "in a contradiction"),
    ("contested", "±", "contested"),
    ("accepted", "✓", "accepted"),
    ("open", "○", "not accepted"),
    ("aside", "⊖", "set aside"),
    ("goals", "◎", "a goal"),
    ("work-left", "▸", "work left"),
];

const TILES: [theme::Tile; 7] = [
    theme::Tile {
        set: "accepted",
        icon: "✓",
        words: "accepted",
        term: "accepted",
    },
    theme::Tile {
        set: "open",
        icon: "○",
        words: "not accepted",
        term: "(minus * (union accepted aside))",
    },
    theme::Tile {
        set: "contested",
        icon: "±",
        words: "contested",
        term: "contested",
    },
    theme::Tile {
        set: "contradiction",
        icon: "⊥",
        words: "in a contradiction",
        term: "contradiction",
    },
    theme::Tile {
        set: "goals",
        icon: "◎",
        words: "goals",
        term: "(intersect * goals)",
    },
    theme::Tile {
        set: "work-left",
        icon: "▸",
        words: "work left",
        term: "(intersect * work-left)",
    },
    theme::Tile {
        set: "aside",
        icon: "⊖",
        words: "set aside",
        term: "(intersect * aside)",
    },
];

use theme::Theme;

const RAW: Theme = Theme {
    name: "raw",
    tiles: &TILES,
    search: "Search the claims, or write a query  ·  press /",
    sheet: "",
    hint: "No claim is in focus. Click a claim to read it here in full.",
    lanes: &work::LANES,
    rules: theme::Rules::Marks,
    key: log::KEY,
    changed: [
        "no longer accepted",
        "newly in a contradiction",
        "newly accepted",
        "no longer in a contradiction",
    ],
    unchanged: "No claim became accepted or stopped being accepted at this action, and no contradiction began or ended.",
    told: log::told,
    words: theme::Vocabulary {
        claim: "claim",
        premise: "premise",
        proposition: "proposition",
        rule: "claim with premises",
        not: "NOT",
        machine: "machine",
        key: "key",
        action: "action",
        sign: "sign action",
        aside: "set aside",
        goals: "goals",
        needed: "needed",
        work_left: "work left",
        order: "machine order",
        accepted: "accepted",
        contradiction: "contradiction",
        proved: "proved",
        not_proved: "did not prove",
        listed: "The claims without premises that the named view does not set aside",
        reading: "A machine that reads the source proves only that the source states a proposition, not that the proposition is true. Each proposition below is a claim, and a claim with premises has the source as its premise and the proposition as its conclusion.",
        level: "At level k, every k claims with no premises have their k + 1 claims with premises: one for each member as the conclusion of the others, and one NOT of them all.",
    },
    status,
    card: work::job,
    pane: focus::pane,
    glossary: || ().into_any(),
};

struct Bespoke {
    theme: &'static Theme,
    relations: &'static [&'static str],
    page: fn(&Served, &[(String, String)]) -> Reply,
}

static BESPOKE: [Bespoke; 5] = [
    Bespoke {
        theme: &grid::THEME,
        relations: &grid::RELATIONS,
        page: grid::listed,
    },
    Bespoke {
        theme: &maps::THEME,
        relations: &crate::forecasts::NAMES,
        page: maps::listed,
    },
    Bespoke {
        theme: &text::THEME,
        relations: &crate::parts::NAMES,
        page: text::listed,
    },
    Bespoke {
        theme: &timeline::THEME,
        relations: &["composer", "born", "died"],
        page: timeline::listed,
    },
    Bespoke {
        theme: &design::THEME,
        relations: &crate::designs::NAMES,
        page: design::listed,
    },
];

const GENERIC: [(&str, &str); 6] = [
    ("list", "/"),
    ("sources", "/source"),
    ("graph", "/log"),
    ("board", "/work"),
    ("breakdown", "/breakdown"),
    ("levels", "/levels"),
];

fn offered(served: &Served) -> Vec<&'static str> {
    served
        .first
        .iter()
        .map(|own| own.theme.name)
        .chain(GENERIC.iter().map(|(name, _)| *name))
        .collect()
}

fn applies(served: &Served) -> Option<&'static Bespoke> {
    let store = open(&served.store).ok()?;
    let at = last(&store).ok()?;
    let named = crate::trusted(&served.home, &served.view, &served.me).ok()?;
    let read = folded(served, &store, &at, &named).ok()?;
    BESPOKE.iter().find(|bespoke| {
        bespoke.relations.iter().all(|name| {
            read.relation(name)
                .is_some_and(|pairs| !pairs.is_empty())
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Lost,
    Broken,
    Gained,
    Mended,
}

const CHANGES: [(Change, &str, &str); 4] = [
    (Change::Lost, "lost", "−"),
    (Change::Broken, "broken", "⊥"),
    (Change::Gained, "gained", "+"),
    (Change::Mended, "mended", "✓"),
];

enum Reply {
    Page {
        status: &'static str,
        kind: &'static str,
        body: Vec<u8>,
    },
    Events,
}

#[derive(Clone)]
struct Served {
    store: PathBuf,
    home: PathBuf,
    me: Result<crate::Person, String>,
    hosts: [String; 2],
    stores: Arc<Vec<(String, PathBuf, String)>>,
    kept: Sender<Kept>,
    view: String,
    theme: &'static Theme,
    first: Option<&'static Bespoke>,
    chosen: Vec<(&'static str, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Basis {
    at: BTreeSet<String>,
    trusted: crate::Trusted,
    named_views: Vec<String>,
}

enum Kept {
    Find(Box<Basis>, Sender<Option<Arc<View>>>),
    Keep(Box<Basis>, Arc<View>),
}

#[derive(Clone, Debug, Default)]
struct Options {
    stores: Vec<String>,
    site: Option<String>,
    views: Vec<String>,
    key: Option<String>,
    port: Option<String>,
    page: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Toggled {
    drop: BTreeSet<String>,
    add: BTreeSet<String>,
    aside: BTreeSet<String>,
    restore: BTreeSet<String>,
    goal: BTreeSet<String>,
    ungoal: BTreeSet<String>,
}

struct Seen {
    read: Arc<View>,
    end: Arc<View>,
    base: Option<Arc<View>>,
    trusted: crate::Trusted,
    last: String,
}

enum Ended {
    Left,
    Failed(Box<dyn Error>),
}

enum Woke {
    Store,
    Page,
    Again,
}

struct Page<'a> {
    class: &'a str,
    view: &'a str,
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
        [flag, value, rest @ ..] if flag == "--site" => options(
            rest,
            Options {
                site: Some(value.clone()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] if flag == "--view" => options(
            rest,
            Options {
                views: [parsed.views.as_slice(), std::slice::from_ref(value)].concat(),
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
            "usage: praxis wui [--store DIR]... [--view NAME|FILE]... [--key FILE] [--port PORT] \
             [--page TARGET] [--site DIR]"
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
                .map(|store| {
                    let folder = start.join(store);
                    if folder.join(".praxis").join("praxis.db").is_file() {
                        Ok(folder)
                    } else {
                        Err(format!(
                            "--store {store}: no store in {}; name a folder that praxis init made",
                            folder.display()
                        ))
                    }
                })
                .collect::<Result<_, String>>()?
        };
        let views: Vec<String> = match options.views.as_slice() {
            [] => vec![crate::FIRST_VIEW.to_owned(); folders.len()],
            [view] => vec![view.clone(); folders.len()],
            views if views.len() == folders.len() => views.to_vec(),
            views => {
                return Err(format!(
                    "{} --view and {} --store; name one --view, or one --view for each --store, \
                     in the order of the stores",
                    views.len(),
                    options.stores.len()
                )
                .into());
            }
        };
        let chosen: Vec<(String, PathBuf, String)> = folders
            .iter()
            .zip(&views)
            .map(|(folder, view)| {
                let parts: Vec<std::path::Component> = folder.components().collect();
                (1..=parts.len())
                    .map(|count| parts[parts.len() - count..].iter().collect::<PathBuf>())
                    .find(|end| folders.iter().filter(|other| other.ends_with(end)).count() == 1)
                    .map(|end| (end.display().to_string(), folder.clone(), view.clone()))
                    .ok_or_else(|| {
                        format!("--store names {} twice; name it once", folder.display())
                    })
            })
            .collect::<Result<_, String>>()?;
        let me = || {
            options.key.as_deref().map_or_else(
                || crate::person(&home),
                |file| crate::from_key(&start.join(file)),
            )
        };
        if let Some(out) = &options.site {
            if chosen.iter().any(|(.., view)| !view.contains('/')) {
                return Err(
                    "--site: name the file of the view that the pages show, such as --view ./view"
                        .into(),
                );
            }
            return site(&start.join(out), &home, &me, &chosen).map(|lines| {
                lines.iter().for_each(|line| println!("praxis wui: {line}"));
                println!("praxis wui: wrote {}", start.join(out).display());
            });
        }
        let stores: Arc<Vec<(String, PathBuf, String)>> = Arc::new(chosen);
        let serving = |hosts: [String; 2]| -> Vec<Served> {
            stores
                .iter()
                .map(|(_, store, view)| Served {
                    store: store.clone(),
                    me: me(),
                    hosts: hosts.clone(),
                    home: home.clone(),
                    stores: Arc::clone(&stores),
                    kept: keeper(),
                    view: view.clone(),
                    theme: &RAW,
                    first: None,
                    chosen: Vec::new(),
                })
                .collect()
        };
        if let Some(target) = &options.page {
            let all = serving([String::new(), String::new()]);
            return match picked(&all, target).map(|served| reply(&served, target)) {
                Ok(Reply::Page {
                    status: "200 OK",
                    body,
                    ..
                }) => Ok(std::io::stdout().write_all(&body)?),
                Ok(Reply::Page { status, body, .. }) => {
                    Err(format!("{target}: {status}\n{}", String::from_utf8_lossy(&body)).into())
                }
                Ok(Reply::Events) => {
                    Err(format!("{target} is a stream of events, not a page").into())
                }
                Err(e) => Err(format!("{target}: {e}").into()),
            };
        }
        if let Some(connection) = connected()? {
            return answer(&serving(connection.hosts), &connection.stream);
        }
        let listener = TcpListener::bind(("127.0.0.1", first))?;
        let address = listener.local_addr()?;
        let all = Arc::new(serving([
            address.to_string(),
            format!("localhost:{}", address.port()),
        ]));
        stores.iter().zip(0..).for_each(|((name, store, _), at)| {
            let asked = if at == 0 {
                String::new()
            } else {
                format!("?store={}", encode(name))
            };
            println!("praxis wui: {} at http://{address}/{asked}", store.display());
        });
        listener.incoming().for_each(|stream| match stream {
            Ok(stream) => {
                let all = Arc::clone(&all);
                thread::spawn(move || {
                    answer(&all, &stream).unwrap_or_else(|e| eprintln!("praxis wui: {e}"));
                });
            }
            Err(e) => eprintln!("praxis wui: {e}"),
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

fn picked(all: &[Served], target: &str) -> Result<Served, String> {
    let (_, params) = parsed(target);
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.as_str())
    };
    let first = all.first().ok_or("no store")?;
    let (name, served) = param("store").map_or(Ok(("", first)), |name| {
        first
            .stores
            .iter()
            .zip(all)
            .find(|((known, ..), _)| known == name)
            .map(|((known, ..), served)| (known.as_str(), served))
            .ok_or_else(|| {
                format!(
                    "no store {name}; the stores are {}",
                    first
                        .stores
                        .iter()
                        .map(|(known, ..)| known.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
    })?;
    let own = applies(served);
    let plain = param("words") == Some("raw");
    Ok(Served {
        theme: own.filter(|_| !plain).map_or(&RAW, |own| own.theme),
        first: own,
        chosen: [
            (served.store != first.store).then(|| ("store", name.to_owned())),
            (plain && own.is_some()).then(|| ("words", "raw".to_owned())),
            param("focus")
                .filter(|focus| !focus.is_empty())
                .map(|focus| ("focus", focus.to_owned())),
            param("at")
                .filter(|at| !at.is_empty())
                .map(|at| ("at", at.to_owned())),
        ]
        .into_iter()
        .flatten()
        .collect(),
        ..served.clone()
    })
}

fn called(result: libc::c_int) -> std::io::Result<()> {
    (result == 0)
        .then_some(())
        .ok_or_else(std::io::Error::last_os_error)
}

struct Connection {
    stream: std::fs::File,
    hosts: [String; 2],
}

fn connected() -> Result<Option<Connection>, Box<dyn Error>> {
    let stdin = std::io::stdin();
    let fd = stdin.as_raw_fd();
    let mut kind: libc::c_int = 0;
    let mut length = libc::socklen_t::try_from(size_of::<libc::c_int>())?;
    let typed = called(unsafe {
        libc::getsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_TYPE,
            (&raw mut kind).cast(),
            &raw mut length,
        )
    });
    let stream = match typed {
        Ok(()) => kind == libc::SOCK_STREAM,
        Err(e) if matches!(e.raw_os_error(), Some(libc::ENOTSOCK | libc::EBADF)) => false,
        Err(e) => return Err(format!("standard input: {e}").into()),
    };
    if !stream {
        return Ok(None);
    }
    let mut peer: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
    let mut peer_size = libc::socklen_t::try_from(size_of::<libc::sockaddr_storage>())?;
    match called(unsafe { libc::getpeername(fd, (&raw mut peer).cast(), &raw mut peer_size) }) {
        Ok(()) => (),
        Err(e) if e.raw_os_error() == Some(libc::ENOTCONN) => return Ok(None),
        Err(e) => return Err(format!("standard input: {e}").into()),
    }
    let mut named: libc::sockaddr_storage = unsafe { std::mem::zeroed() };
    let mut size = libc::socklen_t::try_from(size_of::<libc::sockaddr_storage>())?;
    called(unsafe { libc::getsockname(fd, (&raw mut named).cast(), &raw mut size) })
        .map_err(|e| format!("standard input: {e}"))?;
    let owned = stdin.as_fd().try_clone_to_owned()?;
    match libc::c_int::from(named.ss_family) {
        libc::AF_INET | libc::AF_INET6 => {
            let tcp = TcpStream::from(owned);
            let address = tcp.local_addr()?;
            Ok(Some(Connection {
                stream: std::fs::File::from(OwnedFd::from(tcp)),
                hosts: [address.to_string(), format!("localhost:{}", address.port())],
            }))
        }
        libc::AF_UNIX => Ok(Some(Connection {
            stream: std::fs::File::from(owned),
            hosts: ["localhost".to_owned(), "localhost".to_owned()],
        })),
        family => Err(format!(
            "standard input: a socket of the address family {family}; give a TCP or a Unix socket"
        )
        .into()),
    }
}

fn answer<S>(all: &[Served], stream: &S) -> Result<(), Box<dyn Error>>
where
    S: AsFd,
    for<'a> &'a S: Read + Write,
{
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
                && all
                    .iter()
                    .any(|served| served.hosts.iter().any(|host| host == value.trim()))
        })
    });
    match (allowed, picked(all, target)) {
        (false, _) => respond(
            stream,
            "421 Misdirected Request",
            TEXT,
            b"praxis wui answers a request to 127.0.0.1 or localhost only\n",
        ),
        (true, Err(e)) => respond(
            stream,
            "404 Not Found",
            TEXT,
            format!("praxis wui: {e}\n").as_bytes(),
        ),
        (true, Ok(served)) => match reply(&served, target) {
            Reply::Page { status, kind, body } => respond(stream, status, kind, &body),
            Reply::Events => events(&served, stream),
        },
    }
}

fn reply(served: &Served, target: &str) -> Reply {
    drawn(served, target, None)
}

fn drawn(served: &Served, target: &str, still: Option<(part::Still, part::Up)>) -> Reply {
    Owner::new_root(Some(Arc::new(
        hydration_context::SsrSharedContext::new_islands(),
    )))
    .with(|| {
        match still {
            Some((still, up)) => {
                provide_context(still);
                provide_context(up);
            }
            None => {
                provide_context(part::Chosen(served.chosen.clone()));
                provide_context(focus::Here(
                    target
                        .split_once('?')
                        .map_or("", |(_, asked)| asked)
                        .split('&')
                        .filter(|pair| !pair.is_empty() && !pair.starts_with("focus="))
                        .collect::<Vec<_>>()
                        .join("&"),
                ));
            }
        }
        routed(served, target)
    })
}

fn missing(message: &str) -> Reply {
    Reply::Page {
        status: "404 Not Found",
        kind: TEXT,
        body: format!("praxis wui: {message}\n").into_bytes(),
    }
}

fn routed(served: &Served, target: &str) -> Reply {
    let (path, params) = parsed(target);
    let view = params
        .iter()
        .find(|(name, _)| name == "view")
        .map(|(_, value)| value.as_str())
        .filter(|view| !view.is_empty());
    let searched = params
        .iter()
        .any(|(name, value)| name == "q" && !value.trim().is_empty());
    let route = |name: &str| {
        GENERIC
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, route)| *route)
    };
    match (path, view, served.first) {
        ("/", Some(name), Some(own)) if name == own.theme.name => (own.page)(served, &params),
        ("/", None, Some(own)) if !searched => (own.page)(served, &params),
        ("/", Some(name), _) => route(name).map_or_else(
            || {
                missing(&format!(
                    "no view {name} of this store; its views are {}",
                    offered(served).join(", ")
                ))
            },
            |route| raw(served, route, &params),
        ),
        ("/", None, _) => raw(served, "/", &params),
        _ if GENERIC.iter().any(|(_, route)| *route == path) => missing(&format!(
            "no page {path}; name a view in the address, as in /?view=graph"
        )),
        _ => raw(served, path, &params),
    }
}

fn shelf(served: &Served) -> String {
    if served.first.is_some() && served.theme.name == RAW.name {
        "raw/".to_owned()
    } else {
        String::new()
    }
}

fn crawl(
    served: &Served,
    folder: &std::path::Path,
    label: &str,
    stores: &Arc<Vec<(String, String)>>,
    done: &BTreeSet<String>,
    todo: &BTreeSet<String>,
) -> Result<BTreeSet<String>, Box<dyn Error>> {
    let shelved = shelf(served);
    let first = served.first.map_or("list", |own| own.theme.name);
    let found = todo
        .iter()
        .map(|request| (part::shift(request), request))
        .collect::<BTreeSet<(String, &String)>>()
        .into_iter()
        .map(|(shift, request)| {
            let (found, heard) = channel();
            let (_, folders) = part::placed(request, first);
            let still = part::Still {
                found,
                label: label.to_owned(),
                stores: Arc::clone(stores),
                shelf: shelved.clone(),
                shift,
                first: first.to_owned(),
                positions: part::positions(request, first),
            };
            match drawn(
                served,
                request,
                Some((still, part::Up("../".repeat(folders.len())))),
            ) {
                Reply::Page {
                    status: "200 OK",
                    body,
                    ..
                } => {
                    let into = folders
                        .iter()
                        .fold(folder.to_owned(), |into, part| into.join(part));
                    std::fs::create_dir_all(&into)?;
                    std::fs::write(into.join("index.html"), body)?;
                    Ok(heard.try_iter().collect::<Vec<String>>())
                }
                Reply::Page { status, body, .. } => {
                    Err(format!("{request}: {status}\n{}", String::from_utf8_lossy(&body)).into())
                }
                Reply::Events => Err(format!("{request} is a stream of events, not a page").into()),
            }
        })
        .collect::<Result<Vec<Vec<String>>, Box<dyn Error>>>()?;
    let done: BTreeSet<String> = done | todo;
    let next: BTreeSet<String> = found
        .into_iter()
        .flatten()
        .filter(|request| !done.contains(request))
        .collect();
    if next.is_empty() {
        Ok(done)
    } else {
        crawl(served, folder, label, stores, &done, &next)
    }
}

fn site(
    out: &std::path::Path,
    home: &std::path::Path,
    me: &dyn Fn() -> Result<crate::Person, String>,
    chosen: &[(String, PathBuf, String)],
) -> Result<Vec<String>, Box<dyn Error>> {
    let next = PathBuf::from(format!("{}.next", out.display()));
    let stores: Arc<Vec<(String, String)>> = Arc::new(
        chosen
            .iter()
            .map(|(label, ..)| (label.clone(), part::safe(label)))
            .collect(),
    );
    if out.exists() && !out.join(".praxis-site").exists() {
        return Err(format!(
            "--site: praxis wui did not write {}; name another folder",
            out.display()
        )
        .into());
    }
    if next.exists() {
        std::fs::remove_dir_all(&next)?;
    }
    std::fs::create_dir_all(next.join("wui"))?;
    let served = chosen
        .iter()
        .zip(stores.iter())
        .map(|((label, folder, view), (_, name))| {
            let bare = Served {
                store: folder.clone(),
                me: me(),
                hosts: [String::new(), String::new()],
                home: home.to_owned(),
                stores: Arc::new(Vec::new()),
                kept: keeper(),
                view: view.clone(),
                theme: &RAW,
                first: None,
                chosen: Vec::new(),
            };
            let own = applies(&bare);
            let raw_words = Served {
                first: own,
                ..bare.clone()
            };
            let shelves: Vec<Served> = own
                .map(|own| Served {
                    theme: own.theme,
                    ..raw_words.clone()
                })
                .into_iter()
                .chain([raw_words.clone()])
                .collect();
            let pages = shelves
                .iter()
                .map(|shelved| {
                    crawl(
                        shelved,
                        &next.join(name).join(shelf(shelved)),
                        label,
                        &stores,
                        &BTreeSet::new(),
                        &BTreeSet::from(["/".to_owned()]),
                    )
                    .map(|pages| {
                        pages
                            .iter()
                            .map(|request| {
                                part::placed(
                                    request,
                                    shelved.first.map_or("list", |own| own.theme.name),
                                )
                                .1
                            })
                            .collect::<BTreeSet<Vec<String>>>()
                            .len()
                    })
                })
                .collect::<Result<Vec<usize>, Box<dyn Error>>>()?;
            let views: Vec<&str> = offered(&raw_words)
                .into_iter()
                .filter(|view| *view != "levels")
                .collect();
            Ok((
                bare,
                format!(
                    "{label}: {} pages in the views {}",
                    pages.iter().sum::<usize>(),
                    views.join(", ")
                ),
            ))
        })
        .collect::<Result<Vec<(Served, String)>, Box<dyn Error>>>()?;
    let (first, _) = served.first().ok_or("--site: no store")?;
    [
        "/wui/praxis_islands.js",
        "/wui/praxis_islands_bg.wasm",
        "/mark.svg",
    ]
    .iter()
    .try_for_each(|file| match reply(first, file) {
        Reply::Page {
            status: "200 OK",
            body,
            ..
        } => Ok(std::fs::write(
            next.join(file.trim_start_matches('/')),
            body,
        )?),
        Reply::Page { status, .. } => Err::<(), Box<dyn Error>>(
            format!("{file}: {status}; this build of praxis does not contain the islands").into(),
        ),
        Reply::Events => Err(format!("{file} is a stream of events").into()),
    })?;
    let links: Vec<AnyView> = stores
        .iter()
        .map(|(label, name)| {
            view! {
                <a class="item" href=format!("{name}/")>
                    {part::visible(label)}
                </a>
            }
            .into_any()
        })
        .collect();
    let index = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>"Praxis"</title>
                <link rel="icon" href="mark.svg"/>
                <style inner_html=CSS></style>
                <style class="arrangement" inner_html=ARRANGEMENT></style>
            </head>
            <body class="list">
                <header>
                    <a class="brand" href="../">
                        <span class="mark light" inner_html=MARK></span>
                        <span class="mark dark" inner_html=MARK_DARK></span>
                        "Praxis"
                    </a>
                </header>
                <main>
                    <h1>"Stores"</h1>
                    <div class="items">{links}</div>
                </main>
            </body>
        </html>
    };
    std::fs::write(
        next.join("index.html"),
        format!("<!doctype html>\n{}", Owner::new().with(|| index.to_html())),
    )?;
    std::fs::write(next.join(".nojekyll"), "")?;
    std::fs::write(next.join(".praxis-site"), "")?;
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::rename(&next, out)?;
    Ok(served.into_iter().map(|(_, line)| line).collect())
}

fn parsed(target: &str) -> (&str, Vec<(String, String)>) {
    let (path, asked) = target.split_once('?').unwrap_or((target, ""));
    (
        path,
        asked
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, value)| (decode(name), decode(value)))
            .collect(),
    )
}

fn raw(served: &Served, path: &str, params: &[(String, String)]) -> Reply {
    let param = |name: &str| {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, value)| value.clone())
    };
    let named_view = param("named")
        .filter(|named| !named.contains('/'))
        .unwrap_or_else(|| shown(&served.view));
    let toggled = toggles(params);
    let keep = kept(&toggled);
    let focus = param("focus").filter(|focus| !focus.is_empty());
    let at = param("at").and_then(|at| at.parse::<usize>().ok());
    let scene = focus::Scene {
        named_view: &named_view,
        keep: &keep,
        me: reader(served).map(|me| me.id.as_str()),
        toggled: &toggled,
    };
    let beside = |drawing: AnyView, end: &View, read: &View, rest: AnyView| {
        focus::beside(
            view! {
                {drawing}
                {(served.theme.glossary)()}
            }
            .into_any(),
            focus
                .as_deref()
                .map(|asked| (served.theme.pane)(end, read, scene, asked)),
            served.theme.hint,
            rest,
        )
    };
    let past = |seen: &Seen, count: usize| earlier(served, seen, &toggled, count);
    match (path, path.strip_prefix("/pane/")) {
        ("/events", _) => Reply::Events,
        ("/mark.svg", _) => Reply::Page {
            status: "200 OK",
            kind: "image/svg+xml",
            body: MARK.as_bytes().to_vec(),
        },
        #[cfg(target_vendor = "apple")]
        (file @ ("/wui/praxis_islands.js" | "/wui/praxis_islands_bg.wasm"), _) => {
            unsafe extern "C" {
                #[link_name = "\u{1}section$start$__DATA$__wui_js"]
                static JS: u8;
                #[link_name = "\u{1}section$end$__DATA$__wui_js"]
                static JS_END: u8;
                #[link_name = "\u{1}section$start$__DATA$__wui_wasm"]
                static WASM: u8;
                #[link_name = "\u{1}section$end$__DATA$__wui_wasm"]
                static WASM_END: u8;
            }
            let (kind, start, end) = match file {
                "/wui/praxis_islands.js" => (
                    "text/javascript; charset=utf-8",
                    &raw const JS,
                    &raw const JS_END,
                ),
                _ => ("application/wasm", &raw const WASM, &raw const WASM_END),
            };
            Reply::Page {
                status: "200 OK",
                kind,
                body: unsafe { std::slice::from_raw_parts(start, end.offset_from_unsigned(start)) }
                    .to_vec(),
            }
        }
        ("/", _) => {
            let search = param("q").filter(|q| !q.trim().is_empty());
            let asked = search.clone().unwrap_or_else(|| STATEMENTS.to_owned());
            html(then(served, &named_view, &toggled, at).and_then(|seen| {
                let body = listing(
                    &seen.read,
                    &named_view,
                    &keep,
                    &asked,
                    reader(served).map(|me| me.id.as_str()),
                    served.theme,
                )?;
                shell(
                    served,
                    &seen,
                    Page {
                        class: "list",
                        view: "list",
                        named_view: &named_view,
                        search: search.as_deref().unwrap_or_default(),
                        keep: &keep,
                        toggled: &toggled,
                        title: search
                            .clone()
                            .unwrap_or_else(|| format!("{}s", served.theme.words.claim)),
                        body: beside(body, &seen.end, &seen.read, ().into_any()),
                        address: &|other| {
                            format!(
                                "/?view=list{}&named={}",
                                search
                                    .as_deref()
                                    .map_or_else(String::new, |q| format!("&q={}", encode(q))),
                                encode(other)
                            )
                        },
                    },
                )
            }))
        }
        ("/log", _) => html(now(served, &named_view, &toggled).and_then(|seen| {
            let total = seen.read.actions.len();
            let at = param("at")
                .and_then(|at| at.parse::<usize>().ok())
                .map_or(total, |at| at.clamp(1, total.max(1)));
            let moment = Seen {
                read: if at == total {
                    Arc::clone(&seen.read)
                } else {
                    past(&seen, at)?
                },
                end: Arc::clone(&seen.read),
                base: Some(past(&seen, at.saturating_sub(1))?),
                trusted: seen.trusted.clone(),
                last: seen.last.clone(),
            };
            let framed = then(served, &named_view, &toggled, Some(at))?;
            let (title, drawing, rest) = log::page(
                &log::Moment {
                    named_view: &named_view,
                    keep: &keep,
                    mine: reader(served).map(|me| me.key.as_str()),
                    world: &world::world(&seen.read),
                    end: &seen.read,
                    then: &moment.read,
                    changes: &changes(&moment),
                    at,
                },
                &|id| {
                    (served.theme.card)(
                        if moment.read.claims.contains_key(id) {
                            &moment.read
                        } else {
                            &seen.read
                        },
                        id,
                        reader(served).map(|me| me.id.as_str()),
                    )
                },
                served.theme,
            );
            shell(
                served,
                &framed,
                Page {
                    class: "log",
                    view: "graph",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body: beside(drawing, &seen.read, &moment.read, rest),
                    address: &|other| format!("/?view=graph&named={}", encode(other)),
                },
            )
        })),
        (_, Some(name)) => {
            let asked = decode(name.split('/').next().unwrap_or_default());
            html(then(served, &named_view, &toggled, at).map(|seen| {
                let pane = (served.theme.pane)(&seen.end, &seen.read, scene, &asked);
                let here = format!(
                    "/?{}named={}",
                    param("view").map_or_else(String::new, |view| format!(
                        "view={}&",
                        encode(&view)
                    )),
                    encode(&named_view)
                );
                let kept = held(
                    &seen,
                    &toggled,
                    &here,
                    Some(asked.as_str()),
                    &served.theme.words,
                );
                Owner::new().with(|| {
                    view! {
                        {pane}
                        {kept}
                    }
                    .to_html()
                })
            }))
        }
        ("/work", _) => html(then(served, &named_view, &toggled, at).and_then(|seen| {
            let (title, body) = work::page(
                &seen.read,
                served.theme,
                &named_view,
                &keep,
                reader(served).map(|me| me.id.as_str()),
                &seen.trusted.order,
            );
            shell(
                served,
                &seen,
                Page {
                    class: "work",
                    view: "board",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body: beside(body, &seen.end, &seen.read, ().into_any()),
                    address: &|other| format!("/?view=board&named={}", encode(other)),
                },
            )
        })),
        ("/breakdown", _) => html(then(served, &named_view, &toggled, at).and_then(|seen| {
            let me = reader(served).map(|me| me.id.as_str());
            let read = &seen.read;
            let drawn = tree::tree(
                read,
                &tree::Words {
                    row: &|id| {
                        view! {
                            {part::badge((served.theme.status)(read, id, me))}
                            {focus::claim(id, &crate::label(read, id))}
                            <span class="text">{part::said(read, id)}</span>
                        }
                        .into_any()
                    },
                    way: &|rule, _| {
                        Some(format!(
                            "{} {}",
                            crate::label(read, rule),
                            (served.theme.status)(read, rule, me).2
                        ))
                    },
                },
            );
            shell(
                served,
                &seen,
                Page {
                    class: "breakdown",
                    view: "breakdown",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title: "the breakdown".to_owned(),
                    body: beside(
                        view! {
                            <nav class="trail">
                                <b>"breakdown"</b>
                                {format!(
                                    "each {claim} above the {premise}s of each {rule} that concludes it",
                                    claim = served.theme.words.claim,
                                    premise = served.theme.words.premise,
                                    rule = served.theme.words.rule,
                                )}
                            </nav>
                            {drawn}
                        }
                        .into_any(),
                        &seen.end,
                        read,
                        ().into_any(),
                    ),
                    address: &|other| format!("/?view=breakdown&named={}", encode(other)),
                },
            )
        })),
        ("/levels", _) => html(
            then(served, &named_view, &Toggled::default(), at).and_then(|seen| {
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
                let (title, body) = levels::page(
                    &seen.read,
                    &named_view,
                    &served.store,
                    &chosen,
                    &served.theme.words,
                )?;
                shell(
                    served,
                    &seen,
                    Page {
                        class: "levels",
                        view: "levels",
                        named_view: &named_view,
                        search: "",
                        keep: "",
                        toggled: &Toggled::default(),
                        title,
                        body,
                        address: &|other| format!("/?view=levels&named={}", encode(other)),
                    },
                )
            }),
        ),
        ("/source", _) => html(then(served, &named_view, &toggled, at).and_then(|seen| {
            let (title, body) =
                source::listing(&seen.read, &named_view, &keep, &served.theme.words);
            shell(
                served,
                &seen,
                Page {
                    class: "sources",
                    view: "sources",
                    named_view: &named_view,
                    search: "",
                    keep: &keep,
                    toggled: &toggled,
                    title,
                    body: beside(body, &seen.end, &seen.read, ().into_any()),
                    address: &|other| format!("/?view=sources&named={}", encode(other)),
                },
            )
        })),
        (_, None) => match path.strip_prefix("/source/") {
            Some(name) => {
                let name = decode(name);
                html(then(served, &named_view, &toggled, at).and_then(|seen| {
                    let (title, body) =
                        source::page(&seen.read, &named_view, &keep, &name, &served.theme.words)?;
                    shell(
                        served,
                        &seen,
                        Page {
                            class: "sources",
                            view: "sources",
                            named_view: &named_view,
                            search: "",
                            keep: &keep,
                            toggled: &toggled,
                            title,
                            body: beside(body, &seen.end, &seen.read, ().into_any()),
                            address: &|other| {
                                format!("/source/{}?named={}", encode(&name), encode(other))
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

fn respond<S>(stream: &S, status: &str, kind: &str, body: &[u8]) -> Result<(), Box<dyn Error>>
where
    for<'a> &'a S: Write,
{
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
                <style class="arrangement" inner_html=ARRANGEMENT></style>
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

fn events<S>(served: &Served, stream: &S) -> Result<(), Box<dyn Error>>
where
    S: AsFd,
    for<'a> &'a S: Read + Write,
{
    let store = open(&served.store)?;
    let file = std::fs::File::open(served.store.join(".praxis").join("praxis.db"))?;
    let queue = watching(file.as_raw_fd(), stream.as_fd().as_raw_fd())?;
    { stream }.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n",
    )?;
    let newest = || last(&store).map_err(|e| Ended::Failed(e.into()));
    let sent = |at: BTreeSet<String>| -> Result<BTreeSet<String>, Ended> {
        { stream }
            .write_all(format!("data: {}\n\n", tip(&at)).as_bytes())
            .map_err(|_| Ended::Left)
            .map(|()| at)
    };
    match newest().and_then(sent).and_then(|first| {
        std::iter::repeat(()).try_fold(first, |written, ()| match woke(&queue)? {
            Woke::Store => newest().and_then(|at| {
                if at == written {
                    Ok(written)
                } else {
                    sent(at)
                }
            }),
            Woke::Page => { stream }
                .read(&mut [0; 512])
                .map_err(|_| Ended::Left)
                .and_then(|count| {
                    if count == 0 {
                        Err(Ended::Left)
                    } else {
                        Ok(written)
                    }
                }),
            Woke::Again => Ok(written),
        })
    }) {
        Ok(_) | Err(Ended::Left) => Ok(()),
        Err(Ended::Failed(e)) => Err(e),
    }
}

fn watching(file: libc::c_int, page: libc::c_int) -> Result<OwnedFd, Box<dyn Error>> {
    let made = unsafe { libc::kqueue() };
    if made == -1 {
        return Err(format!("kqueue: {}", std::io::Error::last_os_error()).into());
    }
    let queue = unsafe { OwnedFd::from_raw_fd(made) };
    let changes = [
        libc::kevent {
            ident: usize::try_from(file)?,
            filter: libc::EVFILT_VNODE,
            flags: libc::EV_ADD | libc::EV_CLEAR,
            fflags: libc::NOTE_WRITE | libc::NOTE_EXTEND,
            data: 0,
            udata: std::ptr::null_mut(),
        },
        libc::kevent {
            ident: usize::try_from(page)?,
            filter: libc::EVFILT_READ,
            flags: libc::EV_ADD,
            fflags: 0,
            data: 0,
            udata: std::ptr::null_mut(),
        },
    ];
    called(unsafe {
        libc::kevent(
            queue.as_raw_fd(),
            changes.as_ptr(),
            libc::c_int::try_from(changes.len())?,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
        )
    })
    .map_err(|e| format!("kevent: {e}"))?;
    Ok(queue)
}

fn woke(queue: &OwnedFd) -> Result<Woke, Ended> {
    let mut got: libc::kevent = unsafe { std::mem::zeroed() };
    match (
        unsafe {
            libc::kevent(
                queue.as_raw_fd(),
                std::ptr::null(),
                0,
                &raw mut got,
                1,
                std::ptr::null(),
            )
        },
        got.filter,
    ) {
        (-1, _) => match std::io::Error::last_os_error() {
            e if e.kind() == std::io::ErrorKind::Interrupted => Ok(Woke::Again),
            e => Err(Ended::Failed(format!("kevent: {e}").into())),
        },
        (0, _) => Ok(Woke::Again),
        (_, libc::EVFILT_VNODE) => Ok(Woke::Store),
        _ => Ok(Woke::Page),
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
        ..crate::Trusted::default()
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

fn parameters(toggled: &Toggled) -> [(&'static str, &BTreeSet<String>); 6] {
    [
        ("drop", &toggled.drop),
        ("add", &toggled.add),
        ("aside", &toggled.aside),
        ("restore", &toggled.restore),
        ("goal", &toggled.goal),
        ("ungoal", &toggled.ungoal),
    ]
}

fn toggles(params: &[(String, String)]) -> Toggled {
    let listed = |name: &str| -> BTreeSet<String> {
        params
            .iter()
            .find(|(named, _)| named == name)
            .map_or("", |(_, value)| value.as_str())
            .split(',')
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect()
    };
    Toggled {
        drop: listed("drop"),
        add: listed("add"),
        aside: listed("aside"),
        restore: listed("restore"),
        goal: listed("goal"),
        ungoal: listed("ungoal"),
    }
}

fn kept(toggled: &Toggled) -> String {
    parameters(toggled)
        .into_iter()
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
    ("stated", STATEMENTS),
    (
        "top",
        "(minus stated (image premise (minus (image (converse conclusion) *) aside)))",
    ),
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
    ("aside", "(intersect * aside)"),
    (
        "not-proved",
        "(minus (image (converse reject) (image reject *)) (union accepted aside))",
    ),
    ("to-run", "(minus work-left not-proved)"),
    (
        "not-needed",
        "(minus * (union needed (union accepted (union aside not-proved))))",
    ),
];

fn named(read: View, sets: &[(&str, &str)]) -> Result<View, Box<dyn Error>> {
    sets.iter().try_fold(read, |read, (name, text)| {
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
    trusted: &crate::Trusted,
) -> Result<Arc<View>, Box<dyn Error>> {
    let basis = Box::new(Basis {
        at: at.clone(),
        trusted: trusted.clone(),
        named_views: crate::named_views(&served.home),
    });
    let (answer, answered) = channel();
    served
        .kept
        .send(Kept::Find(basis.clone(), answer))
        .map_err(|e| e.to_string())?;
    let view = answered.recv()?.map_or_else(
        || {
            [&grid::SETS[..], &maps::SETS[..], &text::SETS[..]]
            .into_iter()
            .try_fold(
                named(
                    crate::designs::relations(crate::composers::relations(
                        crate::parts::relations(crate::forecasts::relations(
                            crate::related(
                                crate::logic::relations(crate::read(store, at, trusted)?),
                                grid::RELATIONS.map(|name| (name, BTreeSet::new())),
                            ),
                        )),
                    )),
                    &SETS,
                )?,
                named,
            )
            .map(Arc::new)
        },
        Ok,
    )?;
    served
        .kept
        .send(Kept::Keep(basis, Arc::clone(&view)))
        .map_err(|e| e.to_string())?;
    Ok(view)
}

fn earlier(
    served: &Served,
    seen: &Seen,
    toggled: &Toggled,
    count: usize,
) -> Result<Arc<View>, Box<dyn Error>> {
    folded(
        served,
        &open(&served.store)?,
        &log::frontier(seen.read.actions.get(..count).unwrap_or_default()),
        &crate::joined(
            &crate::parted(&seen.trusted, &members(&toggled.drop)),
            &members(&toggled.add),
        ),
    )
}

fn keyed(
    served: &Served,
    seen: &Seen,
    toggled: &Toggled,
    key: &str,
) -> Result<Arc<View>, Box<dyn Error>> {
    folded(
        served,
        &open(&served.store)?,
        &log::frontier(&seen.read.actions),
        &crate::Trusted {
            keys: BTreeSet::from([key.to_owned()]),
            ..crate::joined(
                &crate::parted(&seen.trusted, &members(&toggled.drop)),
                &members(&toggled.add),
            )
        },
    )
}

fn shown(view: &str) -> String {
    std::path::Path::new(view).file_name().map_or_else(
        || view.to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn now(served: &Served, named_view: &str, toggled: &Toggled) -> Result<Seen, Box<dyn Error>> {
    let store = open(&served.store)?;
    let at = last(&store)?;
    let source = if named_view == shown(&served.view) {
        served.view.as_str()
    } else {
        named_view
    };
    let named = crate::trusted(&served.home, source, &served.me)?;
    let unshifted = folded(served, &store, &at, &named)?;
    let trusted = shifted(&unshifted, &named, toggled)?;
    let changed = crate::joined(
        &crate::parted(&trusted, &members(&toggled.drop)),
        &members(&toggled.add),
    );
    let read = folded(served, &store, &at, &changed)?;
    let base = if changed == trusted {
        None
    } else {
        Some(folded(served, &store, &at, &trusted)?)
    };
    Ok(Seen {
        end: Arc::clone(&read),
        read,
        base,
        trusted,
        last: tip(&at),
    })
}

fn then(
    served: &Served,
    named_view: &str,
    toggled: &Toggled,
    at: Option<usize>,
) -> Result<Seen, Box<dyn Error>> {
    let seen = now(served, named_view, toggled)?;
    let total = seen.read.actions.len();
    match at.map(|at| at.clamp(1, total.max(1))) {
        Some(at) if at < total => {
            let read = earlier(served, &seen, toggled, at)?;
            let base = seen
                .base
                .as_ref()
                .map(|_| -> Result<Arc<View>, Box<dyn Error>> {
                    folded(
                        served,
                        &open(&served.store)?,
                        &log::frontier(seen.read.actions.get(..at).unwrap_or_default()),
                        &seen.trusted,
                    )
                })
                .transpose()?;
            Ok(Seen { read, base, ..seen })
        }
        Some(_) | None => Ok(seen),
    }
}

fn shifted(
    read: &View,
    trusted: &crate::Trusted,
    toggled: &Toggled,
) -> Result<crate::Trusted, String> {
    let claims = |names: &BTreeSet<String>| -> Result<BTreeSet<String>, String> {
        names.iter().map(|name| crate::named(read, name)).collect()
    };
    Ok(crate::joined(
        &crate::parted(
            trusted,
            &crate::Trusted {
                aside: claims(&toggled.restore)?,
                goals: claims(&toggled.ungoal)?,
                ..crate::Trusted::default()
            },
        ),
        &crate::Trusted {
            aside: claims(&toggled.aside)?,
            goals: claims(&toggled.goal)?,
            ..crate::Trusted::default()
        },
    ))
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

fn caused(read: &View, cause: &Cause, words: &theme::Vocabulary) -> String {
    let label = |id: &str| crate::label(read, id);
    let machine_named = |machine: &str| format!("the {} {}", words.machine, crate::abbrev(machine));
    match cause {
        Cause::Sign { claim, machine } => {
            format!("the run of {} on {}", machine_named(machine), label(claim))
        }
        Cause::Machine { claim, machine } => {
            format!("{}, which ran on {}", machine_named(machine), label(claim))
        }
        Cause::Key {
            claim,
            machine,
            key,
        } => format!(
            "the {} {}, which signed the run of {} on {}",
            words.key,
            crate::abbrev(key),
            machine_named(machine),
            label(claim)
        ),
        Cause::Aside { claim } => format!("{} is {}", label(claim), words.aside),
    }
}

fn reader(served: &Served) -> Option<&crate::Person> {
    match use_context::<part::Still>() {
        Some(_) => None,
        None => served.me.as_ref().ok(),
    }
}

fn panel(
    served: &Served,
    seen: &Seen,
    named_view: &str,
    toggled: &Toggled,
    changes: &[(Change, Worse)],
    here: &dyn Fn(&Toggled) -> String,
    switch: &dyn Fn(&str) -> String,
) -> AnyView {
    let still = use_context::<part::Still>().is_some();
    let read = &seen.read;
    let trusted = entries(&seen.trusted);
    let called = part::visible(named_view);
    let named_views: Vec<(String, BTreeSet<String>)> = crate::named_views(&served.home)
        .into_iter()
        .filter(|_| !still)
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
                    Type::Sign { machine, .. } => Some(format!("machine:{machine}")),
                    Type::Claim { .. } => None,
                })
        })
        .collect();
    let known: BTreeSet<&String> = trusted
        .iter()
        .chain(named_views.iter().flat_map(|(_, set)| set.iter()))
        .chain(&named)
        .collect();
    let me = reader(served);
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
                    ..toggled.clone()
                }
            } else {
                Toggled {
                    add: flipped(&toggled.add),
                    ..toggled.clone()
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
                    (Type::Claim { .. } | Type::Sign { .. }, _) => false,
                })
                .count();
            let words = &served.theme.words;
            let (named_as, signs) = match kind {
                "machine" => (words.machine, crate::plural(count, words.sign)),
                _ => (words.key, crate::plural(count, words.action)),
            };
            let mine = match me {
                Some(me) if me.id == id || me.key == id => Some(format!(" · your {named_as}")),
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

            let state = if on { "on" } else { "off" };
            let mark = on.then_some("✓");
            view! {
                <a class=format!("member {state}") href=(!still).then(|| part::to(href))>
                    <span class="box">{mark}</span>
                    <span class="what">
                        <span>{format!("{named_as} ")}<code>{abbrev}</code>{mine}</span>
                        <span class="note">{signs}{(!still).then(|| format!(" · {among}"))}</span>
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
                ..toggled.clone()
            });
            view! {
                <a class="pill" href=part::to(href)>
                    {format!("+ {}", part::visible(other))}
                </a>
            }
            .into_any()
        })
        .collect();
    let unchanged = Toggled {
        drop: BTreeSet::new(),
        add: BTreeSet::new(),
        ..toggled.clone()
    };
    let reset = (unchanged != *toggled).then(|| {
        view! {
            <a class="pill reset" href=part::to(here(&unchanged))>
                {format!("back to the named view {called}")}
            </a>
        }
    });
    let listed: Vec<AnyView> = CHANGES
        .iter()
        .zip(served.theme.changed)
        .filter_map(|((change, class, icon), words)| {
            let these: Vec<&Worse> = changes
                .iter()
                .filter(|(other, _)| other == change)
                .map(|(_, worse)| worse)
                .collect();
            let items: Vec<AnyView> = these
                .iter()
                .map(|worse| {
                    let label = crate::label(read, &worse.claim);
                    let href = focus::on(&label);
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
                            "the {} {}, which ran on {named}",
                            served.theme.words.machine,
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
                                    .map(|cause| caused(read, cause, &served.theme.words)),
                            )
                            .collect::<Vec<_>>()
                            .join("; "),
                    );
                    view! {
                        <li>
                            <a href=href data-claim data-key=worse.claim.clone()>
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
                        {part::mark(icon)}
                        {format!("{} {words}", these.len())}
                    </h4>
                    <ul class=format!("changes {class}")>{items}</ul>
                }
                .into_any()
            })
        })
        .collect();
    let shown = &called;
    let theme::Vocabulary {
        claim,
        machine,
        key,
        ..
    } = served.theme.words;
    let summary = match (still, seen.base.is_some(), changes.is_empty()) {
        (true, ..) => format!(
            "The written pages show the store in the view's file {shown}, which trusts each {machine} and each {key} that is checked here."
        ),
        (false, false, _) => format!(
            "The pages show the store in the named view {shown}. Uncheck {} or {} that the named view trusts, or check one that it does not, to see which {claim}s that change makes worse and which it makes better. The named view itself does not change.",
            theme::a(machine),
            theme::a(key),
        ),
        (false, true, true) => format!("This change of trust makes no {claim} worse or better."),
        (false, true, false) => {
            format!(
                "This change of trust makes these {claim}s worse and better, each with its cause."
            )
        }
    };
    let changed = (unchanged != *toggled).then(|| {
        view! {
            <span class="changed" title="the pages trust a changed set of machines and keys">
                "trust changed"
            </span>
        }
    });
    let choices: Vec<AnyView> = named_views
        .iter()
        .map(|(other, _)| other.clone())
        .chain([named_view.to_owned()])
        .collect::<BTreeSet<String>>()
        .iter()
        .filter(|_| !still)
        .map(|other| {
            let class = if other == named_view { "pill on" } else { "pill" };
            view! {
                <a class=class href=part::to(switch(other))>
                    {part::visible(other)}
                </a>
            }
            .into_any()
        })
        .collect();
    view! {
        <details class="menu trustbox">
            <summary>"trust"{changed}</summary>
            <section class="trust drop">
                <h3>
                    {format!("Trust: the {machine}s and the {key}s of the named view {shown}")}
                </h3>
                <p class="summary">{summary}</p>
                {listed}
                <div class="pills named-views">{choices}</div>
                <div class="pills">{reset}{compare}</div>
                <div class="members">{rows}</div>
            </section>
        </details>
    }
    .into_any()
}

fn aimed(end: &View, goals: &BTreeSet<String>, toggled: &Toggled, id: &str, label: &str) -> Toggled {
    let naming = |entry: &String| crate::named(end, entry).ok().as_deref() == Some(id);
    let without = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter().filter(|entry| !naming(entry)).cloned().collect()
    };
    let with = |set: &BTreeSet<String>| -> BTreeSet<String> {
        set.iter().cloned().chain([label.to_owned()]).collect()
    };
    match (
        goals.contains(id),
        toggled.goal.iter().any(naming),
        toggled.ungoal.iter().any(naming),
    ) {
        (true, true, _) => Toggled {
            goal: without(&toggled.goal),
            ..toggled.clone()
        },
        (true, false, _) => Toggled {
            ungoal: with(&toggled.ungoal),
            ..toggled.clone()
        },
        (false, _, true) => Toggled {
            ungoal: without(&toggled.ungoal),
            ..toggled.clone()
        },
        (false, _, false) => Toggled {
            goal: with(&toggled.goal),
            ..toggled.clone()
        },
    }
}

fn held(
    seen: &Seen,
    toggled: &Toggled,
    here: &str,
    focus: Option<&str>,
    words: &theme::Vocabulary,
) -> AnyView {
    let linked = use_context::<part::Still>().is_none();
    let end: &View = &seen.end;
    let control = |text: String, next: &Toggled| -> Option<AnyView> {
        linked.then(|| {
            view! {
                <a class="pill" href=part::to(format!("{here}{}", kept(next)))>
                    {text}
                </a>
            }
            .into_any()
        })
    };
    let focused: Option<(String, String)> = focus
        .and_then(|asked| crate::named(end, asked).ok())
        .map(|id| (crate::label(end, &id), id));
    let row = |id: &String, control: Option<AnyView>| -> AnyView {
        view! {
            <li>
                {focus::claim(id, &crate::label(end, id))}
                <span class="said">{part::said(end, id)}</span>
                {control}
            </li>
        }
        .into_any()
    };
    let asides: Vec<&String> = end
        .order
        .iter()
        .filter(|id| seen.trusted.aside.contains(*id))
        .collect();
    let goals: Vec<&String> = end
        .order
        .iter()
        .filter(|id| seen.trusted.goals.contains(*id))
        .collect();
    let flip = |id: &str| reading::flipped(end, end, toggled, id, &crate::label(end, id));
    let aim = |id: &str| aimed(end, &seen.trusted.goals, toggled, id, &crate::label(end, id));
    let aside_rows: Vec<AnyView> = asides
        .iter()
        .map(|id| row(id, control("restore".to_owned(), &flip(id))))
        .collect();
    let goal_rows: Vec<AnyView> = goals
        .iter()
        .map(|id| row(id, control("remove".to_owned(), &aim(id))))
        .collect();
    let aside_focus = focused
        .as_ref()
        .filter(|(_, id)| !seen.trusted.aside.contains(id))
        .and_then(|(label, id)| control(format!("set aside {label}"), &flip(id)))
        .map(|control| view! { <p class="onfocus">{control}</p> });
    let goal_focus = focused
        .as_ref()
        .filter(|(_, id)| !seen.trusted.goals.contains(id))
        .and_then(|(label, id)| control(format!("add {label}"), &aim(id)))
        .map(|control| view! { <p class="onfocus">{control}</p> });
    let moved = [
        &toggled.aside,
        &toggled.restore,
        &toggled.goal,
        &toggled.ungoal,
    ]
    .iter()
    .any(|set| !set.is_empty())
    .then(|| {
        view! {
            <span
                class="changed"
                title="the pages set claims aside, restore them, or change the goals of the named view"
            >
                "view changed"
            </span>
        }
    });
    let chip = focus.filter(|asked| !asked.is_empty()).map(|asked| {
        let clear = linked.then(|| {
            view! {
                <a
                    href=part::unfocused(format!("{here}{}", kept(toggled)))
                    data-onto=""
                    title="put the focus on no claim"
                >
                    "×"
                </a>
            }
        });
        view! {
            <span class="focused onfocus">
                {format!("focus {} ", part::visible(asked))}
                {clear}
            </span>
        }
    });
    let none = |rows: &[AnyView], said: String| {
        rows.is_empty()
            .then(|| view! { <p class="note">{said}</p> })
    };
    let no_aside = none(
        &aside_rows,
        format!("No {} is {}.", words.claim, words.aside),
    );
    let no_goal = none(&goal_rows, format!("The view has no {}.", words.goals));
    view! {
        <div class="held">
            <details class="menu asides">
                <summary>{words.aside}" "<b>{asides.len()}</b></summary>
                <div class="drop">
                    {aside_focus}
                    {no_aside}
                    <ul class="nots">{aside_rows}</ul>
                </div>
            </details>
            <details class="menu goals">
                <summary>{words.goals}" "<b>{goals.len()}</b></summary>
                <div class="drop">
                    {goal_focus}
                    {no_goal}
                    <ul class="nots">{goal_rows}</ul>
                </div>
            </details>
            {moved}
            {chip}
        </div>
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
            "open" => !member("accepted") && !member("aside"),
            set => member(set),
        })
        .collect()
}

fn tone(marks: &[Word]) -> &'static str {
    marks.first().map_or("open", |mark| mark.0)
}

fn noun(read: &View, claims: &[&String], word: &'static str) -> &'static str {
    if claims.iter().all(|id| {
        read.claims
            .get(*id)
            .is_some_and(|entry| entry.premises.is_empty())
    }) {
        word
    } else {
        "claim"
    }
}

const FEW: usize = 8;

fn status(read: &View, id: &str, _: Option<&str>) -> Word {
    let member = |set: &str| {
        read.sets
            .get(set)
            .is_some_and(|members| members.contains(id))
    };
    [
        (member("contradiction"), WORDS[0]),
        (member("contested"), WORDS[1]),
        (member("accepted"), WORDS[2]),
        (member("aside"), WORDS[4]),
        (member("not-proved"), ("rejected", "✗", "not proved")),
        (member("to-run"), ("ready", "▸", "work left")),
        (member("not-needed"), ("none", "∅", "not needed")),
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

fn card(read: &View, id: &str, me: Option<&str>, theme: &Theme) -> AnyView {
    let now = (theme.status)(read, id, me);
    let every = badges(read, id)
        .iter()
        .map(|(_, _, words)| *words)
        .collect::<Vec<_>>()
        .join(", ");
    let label = crate::label(read, id);
    view! {
        <a
            class=format!("item {}", now.0)
            href=focus::on(&label)
            data-claim
            data-key=id.to_owned()
            title=every
        >
            <span class="head">
                <span class="px">{label.clone()}</span>
                {part::badge(now)}
            </span>
            <span class="text">{part::said(read, id)}</span>
        </a>
    }
    .into_any()
}

fn machine(read: &View, id: &str, named_view: &str, keep: &str) -> AnyView {
    let q = encode(&format!(
        "(union (image (converse accept) \"{id}\") (image (converse reject) \"{id}\"))"
    ));
    view! {
        <a
            class="item machine"
            href=part::to(format!("/?view=list&q={q}&named={}{keep}", encode(named_view)))
        >
            <span class="head">
                <span class="px">{format!("machine {}", crate::abbrev(id))}</span>
            </span>
            <span class="text">{part::visible(&crate::counted(read, id))}</span>
        </a>
    }
    .into_any()
}

fn value(read: &View, id: &str, named_view: &str, keep: &str, claim: &str) -> AnyView {
    let literal = format!("\"{}\"", id.replace('\\', "\\\\").replace('"', "\\\""));
    let relations: Vec<AnyView> = read
        .relations
        .iter()
        .filter_map(|(name, pairs)| {
            let count = pairs.iter().filter(|(_, to)| to == id).count();
            (count > 0).then(|| {
                let q = encode(&format!("(image (converse {name}) {literal})"));
                view! {
                    <a
                        href=part::to(
                            format!("/?view=list&q={q}&named={}{keep}", encode(named_view)),
                        )
                    >
                        {format!("the {name} of {}", crate::plural(count, claim))}
                    </a>
                }
                .into_any()
            })
        })
        .collect();
    view! {
        <div class="item value">
            <span class="head">
                <span class="px">{part::visible(id)}</span>
            </span>
            <span class="text">{part::joined(relations, ", ")}</span>
        </div>
    }
    .into_any()
}

fn listing(
    read: &View,
    named_view: &str,
    keep: &str,
    asked: &str,
    me: Option<&str>,
    theme: &Theme,
) -> Result<AnyView, Box<dyn Error>> {
    let theme::Vocabulary {
        claim,
        machine: runner,
        ..
    } = theme.words;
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
    let claimed: Vec<&String> = members
        .iter()
        .filter(|id| read.claims.contains_key(*id))
        .collect();
    let kind = noun(read, &claimed, claim);
    let claims = claimed.len();
    let valued: BTreeSet<&String> = read
        .relations
        .values()
        .flatten()
        .flat_map(|(from, to)| [from, to])
        .filter(|member| !read.claims.contains_key(*member))
        .collect();
    let values = members.iter().filter(|id| valued.contains(id)).count();
    let count = [
        Some(crate::plural(claims, kind)),
        (claims + values < members.len())
            .then(|| crate::plural(members.len() - claims - values, runner)),
        (values > 0).then(|| crate::plural(values, "value")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" and ");
    let narrowed = theme.tiles.iter().find_map(|tile| {
        term.strip_prefix("(intersect ")
            .and_then(|rest| rest.strip_suffix(&format!(" {})", tile.term)))
            .map(|base| (tile.set, base.to_owned()))
    });
    let base = narrowed
        .as_ref()
        .map_or_else(|| term.clone(), |(_, base)| base.clone());
    let chips: Vec<AnyView> = std::iter::once(("all", "", "all", base.clone()))
        .chain(theme.tiles.iter().map(|tile| {
            (
                tile.set,
                tile.icon,
                tile.words,
                format!("(intersect {base} {})", tile.term),
            )
        }))
        .filter(|_| use_context::<part::Still>().is_none())
        .map(|(set, icon, words, narrow)| {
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
                    href=part::to(
                        format!(
                            "/?view=list&q={}&named={}{keep}",
                            encode(&narrow),
                            encode(named_view)
                        ),
                    )
                    title=part::visible(&narrow)
                >
                    {part::mark(icon)}
                    {words}
                    <b>{counted}</b>
                </a>
            }
            .into_any()
        })
        .collect();
    let caption = if term == STATEMENTS {
        theme.words.listed.to_owned()
    } else {
        format!("The {kind}s that the query selects")
    };
    let cards: Vec<AnyView> = members
        .iter()
        .map(|id| match (read.claims.contains_key(id), valued.contains(&id)) {
            (true, _) => card(read, id, me, theme),
            (false, true) => value(read, id, named_view, keep, claim),
            (false, false) => machine(read, id, named_view, keep),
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
            <p class="hint">{format!("↑ ↓ to move, Enter to read the {claim}, / to search")}</p>
        </section>
    }
    .into_any())
}

fn shell(served: &Served, seen: &Seen, page: Page<'_>) -> Result<String, Box<dyn Error>> {
    let read = &seen.read;
    let named_view = part::visible(page.named_view);
    let named_q = encode(page.named_view);
    let keep = page.keep;
    let tiles = served
        .theme
        .tiles
        .iter()
        .map(|tile| {
            let theme::Tile {
                set,
                icon,
                words,
                term,
            } = *tile;
            let count = query(read, &term.parse::<Term>()?)?.len();
            let zero = if count == 0 { " zero" } else { "" };
            Ok(view! {
                <a
                    class=format!("tile {set}{zero}")
                    href=part::to(format!("/?view=list&q={}&named={named_q}{keep}", encode(term)))
                    title=term
                >
                    <span class="label">{part::mark(icon)}{words}</span>
                    <span class="value">{count}</span>
                    <span class="term">{term}</span>
                </a>
            }
            .into_any())
        })
        .collect::<Result<Vec<AnyView>, Box<dyn Error>>>()?;
    let item = |words: String, href: String, on: bool| -> AnyView {
        view! {
            <a class=if on { "on" } else { "" } href=href aria-current=on.then_some("page")>
                {words}
            </a>
        }
        .into_any()
    };
    let hidden: Vec<AnyView> = parameters(page.toggled)
        .into_iter()
        .filter(|(_, set)| !set.is_empty())
        .map(|(name, set)| {
            let value = part::visible(&set.iter().cloned().collect::<Vec<_>>().join(","));
            view! { <input type="hidden" name=name value=value/> }.into_any()
        })
        .collect();
    let class = page.class;
    let named = |folder: &PathBuf| {
        folder.strip_prefix(&served.home).map_or_else(
            |_| folder.display().to_string(),
            |rest| format!("~/{}", rest.display()),
        )
    };
    let still = use_context::<part::Still>();
    let up = use_context::<part::Up>().map_or_else(String::new, |up| up.0);
    let (at, total) = (read.actions.len(), seen.end.actions.len());
    let stepping = still
        .as_ref()
        .map_or(part::Positions::Each, |still| still.positions);
    let position = |name: &str| match &still {
        Some(still)
            if stepping == part::Positions::Each
                && at < total
                && (name == "graph" || name == still.first) =>
        {
            format!("&at={at}")
        }
        Some(_) | None => String::new(),
    };
    let within: String = part::filed(&format!("/?view={}{}", page.view, position(page.view)))
        .1
        .iter()
        .map(|part| format!("{part}/"))
        .collect();
    let out = still.as_ref().map_or_else(String::new, |still| {
        format!("{up}{}", "../".repeat(still.shelf.matches('/').count()))
    });
    let viewing = |view: &str| {
        if page.named_view == shown(&served.view) {
            shown(view)
        } else {
            page.named_view.to_owned()
        }
    };
    let (label, stores): (String, Vec<AnyView>) = match &still {
        Some(still) => (
            part::visible(&still.label),
            still
                .stores
                .iter()
                .map(|(label, folder)| {
                    item(
                        part::visible(label),
                        format!("{out}../{folder}/"),
                        *label == still.label,
                    )
                })
                .chain([view! { <a href=format!("{out}../")>"all stores"</a> }.into_any()])
                .collect(),
        ),
        None => (
            served
                .stores
                .iter()
                .find(|(_, folder, _)| *folder == served.store)
                .map_or_else(|| named(&served.store), |(name, ..)| part::visible(name)),
            served
                .stores
                .iter()
                .zip(0..)
                .map(|((name, folder, view), at)| {
                    item(
                        part::visible(name),
                        format!(
                            "/?named={}{}",
                            encode(&viewing(view)),
                            if at == 0 {
                                String::new()
                            } else {
                                format!("&store={}", encode(name))
                            }
                        ),
                        *folder == served.store,
                    )
                })
                .collect(),
        ),
    };
    let whole = still
        .is_none()
        .then(|| part::visible(&named(&served.store)));
    let tabs: Vec<AnyView> = offered(served)
        .into_iter()
        .filter(|name| still.is_none() || *name != "levels")
        .map(|name| {
            item(
                name.to_owned(),
                part::to(format!("/?view={name}&named={named_q}{keep}{}", position(name))),
                name == page.view,
            )
        })
        .collect();
    let base = (page.address)(page.named_view);
    let plain = served.theme.name == RAW.name;
    let words = match (served.first, &still) {
        (None, _) => view! {
            <span class="wording on" title="this store is read in the raw words">
                "raw words"
            </span>
        }
        .into_any(),
        (Some(_), shelved) => {
            let href = if shelved.is_some() {
                format!("{out}{}{within}", if plain { "" } else { "raw/" })
            } else {
                let flipped: String = served
                    .chosen
                    .iter()
                    .filter(|(name, _)| *name != "words" && part::asked(&base, name).is_none())
                    .map(|(name, value)| format!("&{name}={}", encode(value)))
                    .chain((!plain).then(|| "&words=raw".to_owned()))
                    .collect();
                format!("{base}{keep}{flipped}")
            };
            view! {
                <a
                    class=if plain { "wording on" } else { "wording" }
                    href=href
                    role="switch"
                    aria-checked=if plain { "true" } else { "false" }
                    title="read this store in the raw words, or in the words of its own view"
                >
                    "raw words"
                </a>
            }
            .into_any()
        }
    };
    let scrub = match (&still, stepping) {
        (Some(still), part::Positions::End) => {
            let first = &still.first;
            let moment = if at < total {
                format!("&at={at}")
            } else {
                String::new()
            };
            let said = if at < total {
                format!("{at} / {total}")
            } else {
                "written at the end".to_owned()
            };
            view! {
                <nav class="scrub" aria-label="position in the log">
                    <span class="written">{said}</span>
                    <a
                        href=part::to(format!("/?view={first}&named={named_q}{moment}"))
                        title=format!("the view {first} is written at each action")
                    >
                        {format!("{first} at action {at}")}
                    </a>
                </nav>
            }
            .into_any()
        }
        (Some(_), part::Positions::Each) | (None, _) => {
            let moved = |to_at: usize| part::to(format!("{base}{keep}&at={to_at}"));
            let step = |to_at: Option<usize>, way: &'static str, title: &'static str| -> AnyView {
                match to_at {
                    Some(to_at) => view! {
                        <a href=moved(to_at) data-step=way title=title>
                            {part::mark("▸")}
                        </a>
                    }
                    .into_any(),
                    None => view! {
                        <span data-step=way title=title>
                            {part::mark("▸")}
                        </span>
                    }
                    .into_any(),
                }
            };
            let play = if total > 1 {
                view! {
                    <a
                        class="play"
                        href=moved(if at < total { at + 1 } else { 1 })
                        title="play the actions in order"
                    >
                        <span class="off">{part::mark("▶")}"play"</span>
                        <span class="on">{part::mark("❚❚")}"pause"</span>
                    </a>
                }
                .into_any()
            } else {
                view! {
                    <span class="play">
                        <span class="off">{part::mark("▶")}"play"</span>
                    </span>
                }
                .into_any()
            };
            let positions = still
                .as_ref()
                .map(|_| format!("{}at/", part::written(&format!("{base}{keep}"))));
            view! {
                <nav class="scrub" aria-label="position in the log" data-at=positions>
                    {step((at > 1).then(|| at - 1), "-1", "the action before")}
                    {play}
                    {step((at < total).then(|| at + 1), "1", "the action after")}
                    <input
                        type="range"
                        min="1"
                        max=total
                        value=at
                        aria-label="the number of actions shown"
                    />
                    <span class="at">{format!("{at} / {total}")}</span>
                </nav>
            }
            .into_any()
        }
    };
    let trust = panel(
        served,
        seen,
        page.named_view,
        page.toggled,
        &changes(seen),
        &|other| format!("{base}{}", kept(other)),
        page.address,
    );
    let kept_here = held(
        seen,
        page.toggled,
        &base,
        served
            .chosen
            .iter()
            .find(|(name, _)| *name == "focus")
            .map(|(_, focus)| focus.as_str()),
        &served.theme.words,
    );
    let (icon, root, events) = match &still {
        Some(_) => (format!("{out}../mark.svg"), format!("{out}.."), None),
        None => (
            "/mark.svg".to_owned(),
            String::new(),
            Some(part::to("/events".to_owned())),
        ),
    };
    let asking = still.is_none().then(|| {
        view! {
            <form class="search" action="/" method="get">
                <praxis_islands::Search
                    value=part::visible(page.search)
                    kept=format!("&view=list&named={named_q}{}", part::chosen())
                    placeholder=served.theme.search.to_owned()
                />
                <input type="hidden" name="view" value="list"/>
                <input type="hidden" name="named" value=named_view.clone()/>
                {part::hidden()}
                {hidden}
            </form>
        }
    });
    let document = view! {
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                "\n"
                <title>{format!("{} · Praxis", part::visible(&page.title))}</title>
                <link rel="icon" href=icon/>
                <style inner_html=CSS></style>
                <style class="arrangement" inner_html=ARRANGEMENT></style>
                <style
                    class="theme"
                    inner_html=served.first.map_or("", |own| own.theme.sheet)
                ></style>
                <HydrationScripts
                    options=leptos::config::LeptosOptions::builder()
                        .output_name("praxis_islands")
                        .site_pkg_dir("wui")
                        .build()
                    islands=true
                    root=root
                />
            </head>
            "\n"
            <body class=class.to_owned() data-last=seen.last.clone() data-events=events>
                "\n"
                <div class="sprite" inner_html=include_str!("wui/marks.svg")></div>
                <header>
                    <div class="bar">
                        <a class="brand" href=part::to(format!("/?named={named_q}"))>
                            <span class="mark light" inner_html=MARK></span>
                            <span class="mark dark" inner_html=MARK_DARK></span>
                            "Praxis"
                        </a>
                        <details class="menu stores">
                            <summary title=whole>{label}</summary>
                            <div class="drop">{stores}</div>
                        </details>
                        <nav class="views" aria-label="views">
                            {tabs}
                        </nav>
                        {words}
                    </div>
                    "\n"
                    <div class="bar controls">{scrub}{trust}{kept_here}{asking}</div>
                </header>
                "\n"
                <nav class="tiles" aria-label="counts">
                    {tiles}
                </nav>
                "\n"
                <main>{page.body}</main>
                "\n"
                <praxis_islands::Page/>
            </body>
        </html>
    };
    Ok(format!(
        "<!doctype html>\n{}",
        Owner::new().with(|| document.to_html())
    ))
}

const CSS: &str = include_str!("wui/style.css");
const ARRANGEMENT: &str = include_str!("wui/arrangement.css");
