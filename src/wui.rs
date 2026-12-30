use praxis_core::{discover, entries, framed, hex, open};
use praxis_scene::{
    Marks, Order, Render, State, Surface, camera, decode, encode, opening, printed, probe, renders,
    scene, sheets, summary, world,
};
use std::collections::BTreeSet;
use std::env;
use std::error::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const TOKENS: &str = include_str!("wui/tokens.css");

pub const SHEETS: [&str; 2] = [
    concat!(include_str!("wui/tokens.css"), include_str!("wui/style.css")),
    include_str!("wui/arrangement.css"),
];

pub const MARKS: [&str; 2] = [
    include_str!("../brand/mark.svg"),
    include_str!("../brand/mark-dark.svg"),
];

const HTML: &str = "text/html; charset=utf-8";

const TEXT: &str = "text/plain; charset=utf-8";

const USAGE: &str = "usage: praxis wui [--store DIR]... [--view NAME]... \
                     [--port PORT] [--site DIR] [--scene ADDRESS [--from ADDRESS] \
                     [--probe CHANGE] [--room WIDTHxHEIGHT]] [--measure]";

const APPLICATION: [&str; 5] = [
    "index.html",
    "praxis_islands.js",
    "praxis_islands_bg.wasm",
    "stores",
    "renders",
];

#[derive(Clone, Debug, Default)]
struct Options {
    stores: Vec<String>,
    views: Vec<String>,
    port: Option<String>,
    site: Option<String>,
    scene: Option<String>,
    from: Option<String>,
    probe: Option<String>,
    room: Option<String>,
    measure: Option<()>,
}

#[derive(Clone, Debug)]
struct Served {
    name: String,
    store: PathBuf,
    view: String,
}

struct Site {
    stores: Vec<Served>,
    hosts: [String; 2],
    render: fn(&Path) -> Vec<String>,
    wrote: fn(&Path, &str),
    pages: &'static [Surface],
    starts: &'static [&'static str],
}

enum Reply {
    Page {
        status: &'static str,
        kind: &'static str,
        body: Vec<u8>,
    },
    Events {
        served: Served,
        after: usize,
    },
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

struct Connection {
    stream: std::fs::File,
    hosts: [String; 2],
}

fn options(args: &[String], parsed: Options) -> Result<Options, String> {
    match args {
        [] => Ok(parsed),
        [flag, rest @ ..] if flag == "--measure" => options(
            rest,
            Options {
                measure: Some(()),
                ..parsed
            },
        ),
        [flag, value, rest @ ..] => {
            let more = |held: &[String]| [held, std::slice::from_ref(value)].concat();
            let named = Some(value.clone());
            match flag.as_str() {
                "--store" => Some(Options {
                    stores: more(&parsed.stores),
                    ..parsed
                }),
                "--view" => Some(Options {
                    views: more(&parsed.views),
                    ..parsed
                }),
                "--port" => Some(Options {
                    port: named,
                    ..parsed
                }),
                "--site" => Some(Options {
                    site: named,
                    ..parsed
                }),
                "--scene" => Some(Options {
                    scene: named,
                    ..parsed
                }),
                "--from" => Some(Options {
                    from: named,
                    ..parsed
                }),
                "--probe" => Some(Options {
                    probe: named,
                    ..parsed
                }),
                "--room" => Some(Options {
                    room: named,
                    ..parsed
                }),
                _ => None,
            }
            .map_or_else(|| Err(USAGE.to_owned()), |parsed| options(rest, parsed))
        }
        _ => Err(USAGE.to_owned()),
    }
}

pub fn main(
    args: &[String],
    render: fn(&Path) -> Vec<String>,
    wrote: fn(&Path, &str),
    pages: &'static [Surface],
    starts: &'static [&'static str],
) -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        let start = env::current_dir()?;
        let options = options(args, Options::default())?;
        let port = options
            .port
            .as_deref()
            .map_or(Ok(0), str::parse::<u16>)
            .map_err(|e| format!("--port: {e}"))?;
        let sought: Vec<Vec<PathBuf>> = match options.stores.as_slice() {
            [] => vec![Vec::new()],
            stores => stores
                .iter()
                .map(|store| vec![start.join(store)])
                .collect(),
        };
        let (folders, lacking): (Vec<PathBuf>, Vec<String>) = sought
            .iter()
            .map(|named| {
                discover(
                    &start,
                    named,
                    |dir| (vec![dir.to_owned()], Vec::new()),
                    |said| (Vec::new(), vec![said]),
                )
            })
            .fold(
                (Vec::new(), Vec::new()),
                |(folders, lacking), (found, said)| {
                    ([folders, found].concat(), [lacking, said].concat())
                },
            );
        if let [said, ..] = lacking.as_slice() {
            return Err(Box::<dyn Error>::from(said.clone()));
        }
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
        let stores: Vec<Served> = folders
            .iter()
            .zip(&views)
            .map(|(folder, view)| Served {
                name: folder.file_name().map_or_else(
                    || "store".to_owned(),
                    |name| name.to_string_lossy().into_owned(),
                ),
                store: folder.clone(),
                view: view.clone(),
            })
            .collect();
        if let Some(twice) = stores.iter().find(|served| {
            stores
                .iter()
                .filter(|other| other.name == served.name)
                .count()
                > 1
        }) {
            return Err(format!(
                "two stores are in folders named {}: the application names a store by its \
                 folder's name, so serve them apart, or rename one folder",
                twice.name
            )
            .into());
        }
        let site = |hosts: [String; 2]| Site {
            stores: stores.clone(),
            hosts,
            render,
            wrote,
            pages,
            starts,
        };
        let quiet = || site([String::new(), String::new()]);
        if let Some(out) = &options.site {
            return written(&start.join(out), &quiet()).map(|lines| {
                lines.iter().for_each(|line| println!("praxis wui: {line}"));
                println!("praxis wui: wrote {}", start.join(out).display());
            });
        }
        if let Some(address) = &options.scene {
            return shown(&quiet(), &options, address).map(|text| print!("{text}"));
        }
        if options.measure.is_some() {
            return measured(&quiet(), &Instant::now).map(|lines| {
                lines.iter().for_each(|line| println!("praxis wui: {line}"));
            });
        }
        if let Some(connection) = connected()? {
            return answer(&site(connection.hosts), &connection.stream);
        }
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        let address = listener.local_addr()?;
        let all = Arc::new(site([
            address.to_string(),
            format!("localhost:{}", address.port()),
        ]));
        all.stores.iter().for_each(|served| {
            println!(
                "praxis wui: {} at http://{address}/?store={}",
                served.store.display(),
                encode(&served.name)
            );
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

fn logged(served: &Served) -> Result<Vec<u8>, Box<dyn Error>> {
    let log = entries(&open(&served.store)?)?;
    let numbers: BTreeSet<usize> = log.numbers.values().copied().collect();
    if numbers == (1..=log.numbers.len()).collect() {
        Ok(framed(&log))
    } else {
        Err(format!(
            "{}: the store's numbers of its claims have a gap, and the log's stream numbers \
             its claims by their order",
            served.store.display()
        )
        .into())
    }
}

fn file(served: &Served) -> Result<String, String> {
    crate::trusted(&served.store, &served.view).map(|trusted| {
        crate::lines(&trusted)
            .iter()
            .map(|line| format!("{line}\n"))
            .collect()
    })
}

fn rendered(site: &Site) -> Vec<String> {
    site.stores
        .iter()
        .flat_map(|served| {
            (site.render)(&served.store)
                .into_iter()
                .map(move |line| format!("{} {line}", encode(&served.name)))
        })
        .collect()
}

fn names(site: &Site) -> Vec<String> {
    site.stores
        .iter()
        .map(|served| served.name.clone())
        .collect()
}

fn listed(site: &Site) -> String {
    names(site).iter().map(|name| format!("{name}\n")).collect()
}

fn page(site: &Site) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Praxis</title>\n<style>\n{TOKENS}{}{}</style>\n</head>\n<body>\n\
         <div id=\"app\"></div>\n<script type=\"module\">\n\
         import init, {{ {} }} from \"./praxis_islands.js\";\n\
         await init({{ module_or_path: new URL(\"./praxis_islands_bg.wasm\", import.meta.url) }});\n\
         {}</script>\n</body>\n</html>\n",
        sheets(site.pages),
        ".rows .strip { flex-wrap: nowrap; align-items: center; height: var(--u); padding-left: 0; overflow-x: auto; overflow-y: hidden; scrollbar-width: none; }\n\
         .rows .strip::-webkit-scrollbar { display: none; }\n\
         .rows .strip > .name { position: sticky; left: 0; z-index: 1; width: 10ch; margin-left: 0; margin-right: -1ch; background: var(--paper); }\n\
         .rows .strip .switch, .rows .strip .none { flex: none; max-width: none; }\n\
         .rows .strip.aside .switch, .rows .strip.goal .switch { height: var(--u); white-space: nowrap; overflow-wrap: normal; }\n\
         .rows .trust .words { flex-wrap: nowrap; }\n\
         .rows .trust .called { flex: none; min-width: 0; }\n\
         .ticks[data-run] .tick { transform: translateX(-50%); }\n\
         .ticks[data-run] .tick:hover { background: none; }\n\
         .ticks[data-run] .tick::before { background: var(--paper); }\n\
         .ticks[data-run] .tick[data-run] { flex: 0 0 10px; margin: 0 -5px; transform: none; pointer-events: none; }\n\
         .ticks[data-run] .tick.not-proved { z-index: 1; }\n\
         .ticks[data-run] .tick.now::after { z-index: 2; }\n",
        site.starts.join(", "),
        site.starts
            .iter()
            .map(|name| format!("{name}();\n"))
            .collect::<String>()
    )
}

#[cfg(target_vendor = "apple")]
fn asset(file: &str) -> Option<(&'static str, Vec<u8>)> {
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
        "praxis_islands.js" => (
            "text/javascript; charset=utf-8",
            &raw const JS,
            &raw const JS_END,
        ),
        "praxis_islands_bg.wasm" => ("application/wasm", &raw const WASM, &raw const WASM_END),
        _ => return None,
    };
    Some((
        kind,
        unsafe { std::slice::from_raw_parts(start, end.offset_from_unsigned(start)) }.to_vec(),
    ))
}

#[cfg(not(target_vendor = "apple"))]
fn asset(_: &str) -> Option<(&'static str, Vec<u8>)> {
    None
}

fn found(kind: &'static str, body: Vec<u8>) -> Reply {
    Reply::Page {
        status: "200 OK",
        kind,
        body,
    }
}

fn missing(message: &str) -> Reply {
    Reply::Page {
        status: "404 Not Found",
        kind: TEXT,
        body: format!("praxis wui: {message}\n").into_bytes(),
    }
}

fn failed(message: &str) -> Reply {
    Reply::Page {
        status: "500 Internal Server Error",
        kind: TEXT,
        body: format!("praxis wui: {message}\n").into_bytes(),
    }
}

fn picked<'a>(site: &'a Site, name: &str) -> Result<&'a Served, String> {
    site.stores
        .iter()
        .find(|served| name.is_empty() || served.name == name)
        .ok_or_else(|| {
            format!(
                "no store {name}; the stores are {}",
                names(site).join(", ")
            )
        })
}

fn reply(site: &Site, target: &str) -> Reply {
    let (path, asked) = target.split_once('?').unwrap_or((target, ""));
    let name = path.trim_start_matches('/');
    let ending = |ending: &str| {
        name.strip_suffix(ending)
            .map(decode)
            .and_then(|store| site.stores.iter().find(|served| served.name == store))
    };
    match (name, ending(".log"), ending(".view")) {
        ("" | "index.html", ..) => found(HTML, page(site).into_bytes()),
        ("stores", ..) => found(TEXT, listed(site).into_bytes()),
        ("events", ..) => picked(site, &State::parse(asked).store).map_or_else(
            |e| missing(&e),
            |served| Reply::Events {
                served: served.clone(),
                after: asked
                    .split('&')
                    .find_map(|pair| pair.strip_prefix("after="))
                    .and_then(|after| after.parse().ok())
                    .unwrap_or(0),
            },
        ),
        (_, Some(served), _) => logged(served).map_or_else(
            |e| failed(&e.to_string()),
            |bytes| found("application/octet-stream", bytes),
        ),
        (_, _, Some(served)) => file(served)
            .map_or_else(|e| failed(&e), |lines| found(TEXT, lines.into_bytes())),
        (other, ..) => asset(other).map_or_else(
            || missing(&format!("no file {path}")),
            |(kind, body)| found(kind, body),
        ),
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

fn answer<S>(site: &Site, stream: &S) -> Result<(), Box<dyn Error>>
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
            name.eq_ignore_ascii_case("host") && site.hosts.iter().any(|host| host == value.trim())
        })
    });
    let replied = || match target {
        "/renders" => found(
            TEXT,
            rendered(site)
                .iter()
                .map(|line| format!("{line}\n"))
                .collect::<String>()
                .into_bytes(),
        ),
        _ => reply(site, target),
    };
    if allowed {
        match replied() {
            Reply::Page { status, kind, body } => respond(stream, status, kind, &body),
            Reply::Events { served, after } => events(&served, after, stream),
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

fn events<S>(served: &Served, after: usize, stream: &S) -> Result<(), Box<dyn Error>>
where
    S: AsFd,
    for<'a> &'a S: Read + Write,
{
    let file = std::fs::File::open(served.store.join(".praxis").join("praxis.db"))?;
    let queue = watching(file.as_raw_fd(), stream.as_fd().as_raw_fd())?;
    { stream }.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\n\r\n\
          : praxis\n\n",
    )?;
    let sent = |from: usize| -> Result<usize, Ended> {
        let whole = logged(served).map_err(Ended::Failed)?;
        match whole.get(from..).filter(|more| !more.is_empty()) {
            Some(more) => { stream }
                .write_all(format!("data: {from} {}\n\n", hex(more)).as_bytes())
                .map_err(|_| Ended::Left)
                .map(|()| whole.len()),
            None => Ok(from),
        }
    };
    match sent(after).and_then(|first| {
        std::iter::repeat(()).try_fold(first, |written, ()| match woke(&queue)? {
            Woke::Store => sent(written),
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

fn called(result: libc::c_int) -> std::io::Result<()> {
    (result == 0)
        .then_some(())
        .ok_or_else(std::io::Error::last_os_error)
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

fn written(out: &Path, site: &Site) -> Result<Vec<String>, Box<dyn Error>> {
    if out.exists() {
        let foreign = std::fs::read_dir(out)?
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<std::io::Result<Vec<String>>>()?
            .into_iter()
            .find(|name| {
                !(APPLICATION.contains(&name.as_str())
                    || name.ends_with(".log")
                    || name.ends_with(".view"))
            });
        if let Some(name) = foreign {
            return Err(format!(
                "--site: {} holds {name}, which praxis wui did not write; name another folder",
                out.display()
            )
            .into());
        }
    }
    let next = PathBuf::from(format!("{}.next", out.display()));
    if next.exists() {
        std::fs::remove_dir_all(&next)?;
    }
    std::fs::create_dir_all(&next)?;
    (site.wrote)(&next.join("index.html"), &page(site));
    ["praxis_islands.js", "praxis_islands_bg.wasm"]
        .iter()
        .try_for_each(|name| -> Result<(), Box<dyn Error>> {
            let (_, body) = asset(name).ok_or_else(|| {
                format!("{name}: this build of praxis does not contain the application")
            })?;
            Ok(std::fs::write(next.join(name), body)?)
        })?;
    std::fs::write(next.join("stores"), listed(site))?;
    (site.wrote)(
        &next.join("renders"),
        &rendered(site)
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    );
    let lines = site
        .stores
        .iter()
        .map(|served| {
            let bytes = logged(served)?;
            std::fs::write(next.join(format!("{}.view", served.name)), file(served)?)?;
            std::fs::write(next.join(format!("{}.log", served.name)), &bytes)?;
            Ok(format!(
                "{}: a log of {} bytes and the view's file",
                served.name,
                bytes.len()
            ))
        })
        .collect::<Result<Vec<String>, Box<dyn Error>>>()?;
    if out.exists() {
        std::fs::remove_dir_all(out)?;
    }
    std::fs::rename(&next, out)?;
    Ok(lines)
}

fn said(made: &praxis_scene::World, id: &str) -> String {
    made.whole
        .claims
        .get(id)
        .filter(|entry| entry.premises.is_empty())
        .map_or_else(String::new, |entry| crate::first_line(&entry.statement))
}

fn shown(site: &Site, options: &Options, address: &str) -> Result<String, Box<dyn Error>> {
    let state = State::parse(address);
    let served = picked(site, &state.store)?;
    let made = world(&logged(served)?, &file(served)?)?;
    let state = State {
        render: match renders(&rendered(site)).get(&encode(&served.name)) {
            Some(render) => render.clone(),
            None => Render::default(),
        },
        ..state
    };
    let name = |id: &str| made.name(id);
    let stated = |id: &str| said(&made, id);
    match &options.probe {
        Some(change) => {
            let marks = probe(&made, &state, change)?;
            Ok(marks
                .iter()
                .map(|(id, mark)| format!("mark {} {} {}\n", mark.word(), name(id), stated(id)))
                .chain([format!("summary {}\n", summary(&marks))])
                .collect())
        }
        None => {
            let drawn = match &options.from {
                Some(from) => {
                    match made.marks(&made.basis(&State::parse(from)), &made.basis(&state)) {
                        Ok(marks) => scene(&made, &names(site), &state, &marks, site.pages),
                        Err(e) => Err(e),
                    }
                }
                None => scene(&made, &names(site), &state, &Marks::new(), site.pages),
            };
            match drawn {
                Ok(drawn) => {
                    let aimed = options
                        .room
                        .as_deref()
                        .map(stage)
                        .transpose()?
                        .and_then(|room| opening(std::slice::from_ref(&drawn.root), room));
                    let told = aimed.map_or_else(String::new, |aim| {
                        format!("camera {}\n", camera::transform(aim))
                    });
                    Ok(format!("{}{told}", printed(&drawn, &name, &stated)))
                }
                Err(e) => Err(e.into()),
            }
        }
    }
}

fn stage(text: &str) -> Result<(f64, f64), String> {
    text.split_once('x')
        .and_then(|(wide, high)| wide.parse::<f64>().ok().zip(high.parse::<f64>().ok()))
        .filter(|(wide, high)| wide.is_finite() && high.is_finite() && *wide > 0.0 && *high > 0.0)
        .ok_or_else(|| {
            format!(
                "--room {text} is no size of a stage; name its width and height in CSS pixels, \
                 such as --room 1000x580"
            )
        })
}

fn measured(site: &Site, clock: &dyn Fn() -> Instant) -> Result<Vec<String>, Box<dyn Error>> {
    let stores = names(site);
    site.stores
        .iter()
        .map(|served| {
            let (bytes, view) = (logged(served)?, file(served)?);
            let began = clock();
            let made = world(&bytes, &view)?;
            let built = began.elapsed();
            let total = made.whole.actions.len();
            let ordering = clock();
            made.actions(Order::Derivation)?;
            let ordered = ordering.elapsed();
            let last = made
                .whole
                .order
                .iter()
                .rev()
                .find(|id| made.whole.claims.contains_key(*id))
                .map_or_else(String::new, |id| made.name(id));
            let sweeps = [
                (
                    "the log's order",
                    State {
                        store: served.name.clone(),
                        ..State::default()
                    },
                ),
                (
                    "the order of derivation",
                    State {
                        store: served.name.clone(),
                        order: Order::Derivation,
                        ..State::default()
                    },
                ),
                (
                    "the hood with a claim in focus",
                    State {
                        store: served.name.clone(),
                        hood: true,
                        focus: last,
                        ..State::default()
                    },
                ),
            ];
            let sweeps = sweeps.map(|(sweep, state)| {
                (
                    sweep,
                    State {
                        render: match renders(&rendered(site)).get(&encode(&served.name)) {
                            Some(render) => render.clone(),
                            None => Render::default(),
                        },
                        ..state
                    },
                )
            });
            let timed = sweeps
                .iter()
                .flat_map(|(sweep, state)| {
                    (1..=total).map(move |at| (*sweep, state, at))
                })
                .map(|(sweep, state, at)| {
                    let before = State {
                        at: Some(at.saturating_sub(1).max(1)),
                        ..state.clone()
                    };
                    let now = State {
                        at: Some(at),
                        ..state.clone()
                    };
                    let drawing = clock();
                    match made.marks(&made.basis(&before), &made.basis(&now)) {
                        Ok(marks) => match scene(&made, &stores, &now, &marks, site.pages) {
                            Ok(_) => Ok((drawing.elapsed(), sweep, at)),
                            Err(e) => Err(e),
                        },
                        Err(e) => Err(e),
                    }
                })
                .collect::<Result<Vec<(Duration, &str, usize)>, String>>();
            match timed {
                Ok(times) => {
                    let sum: Duration = times.iter().map(|(time, ..)| *time).sum();
                    let (worst, sweep, at) = times.iter().max().copied().unwrap_or_default();
                    Ok(format!(
                        "{}: {total} actions in a log of {} bytes; the world built in \
                         {built:?}, the order of derivation in {ordered:?}; {} scenes, the mean \
                         in {:?}, the worst in {worst:?} at position {at} in {sweep}",
                        served.name,
                        bytes.len(),
                        times.len(),
                        sum.checked_div(u32::try_from(times.len().max(1))?)
                            .unwrap_or_default(),
                    ))
                }
                Err(e) => Err(e.into()),
            }
        })
        .collect()
}
