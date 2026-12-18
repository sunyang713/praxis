use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Scratch {
    home: PathBuf,
    release: PathBuf,
    path: OsString,
}

fn scratch(name: &str, path: &OsString) -> Scratch {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let home = target.join("tmp").join(name);
    home.exists()
        .then(|| std::fs::remove_dir_all(&home).unwrap());
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(home.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    let release = target.join("release");
    Scratch {
        path: std::env::join_paths(
            std::iter::once(release.clone()).chain(std::env::split_paths(path)),
        )
        .unwrap(),
        home,
        release,
    }
}

fn ran(scratch: &Scratch, program: &str, args: &[&str]) -> Output {
    Command::new(scratch.release.join(program))
        .args(args)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap()
}

fn examples(scratch: &Scratch) {
    let made = Command::new(std::fs::canonicalize("../examples/make").unwrap())
        .arg(&scratch.home)
        .current_dir(&scratch.home)
        .env("HOME", &scratch.home)
        .env("PATH", &scratch.path)
        .output()
        .unwrap();
    assert!(made.status.success(), "examples/make: {made:?}");
}

fn page(scratch: &Scratch, target: &str) -> String {
    let printed = ran(scratch, "praxis", &["wui", "--page", target]);
    assert!(
        printed.status.success(),
        "praxis wui --page {target}: {printed:?}"
    );
    String::from_utf8(printed.stdout).unwrap()
}

fn counted(page: &str, k: usize) -> String {
    let opening = format!("value=\"{k}\"");
    page.split_once(&opening)
        .and_then(|(_, rest)| rest.split_once("</label>"))
        .map(|(row, _)| {
            row.split_once("> ")
                .map_or(row, |(_, words)| words)
                .to_owned()
        })
        .unwrap_or_else(|| panic!("no row for level {k} in {page}"))
}

#[test]
fn the_manual_of_praxis_wui_names_the_levels_page_and_the_named_view_in_the_address() {
    let target = std::fs::canonicalize("../target").expect("the target directory");
    let ran = Command::new(target.join("release").join("praxis"))
        .args(["help", "wui"])
        .output()
        .unwrap();
    assert!(ran.status.success(), "praxis help wui: {ran:?}");
    let text = String::from_utf8(ran.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    [
        "usage: praxis wui [--store DIR]... [--view NAME|FILE]... [--key FILE] [--port PORT] \
         [--page TARGET] [--site DIR]",
        "With --site DIR",
        "in every theme",
        "The themes are raw, which is the pages above, and tracker.",
        "the lanes Blocked, To do, In progress, Failed, and Done",
        "it serves every store at the one port that --port names",
        "a click on one choice changes it and keeps the other three",
        "the list, the sources, the graph, the board, the breakdown, and the levels",
        "such as ?store=NAME&theme=NAME&view=NAME",
        "The levels' page offers levels 1, 2, and 3 and any level typed in",
        "the page itself writes nothing",
        "With --page TARGET",
    ]
    .iter()
    .for_each(|words| assert!(text.contains(words), "{words:?} is not in: {text}"));
    assert!(!text.contains("tag"), "the manual says tag: {text}");
}

#[test]
fn the_levels_page_counts_the_sets_that_level_check_lists() {
    let made = scratch("praxis-wui-levels", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        "Deploys run only on weekdays",
        "The payments deploy runs on Saturday",
        "Each deploy has two approvals",
    ]
    .iter()
    .for_each(|statement| {
        assert!(ran(&made, "praxis", &["claim", statement]).status.success());
    });
    let address = "/levels?view=default&level=1&level=2&level=3";
    let before = page(&made, address);
    let checked =
        String::from_utf8(ran(&made, "level", &["--check", "1", "2", "3"]).stdout).unwrap();
    assert!(ran(&made, "level", &["2"]).status.success());
    let after = page(&made, address);
    let first = page(&made, "/levels");
    let typed = page(&made, "/levels?view=default&level=4");
    let lines = |k: usize| {
        checked
            .lines()
            .filter(|line| line.starts_with(&format!("{k} ")))
            .count()
    };
    assert_eq!(
        (1..=3).map(|k| counted(&before, k)).collect::<Vec<_>>(),
        [
            format!(
                "level 1 <b>{}</b> of 3 sets lack a claim with premises",
                lines(1)
            ),
            format!(
                "level 2 <b>{}</b> of 3 sets lack a claim with premises",
                lines(2)
            ),
            format!(
                "level 3 <b>{}</b> of 1 sets lack a claim with premises",
                lines(3)
            ),
        ],
        "each count is the number of lines that level --check prints for its level"
    );
    assert_eq!(
        counted(&after, 2),
        "level 2 <b>0</b> of 3 sets lack a claim with premises"
    );
    assert_eq!(
        counted(&after, 3),
        "level 3 <b>1</b> of 1 sets lack a claim with premises"
    );
    assert!(
        after.contains("libexec/praxis/level\" --store ") && after.contains(" 1 2 3</code>"),
        "the page shows the command for the levels chosen: {after}"
    );
    assert!(
        first.contains(r#"name="level" value="2" checked"#)
            && !first.contains(r#"name="level" value="1" checked"#),
        "with no level chosen, the page chooses level 2"
    );
    assert!(
        first.contains(r#"<nav role="radiogroup" aria-label="rendering" class="tabs choice">"#)
            && first.contains(r#"href="/levels?view=default""#),
        "the row of tabs leads to the levels"
    );
    assert_eq!(
        counted(&typed, 4),
        "level 4 <b>0</b> of 0 sets lack a claim with premises",
        "a level typed in has its row"
    );
    assert!(
        typed.contains(r#"name="level" value="4" checked"#) && typed.contains(" 4</code>"),
        "a level typed in is chosen: {typed}"
    );
}

#[test]
fn praxis_wui_site_writes_a_file_for_each_page_that_a_page_links_to() {
    let made = scratch("praxis-wui-site", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        "Deploys run only on weekdays",
        "Each deploy has two approvals",
    ]
    .iter()
    .for_each(|statement| {
        assert!(ran(&made, "praxis", &["claim", statement]).status.success());
    });
    let unnamed = ran(&made, "praxis", &["wui", "--site", "site", "--store", "."]);
    assert_eq!(unnamed.status.code(), Some(1), "{unnamed:?}");
    assert!(
        String::from_utf8(unnamed.stderr)
            .unwrap()
            .contains("--site: name the file of the view"),
        "the command writes no site without the file of a view"
    );
    std::fs::write(made.home.join("view"), "").unwrap();
    let trusted = ran(
        &made,
        "praxis",
        &["trust", "--view", "./view", ".ssh/id_ed25519.pub"],
    );
    assert!(trusted.status.success(), "praxis trust: {trusted:?}");
    assert!(
        std::fs::read_to_string(made.home.join("view"))
            .unwrap()
            .starts_with("key "),
        "a view named with a path is that file"
    );
    let wrote = ran(
        &made,
        "praxis",
        &["wui", "--site", "site", "--store", ".", "--view", "./view"],
    );
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    assert!(
        String::from_utf8(wrote.stdout)
            .unwrap()
            .contains("praxis wui: praxis-wui-site in the theme tracker: "),
        "the command prints the count of pages of each store in each theme"
    );
    let site = made.home.join("site");
    let store = site.join("praxis-wui-site");
    let read =
        |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
    let claims = read(store.join("index.html"));
    let graph = read(store.join("log").join("index.html"));
    let pane = read(store.join("pane").join("px-1").join("index.html"));
    assert!(
        read(site.join("index.html")).contains(r#"href="praxis-wui-site/""#),
        "the first page links to the store"
    );
    assert!(
        claims.contains(r#"import(`${root}"#)
            && claims.contains(r#"("..", "wui""#)
            && graph.contains(r#"("../..", "wui""#),
        "each page loads the islands from the site's folder, by a path from the page"
    );
    assert!(
        claims.contains(r##"<use href="#mark-radio-button"></use></svg></i>praxis-wui-site</a>"##),
        "a page names its store by the folder's name: {claims}"
    );
    assert!(
        claims.contains(r#"href="?focus=px-1""#)
            && claims.contains(r#"data-pane="pane/""#)
            && graph.contains(r#"href="?focus=px-1""#)
            && graph.contains(r#"data-pane="../pane/""#),
        "on each rendering a claim's link puts the focus on the claim and keeps the page, and the page names the folder of the panes: {claims}"
    );
    assert!(
        pane.contains(r#"data-asked="px-1""#)
            && pane.contains("Deploys run only on weekdays")
            && !store.join("claim").exists(),
        "a claim in full is one file, which every rendering shows beside its own drawing: {pane}"
    );
    [
        (&claims, store.clone()),
        (&graph, store.join("log")),
        (&pane, store.join("pane").join("px-1")),
    ]
    .iter()
    .for_each(|(page, folder)| {
        assert!(
            !page.contains(r#"href="/"#)
                && !page.contains(&made.home.display().to_string())
                && !page.contains("./view")
                && !page.contains("<base")
                && !page.contains("class=\"search\""),
            "a written page has no link to a server's address, no path of this computer, and no search box: {page}"
        );
        page.split(r#"<a "#)
            .skip(1)
            .filter_map(|rest| rest.split_once(r#"href=""#))
            .filter_map(|(_, rest)| rest.split_once('"'))
            .for_each(|(link, _)| {
                let (path, asked) = link.split_once('?').unwrap_or((link, ""));
                assert!(
                    folder.join(path).join("index.html").is_file(),
                    "the link {link} leads to a file"
                );
                asked
                    .split('&')
                    .filter_map(|pair| pair.strip_prefix("focus="))
                    .for_each(|focus| {
                        assert!(
                            store.join("pane").join(focus).join("index.html").is_file(),
                            "the link {link} names a claim whose pane is a file"
                        );
                    });
            });
    });
    assert!(site.join("wui").join("praxis_islands_bg.wasm").is_file());
    assert!(
        ran(
            &made,
            "praxis",
            &["wui", "--site", "site", "--store", ".", "--view", "./view"]
        )
        .status
        .success(),
        "a second run replaces the folder that the first wrote"
    );
    let refused = ran(
        &made,
        "praxis",
        &["wui", "--site", ".ssh", "--store", ".", "--view", "./view"],
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("praxis wui did not write "),
        "the command refuses a folder that it did not write"
    );
}

#[test]
fn praxis_wui_answers_the_connection_that_is_its_standard_input_and_exits() {
    let made = scratch("praxis-wui-connection", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    assert!(
        ran(&made, "praxis", &["claim", "Deploys run only on weekdays"])
            .status
            .success()
    );
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
    let mut served = Command::new(made.release.join("praxis"))
        .arg("wui")
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .env("PATH", &made.path)
        .stdin(std::process::Stdio::from(std::os::fd::OwnedFd::from(
            theirs.try_clone().unwrap(),
        )))
        .stdout(std::process::Stdio::from(std::os::fd::OwnedFd::from(
            theirs,
        )))
        .spawn()
        .unwrap();
    let fetched = ours
        .set_read_timeout(Some(std::time::Duration::from_secs(60)))
        .and_then(|()| {
            std::io::Write::write_all(
                &mut { &ours },
                b"GET / HTTP/1.1\r\nHost: localhost\r\n\r\n",
            )
        })
        .and_then(|()| {
            let mut page = String::new();
            std::io::Read::read_to_string(&mut { &ours }, &mut page).map(|_| page)
        });
    let exited = match &fetched {
        Ok(_) => served.wait(),
        Err(_) => served.kill().and_then(|()| served.wait()),
    }
    .unwrap();
    let page = fetched.unwrap();
    assert!(
        exited.success(),
        "the command exits 0 after it answers the connection: {exited}"
    );
    assert!(
        page.starts_with("HTTP/1.1 200 OK") && page.contains("Deploys run only on weekdays"),
        "the command answers a page on the connection that it was given: {page}"
    );
}

#[test]
fn praxis_wui_events_writes_a_line_when_the_store_changes_and_ends_when_the_page_leaves() {
    let made = scratch("praxis-wui-events", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    assert!(
        ran(&made, "praxis", &["claim", "Deploys run only on weekdays"])
            .status
            .success()
    );
    let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
    let served = Command::new(made.release.join("praxis"))
        .arg("wui")
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .env("PATH", &made.path)
        .stdin(std::process::Stdio::from(std::os::fd::OwnedFd::from(
            theirs.try_clone().unwrap(),
        )))
        .stdout(std::process::Stdio::from(std::os::fd::OwnedFd::from(
            theirs,
        )))
        .spawn()
        .unwrap();
    let id = served.id().to_string();
    let (exited, heard) = std::sync::mpsc::channel();
    std::thread::spawn(move || exited.send(served.wait_with_output()));
    ours.set_read_timeout(Some(std::time::Duration::from_secs(60)))
        .unwrap();
    std::io::Write::write_all(
        &mut { &ours },
        b"GET /events HTTP/1.1\r\nHost: localhost\r\n\r\n",
    )
    .unwrap();
    let mut lines = std::io::BufRead::lines(std::io::BufReader::new(&ours));
    let mut data = || {
        lines
            .by_ref()
            .map(Result::unwrap)
            .find(|line| line.starts_with("data: "))
            .unwrap()
    };
    let first = data();
    assert!(
        ran(&made, "praxis", &["claim", "Each deploy has two approvals"])
            .status
            .success()
    );
    let second = data();
    assert_ne!(
        first, second,
        "the stream writes a new line when a claim is written to the store"
    );
    drop(ours);
    let ended = heard
        .recv_timeout(std::time::Duration::from_secs(60))
        .unwrap_or_else(|e| {
            Command::new("kill").args(["-9", &id]).status().unwrap();
            panic!("praxis wui did not end after the page closed the connection: {e}")
        })
        .unwrap();
    assert!(
        ended.status.success(),
        "the command exits 0 when the page closes the connection: {ended:?}"
    );
}

#[test]
fn praxis_wui_page_fails_on_a_page_it_does_not_have() {
    let made = scratch("praxis-wui-missing", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let missing = ran(&made, "praxis", &["wui", "--page", "/nowhere"]);
    assert_eq!(missing.status.code(), Some(1), "{missing:?}");
    assert!(missing.stdout.is_empty(), "{missing:?}");
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .contains("/nowhere: 404 Not Found"),
        "the error names the page and its status"
    );
    let events = ran(&made, "praxis", &["wui", "--page", "/events"]);
    assert_eq!(events.status.code(), Some(1), "{events:?}");
}

const ARRANGES: [&str; 48] = [
    "display",
    "grid-template-columns",
    "grid-template-rows",
    "grid-auto-columns",
    "grid-auto-rows",
    "grid-column",
    "grid-row",
    "flex",
    "flex-direction",
    "flex-wrap",
    "gap",
    "align-items",
    "align-self",
    "justify-content",
    "justify-self",
    "place-items",
    "position",
    "top",
    "right",
    "bottom",
    "left",
    "z-index",
    "overflow",
    "overflow-x",
    "overflow-y",
    "width",
    "min-width",
    "max-width",
    "height",
    "min-height",
    "max-height",
    "margin-top",
    "margin-right",
    "margin-bottom",
    "margin-left",
    "padding-top",
    "padding-right",
    "padding-bottom",
    "padding-left",
    "white-space",
    "text-overflow",
    "text-align",
    "list-style",
    "cursor",
    "-webkit-line-clamp",
    "-webkit-box-orient",
    "word-break",
    "order",
];

const VERTICAL: [&str; 12] = [
    "grid-auto-rows",
    "top",
    "bottom",
    "height",
    "min-height",
    "max-height",
    "margin-top",
    "margin-bottom",
    "padding-top",
    "padding-bottom",
    "grid-template-rows",
    "grid-row",
];

const VALUES: [&str; 51] = [
    "auto",
    "none",
    "flex",
    "grid",
    "block",
    "inline-flex",
    "inline-block",
    "contents",
    "-webkit-box",
    "row",
    "column",
    "wrap",
    "nowrap",
    "center",
    "start",
    "end",
    "baseline",
    "stretch",
    "space-between",
    "sticky",
    "relative",
    "absolute",
    "static",
    "hidden",
    "visible",
    "scroll",
    "pre-wrap",
    "ellipsis",
    "left",
    "right",
    "pointer",
    "help",
    "default",
    "vertical",
    "break-all",
    "min-content",
    "max-content",
    "span",
    "repeat",
    "minmax",
    "calc",
    "var",
    "--u",
    "*",
    "+",
    "/",
    "-",
    "round",
    "down",
    "column-reverse",
    "auto-fill",
];

fn declared(body: &str) -> Result<(), String> {
    body.split(';')
        .map(str::trim)
        .filter(|declaration| !declaration.is_empty())
        .try_for_each(|declaration| {
            let (property, value) = declaration
                .split_once(':')
                .map(|(property, value)| (property.trim(), value.trim()))
                .ok_or_else(|| format!("{declaration}: write property: value"))?;
            if !ARRANGES.contains(&property) {
                return Err(format!(
                    "{property}: a theme's sheet arranges; the web UI's own sheet declares {property}"
                ));
            }
            let across = !VERTICAL.contains(&property)
                && (property != "gap" || value.starts_with("0 "));
            value
                .split(|c: char| c.is_whitespace() || "(),".contains(c))
                .filter(|word| !word.is_empty())
                .try_for_each(|word| {
                    let unsigned = word.strip_prefix('-').unwrap_or(word);
                    let unit =
                        unsigned.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
                    let fits = if unit.len() < unsigned.len() {
                        ["", "fr", "vh", "vw"].contains(&unit)
                            || (across && ["ch", "%"].contains(&unit))
                    } else {
                        VALUES.contains(&word)
                    };
                    if fits {
                        Ok(())
                    } else {
                        Err(format!(
                            "{property}: {value}: write a length down the page as calc(N * var(--u)), and one across it in ch"
                        ))
                    }
                })
        })
}

fn arranged(sheet: &str) -> Result<&str, String> {
    let rest = sheet.trim_start();
    if rest.is_empty() || rest.starts_with('}') {
        Ok(rest)
    } else {
        let (prelude, after) = rest
            .split_once('{')
            .ok_or_else(|| format!("{rest}: write selector {{ declarations }}"))?;
        match prelude.trim().strip_prefix("@media ") {
            Some(query) => {
                let bounds = query.split(", ").try_for_each(|bound| {
                    ["(max-width: ", "(max-height: "]
                        .iter()
                        .find_map(|side| bound.strip_prefix(side))
                        .and_then(|bound| bound.strip_suffix("px)"))
                        .and_then(|length| length.parse::<u32>().ok())
                        .filter(|length| length % 20 == 0)
                        .map(|_| ())
                });
                if bounds.is_none() {
                    return Err(format!(
                        "@media {query}: write @media (max-width: Npx) or (max-height: Npx), N a multiple of 20, joined by commas"
                    ));
                }
                arranged(
                    arranged(after)?
                        .strip_prefix('}')
                        .ok_or("@media: write its closing }")?,
                )
            }
            None => {
                if !prelude
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || " .,>:()-_\n[]=\"+*".contains(c))
                {
                    return Err(format!(
                        "{prelude}: write a selector of classes and elements"
                    ));
                }
                let (body, next) = after
                    .split_once('}')
                    .ok_or_else(|| format!("{prelude}: write its closing }}"))?;
                declared(body)?;
                arranged(next)
            }
        }
    }
}

#[test]
fn a_cycle_is_drawn_down_the_rows_with_its_turned_line_bent_around_the_cards() {
    let made = scratch("praxis-wui-cycle", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        &["claim", "The fleet has 100 nodes"][..],
        &["claim", "The fleet has a hundred nodes"],
        &["claim", "--premise", "px-1", "--conclusion", "px-2"],
        &["claim", "--premise", "px-2", "--conclusion", "px-1"],
    ]
    .iter()
    .for_each(|args| {
        let ran = ran(&made, "praxis", args);
        assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    });
    let graph = page(&made, "/log");
    let top = |n: usize| -> i64 {
        graph
            .split_once(&format!("<div data-onto=\"px-{n}\""))
            .and_then(|(_, rest)| rest.split_once(";top:"))
            .and_then(|(_, rest)| rest.split_once("px"))
            .and_then(|(y, _)| y.parse().ok())
            .unwrap_or_else(|| panic!("no card of px-{n} on the graph: {graph}"))
    };
    assert!(
        top(1) < top(2),
        "the first claim of the cycle is above the second: {} and {}",
        top(1),
        top(2)
    );
    let lines: Vec<&str> = graph
        .split("<path ")
        .skip(1)
        .filter_map(|path| path.split_once('>').map(|(path, _)| path))
        .filter(|path| path.contains("class=\"line "))
        .collect();
    assert!(
        lines.iter().filter(|path| path.contains(" C")).count() == 1,
        "the one line that runs back up the cycle bends through the rows between: {lines:?}"
    );
}

#[test]
fn the_breakdown_shows_a_ticket_in_full_once_and_links_to_it_after() {
    let made = scratch("praxis-wui-breakdown", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        &["claim", "The blog is launched"][..],
        &["claim", "The first post is published"],
        &["claim", "The domain points at the host"],
        &["claim", "--premise", "px-2", "--premise", "px-3", "--conclusion", "px-1"],
        &["claim", "The feed is published"],
        &["claim", "--premise", "px-3", "--conclusion", "px-5"],
    ]
    .iter()
    .for_each(|args| {
        let ran = ran(&made, "praxis", args);
        assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    });
    [themed(&made, "/breakdown"), page(&made, "/breakdown")]
        .iter()
        .for_each(|breakdown| {
            assert!(
                breakdown.matches("The domain points at the host").count() == 1
                    && breakdown.matches("shown in full above").count() == 1
                    && breakdown.contains("id=\"in-full-")
                    && breakdown
                        .split_once("shown in full above")
                        .and_then(|(before, _)| before.rsplit_once("href=\"#in-full-"))
                        .is_some_and(|(_, link)| link.contains(">px-3</a>")),
                "a ticket under two others is shown in full once and linked to at its later place: {breakdown}"
            );
        });
}

#[test]
fn the_argument_and_changes_themes_read_a_store_in_their_own_words() {
    let made = scratch("praxis-wui-readers", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        &["claim", "The bridge holds 10 tons"][..],
        &["claim", "The beams of the bridge are rated for 12 tons"],
        &["claim", "--premise", "px-2", "--conclusion", "px-1"],
        &["claim", "The bridge holds 12 tons"],
    ]
    .iter()
    .for_each(|args| {
        let ran = ran(&made, "praxis", args);
        assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    });
    let shown = |target: &str| {
        let printed = ran(&made, "praxis", &["wui", "--page", target]);
        assert!(
            printed.status.success(),
            "praxis wui --page {target}: {printed:?}"
        );
        String::from_utf8(printed.stdout).unwrap()
    };
    let point = shown("/pane/px-2?theme=argument");
    assert!(
        point.contains("A reason in") && point.contains(">px-3<") && point.contains("Reviewers"),
        "a point's pane names the arguments in which it is a reason: {point}"
    );
    let argument = shown("/pane/px-3?theme=argument");
    assert!(
        argument.contains(" follows from ") && argument.contains("Its reasons"),
        "an argument's pane says that its point follows from its reasons: {argument}"
    );
    let board = shown("/work?theme=argument");
    assert!(
        ["Asserted", "Argued", "Overruled", "Established", "Inconsistent"]
            .iter()
            .all(|lane| board.contains(lane)),
        "the argument's board has a lane for each standing of a point: {board}"
    );
    assert!(
        shown("/?theme=changes").contains("The items that are not dropped")
            && shown("/breakdown?theme=argument").contains("each point above the reasons"),
        "each rendering says the theme's words"
    );
    let aside = ran(&made, "praxis", &["aside", "px-4"]);
    assert!(aside.status.success(), "praxis aside px-4: {aside:?}");
    let dropped = shown("/pane/px-4?theme=changes");
    assert!(
        dropped.contains("Dropped") && dropped.contains("class=\"focus aside\""),
        "the pane marks an item that the named view sets aside as dropped: {dropped}"
    );
    let board = shown("/work?theme=changes");
    assert!(
        lane(&board, "dropped").contains("focus=px-4\" data-claim")
            && !lane(&board, "pending").contains("focus=px-4\" data-claim"),
        "the board puts an item set aside in the lane Dropped alone: {board}"
    );
    let listed = shown("/?theme=changes");
    assert!(
        !listed.contains("The bridge holds 12 tons")
            && shown("/?theme=changes&q=dropped").contains("The bridge holds 12 tons"),
        "the list leaves out an item set aside, and the set dropped lists it: {listed}"
    );
    let point = shown("/pane/px-4?theme=argument");
    assert!(
        point.contains("Struck") && point.contains("class=\"focus aside\""),
        "the argument marks a point set aside as struck: {point}"
    );
}

fn in_tracker(target: &str) -> String {
    format!(
        "{target}{}theme=tracker",
        if target.contains('?') { "&" } else { "?" }
    )
}

fn themed(scratch: &Scratch, target: &str) -> String {
    let asked = in_tracker(target);
    let printed = ran(scratch, "praxis", &["wui", "--page", &asked]);
    assert!(
        printed.status.success(),
        "praxis wui --page {asked}: {printed:?}"
    );
    String::from_utf8(printed.stdout).unwrap()
}

fn lane<'a>(board: &'a str, set: &str) -> &'a str {
    board
        .split_once(&format!("The set {set}: "))
        .and_then(|(_, rest)| rest.split_once("</section>"))
        .map(|(lane, _)| lane)
        .unwrap_or_else(|| panic!("no lane {set} in {board}"))
}

#[test]
fn a_themes_sheet_arranges_and_declares_no_type_colour_or_line() {
    let made = scratch("praxis-wui-sheet", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let sheet = |page: String| {
        page.split_once("class=\"theme\">")
            .and_then(|(_, rest)| rest.split_once("</style>"))
            .map(|(sheet, _)| sheet.to_owned())
            .unwrap_or_else(|| panic!("no theme's sheet in {page}"))
    };
    let tracker = sheet(themed(&made, "/"));
    assert_eq!(
        arranged(&tracker),
        Ok(""),
        "the tracker's sheet is in the language of arrangement"
    );
    assert!(
        tracker.contains(".glossary") && !tracker.contains(".branch"),
        "the tracker's sheet arranges the tracker's own parts, and no rendering that every theme draws: {tracker}"
    );
    let checklist = sheet(page(&made, "/?theme=checklist"));
    assert_eq!(
        arranged(&checklist),
        Ok(""),
        "the checklist's sheet is in the language of arrangement"
    );
    assert!(
        checklist.contains(".checklist") && !checklist.contains(".branch"),
        "the checklist's sheet arranges the checklist's own parts, and no rendering that every theme draws: {checklist}"
    );
    let grid = sheet(page(&made, "/?theme=grid"));
    assert_eq!(
        arranged(&grid),
        Ok(""),
        "the grid's sheet is in the language of arrangement"
    );
    assert!(
        grid.contains(".puzzle") && !grid.contains(".branch"),
        "the grid's sheet arranges the grid's own parts, and no rendering that every theme draws: {grid}"
    );
    let maps = sheet(page(&made, "/?theme=maps"));
    assert_eq!(
        arranged(&maps),
        Ok(""),
        "the maps' sheet is in the language of arrangement"
    );
    assert!(
        maps.contains(".maps") && !maps.contains(".branch"),
        "the maps' sheet arranges the maps' own parts, and no rendering that every theme draws: {maps}"
    );
    let text = sheet(page(&made, "/?theme=text"));
    assert_eq!(
        arranged(&text),
        Ok(""),
        "the text's sheet is in the language of arrangement"
    );
    assert!(
        text.contains(".law") && !text.contains(".branch"),
        "the text's sheet arranges the text's own parts, and no rendering that every theme draws: {text}"
    );
    let schools = sheet(page(&made, "/?theme=schools"));
    assert_eq!(
        arranged(&schools),
        Ok(""),
        "the schools' sheet is in the language of arrangement"
    );
    assert!(
        schools.contains(".argued") && !schools.contains(".branch"),
        "the schools' sheet arranges the argument's own parts, and no rendering that every theme draws: {schools}"
    );
    let timeline = sheet(page(&made, "/?theme=timeline"));
    assert_eq!(
        arranged(&timeline),
        Ok(""),
        "the timeline's sheet is in the language of arrangement"
    );
    assert!(
        timeline.contains(".timeline") && !timeline.contains(".branch"),
        "the timeline's sheet arranges the timeline's own parts, and no rendering that every theme draws: {timeline}"
    );
    let design = sheet(page(&made, "/?theme=design"));
    assert_eq!(
        arranged(&design),
        Ok(""),
        "the board's sheet is in the language of arrangement"
    );
    assert!(
        design.contains(".design") && design.contains("flex-wrap: wrap") && !design.contains(".branch"),
        "the board's sheet arranges the board's own parts, wraps its columns, and arranges no rendering that every theme draws: {design}"
    );
    assert_eq!(
        sheet(page(&made, "/")),
        "",
        "with no theme, the page has the web UI's own sheet alone"
    );
    let raw = page(&made, "/");
    let arrangement = raw
        .split_once("class=\"arrangement\">")
        .and_then(|(_, rest)| rest.split_once("</style>"))
        .map(|(sheet, _)| sheet)
        .unwrap_or_else(|| panic!("no arrangement's sheet in {raw}"));
    assert_eq!(
        arranged(arrangement),
        Ok(""),
        "the web UI's own arrangement is in the language of arrangement"
    );
    [
        ".a { color: red; }",
        ".a { font-size: 15px; }",
        ".a { font: 600 14px/20px serif; }",
        ".a { background: var(--surface); }",
        ".a { box-shadow: 0 0 4px var(--rule); }",
        ".a { border-radius: 4px; }",
        ".a { margin-top: 3px; }",
        ".a { margin-top: 1ch; }",
        ".a { gap: 1ch; }",
        ".a { padding-left: var(--yes); }",
        ".a { margin: 0; }",
        ".a { display: grid !important; }",
        "/* a note */ .a { display: grid; }",
        "@media (max-width: 910px) { .a { display: grid; } }",
        "@media (max-width: 900px), (min-height: 600px) { .a { display: grid; } }",
        "@import url(other.css);",
        ".a { display: grid; } }",
    ]
    .iter()
    .for_each(|refused| {
        assert!(
            arranged(refused) != Ok(""),
            "{refused} is outside the language of arrangement"
        );
    });
    [
        ".a { margin-top: calc(2 * var(--u)); gap: 0 1ch; }",
        ".a, .b > c { grid-template-columns: 14ch minmax(0, 1fr) auto; }",
        "@media (max-width: 900px) { .a { display: block; } }",
        "@media (max-width: 900px), (max-height: 600px) { .a { display: block; } }",
    ]
    .iter()
    .for_each(|taken| {
        assert_eq!(arranged(taken), Ok(""), "{taken}");
    });
}

#[derive(Debug, PartialEq, Eq)]
struct Marks {
    checked: BTreeSet<u32>,
    unchecked: BTreeSet<u32>,
    struck: BTreeSet<u32>,
    clashing: BTreeSet<u32>,
}

fn items(page: &str) -> Vec<(u32, &str)> {
    page.split_once(r#"class="nots entries""#)
        .and_then(|(_, rest)| rest.split_once("</ul>"))
        .map(|(list, _)| list)
        .unwrap_or_else(|| panic!("no list of items in {page}"))
        .split("<li ")
        .skip(1)
        .map(|item| {
            let number = item
                .split_once(">px-")
                .and_then(|(_, rest)| rest.split_once('<'))
                .and_then(|(number, _)| number.parse().ok())
                .unwrap_or_else(|| panic!("no number in the item {item}"));
            (number, item)
        })
        .collect()
}

fn numbered(page: &str, mark: &str) -> BTreeSet<u32> {
    items(page)
        .into_iter()
        .filter(|(_, item)| item.contains(mark))
        .map(|(number, _)| number)
        .collect()
}

fn marks(page: &str) -> Marks {
    Marks {
        checked: numbered(page, r#"class="member on""#),
        unchecked: numbered(page, r#"class="member off open""#),
        struck: numbered(page, "<s>"),
        clashing: numbered(page, "badge contradiction"),
    }
}

fn control(page: &str, number: u32) -> String {
    items(page)
        .into_iter()
        .find(|(found, _)| *found == number)
        .and_then(|(_, item)| {
            item.split("<a ")
                .find(|tag| {
                    tag.split_once('>').is_some_and(|(attributes, _)| {
                        attributes.contains(r#"class="pill flip""#)
                    })
                })
                .and_then(|tag| tag.split_once(r#"href=""#))
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(href, _)| href.replace("&amp;", "&"))
        })
        .unwrap_or_else(|| panic!("no control on px-{number} in {page}"))
}

#[test]
fn the_checklist_shows_each_view_of_the_picnic_by_its_own_marks() {
    let made = scratch("praxis-wui-picnic", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let shown = |target: &str| {
        let printed = ran(
            &made,
            "praxis",
            &[
                "wui",
                "--store",
                "picnic",
                "--view",
                "picnic/view",
                "--page",
                target,
            ],
        );
        assert!(printed.status.success(), "--page {target}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let but = |numbers: &[u32]| {
        (1..=17)
            .filter(|number| !numbers.contains(number))
            .collect::<BTreeSet<u32>>()
    };
    let rows = [
        (
            "the view's file, which sets px-2 aside",
            Marks {
                checked: but(&[2, 4, 6, 8]),
                unchecked: of(&[2, 4, 6, 8]),
                struck: of(&[2]),
                clashing: of(&[]),
            },
        ),
        (
            "px-2 restored",
            Marks {
                checked: but(&[]),
                unchecked: of(&[]),
                struck: of(&[]),
                clashing: of(&[2, 9]),
            },
        ),
        (
            "px-2 restored and px-9 set aside",
            Marks {
                checked: but(&[9, 11, 13, 15]),
                unchecked: of(&[9, 11, 13, 15]),
                struck: of(&[9]),
                clashing: of(&[]),
            },
        ),
        (
            "px-2 and px-9 set aside",
            Marks {
                checked: of(&[1, 3, 5, 7, 10, 12, 14, 17]),
                unchecked: but(&[1, 3, 5, 7, 10, 12, 14, 17]),
                struck: of(&[2, 9]),
                clashing: of(&[]),
            },
        ),
    ];
    let first = shown("/?theme=checklist");
    let second = shown(&control(&first, 2));
    let third = shown(&control(&second, 9));
    let fourth = shown(&control(&first, 9));
    [&first, &second, &third, &fourth]
        .iter()
        .zip(&rows)
        .for_each(|(page, (row, expected))| {
            assert_eq!(
                &marks(page),
                expected,
                "the checklist of {row} marks the row of the table: {page}"
            );
        });
    assert!(
        control(&first, 2).contains("restore=px-2") && second.contains("view changed"),
        "the control of px-2 restores it in the address alone, and the row of named views shows the change: {second}"
    );
    assert!(
        first.contains("13 of 17 items checked")
            && !first.contains(r#"class="tally""#)
            && second.contains("17 of 17 items checked")
            && second.contains("4 newly checked")
            && second.contains("2 newly in a clash")
            && second.contains(r#"class="pill reset""#),
        "the heading counts the checked items, and a changed page lists what the change made better and worse: {second}"
    );
    assert!(
        items(&second).iter().any(|(number, item)| *number == 4
            && item.contains("follows from")
            && item.contains(">px-2</a>")),
        "a derived item names the items that it is derived from: {second}"
    );
    let stores = ["decision", "dinner", "fleet", "picnic", "tracker"];
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", *store, "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |folder: &Path| {
        std::fs::read_to_string(folder.join("index.html"))
            .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
    };
    let root = made.home.join("site").join("picnic").join("checklist");
    let first = read(&root);
    let second_at = root.join(control(&first, 2));
    let second = read(&second_at);
    let third_at = second_at.join(control(&second, 9));
    let third = read(&third_at);
    let fourth_at = root.join(control(&first, 9));
    let fourth = read(&fourth_at);
    [&first, &second, &third, &fourth]
        .iter()
        .zip(&rows)
        .for_each(|(page, (row, expected))| {
            assert_eq!(
                &marks(page),
                expected,
                "the written checklist of {row} marks the row of the table: {page}"
            );
        });
    assert!(
        numbered(&first, r#"class="pill flip""#).len() == 17
            && numbered(&second, r#"class="pill flip""#).len() == 17
            && numbered(&third, r#"class="pill flip""#) == of(&[2, 9]),
        "a written page draws a control on each item within two changes of the view's file, and none that makes a third change: {third}"
    );
    [2, 9].iter().for_each(|number| {
        let to = third_at.join(control(&third, *number));
        assert!(
            to.join("index.html").is_file(),
            "the control of px-{number} on a written page leads to a written page: {}",
            to.display()
        );
    });
    let pane = |folder: &Path, page: &str| {
        page.split_once(r#"data-pane=""#)
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(base, _)| read(&folder.join(base).join("px-2")))
            .unwrap_or_else(|| panic!("no folder of panes in {page}"))
    };
    assert!(
        pane(&root, &first).contains("Crossed out") && pane(&second_at, &second).contains("Clashing"),
        "each written page has the panes of its own view"
    );
    let count = |store: &str, theme: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {theme}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {theme}: {printed}"))
    };
    stores.iter().for_each(|store| {
        let folder = made.home.join("site").join(store).join("checklist");
        let n = items(&read(&folder)).len();
        let panes = std::fs::read_dir(folder.join("pane")).map_or(0, Iterator::count);
        let addresses = 1 + n + n * (n - 1) / 2;
        let written = count(store, "checklist");
        assert!(
            written > addresses && written <= addresses * (panes + 1) + count(store, "raw"),
            "{store}: the site holds the checklist at {addresses} addresses, in {written} pages: {printed}"
        );
    });
}

fn sudoku(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "sudoku",
            "--view",
            "sudoku/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

fn stripped(fragment: &str) -> String {
    fragment
        .split('<')
        .enumerate()
        .map(|(at, part)| match (at, part.split_once('>')) {
            (0, _) => part,
            (_, Some((_, after))) => after,
            (_, None) => "",
        })
        .collect()
}

struct Cell {
    place: (u32, u32),
    wrong: bool,
    marked: bool,
    digits: Vec<(String, u32, String)>,
}

fn cells(page: &str) -> Vec<Cell> {
    page.split("<div ")
        .skip(1)
        .filter_map(|cell| {
            let (head, rest) = cell.split_once('>')?;
            head.contains(r#"class="spot cell"#)
                .then_some((head, rest))
        })
        .map(|(head, rest)| {
            let number = |name: &str| -> u32 {
                head.split_once(&format!("{name}=\""))
                    .and_then(|(_, value)| value.split_once('"'))
                    .and_then(|(value, _)| value.parse().ok())
                    .unwrap_or_else(|| panic!("no {name} in the cell {head}"))
            };
            let (marks, list) = rest
                .split_once(r#"<ul class="nots digits">"#)
                .unwrap_or_else(|| panic!("no digits in the cell {head}"));
            Cell {
                place: (number("data-row"), number("data-column")),
                wrong: head.contains(r#"class="spot cell contradiction""#),
                marked: marks.contains(r#"class="rest focus""#),
                digits: list
                    .split_once("</ul>")
                    .map_or(list, |(digits, _)| digits)
                    .split(r#"<li class=""#)
                    .skip(1)
                    .map(|item| {
                        let (class, rest) = item
                            .split_once('"')
                            .unwrap_or_else(|| panic!("no class of the digit {item}"));
                        let claim = rest
                            .split_once("focus=px-")
                            .and_then(|(_, after)| after.split_once('"'))
                            .and_then(|(number, _)| number.parse().ok())
                            .unwrap_or_else(|| panic!("no claim in the digit {item}"));
                        let digit = rest
                            .split_once("<a ")
                            .and_then(|(_, after)| after.split_once('>'))
                            .and_then(|(_, after)| after.split_once("</a>"))
                            .map(|(inside, _)| stripped(inside))
                            .unwrap_or_else(|| panic!("no digit in {item}"));
                        (class.to_owned(), claim, digit)
                    })
                    .collect(),
            }
        })
        .collect()
}

fn off(page: &str) -> Vec<(String, u32)> {
    page.split_once(r#"<ul class="nots unplaced">"#)
        .and_then(|(_, rest)| rest.split_once("</ul>"))
        .map(|(list, _)| list)
        .unwrap_or_else(|| panic!("no list of the facts that no cell holds in {page}"))
        .split("<li>")
        .skip(1)
        .map(|item| {
            let state = item
                .split_once(r#"class="badge "#)
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(state, _)| state.to_owned())
                .unwrap_or_else(|| panic!("no state of the fact {item}"));
            let claim = item
                .split_once(">px-")
                .and_then(|(_, rest)| rest.split_once('<'))
                .and_then(|(number, _)| number.parse().ok())
                .unwrap_or_else(|| panic!("no number of the fact {item}"));
            (state, claim)
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
struct Shown {
    accepted: usize,
    full: Vec<String>,
    small: Vec<String>,
    wrong: BTreeSet<u32>,
}

fn gridded(page: &str) -> Shown {
    let grid = cells(page);
    let facts = off(page);
    let there: Vec<&(String, u32, String)> = grid
        .iter()
        .filter(|cell| cell.place == (3, 4))
        .flat_map(|cell| &cell.digits)
        .collect();
    let at = |state: &str| -> Vec<String> {
        there
            .iter()
            .filter(|(class, ..)| class == state)
            .map(|(.., digit)| digit.clone())
            .collect()
    };
    Shown {
        accepted: grid
            .iter()
            .flat_map(|cell| &cell.digits)
            .filter(|(class, ..)| class == "on")
            .count()
            + facts
                .iter()
                .filter(|(state, _)| ["accepted", "contradiction"].contains(&state.as_str()))
                .count(),
        full: at("on"),
        small: at("open"),
        wrong: grid
            .iter()
            .filter(|cell| cell.wrong)
            .flat_map(|cell| {
                cell.digits
                    .iter()
                    .filter(|(class, ..)| class == "on")
                    .map(|(_, claim, _)| *claim)
            })
            .chain(
                facts
                    .iter()
                    .filter(|(state, _)| state == "contradiction")
                    .map(|(_, claim)| *claim),
            )
            .collect(),
    }
}

fn steered(pane: &str) -> String {
    pane.split("<a ")
        .find(|tag| {
            tag.split_once('>')
                .is_some_and(|(attributes, _)| attributes.contains(r#"class="pill flip""#))
        })
        .and_then(|tag| tag.split_once(r#"href=""#))
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(href, _)| href.replace("&amp;", "&"))
        .unwrap_or_else(|| panic!("no control in the pane {pane}"))
}

#[test]
fn the_grid_shows_each_view_of_the_sudoku_by_its_own_marks() {
    let made = scratch("praxis-wui-sudoku", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let claims = std::fs::read_to_string("../examples/sudoku/claims").unwrap();
    let alone = made.home.join("alone").join("examples");
    let folder = alone.join("sudoku");
    std::fs::create_dir_all(folder.join("machines")).unwrap();
    std::fs::copy("../examples/make", alone.join("make")).unwrap();
    std::fs::copy("../examples/sudoku/claims", folder.join("claims")).unwrap();
    std::fs::read_dir("../examples/sudoku/machines")
        .unwrap()
        .filter_map(Result::ok)
        .for_each(|entry| {
            std::fs::copy(
                entry.path(),
                folder.join("machines").join(entry.file_name()),
            )
            .unwrap();
        });
    let built = Command::new(alone.join("make"))
        .arg(made.home.join("alone").join("stores"))
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .env("PATH", &made.path)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "examples/make of the Sudoku alone: {built:?}"
    );
    let out = String::from_utf8(built.stdout).unwrap();
    let runs: usize = claims
        .lines()
        .filter_map(|line| line.strip_prefix("run "))
        .map(|rest| rest.split_whitespace().skip(2).count())
        .sum();
    let ending = |end: &str| out.lines().filter(|line| line.ends_with(end)).count();
    assert_eq!(
        (ending(": proved"), ending(": not proved")),
        (runs, 0),
        "examples/make proves each of the Sudoku's {runs} runs and prints no line \"not proved\": {out}"
    );
    let written: Vec<&str> = claims
        .lines()
        .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
        .collect();
    let printed_at = written.len()
        + claims
            .lines()
            .find_map(|line| line.strip_prefix("run machines/printed "))
            .map_or(0, |rest| rest.split_whitespace().count() - 1);
    std::fs::write(made.home.join("guess"), "").unwrap();
    let guess = std::fs::canonicalize("../examples/sudoku/machines/guess").unwrap();
    let trusted = ran(
        &made,
        "praxis",
        &["trust", "--view", "./guess", guess.to_str().unwrap()],
    );
    assert!(trusted.status.success(), "praxis trust: {trusted:?}");
    let hash = std::fs::read_to_string(made.home.join("guess"))
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("machine "))
        .map(str::to_owned)
        .unwrap_or_else(|| panic!("no machine in the view of guess"));
    let digits = |shown: &[&str]| {
        shown
            .iter()
            .map(|digit| (*digit).to_owned())
            .collect::<Vec<String>>()
    };
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let rows = [
        (
            "the view's file",
            Shown {
                accepted: 83,
                full: digits(&["3", "9"]),
                small: digits(&[]),
                wrong: of(&[1, 21, 23, 83]),
            },
        ),
        (
            "px-83 set aside",
            Shown {
                accepted: 82,
                full: digits(&["3"]),
                small: digits(&[]),
                wrong: of(&[]),
            },
        ),
        (
            "the machine guess not trusted",
            Shown {
                accepted: 82,
                full: digits(&["3"]),
                small: digits(&["9"]),
                wrong: of(&[]),
            },
        ),
        (
            "the log after the last sign of printed",
            Shown {
                accepted: 35,
                full: digits(&[]),
                small: digits(&["3", "9"]),
                wrong: of(&[]),
            },
        ),
    ];
    let aside = steered(&sudoku(&made, "/pane/px-83?theme=grid"));
    let pages = [
        sudoku(&made, "/?theme=grid"),
        sudoku(&made, &aside),
        sudoku(&made, &format!("/?theme=grid&drop=machine:{hash}")),
        sudoku(&made, &format!("/?theme=grid&at={printed_at}")),
    ];
    pages
        .iter()
        .zip(&rows)
        .for_each(|(page, (row, expected))| {
            assert_eq!(
                &gridded(page),
                expected,
                "the grid of {row} marks the row of the table: {page}"
            );
        });
    assert!(
        aside.contains("aside=px-83") && pages[1].contains("view changed"),
        "the control of px-83's pane sets it aside in the address alone, and the row of named views shows the change: {aside}"
    );
    assert!(
        pages[3].contains(r#"type="range""#) && pages[3].contains(&format!("{printed_at} / ")),
        "the slider under the grid stands at the action of the address: {}",
        pages[3]
    );
    let place = |number: usize| -> Option<(u32, u32)> {
        let (row, rest) = written
            .get(number.checked_sub(1)?)?
            .strip_prefix("statement The cell at row ")?
            .split_once(", column ")?;
        Some((row.parse().ok()?, rest.split_once(' ')?.0.parse().ok()?))
    };
    let reasons: BTreeSet<(u32, u32)> = written
        .iter()
        .find(|line| line.ends_with(" conclusion px-23"))
        .unwrap_or_else(|| panic!("no step concludes px-23"))
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("px-"))
        .filter_map(|number| number.parse::<usize>().ok())
        .filter(|number| *number != 23)
        .filter_map(place)
        .collect();
    let focused = sudoku(&made, "/?theme=grid&focus=px-23");
    assert!(
        reasons.len() == 8
            && cells(&focused)
                .iter()
                .filter(|cell| cell.marked)
                .map(|cell| cell.place)
                .collect::<BTreeSet<(u32, u32)>>()
                == reasons,
        "the focus on px-23 marks the eight cells of its premises, {reasons:?}: {focused}"
    );
    let row = sudoku(
        &made,
        "/?theme=grid&q=%28image%20%28converse%20row%29%20%223%22%29",
    );
    assert!(
        row.contains("<h1>10 facts</h1>")
            && row.matches("The cell at row 3, column").count() == 10,
        "the query (image (converse row) \"3\") lists the ten claims of row 3: {row}"
    );
    let number = sudoku(&made, "/?theme=grid&q=%28image%20row%20%22px-23%22%29");
    assert!(
        number.contains("<h1>0 facts and 1 value</h1>")
            && number.contains(r#"<span class="px">3</span>"#),
        "a named relation's member that is no claim is a member of a query's answer: {number}"
    );
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let led = |pane: &Path| -> PathBuf {
        pane.join(
            steered(&read(&pane.join("index.html")))
                .split('?')
                .next()
                .unwrap_or_default(),
        )
    };
    let root = made.home.join("site").join("sudoku").join("grid");
    let room = led(&root.join("pane").join("px-83"));
    [(&root, &rows[0]), (&room, &rows[1])]
        .iter()
        .for_each(|(folder, (row, expected))| {
            let page = read(&folder.join("index.html"));
            assert_eq!(
                &gridded(&page),
                expected,
                "the written grid of {row} marks the row of the table: {page}"
            );
        });
    assert!(
        led(&room.join("pane").join("px-83"))
            .join("index.html")
            .is_file(),
        "the control that restores px-83 on a written page leads to a written page"
    );
    let second = root
        .join("aside")
        .join("px-21")
        .join("pane")
        .join("px-23")
        .join("index.html");
    assert!(
        !read(&second).contains(r#"class="pill flip""#),
        "a written pane draws no control that would make a second change"
    );
    let count = |store: &str, theme: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {theme}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {theme}: {printed}"))
    };
    stores.iter().for_each(|store| {
        let panes: Vec<PathBuf> =
            std::fs::read_dir(made.home.join("site").join(store).join("grid").join("pane"))
                .map_or_else(
                    |_| Vec::new(),
                    |entries| {
                        entries
                            .filter_map(Result::ok)
                            .map(|entry| entry.path())
                            .collect()
                    },
                );
        let addresses = 1 + panes
            .iter()
            .filter(|pane| read(&pane.join("index.html")).contains(r#"class="pill flip""#))
            .count();
        assert!(
            count(store, "grid") <= addresses * (panes.len() + 1) + count(store, "raw")
                && count(store, "checklist") <= 5_000 + count(store, "raw"),
            "{store}: the site holds the grid at {addresses} addresses, and the checklist in at most 5,000 pages of its own: {printed}"
        );
    });
}

#[test]
fn the_machine_rules_does_not_prove_a_cell_from_the_rule_and_seven_others() {
    let made = scratch("praxis-sudoku-rules", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let claims = std::fs::read_to_string("../examples/sudoku/claims").unwrap();
    let statements: Vec<&str> = claims
        .lines()
        .filter_map(|line| line.strip_prefix("statement "))
        .collect();
    let step: Vec<&str> = claims
        .lines()
        .find(|line| line.starts_with("premises "))
        .unwrap_or_else(|| panic!("no claim with premises in the Sudoku"))
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("px-"))
        .filter_map(|number| number.parse::<usize>().ok())
        .filter_map(|number| statements.get(number.checked_sub(1)?).copied())
        .collect();
    let (conclusion, premises) = step
        .split_last()
        .unwrap_or_else(|| panic!("px-84 names no statement"));
    let ids: Vec<(String, &str)> = premises
        .iter()
        .map(|premise| {
            let wrote = ran(&made, "praxis", &["claim", "--store", ".", "--", premise]);
            assert!(wrote.status.success(), "praxis claim: {wrote:?}");
            (
                String::from_utf8(wrote.stdout).unwrap().trim_end().to_owned(),
                *premise,
            )
        })
        .collect();
    let record = |kind: &str, statement: &str| format!("{kind} {}\n{statement}", statement.len());
    let rules = std::fs::canonicalize("../examples/sudoku/machines/rules").unwrap();
    let exit = |left: Option<usize>| -> Option<i32> {
        let input: String = ids
            .iter()
            .enumerate()
            .filter(|(at, _)| Some(*at) != left)
            .map(|(_, pair)| pair.clone())
            .collect::<BTreeSet<(String, &str)>>()
            .into_iter()
            .map(|(_, premise)| record("premise", premise))
            .chain([record("conclusion", conclusion)])
            .collect();
        let child = Command::new(&rules)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut { child.stdin.as_ref().unwrap() }, input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        exit(None),
        Some(0),
        "rules proves px-84 from its nine premises"
    );
    premises.iter().enumerate().for_each(|(left, premise)| {
        assert_eq!(
            exit(Some(left)),
            Some(1),
            "rules does not prove px-84 without the premise {premise:?}"
        );
    });
}

fn weather(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "weather",
            "--view",
            "weather/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct Square {
    place: (u32, u32),
    named: String,
    differs: bool,
    wrong: bool,
    skies: Vec<(u32, String, bool)>,
}

struct Chart {
    signer: Option<String>,
    squares: Vec<Square>,
}

fn squares(chart: &str) -> Vec<Square> {
    chart
        .split("<div ")
        .skip(1)
        .filter_map(|square| {
            let (head, rest) = square.split_once('>')?;
            head.contains(r#"class="spot cell"#).then_some((head, rest))
        })
        .map(|(head, rest)| {
            let attribute = |name: &str| -> String {
                head.split_once(&format!("{name}=\""))
                    .and_then(|(_, value)| value.split_once('"'))
                    .map_or_else(String::new, |(value, _)| value.to_owned())
            };
            let number = |name: &str| -> u32 {
                attribute(name)
                    .parse()
                    .unwrap_or_else(|_| panic!("no {name} in the square {head}"))
            };
            let class = attribute("class");
            let classes: Vec<&str> = class.split(' ').collect();
            let list = rest
                .split_once(r#"<ul class="nots skies">"#)
                .map(|(_, list)| list.split_once("</ul>").map_or(list, |(items, _)| items))
                .unwrap_or_else(|| panic!("no skies in the square {head}"));
            Square {
                place: (number("data-row"), number("data-column")),
                named: rest
                    .split_once(r#"<span class="place">"#)
                    .and_then(|(_, after)| after.split_once("</span>"))
                    .map_or_else(String::new, |(place, _)| stripped(place)),
                differs: classes.contains(&"differs"),
                wrong: classes.contains(&"contradiction"),
                skies: list
                    .split(r#"<li class=""#)
                    .skip(1)
                    .map(|item| {
                        let (state, rest) = item
                            .split_once('"')
                            .unwrap_or_else(|| panic!("no class of the sky {item}"));
                        let claim = rest
                            .split_once("focus=px-")
                            .and_then(|(_, after)| after.split_once('"'))
                            .and_then(|(number, _)| number.parse().ok())
                            .unwrap_or_else(|| panic!("no claim of the sky {item}"));
                        let sky = rest
                            .split_once("<a ")
                            .and_then(|(_, after)| after.split_once('>'))
                            .and_then(|(_, after)| after.split_once("</a>"))
                            .map(|(inside, _)| stripped(inside))
                            .unwrap_or_else(|| panic!("no sky in {item}"));
                        (
                            claim,
                            sky,
                            state.split(' ').any(|word| word == "contested"),
                        )
                    })
                    .collect(),
            }
        })
        .collect()
}

fn charts(page: &str) -> Vec<Chart> {
    page.split("<section ")
        .skip(1)
        .filter_map(|chart| {
            let (head, body) = chart.split_once('>')?;
            head.contains(r#"class="chart""#).then_some((head, body))
        })
        .map(|(head, body)| Chart {
            signer: head
                .split_once(r#"data-signer=""#)
                .and_then(|(_, rest)| rest.split_once('"'))
                .map(|(key, _)| key.to_owned())
                .filter(|key| !key.is_empty()),
            squares: squares(
                body.split_once("</section>")
                    .map_or(body, |(inside, _)| inside),
            ),
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
struct Forecast {
    maps: usize,
    squares: BTreeSet<usize>,
    accepted: BTreeSet<u32>,
    contested: BTreeSet<u32>,
    conflicting: BTreeSet<u32>,
    differing: BTreeSet<(u32, u32)>,
}

fn forecast(page: &str) -> Forecast {
    let drawn = charts(page);
    let view = drawn
        .iter()
        .find(|chart| chart.signer.is_none())
        .unwrap_or_else(|| panic!("no map of the view in {page}"));
    let shown: Vec<(&Square, &(u32, String, bool))> = view
        .squares
        .iter()
        .flat_map(|square| square.skies.iter().map(move |sky| (square, sky)))
        .collect();
    Forecast {
        maps: drawn.iter().filter(|chart| chart.signer.is_some()).count(),
        squares: drawn.iter().map(|chart| chart.squares.len()).collect(),
        accepted: shown.iter().map(|(_, (claim, ..))| *claim).collect(),
        contested: shown
            .iter()
            .filter(|(_, (.., contested))| *contested)
            .map(|(_, (claim, ..))| *claim)
            .collect(),
        conflicting: shown
            .iter()
            .filter(|(square, _)| square.wrong)
            .map(|(_, (claim, ..))| *claim)
            .collect(),
        differing: drawn
            .iter()
            .filter(|chart| chart.signer.is_some())
            .flat_map(|chart| &chart.squares)
            .filter(|square| square.differs)
            .map(|square| square.place)
            .collect(),
    }
}

#[test]
fn the_maps_show_each_view_of_the_weather_by_their_own_marks() {
    let made = scratch("praxis-wui-weather", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let id = |file: &str| -> String {
        ssh_key::PublicKey::from_openssh(&std::fs::read_to_string(made.home.join(file)).unwrap())
            .unwrap()
            .fingerprint(ssh_key::HashAlg::Sha256)
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let (first, second) = (id("key.pub"), id("other.pub"));
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let at = |places: &[(u32, u32)]| places.iter().copied().collect::<BTreeSet<(u32, u32)>>();
    let both = [6, 7, 9, 10, 13, 14, 15, 16];
    let rows = [
        (
            "the view's file",
            Forecast {
                maps: 2,
                squares: BTreeSet::from([12]),
                accepted: (1..=16).collect(),
                contested: of(&both),
                conflicting: of(&both),
                differing: at(&[(2, 2), (2, 3), (3, 1), (3, 2)]),
            },
        ),
        (
            "the first key alone trusted",
            Forecast {
                maps: 1,
                squares: BTreeSet::from([12]),
                accepted: (1..=12).collect(),
                contested: of(&[]),
                conflicting: of(&[]),
                differing: at(&[]),
            },
        ),
        (
            "the second key alone trusted",
            Forecast {
                maps: 1,
                squares: BTreeSet::from([12]),
                accepted: of(&[1, 2, 3, 4, 5, 8, 11, 12, 13, 14, 15, 16]),
                contested: of(&[]),
                conflicting: of(&[]),
                differing: at(&[]),
            },
        ),
        (
            "px-13 set aside",
            Forecast {
                maps: 2,
                squares: BTreeSet::from([12]),
                accepted: (1..=16).filter(|number| *number != 13).collect(),
                contested: of(&[6, 7, 9, 10, 14, 15, 16]),
                conflicting: of(&[7, 9, 10, 14, 15, 16]),
                differing: at(&[(2, 3), (3, 1), (3, 2)]),
            },
        ),
    ];
    let aside = steered(&weather(&made, "/pane/px-13?theme=maps"));
    let pages = [
        weather(&made, "/?theme=maps"),
        weather(&made, &format!("/?theme=maps&drop=key:{second}")),
        weather(&made, &format!("/?theme=maps&drop=key:{first}")),
        weather(&made, &aside),
    ];
    pages
        .iter()
        .zip(&rows)
        .for_each(|(page, (row, expected))| {
            assert_eq!(
                &forecast(page),
                expected,
                "the maps of {row} mark the row of the table: {page}"
            );
        });
    let drawn = charts(&pages[0]);
    assert!(
        pages[0].contains("<h1>2 maps of 12 squares</h1>")
            && drawn
                .iter()
                .filter_map(|chart| chart.signer.clone())
                .collect::<Vec<String>>()
                == BTreeSet::from([first.clone(), second.clone()])
                    .into_iter()
                    .collect::<Vec<String>>(),
        "the page in the view's file draws two maps of 12 squares, one for each key, in the order of the keys' ids, in which the trust panel lists them: {}",
        pages[0]
    );
    assert!(
        pages[0].contains(r#"<p class="note">Forecasts of Saturday, 19 June 2027.</p>"#),
        "the line under the heading names the day that the relation day names, without the comma that closes the date: {}",
        pages[0]
    );
    let sheet = pages[0]
        .split_once(r#"class="theme">"#)
        .and_then(|(_, rest)| rest.split_once("</style>"))
        .map(|(sheet, _)| sheet)
        .unwrap_or_else(|| panic!("no theme's sheet in {}", pages[0]));
    let square: u32 = sheet
        .split_once(".maps .cell {")
        .and_then(|(_, rest)| rest.split_once('}'))
        .and_then(|(body, _)| body.split_once(" width: "))
        .and_then(|(_, rest)| rest.split_once("ch;"))
        .and_then(|(width, _)| width.parse().ok())
        .unwrap_or_else(|| panic!("no width of a square in ch in {sheet}"));
    assert!(
        2 * 4 * square * 9 + 2 * 20 <= 1_790 * 7 / 10 - 2 * 20,
        "two maps of 4 squares {square} ch wide, a ch 9 points wide, and a gap of 2 * 20 points fit side by side in the drawing of a window 1,790 points wide, 70% of the window less its padding: {sheet}"
    );
    let skies = |signer: &str, place: (u32, u32)| -> Vec<String> {
        drawn
            .iter()
            .filter(|chart| chart.signer.as_deref() == Some(signer))
            .flat_map(|chart| &chart.squares)
            .filter(|square| square.place == place)
            .flat_map(|square| square.skies.iter().map(|(_, sky, _)| sky.clone()))
            .collect()
    };
    assert!(
        [(2, 2), (3, 1)]
            .iter()
            .all(|place| skies(&first, *place) == ["rain"] && skies(&second, *place) == ["cloud"]),
        "the first key's map has rain over Millbrook and Port Ansel, and the second key's map cloud: {}",
        pages[0]
    );
    assert_eq!(
        drawn
            .iter()
            .flat_map(|chart| &chart.squares)
            .filter(|square| square.differs)
            .map(|square| square.named.as_str())
            .collect::<BTreeSet<&str>>(),
        BTreeSet::from(["Harlow", "Millbrook", "Port Ansel", "Saltmarsh"]),
        "exactly the squares of Millbrook, Harlow, Port Ansel, and Saltmarsh have the mark of a difference: {}",
        pages[0]
    );
    let whole = drawn
        .iter()
        .find(|chart| chart.signer.is_none())
        .unwrap_or_else(|| panic!("no map of the view in {}", pages[0]));
    let wrong: Vec<&Square> = whole.squares.iter().filter(|square| square.wrong).collect();
    assert!(
        wrong.len() == 4
            && wrong.iter().all(|square| {
                square
                    .skies
                    .iter()
                    .map(|(_, sky, _)| sky)
                    .collect::<BTreeSet<&String>>()
                    .len()
                    == 2
                    && square.skies.iter().all(|(.., contested)| *contested)
            })
            && whole.squares.iter().all(|square| !square.differs),
        "the map of the view shows both skies in the four squares, each with the mark of a contested claim, in a square with the mark of a contradiction: {}",
        pages[0]
    );
    [&pages[1], &pages[2]].iter().for_each(|page| {
        let drawn = charts(page);
        assert!(
            matches!(drawn.as_slice(), [one, view] if one.signer.is_some() && view.signer.is_none() && one.squares == view.squares)
                && page.contains("<h1>1 map of 12 squares</h1>"),
            "with one key dropped, the page draws one map, and the map of the view equals it: {page}"
        );
    });
    assert!(
        aside.contains("aside=px-13")
            && pages[3].contains("view changed")
            && pages[3]
                .split_once(r#"data-asked="px-13""#)
                .is_some_and(|(_, pane)| {
                    pane.contains("badge contested") && pane.contains(r#"class="pill flip""#)
                }),
        "the control of px-13's pane sets it aside in the address alone, and its pane shows it contested, with the control that restores it: {}",
        pages[3]
    );
    let rain = weather(
        &made,
        "/?theme=maps&q=%28image%20%28converse%20sky%29%20%22rain%22%29",
    );
    assert!(
        rain.contains("<h1>4 forecasts</h1>")
            && rain
                .split(r#"<span class="px">px-"#)
                .skip(1)
                .filter_map(|rest| rest.split_once('<'))
                .filter_map(|(number, _)| number.parse().ok())
                .collect::<BTreeSet<u32>>()
                == of(&[1, 2, 6, 9]),
        "the query (image (converse sky) \"rain\") lists px-1, px-2, px-6, and px-9: {rain}"
    );
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let led = |pane: &Path| -> PathBuf {
        pane.join(
            steered(&read(&pane.join("index.html")))
                .split('?')
                .next()
                .unwrap_or_default(),
        )
    };
    let root = made.home.join("site").join("weather").join("maps");
    let room = led(&root.join("pane").join("px-13"));
    [(&root, &rows[0]), (&room, &rows[3])]
        .iter()
        .for_each(|(folder, (row, expected))| {
            let page = read(&folder.join("index.html"));
            assert_eq!(
                &forecast(&page),
                expected,
                "the written maps of {row} mark the row of the table: {page}"
            );
        });
    assert!(
        led(&room.join("pane").join("px-13"))
            .join("index.html")
            .is_file(),
        "the control that restores px-13 on a written page leads to a written page"
    );
    assert!(
        !read(&room.join("pane").join("px-14").join("index.html")).contains(r#"class="pill flip""#),
        "a written pane draws no control that would make a second change"
    );
    let count = |store: &str, theme: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {theme}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {theme}: {printed}"))
    };
    stores.iter().for_each(|store| {
        let panes: Vec<PathBuf> =
            std::fs::read_dir(made.home.join("site").join(store).join("maps").join("pane"))
                .map_or_else(
                    |_| Vec::new(),
                    |entries| {
                        entries
                            .filter_map(Result::ok)
                            .map(|entry| entry.path())
                            .collect()
                    },
                );
        let addresses = 1 + panes
            .iter()
            .filter(|pane| read(&pane.join("index.html")).contains(r#"class="pill flip""#))
            .count();
        assert!(
            count(store, "maps") <= addresses * (panes.len() + 1) + count(store, "raw"),
            "{store}: the site holds the maps at {addresses} addresses: {printed}"
        );
    });
    let stated: [(&str, &str, usize); 19] = [
        ("decision", "checklist", 1_978),
        ("decision", "grid", 152),
        ("decision", "maps", 151),
        ("dinner", "checklist", 1_185),
        ("dinner", "grid", 132),
        ("dinner", "maps", 92),
        ("fleet", "checklist", 726),
        ("fleet", "grid", 82),
        ("fleet", "maps", 81),
        ("picnic", "checklist", 4_214),
        ("picnic", "grid", 111),
        ("picnic", "maps", 108),
        ("sudoku", "checklist", 361),
        ("sudoku", "grid", 894),
        ("sudoku", "maps", 893),
        ("tracker", "checklist", 3_058),
        ("tracker", "grid", 199),
        ("tracker", "maps", 124),
        ("weather", "maps", 260),
    ];
    assert_eq!(
        stated
            .iter()
            .map(|(store, theme, _)| (*store, *theme, count(store, theme)))
            .collect::<Vec<(&str, &str, usize)>>(),
        stated.to_vec(),
        "each written site holds the count of pages that the documents state"
    );
}

#[test]
fn the_machine_one_sky_proves_a_not_of_two_skies_of_one_square_and_no_other() {
    let made = scratch("praxis-weather-one-sky", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let claims = std::fs::read_to_string("../examples/weather/claims").unwrap();
    let statements: Vec<&str> = claims
        .lines()
        .filter_map(|line| line.strip_prefix("statement "))
        .collect();
    let first_not: Vec<&str> = claims
        .lines()
        .find(|line| line.starts_with("premises "))
        .unwrap_or_else(|| panic!("no NOT in the weather"))
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("px-"))
        .filter_map(|number| number.parse::<usize>().ok())
        .filter_map(|number| statements.get(number.checked_sub(1)?).copied())
        .collect();
    let apart: Vec<&str> = [0, 15]
        .iter()
        .filter_map(|at| statements.get(*at).copied())
        .collect();
    let one_sky = std::fs::canonicalize("../examples/weather/machines/one-sky").unwrap();
    let exit = |premises: &[&str]| -> Option<i32> {
        let input: String = premises
            .iter()
            .map(|premise| {
                let wrote = ran(&made, "praxis", &["claim", "--store", ".", "--", premise]);
                assert!(wrote.status.success(), "praxis claim: {wrote:?}");
                (
                    String::from_utf8(wrote.stdout).unwrap().trim_end().to_owned(),
                    *premise,
                )
            })
            .collect::<BTreeSet<(String, &str)>>()
            .into_iter()
            .map(|(_, premise)| format!("premise {}\n{premise}", premise.len()))
            .collect();
        let child = Command::new(&one_sky)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut { child.stdin.as_ref().unwrap() }, input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        (first_not.len(), exit(&first_not)),
        (2, Some(0)),
        "one-sky proves px-17, the NOT of two skies over Millbrook: {first_not:?}"
    );
    assert_eq!(
        (apart.len(), exit(&apart)),
        (2, Some(1)),
        "one-sky does not prove a NOT of two forecasts of different squares: {apart:?}"
    );
}

fn constitution(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "constitution",
            "--view",
            "constitution/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

struct Part {
    number: u32,
    classes: Vec<String>,
    struck: bool,
    with: String,
}

fn parts(page: &str) -> Vec<Part> {
    page.split_once(r#"<ol class="nots parts">"#)
        .and_then(|(_, rest)| rest.split_once("</ol>"))
        .map(|(list, _)| list)
        .unwrap_or_else(|| panic!("no text in {page}"))
        .split("<li ")
        .skip(1)
        .map(|item| {
            let (head, body) = item
                .split_once('>')
                .unwrap_or_else(|| panic!("no part in {item}"));
            Part {
                number: body
                    .split_once("focus=px-")
                    .map(|(_, rest)| {
                        rest.chars()
                            .take_while(char::is_ascii_digit)
                            .collect::<String>()
                    })
                    .and_then(|number| number.parse().ok())
                    .unwrap_or_else(|| panic!("no claim of the part {item}")),
                classes: head
                    .split_once(r#"class=""#)
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map_or_else(Vec::new, |(class, _)| {
                        class.split(' ').map(str::to_owned).collect()
                    }),
                struck: body.contains("<s>"),
                with: body
                    .split_once(r#"<p class="with">"#)
                    .and_then(|(_, rest)| rest.split_once("</p>"))
                    .map_or_else(String::new, |(with, _)| stripped(with)),
            }
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
struct Year {
    heading: String,
    full: usize,
    struck: BTreeSet<u32>,
    conflicting: usize,
}

fn marked(page: &str) -> Year {
    let drawn = parts(page);
    let classed = |part: &Part, class: &str| part.classes.iter().any(|named| named == class);
    Year {
        heading: page
            .split_once("<h1>")
            .and_then(|(_, rest)| rest.split_once("</h1>"))
            .map_or_else(String::new, |(heading, _)| heading.to_owned()),
        full: drawn.iter().filter(|part| classed(part, "on")).count(),
        struck: drawn
            .iter()
            .filter(|part| part.struck)
            .map(|part| part.number)
            .collect(),
        conflicting: drawn
            .iter()
            .filter(|part| classed(part, "contradiction"))
            .count(),
    }
}

fn choices(page: &str, row: &str) -> Vec<(String, String, bool)> {
    page.split_once(&format!(r#"class="choice {row}""#))
        .and_then(|(_, rest)| rest.split_once("</nav>"))
        .map(|(options, _)| options)
        .unwrap_or_else(|| panic!("no row {row} in {page}"))
        .split("<a ")
        .skip(1)
        .map(|link| {
            let (attributes, rest) = link
                .split_once('>')
                .unwrap_or_else(|| panic!("no link in {link}"));
            (
                stripped(rest.split_once("</a>").map_or(rest, |(words, _)| words)),
                attributes
                    .split_once(r#"href=""#)
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map_or_else(String::new, |(href, _)| href.replace("&amp;", "&")),
                attributes.contains(r#"aria-checked="true""#),
            )
        })
        .collect()
}

#[test]
fn the_text_shows_each_year_of_the_constitution_by_its_own_marks() {
    let made = scratch("praxis-wui-constitution", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let total = 46;
    let table: [(&str, usize, usize, usize, usize); 10] = [
        ("1788", 14, 2, 7, 0),
        ("1791", 16, 3, 8, 0),
        ("1804", 20, 4, 9, 2),
        ("1865", 24, 5, 10, 4),
        ("1868", 28, 6, 11, 6),
        ("1913", 32, 7, 12, 8),
        ("1919", 34, 7, 13, 8),
        ("1920", 36, 8, 14, 8),
        ("1933", 44, 10, 16, 12),
        ("1971", 46, 11, 17, 12),
    ];
    let first = constitution(&made, "/?theme=text");
    let stops = choices(&first, "stops");
    assert_eq!(
        stops
            .iter()
            .map(|(year, ..)| year.as_str())
            .collect::<Vec<&str>>(),
        table
            .iter()
            .map(|(year, ..)| *year)
            .collect::<Vec<&str>>(),
        "the slider has a stop for each year that the relation year names"
    );
    let pages: Vec<(&str, String, String)> = table
        .iter()
        .zip(&stops)
        .map(|((year, actions, kept, all, conflicting), (_, href, _))| {
            let at = href
                .split(['?', '&'])
                .find_map(|pair| pair.strip_prefix("at="))
                .map_or(total, |at| at.parse().unwrap());
            let page = constitution(&made, href);
            let none = choices(&page, "superseded")
                .into_iter()
                .find(|(words, ..)| words == "none")
                .map(|(_, href, _)| href)
                .unwrap_or_else(|| panic!("no control of nothing set aside at {href}"));
            let bare = constitution(&made, &none);
            let struck = if *year < "1919" {
                of(&[2, 3, 4, 5, 6])
            } else {
                of(&[2, 3, 4, 5, 6, 17])
            };
            assert_eq!(
                (at, marked(&page), marked(&bare)),
                (
                    *actions,
                    Year {
                        heading: format!("{kept} of {all} parts in force"),
                        full: *kept,
                        struck,
                        conflicting: 0,
                    },
                    Year {
                        heading: format!("{all} of {all} parts in force"),
                        full: *all,
                        struck: of(&[]),
                        conflicting: *conflicting,
                    },
                ),
                "the text of {year}, at {href} and {none}, marks the row of the table in the view's file and with nothing set aside"
            );
            [&page, &bare].iter().for_each(|shown| {
                assert_eq!(
                    choices(shown, "stops")
                        .into_iter()
                        .filter(|(.., on)| *on)
                        .map(|(named, ..)| named)
                        .collect::<Vec<String>>(),
                    vec![(*year).to_owned()],
                    "the slider stands at {year} in the view's file and with nothing set aside"
                );
            });
            assert!(
                *actions == total || none.contains(&format!("at={actions}&")),
                "the control of nothing set aside keeps the position in the log: {none}"
            );
            (*year, page, bare)
        })
        .collect();
    let at = |year: &str| {
        pages
            .iter()
            .find(|(named, ..)| *named == year)
            .unwrap_or_else(|| panic!("no page of {year}"))
    };
    let (_, _, ratified) = at("1788");
    assert!(
        parts(ratified)
            .iter()
            .map(|part| part.number)
            .collect::<BTreeSet<u32>>()
            == (1..=7).collect::<BTreeSet<u32>>()
            && parts(ratified)
                .iter()
                .all(|part| part.classes.iter().any(|class| class == "on") && !part.struck),
        "the text of 1788 with nothing set aside draws px-1 to px-7 in full and no other statement"
    );
    let (_, amended, _) = at("1971");
    assert!(
        parts(amended)
            .iter()
            .any(|part| part.number == 3 && part.struck && part.with == "with Amendment XVII"),
        "the text of 1971 in the view's file strikes px-3 through and names Amendment XVII under it"
    );
    let (_, enacted, _) = at("1913");
    assert!(
        stripped(enacted).contains("The text after the store's first 32 of 46 entries.")
            && stripped(enacted)
                .contains("Trust: the records and the clerks of the named view “view”"),
        "the text of 1913 counts its entries in the plural of entry, and its trust line names the view in quotes: {enacted}"
    );
    let restored = steered(&constitution(&made, "/pane/px-3?theme=text"));
    let back = constitution(&made, &restored);
    assert!(
        restored.contains("restore=px-3")
            && parts(&back).iter().any(|part| {
                part.number == 3
                    && !part.struck
                    && part.classes.iter().any(|class| class == "contradiction")
                    && part.with == "with Amendment XVII"
            })
            && back.contains("view changed"),
        "the control of px-3's pane restores it in the address alone, and the text then shows px-3 in a conflict with Amendment XVII: {restored}"
    );
    let listed = constitution(
        &made,
        "/?theme=text&q=%28image%20%28converse%20year%29%20%221933%22%29",
    );
    assert!(
        listed.contains("<h1>2 parts</h1>")
            && listed
                .split(r#"<span class="px">px-"#)
                .skip(1)
                .filter_map(|rest| rest.split_once('<'))
                .filter_map(|(number, _)| number.parse().ok())
                .collect::<BTreeSet<u32>>()
                == of(&[19, 21]),
        "the query (image (converse year) \"1933\") lists px-19 and px-21"
    );
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let linked = |folder: &Path, row: &str| -> BTreeSet<PathBuf> {
        choices(&read(&folder.join("index.html")), row)
            .iter()
            .filter(|(words, ..)| row == "stops" || words == "none")
            .map(|(_, href, _)| {
                std::fs::canonicalize(folder.join(href))
                    .unwrap_or_else(|e| panic!("{href} from {}: {e}", folder.display()))
            })
            .collect()
    };
    let root = std::fs::canonicalize(made.home.join("site").join("constitution").join("text"))
        .unwrap();
    let years = linked(&root, "stops");
    let bare = linked(&root, "superseded")
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("no written control of nothing set aside"));
    let bare_years = linked(&bare, "stops");
    assert!(
        years.len() == 10
            && bare_years.len() == 10
            && years.contains(&root)
            && bare_years.contains(&bare)
            && years.is_disjoint(&bare_years)
            && years.iter().all(|folder| linked(folder, "stops") == years)
            && bare_years
                .iter()
                .all(|folder| linked(folder, "stops") == bare_years),
        "a written site holds the 20 pages of text, each linked from the slider of the others: {years:?} {bare_years:?}"
    );
    let count = |store: &str, theme: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {theme}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {theme}: {printed}"))
    };
    stores.iter().for_each(|store| {
        let folder = made.home.join("site").join(store).join("text");
        let panes: Vec<PathBuf> = std::fs::read_dir(folder.join("pane")).map_or_else(
            |_| Vec::new(),
            |entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .collect()
            },
        );
        let addresses = 1 + panes
            .iter()
            .filter(|pane| read(&pane.join("index.html")).contains(r#"class="pill flip""#))
            .count();
        let stops = choices(&read(&folder.join("index.html")), "stops").len();
        assert!(
            count(store, "text") <= (2 * stops + addresses) * (panes.len() + 1) + count(store, "raw"),
            "{store}: the site holds the text at {stops} stops and {addresses} addresses: {printed}"
        );
    });
    let stated: [(&str, &str, usize); 11] = [
        ("constitution", "checklist", 3_753),
        ("constitution", "grid", 226),
        ("constitution", "maps", 105),
        ("constitution", "text", 267),
        ("decision", "text", 151),
        ("dinner", "text", 131),
        ("fleet", "text", 96),
        ("picnic", "text", 110),
        ("sudoku", "text", 893),
        ("tracker", "text", 220),
        ("weather", "text", 260),
    ];
    assert_eq!(
        stated
            .iter()
            .map(|(store, theme, _)| (*store, *theme, count(store, theme)))
            .collect::<Vec<(&str, &str, usize)>>(),
        stated.to_vec(),
        "each written site holds the count of pages that the documents state"
    );
}

#[test]
fn the_machine_supersedes_proves_a_not_of_a_part_and_its_amendment_and_no_other() {
    let made = scratch(
        "praxis-constitution-supersedes",
        &std::env::var_os("PATH").unwrap(),
    );
    let claims = std::fs::read_to_string("../examples/constitution/claims").unwrap();
    let written: Vec<&str> = claims
        .lines()
        .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
        .collect();
    let statement = |number: usize| -> &str {
        written
            .get(number.saturating_sub(1))
            .and_then(|line| line.strip_prefix("statement "))
            .unwrap_or_else(|| panic!("px-{number} is no statement of the Constitution"))
    };
    let superseding: Vec<&str> = written
        .get(15)
        .and_then(|line| line.strip_prefix("premises "))
        .unwrap_or_else(|| panic!("px-16 is no NOT of the Constitution"))
        .split_whitespace()
        .filter_map(|word| word.strip_prefix("px-"))
        .filter_map(|number| number.parse().ok())
        .map(statement)
        .collect();
    let supersedes =
        std::fs::canonicalize("../examples/constitution/machines/supersedes").unwrap();
    let exit = |premises: &[&str]| -> Option<i32> {
        let input: String = premises
            .iter()
            .map(|premise| format!("premise {}\n{premise}", premise.len()))
            .collect();
        let child = Command::new(&supersedes)
            .current_dir(&made.home)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut { child.stdin.as_ref().unwrap() }, input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        (superseding.len(), exit(&superseding)),
        (2, Some(0)),
        "supersedes proves px-16, the NOT of px-3 and Amendment XVII: {superseding:?}"
    );
    assert_eq!(
        exit(&[statement(1), statement(8)]),
        Some(1),
        "supersedes does not prove a NOT of px-1 and px-8, two parts that no amendment set against each other"
    );
}

fn schooled(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "schools",
            "--view",
            "schools/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

struct School {
    machine: String,
    trusted: bool,
    controls: Vec<(String, String)>,
}

fn row(page: &str) -> Vec<School> {
    page.split_once(r#"class="schools""#)
        .and_then(|(_, rest)| rest.split_once("</ul>"))
        .map(|(row, _)| row)
        .unwrap_or_else(|| panic!("no row of schools in {page}"))
        .split("<li ")
        .skip(1)
        .map(|member| {
            let (tag, body) = member
                .split_once('>')
                .unwrap_or_else(|| panic!("no school in {member}"));
            School {
                machine: tag
                    .split_once(r#"data-machine=""#)
                    .and_then(|(_, rest)| rest.split_once('"'))
                    .map_or_else(String::new, |(machine, _)| machine.to_owned()),
                trusted: tag.contains(r#"class="member on""#),
                controls: body
                    .split("<a ")
                    .skip(1)
                    .map(|link| {
                        let (attributes, rest) = link
                            .split_once('>')
                            .unwrap_or_else(|| panic!("no link in {link}"));
                        (
                            stripped(rest.split_once("</a>").map_or(rest, |(words, _)| words)),
                            attributes
                                .split_once(r#"href=""#)
                                .and_then(|(_, rest)| rest.split_once('"'))
                                .map_or_else(String::new, |(href, _)| href.replace("&amp;", "&")),
                        )
                    })
                    .collect(),
            }
        })
        .collect()
}

fn statements(page: &str) -> Vec<(u32, String)> {
    page.split_once(r#"class="nots statements""#)
        .and_then(|(_, rest)| rest.split_once("</ol>"))
        .map(|(list, _)| list)
        .unwrap_or_else(|| panic!("no statements in {page}"))
        .split("<li ")
        .skip(1)
        .map(|item| {
            (
                item.split_once("focus=px-")
                    .map(|(_, rest)| {
                        rest.chars()
                            .take_while(char::is_ascii_digit)
                            .collect::<String>()
                    })
                    .and_then(|number| number.parse().ok())
                    .unwrap_or_else(|| panic!("no claim of the statement {item}")),
                item.to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_schools_show_each_trust_of_the_argument_by_their_own_marks() {
    let made = scratch("praxis-wui-schools", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let hashed = |name: &str| -> String {
        ssh_key::HashAlg::Sha256
            .digest(&std::fs::read(format!("../examples/schools/machines/{name}")).unwrap())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    };
    let determinist = hashed("hard-determinist");
    let libertarian = hashed("libertarian");
    let compatibilist = hashed("compatibilist");
    let held = |schools: &[&String]| -> BTreeSet<String> {
        schools.iter().copied().cloned().collect()
    };
    let first = schooled(&made, "/?theme=schools");
    let members = row(&first);
    let control = |school: &String, words: &str| -> String {
        members
            .iter()
            .find(|member| member.machine == *school)
            .and_then(|member| member.controls.iter().find(|(said, _)| said == words))
            .map(|(_, href)| href.clone())
            .unwrap_or_else(|| {
                panic!("no control {words} of the school {school} in the row: {first}")
            })
    };
    let all: BTreeSet<u32> = (1..=9).collect();
    let seven = of(&[1, 2, 3, 4, 5, 8, 9]);
    let table = [
        (
            "hard-determinist",
            control(&determinist, "only"),
            held(&[&determinist]),
            of(&[1, 2, 4, 7, 8]),
            of(&[]),
            of(&[]),
        ),
        (
            "libertarian",
            control(&libertarian, "only"),
            held(&[&libertarian]),
            of(&[2, 3, 5, 7, 9]),
            of(&[]),
            of(&[]),
        ),
        (
            "compatibilist",
            control(&compatibilist, "only"),
            held(&[&compatibilist]),
            of(&[1, 3, 6, 7, 9]),
            of(&[]),
            of(&[]),
        ),
        (
            "hard-determinist, libertarian",
            control(&compatibilist, "drop"),
            held(&[&determinist, &libertarian]),
            &all - &of(&[6]),
            seven.clone(),
            of(&[1, 9]),
        ),
        (
            "hard-determinist, compatibilist",
            control(&libertarian, "drop"),
            held(&[&determinist, &compatibilist]),
            all.clone(),
            seven.clone(),
            of(&[2, 9]),
        ),
        (
            "libertarian, compatibilist",
            control(&determinist, "drop"),
            held(&[&libertarian, &compatibilist]),
            all.clone(),
            seven.clone(),
            of(&[1, 2]),
        ),
        (
            "all three, the view file",
            "/?theme=schools".to_owned(),
            held(&[&determinist, &libertarian, &compatibilist]),
            all.clone(),
            seven.clone(),
            of(&[1, 2, 9]),
        ),
    ];
    let marked = |page: &str, mark: &str| -> BTreeSet<u32> {
        statements(page)
            .into_iter()
            .filter(|(_, item)| item.contains(&format!(r#"class="badge {mark}""#)))
            .map(|(number, _)| number)
            .collect()
    };
    let rows: Vec<(String, String, String)> = table
        .iter()
        .flat_map(|(named, target, trusted, accepted, wrong, contested)| {
            let page = schooled(&made, target);
            let heading = format!(
                "{} of 3 schools trusted, {} of 9 statements accepted, {} in a contradiction",
                trusted.len(),
                accepted.len(),
                if wrong.is_empty() {
                    "none".to_owned()
                } else {
                    wrong.len().to_string()
                }
            );
            [
                compared(
                    &format!("the schools that the row marks trusted with {named}"),
                    row(&page)
                        .into_iter()
                        .filter(|school| school.trusted)
                        .map(|school| school.machine)
                        .collect::<BTreeSet<String>>(),
                    trusted.clone(),
                ),
                compared(&format!("the heading with {named}"), headed(&page), heading),
                compared(
                    &format!("the accepted statements with {named}"),
                    marked(&page, "accepted"),
                    accepted.clone(),
                ),
                compared(
                    &format!("the statements in a contradiction with {named}"),
                    marked(&page, "contradiction"),
                    wrong.clone(),
                ),
                compared(
                    &format!("the contested statements with {named}"),
                    marked(&page, "contested"),
                    contested.clone(),
                ),
            ]
        })
        .collect();
    let reasons: Vec<String> = statements(&schooled(&made, &table[0].1))
        .into_iter()
        .filter(|(number, _)| *number == 4)
        .flat_map(|(_, item)| {
            item.split(r#"<p class="why">"#)
                .skip(1)
                .filter_map(|rest| rest.split_once("</p>").map(|(why, _)| stripped(why)))
                .collect::<Vec<String>>()
        })
        .collect();
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let site = made.home.join("site");
    let root = std::fs::canonicalize(site.join("schools").join("schools")).unwrap();
    let linked = |folder: &Path| -> BTreeSet<PathBuf> {
        row(&read(&folder.join("index.html")))
            .into_iter()
            .flat_map(|school| school.controls)
            .map(|(_, href)| {
                std::fs::canonicalize(folder.join(&href))
                    .unwrap_or_else(|e| panic!("{href} from {}: {e}", folder.display()))
            })
            .collect()
    };
    let reached: BTreeSet<PathBuf> = std::iter::successors(
        Some(BTreeSet::from([root.clone()])),
        |seen: &BTreeSet<PathBuf>| {
            let next: BTreeSet<PathBuf> = seen
                .iter()
                .flat_map(|folder| linked(folder))
                .chain(seen.iter().cloned())
                .collect();
            (next.len() > seen.len()).then_some(next)
        },
    )
    .last()
    .unwrap_or_default();
    let trusting: BTreeSet<BTreeSet<String>> = reached
        .iter()
        .map(|folder| {
            row(&read(&folder.join("index.html")))
                .into_iter()
                .filter(|school| school.trusted)
                .map(|school| school.machine)
                .collect()
        })
        .collect();
    let expected: BTreeSet<BTreeSet<String>> = [
        held(&[&determinist, &libertarian, &compatibilist]),
        held(&[&libertarian, &compatibilist]),
        held(&[&determinist, &compatibilist]),
        held(&[&determinist, &libertarian]),
        held(&[&determinist]),
        held(&[&libertarian]),
        held(&[&compatibilist]),
    ]
    .into_iter()
    .collect();
    let count = |store: &str, theme: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {theme}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {theme}: {printed}"))
    };
    let bounded: Vec<(String, String, String)> = stores
        .iter()
        .map(|store| {
            let schools = row(&read(&site.join(store).join("schools").join("index.html"))).len();
            compared(
                &format!(
                    "{store}: at most its pages of the theme raw and two for each of its {schools} schools"
                ),
                count(store, "schools") <= count(store, "raw") + 2 * schools,
                true,
            )
        })
        .collect();
    let stated: [(&str, usize); 9] = [
        ("constitution", 103),
        ("decision", 105),
        ("dinner", 87),
        ("fleet", 76),
        ("picnic", 134),
        ("schools", 107),
        ("sudoku", 587),
        ("tracker", 104),
        ("weather", 110),
    ];
    let differ: Vec<String> = rows
        .into_iter()
        .chain([
            compared(
                "the lines beside px-4 with hard-determinist alone",
                reasons,
                vec!["derived by px-10 from px-1 and px-2".to_owned()],
            ),
            compared(
                "the written pages of argument, and the schools that the row of each marks trusted",
                (reached.len(), reached.contains(&root), trusting),
                (7, true, expected),
            ),
            compared(
                "the pages of the theme schools of each store",
                stated
                    .iter()
                    .map(|(store, _)| (*store, count(store, "schools")))
                    .collect::<Vec<(&str, usize)>>(),
                stated.to_vec(),
            ),
        ])
        .chain(bounded)
        .filter(|(_, got, wanted)| got != wanted)
        .map(|(what, got, wanted)| format!("{what}: the pages show {got}, and docs/32 states {wanted}"))
        .collect();
    assert!(
        differ.is_empty(),
        "the pages differ from docs/32-schools.md:\n{}",
        differ.join("\n")
    );
}

#[test]
fn the_machine_libertarian_proves_px_9_and_not_px_1() {
    let made = scratch(
        "praxis-schools-libertarian",
        &std::env::var_os("PATH").unwrap(),
    );
    let claims = std::fs::read_to_string("../examples/schools/claims").unwrap();
    let statement = |number: usize| -> String {
        claims
            .lines()
            .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
            .nth(number.saturating_sub(1))
            .and_then(|line| line.strip_prefix("statement "))
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("px-{number} is no statement of the schools"))
    };
    let libertarian = std::fs::canonicalize("../examples/schools/machines/libertarian").unwrap();
    let exit = |stated: &str| -> Option<i32> {
        let child = Command::new(&libertarian)
            .current_dir(&made.home)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(
            &mut { child.stdin.as_ref().unwrap() },
            format!("statement {}\n{stated}", stated.len()).as_bytes(),
        )
        .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        exit(&statement(9)),
        Some(0),
        "libertarian proves px-9, that some persons are morally responsible for some acts"
    );
    assert_eq!(
        exit(&statement(1)),
        Some(1),
        "libertarian does not prove px-1, that every event is necessitated by earlier events and the laws of nature"
    );
}

fn music(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "music",
            "--view",
            "music/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

struct Lifeline {
    number: u32,
    classes: BTreeSet<String>,
    struck: bool,
    sides: BTreeSet<String>,
    rooting: String,
    works: Vec<(u32, BTreeSet<String>)>,
}

fn numbered_at(fragment: &str) -> u32 {
    fragment
        .split_once("focus=px-")
        .map(|(_, rest)| {
            rest.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|number| number.parse().ok())
        .unwrap_or_else(|| panic!("no claim in {fragment}"))
}

fn lifelines(page: &str) -> Vec<Lifeline> {
    page.split_once(r#"<ol class="nots lives">"#)
        .and_then(|(_, rest)| rest.split_once("</ol>"))
        .map(|(list, _)| list)
        .unwrap_or_else(|| panic!("no timeline in {page}"))
        .split("<li ")
        .skip(1)
        .fold(Vec::new(), |lines: Vec<Lifeline>, item| {
            let classes: BTreeSet<String> = item
                .split_once('>')
                .and_then(|(head, _)| head.split_once(r#"class=""#))
                .and_then(|(_, rest)| rest.split_once('"'))
                .map_or_else(BTreeSet::new, |(class, _)| {
                    class.split(' ').map(str::to_owned).collect()
                });
            if item.contains(r#"class="who""#) {
                lines
                    .into_iter()
                    .chain([Lifeline {
                        number: numbered_at(item),
                        classes,
                        struck: item.contains("<s>"),
                        sides: ["before", "after"]
                            .into_iter()
                            .filter(|side| item.contains(&format!(r#"class="side {side}""#)))
                            .map(str::to_owned)
                            .collect(),
                        rooting: anchors(item)
                            .find(|attributes| attributes.contains("data-root"))
                            .and_then(|attributes| attributes.split_once(r#"href=""#))
                            .and_then(|(_, rest)| rest.split_once('"'))
                            .map_or_else(String::new, |(href, _)| href.replace("&amp;", "&")),
                        works: Vec::new(),
                    }])
                    .collect()
            } else {
                let last = lines.len().saturating_sub(1);
                lines
                    .into_iter()
                    .enumerate()
                    .map(|(at, line)| {
                        if at == last {
                            Lifeline {
                                works: line
                                    .works
                                    .into_iter()
                                    .chain([(numbered_at(item), classes.clone())])
                                    .collect(),
                                ..line
                            }
                        } else {
                            line
                        }
                    })
                    .collect()
            }
        })
}

fn files(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder).map_or_else(
        |_| Vec::new(),
        |entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .flat_map(|path| {
                    if path.is_dir() {
                        files(&path)
                    } else {
                        vec![path]
                    }
                })
                .collect()
        },
    )
}

#[test]
fn the_timeline_shows_each_composer_of_the_music_by_its_own_marks() {
    let made = scratch("praxis-wui-music", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let all: BTreeSet<u32> = (1..=15).collect();
    let classed = |lines: &[Lifeline], class: &str| -> BTreeSet<u32> {
        lines
            .iter()
            .filter(|line| line.classes.contains(class))
            .map(|line| line.number)
            .collect()
    };
    let flip = |pane: &str| -> Option<String> {
        anchors(pane)
            .find(|attributes| attributes.contains(r#"class="pill flip""#))
            .and_then(|attributes| attributes.split_once(r#"href=""#))
            .and_then(|(_, rest)| rest.split_once('"'))
            .map(|(href, _)| href.replace("&amp;", "&"))
    };
    let first = music(&made, "/?theme=timeline");
    let drawn = lifelines(&first);
    let works: Vec<&(u32, BTreeSet<String>)> =
        drawn.iter().flat_map(|line| line.works.iter()).collect();
    let file = [
        compared(
            "the composers of the view's file in the order of birth, those drawn in full, and the heading",
            (
                drawn.iter().map(|line| line.number).collect::<Vec<u32>>(),
                classed(&drawn, "on"),
                headed(&first),
            ),
            (
                (1..=15).collect(),
                all.clone(),
                "15 of 15 composers accepted, 3 of 4 attributions contested".to_owned(),
            ),
        ),
        compared(
            "the attributions under the composers, and those marked contested",
            (
                works
                    .iter()
                    .map(|(number, _)| *number)
                    .collect::<BTreeSet<u32>>(),
                works
                    .iter()
                    .filter(|(_, classes)| classes.contains("contested"))
                    .map(|(number, _)| *number)
                    .collect::<BTreeSet<u32>>(),
            ),
            (of(&[16, 17, 18, 19]), of(&[16, 17, 18])),
        ),
    ];
    let control = |number: u32| -> String {
        let pane = music(&made, &format!("/pane/px-{number}?theme=timeline"));
        flip(&pane).unwrap_or_else(|| panic!("no control in the pane of px-{number}: {pane}"))
    };
    let set: Vec<(String, String, String)> = [
        ("nothing", None, 15, of(&[])),
        ("px-1, Bach", Some(1), 12, of(&[3, 8])),
        ("px-2, Handel", Some(2), 14, of(&[])),
        ("px-4, Haydn", Some(4), 14, of(&[])),
        ("px-6, Beethoven", Some(6), 8, of(&[7, 9, 11, 12, 13, 15])),
    ]
    .iter()
    .map(|(named, number, accepted, lost)| {
        let page = number.map_or_else(|| first.clone(), |number| music(&made, &control(number)));
        let lines = lifelines(&page);
        compared(
            &format!(
                "the timeline with {named} set aside: the composers accepted, those no longer accepted besides the one set aside, and those struck through"
            ),
            (
                classed(&lines, "on").len(),
                classed(&lines, "open"),
                lines
                    .iter()
                    .filter(|line| line.struck)
                    .map(|line| line.number)
                    .collect::<BTreeSet<u32>>(),
            ),
            (*accepted, lost.clone(), number.iter().copied().collect()),
        )
    })
    .collect();
    let rooted = |number: u32| -> String {
        drawn
            .iter()
            .find(|line| line.number == number)
            .map(|line| line.rooting.clone())
            .filter(|href| !href.is_empty())
            .unwrap_or_else(|| panic!("no link that roots the timeline at px-{number}: {first}"))
    };
    let roots: Vec<(String, String, String)> = [
        (
            "px-6, Beethoven",
            6,
            of(&[1, 2, 3, 4, 5]),
            of(&[7, 9, 11, 12, 13, 14, 15]),
            "Ludwig van Beethoven rests on 5 composers, and 7 rest on Ludwig van Beethoven",
        ),
        (
            "px-14, Debussy",
            14,
            of(&[1, 2, 3, 4, 5, 6, 10, 11]),
            of(&[]),
            "Claude Debussy rests on 8 composers, and none rests on Claude Debussy",
        ),
        (
            "px-1, Bach",
            1,
            of(&[]),
            &all - &of(&[1, 2]),
            "Johann Sebastian Bach rests on no composer, and 13 rest on Johann Sebastian Bach",
        ),
    ]
    .iter()
    .map(|(named, number, before, after, heading)| {
        let page = music(&made, &rooted(*number));
        let lines = lifelines(&page);
        let sided = |side: &str| -> BTreeSet<u32> {
            lines
                .iter()
                .filter(|line| line.sides.contains(side))
                .map(|line| line.number)
                .collect()
        };
        compared(
            &format!(
                "the timeline rooted at {named}: the marks before and after, the composers drawn faint, the composer in focus, and the heading"
            ),
            (
                sided("before"),
                sided("after"),
                classed(&lines, "faint"),
                classed(&lines, "focus"),
                headed(&page),
            ),
            (
                before.clone(),
                after.clone(),
                &(&(&all - before) - after) - &of(&[*number]),
                of(&[*number]),
                (*heading).to_owned(),
            ),
        )
    })
    .collect();
    let listed = music(
        &made,
        "/?theme=timeline&q=%28image%20%28converse%20by%29%20%22Joseph%20Haydn%22%29",
    );
    let found: BTreeSet<u32> = listed
        .split(r#"<span class="px">px-"#)
        .skip(1)
        .filter_map(|rest| rest.split_once('<'))
        .filter_map(|(number, _)| number.parse().ok())
        .collect();
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let site = made.home.join("site");
    let theme = std::fs::canonicalize(site.join("music").join("timeline")).unwrap();
    let folder_of = |from: &Path, href: &str| -> PathBuf {
        let path = href.split_once('?').map_or(href, |(path, _)| path);
        std::fs::canonicalize(from.join(path))
            .unwrap_or_else(|e| panic!("{href} from {}: {e}", from.display()))
    };
    let pages: BTreeSet<PathBuf> = files(&theme)
        .into_iter()
        .filter(|file| {
            file.ends_with("index.html") && read(file).contains(r#"<section class="timeline">"#)
        })
        .filter_map(|file| file.parent().map(Path::to_path_buf))
        .collect();
    let index = lifelines(&read(&theme.join("index.html")));
    let rooted_pages: BTreeSet<PathBuf> = index
        .iter()
        .map(|line| folder_of(&theme, &line.rooting))
        .collect();
    let controlled = |number: u32, from: &Path| -> PathBuf {
        let folder = from.join("pane").join(format!("px-{number}"));
        let pane = read(&folder.join("index.html"));
        folder_of(
            &folder,
            &flip(&pane).unwrap_or_else(|| {
                panic!("no written control in the pane of px-{number} at {}", folder.display())
            }),
        )
    };
    let changed_pages: BTreeSet<PathBuf> = index
        .iter()
        .map(|line| controlled(line.number, &theme))
        .collect();
    let restored: BTreeSet<PathBuf> = index
        .iter()
        .map(|line| controlled(line.number, &controlled(line.number, &theme)))
        .collect();
    let reached: BTreeSet<PathBuf> = std::iter::once(theme.clone())
        .chain(rooted_pages.iter().cloned())
        .chain(changed_pages.iter().cloned())
        .collect();
    let count = |store: &str, named: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {named}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {named}: {printed}"))
    };
    let bounded: Vec<(String, String, String)> = stores
        .iter()
        .map(|store| {
            let folder = site.join(store).join("timeline");
            let composers = read(&folder.join("index.html"))
                .matches(r#"class="who""#)
                .count();
            let panes = std::fs::read_dir(folder.join("pane")).map_or(0, Iterator::count);
            compared(
                &format!(
                    "{store}: at most its pages of the theme raw, and for each of its {composers} composers two pages of timeline and a pane of each of its {panes} claims with a pane"
                ),
                count(store, "timeline") <= count(store, "raw") + composers * (2 + panes),
                true,
            )
        })
        .collect();
    let stated: [(&str, usize); 10] = [
        ("constitution", 102),
        ("decision", 103),
        ("dinner", 86),
        ("fleet", 75),
        ("music", 885),
        ("picnic", 128),
        ("schools", 101),
        ("sudoku", 585),
        ("tracker", 98),
        ("weather", 108),
    ];
    let differ: Vec<String> = file
        .into_iter()
        .chain(set)
        .chain(roots)
        .chain([
            compared(
                "the query (image (converse by) \"Joseph Haydn\")",
                found,
                of(&[17]),
            ),
            compared(
                "the written pages of timeline, each linked from the timeline in the view's file or from the pane of a composer, and the control at each change that returns to its composer's page",
                (
                    pages.len(),
                    pages == reached,
                    rooted_pages.len(),
                    changed_pages.len(),
                    restored == rooted_pages,
                ),
                (31, true, 15, 15, true),
            ),
            compared(
                "the pages of the theme timeline of each store",
                stated
                    .iter()
                    .map(|(store, _)| (*store, count(store, "timeline")))
                    .collect::<Vec<(&str, usize)>>(),
                stated.to_vec(),
            ),
        ])
        .chain(bounded)
        .filter(|(_, got, wanted)| got != wanted)
        .map(|(what, got, wanted)| {
            format!("{what}: the pages show {got}, and docs/33 states {wanted}")
        })
        .collect();
    assert!(
        differ.is_empty(),
        "the pages differ from docs/33-music.md:\n{}",
        differ.join("\n")
    );
}

#[test]
fn the_machine_historian_proves_px_20_and_not_px_4_from_px_6() {
    let made = scratch(
        "praxis-music-historian",
        &std::env::var_os("PATH").unwrap(),
    );
    let claims = std::fs::read_to_string("../examples/music/claims").unwrap();
    let statement = |number: usize| -> String {
        claims
            .lines()
            .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
            .nth(number.saturating_sub(1))
            .and_then(|line| line.strip_prefix("statement "))
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("px-{number} is no statement of the music"))
    };
    let historian = std::fs::canonicalize("../examples/music/machines/historian").unwrap();
    let exit = |premise: usize, conclusion: usize| -> Option<i32> {
        let (from, to) = (statement(premise), statement(conclusion));
        let child = Command::new(&historian)
            .current_dir(&made.home)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(
            &mut { child.stdin.as_ref().unwrap() },
            format!(
                "premise {}\n{from}conclusion {}\n{to}",
                from.len(),
                to.len()
            )
            .as_bytes(),
        )
        .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        exit(1, 3),
        Some(0),
        "historian proves px-20, the claim that px-1, Johann Sebastian Bach, implies px-3, Carl Philipp Emanuel Bach"
    );
    assert_eq!(
        exit(6, 4),
        Some(1),
        "historian does not prove a claim that derives px-4, Joseph Haydn, from px-6, Ludwig van Beethoven"
    );
}

fn drone(scratch: &Scratch, target: &str) -> String {
    let printed = ran(
        scratch,
        "praxis",
        &[
            "wui",
            "--store",
            "drone",
            "--view",
            "drone/view",
            "--page",
            target,
        ],
    );
    assert!(printed.status.success(), "--page {target}: {printed:?}");
    String::from_utf8(printed.stdout).unwrap()
}

struct Card {
    number: u32,
    classes: BTreeSet<String>,
    control: String,
}

fn carried(page: &str, list: &str) -> Vec<Card> {
    let opening = format!(r#"<ul class="nots {list}">"#);
    page.split(opening.as_str())
        .skip(1)
        .filter_map(|rest| rest.split_once("</ul>"))
        .flat_map(|(items, _)| items.split("<li ").skip(1))
        .map(|item| Card {
            number: numbered_at(item),
            classes: item
                .split_once('>')
                .and_then(|(head, _)| head.split_once(r#"class=""#))
                .and_then(|(_, rest)| rest.split_once('"'))
                .map_or_else(BTreeSet::new, |(class, _)| {
                    class.split(' ').map(str::to_owned).collect()
                }),
            control: anchors(item)
                .find(|attributes| attributes.contains(r#"class="pill flip""#))
                .and_then(|attributes| attributes.split_once(r#"href=""#))
                .and_then(|(_, rest)| rest.split_once('"'))
                .map_or_else(String::new, |(href, _)| href.replace("&amp;", "&")),
        })
        .collect()
}

#[test]
fn the_board_shows_each_design_of_the_drone_by_its_own_marks() {
    let made = scratch("praxis-wui-drone", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let classed = |cards: &[Card], class: &str| -> BTreeSet<u32> {
        cards
            .iter()
            .filter(|card| card.classes.contains(class))
            .map(|card| card.number)
            .collect()
    };
    let shown = |page: &str| -> (BTreeSet<u32>, bool, bool, BTreeSet<u32>) {
        let goals = classed(&carried(page, "goals"), "on");
        let every: Vec<Card> = ["parts", "limits", "goals"]
            .into_iter()
            .flat_map(|list| carried(page, list))
            .collect();
        (
            classed(&carried(page, "parts"), "on"),
            goals.contains(&9),
            goals.contains(&10),
            classed(&every, "contradiction"),
        )
    };
    let first = drone(&made, "/?theme=design");
    let control = |page: &str, list: &str, number: u32| -> String {
        carried(page, list)
            .into_iter()
            .find(|card| card.number == number)
            .map(|card| card.control)
            .unwrap_or_else(|| panic!("no px-{number} among the {list} of the board: {page}"))
    };
    let chosen = |numbers: &[u32]| -> String {
        numbers.iter().fold(first.clone(), |page, number| {
            match control(&page, "parts", *number) {
                href if href.is_empty() => page,
                href => drone(&made, &href),
            }
        })
    };
    let named = |numbers: &[u32]| {
        numbers
            .iter()
            .map(|number| format!("px-{number}"))
            .collect::<Vec<String>>()
            .join(", ")
    };
    let table: [(&[u32], bool, bool, &[u32]); 8] = [
        (&[1, 3, 5], false, false, &[]),
        (&[1, 3, 6], false, false, &[]),
        (&[1, 4, 5], true, false, &[]),
        (&[1, 4, 6], true, false, &[1, 4, 6, 8]),
        (&[2, 3, 5], false, false, &[]),
        (&[2, 3, 6], false, false, &[2, 3, 6, 8]),
        (&[2, 4, 5], true, false, &[]),
        (&[2, 4, 6], true, false, &[2, 4, 6, 7, 8]),
    ];
    let designs: Vec<(String, String, String)> = table
        .iter()
        .map(|(parts, flies, films, wrong)| {
            compared(
                &format!(
                    "the design of {}: the parts drawn in full, whether px-9 and px-10 are accepted, and the statements with the mark of a contradiction",
                    named(parts)
                ),
                shown(&chosen(parts)),
                (of(parts), *flies, *films, of(wrong)),
            )
        })
        .collect();
    let headings = [
        compared(
            "the heading of the board in the view's file",
            headed(&first),
            "3 of 3 slots filled, 0 of 2 goals reached, no statement in a contradiction".to_owned(),
        ),
        compared(
            "the heading of the design of px-1, px-4, and px-6",
            headed(&chosen(&[1, 4, 6])),
            "3 of 3 slots filled, 1 of 2 goals reached, 4 statements in a contradiction".to_owned(),
        ),
    ];
    let every = chosen(&[2, 4, 6]);
    let costly = drone(&made, &control(&every, "limits", 8));
    let free = drone(&made, &control(&costly, "limits", 7));
    let limits = [
        compared(
            "the design of px-2, px-4, and px-6 with px-8 set aside: its marks, and the limits set aside",
            (shown(&costly), classed(&carried(&costly, "limits"), "aside")),
            ((of(&[2, 4, 6]), true, false, of(&[2, 4, 6, 7])), of(&[8])),
        ),
        compared(
            "the design of px-2, px-4, and px-6 with px-7 and px-8 set aside: its marks, and the limits set aside",
            (shown(&free), classed(&carried(&free, "limits"), "aside")),
            ((of(&[2, 4, 6]), true, false, of(&[])), of(&[7, 8])),
        ),
    ];
    let steps: Vec<(String, String)> = [11, 12, 13]
        .iter()
        .map(|number| state(&drone(&made, &format!("/pane/px-{number}?theme=design"))))
        .collect();
    let listed = drone(
        &made,
        "/?theme=design&q=%28image%20%28converse%20slot%29%20%22battery%22%29",
    );
    let found: BTreeSet<u32> = listed
        .split(r#"<span class="px">px-"#)
        .skip(1)
        .filter_map(|rest| rest.split_once('<'))
        .filter_map(|(number, _)| number.parse().ok())
        .collect();
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let views: Vec<String> = stores.iter().map(|store| format!("{store}/view")).collect();
    let args: Vec<&str> = ["wui", "--site", "site"]
        .into_iter()
        .chain(
            stores
                .iter()
                .zip(&views)
                .flat_map(|(store, view)| ["--store", store.as_str(), "--view", view.as_str()]),
        )
        .collect();
    let wrote = ran(&made, "praxis", &args);
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let printed = String::from_utf8(wrote.stdout).unwrap();
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let theme =
        std::fs::canonicalize(made.home.join("site").join("drone").join("design")).unwrap();
    let folder_of = |from: &Path, href: &str| -> PathBuf {
        let path = href.split_once('?').map_or(href, |(path, _)| path);
        std::fs::canonicalize(from.join(path))
            .unwrap_or_else(|e| panic!("{href} from {}: {e}", from.display()))
    };
    let pages: BTreeSet<PathBuf> = files(&theme)
        .into_iter()
        .filter(|file| {
            file.ends_with("index.html") && read(file).contains(r#"<section class="design">"#)
        })
        .filter_map(|file| file.parent().map(Path::to_path_buf))
        .collect();
    let controls = |folder: &Path| -> Vec<PathBuf> {
        let page = read(&folder.join("index.html"));
        anchors(&page)
            .filter(|attributes| {
                attributes.contains(r#"class="pill flip""#)
                    || attributes.contains(r#"class="pill reset""#)
            })
            .filter_map(|attributes| attributes.split_once(r#"href=""#))
            .filter_map(|(_, rest)| rest.split_once('"'))
            .map(|(href, _)| folder_of(folder, &href.replace("&amp;", "&")))
            .collect()
    };
    let reached: BTreeSet<PathBuf> = std::iter::successors(
        Some((
            BTreeSet::from([theme.clone()]),
            BTreeSet::from([theme.clone()]),
        )),
        |(seen, frontier): &(BTreeSet<PathBuf>, BTreeSet<PathBuf>)| {
            let next: BTreeSet<PathBuf> = frontier
                .iter()
                .flat_map(|folder| controls(folder))
                .filter(|folder| !seen.contains(folder))
                .collect();
            (!next.is_empty()).then(|| (seen | &next, next))
        },
    )
    .last()
    .map_or_else(BTreeSet::new, |(seen, _)| seen);
    let paned: BTreeSet<PathBuf> = pages
        .iter()
        .map(|folder| {
            let page = read(&folder.join("index.html"));
            let pane = page
                .split_once(r#"data-pane=""#)
                .and_then(|(_, rest)| rest.split_once('"'))
                .map_or_else(String::new, |(pane, _)| pane.to_owned());
            folder_of(folder, &pane)
        })
        .collect();
    let count = |store: &str, named: &str| -> usize {
        let start = format!("praxis wui: {store} in the theme {named}: ");
        printed
            .lines()
            .find_map(|line| line.strip_prefix(start.as_str()))
            .and_then(|rest| rest.strip_suffix(" pages"))
            .and_then(|count| count.parse().ok())
            .unwrap_or_else(|| panic!("no count of {store} in the theme {named}: {printed}"))
    };
    let boards = |store: &str| -> usize {
        files(&made.home.join("site").join(store).join("design"))
            .into_iter()
            .filter(|file| {
                file.ends_with("index.html") && read(file).contains(r#"<section class="design">"#)
            })
            .count()
    };
    let bounded: Vec<(String, String, String)> = stores
        .iter()
        .map(|store| {
            compared(
                &format!(
                    "{store}: at most its pages of the theme raw and one page for each written board but the board of the view's file"
                ),
                count(store, "design") < count(store, "raw") + boards(store),
                true,
            )
        })
        .collect();
    let stated: [(&str, usize); 11] = [
        ("constitution", 102),
        ("decision", 103),
        ("dinner", 86),
        ("drone", 134),
        ("fleet", 75),
        ("music", 210),
        ("picnic", 128),
        ("schools", 101),
        ("sudoku", 585),
        ("tracker", 98),
        ("weather", 108),
    ];
    let differ: Vec<String> = headings
        .into_iter()
        .chain(designs)
        .chain(limits)
        .chain([
            compared(
                "the query (image (converse slot) \"battery\")",
                found,
                of(&[3, 4]),
            ),
            compared(
                "the states of the steps px-11, px-12, and px-13 in their panes in the view's file",
                steps,
                [
                    ("accepted", "accepted"),
                    ("rejected", "not proved"),
                    ("rejected", "not proved"),
                ]
                .iter()
                .map(|(tone, words)| ((*tone).to_owned(), (*words).to_owned()))
                .collect::<Vec<(String, String)>>(),
            ),
            compared(
                "the written pages of board, each reached by the controls from the board of the view's file, and the folder of the panes of each",
                (pages.len(), reached == pages, paned),
                (32, true, BTreeSet::from([theme.join("pane")])),
            ),
            compared(
                "the pages of the theme design of each store",
                stated
                    .iter()
                    .map(|(store, _)| (*store, count(store, "design")))
                    .collect::<Vec<(&str, usize)>>(),
                stated.to_vec(),
            ),
        ])
        .chain(bounded)
        .filter(|(_, got, wanted)| got != wanted)
        .map(|(what, got, wanted)| {
            format!("{what}: the pages show {got}, and docs/34 states {wanted}")
        })
        .collect();
    assert!(
        differ.is_empty(),
        "the pages differ from docs/34-drone.md:\n{}",
        differ.join("\n")
    );
}

#[test]
fn the_machine_rules_of_the_drone_proves_px_19_and_not_a_not_of_px_8_px_1_px_3_and_px_6() {
    let made = scratch("praxis-drone-rules", &std::env::var_os("PATH").unwrap());
    let claims = std::fs::read_to_string("../examples/drone/claims").unwrap();
    let statement = |number: usize| -> String {
        claims
            .lines()
            .filter(|line| line.starts_with("statement ") || line.starts_with("premises "))
            .nth(number.saturating_sub(1))
            .and_then(|line| line.strip_prefix("statement "))
            .map(str::to_owned)
            .unwrap_or_else(|| panic!("px-{number} is no statement of the drone"))
    };
    let rules = std::fs::canonicalize("../examples/drone/machines/rules").unwrap();
    let exit = |premises: &[usize]| -> Option<i32> {
        let context: String = premises
            .iter()
            .map(|number| {
                let text = statement(*number);
                format!("premise {}\n{text}", text.len())
            })
            .collect();
        let child = Command::new(&rules)
            .current_dir(&made.home)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(
            &mut { child.stdin.as_ref().unwrap() },
            context.as_bytes(),
        )
        .unwrap();
        child.wait_with_output().unwrap().status.code()
    };
    assert_eq!(
        exit(&[8, 2, 4, 6]),
        Some(0),
        "rules proves px-19, the NOT of px-8, the cost limit of 500 dollars, and px-2, px-4, and px-6, which cost 560 dollars together"
    );
    assert_eq!(
        exit(&[8, 1, 3, 6]),
        Some(1),
        "rules does not prove a NOT of px-8, the cost limit of 500 dollars, and px-1, px-3, and px-6, which cost 460 dollars together"
    );
}

#[test]
fn the_tracker_theme_sorts_each_ticket_into_one_lane() {
    let made = scratch("praxis-wui-tracker", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let yes = made.home.join("yes");
    std::fs::write(&yes, "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(&yes, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
    [
        &["claim", "The blog is launched"][..],
        &["claim", "The domain points at the host"],
        &["claim", "The first post is published"],
        &[
            "claim",
            "--premise",
            "px-2",
            "--premise",
            "px-3",
            "--conclusion",
            "px-1",
        ],
        &["trust", "yes"],
        &["run", "px-2", "yes"],
    ]
    .iter()
    .for_each(|args| {
        let ran = ran(&made, "praxis", args);
        assert!(ran.status.success(), "praxis {args:?}: {ran:?}");
    });
    let board = themed(&made, "/work");
    let ticket = |n: usize| format!("focus=px-{n}\" data-claim");
    [("done", 2), ("blocked", 1), ("to-do", 3)]
        .iter()
        .for_each(|(set, n)| {
            assert!(
                lane(&board, set).contains(&ticket(*n)),
                "px-{n} is in the lane {set}: {board}"
            );
            assert_eq!(
                board
                    .matches(&format!("{} class=\"px\"", ticket(*n)))
                    .count(),
                1,
                "px-{n} is in one lane: {board}"
            );
        });
    assert!(
        lane(&board, "blocked").contains("blocked by ")
            && lane(&board, "blocked").contains(&ticket(3))
            && !lane(&board, "blocked").contains(&ticket(2)),
        "a blocked ticket names the tickets that block it, and none that is done: {board}"
    );
    assert!(
        !board.contains("px-4") && !board.contains(" style="),
        "the board draws no claim with premises, and no element carries a style: {board}"
    );
    assert!(
        board.contains("<dt>ticket</dt>")
            && board.contains("<dt>Done</dt>")
            && board.contains("(intersect tickets accepted)")
            && board.contains("<dt>depends on</dt>")
            && board.contains("<b>premise</b>"),
        "the page shows the word of Praxis or the set that each of the tracker's words stands for: {board}"
    );
    assert!(
        board.contains(">board</a>")
            && board.contains(">breakdown</a>")
            && board.contains(">sources</a>"),
        "the renderings are one set, whatever the theme: {board}"
    );
    let listed = themed(&made, "/");
    assert!(
        [1, 2, 3].iter().all(|n| listed.contains(&ticket(*n))) && !listed.contains("px-4"),
        "the list lists each ticket and no claim with premises: {listed}"
    );
    let launch = themed(&made, "/pane/px-1");
    assert!(
        launch.contains("Depends on")
            && launch.contains(&ticket(2))
            && launch.contains(&ticket(3))
            && launch.contains("Blocked")
            && !launch.contains("<header"),
        "a ticket in full lists the tickets that it depends on, and is a part of a page: {launch}"
    );
    let domain = themed(&made, "/pane/px-2");
    assert!(
        domain.contains("Needed for")
            && domain.contains(&ticket(1))
            && domain.contains("signed off by ")
            && !domain.contains("does not count"),
        "a ticket in full lists what it is needed for and who signed it off: {domain}"
    );
    let focused = themed(&made, "/breakdown?focus=px-2");
    assert!(
        focused.contains(r#"data-asked="px-2""#)
            && focused.contains("Needed for")
            && focused.contains(r#"href="/log?view=default&amp;theme=tracker&amp;focus=px-2""#),
        "a page whose address names a focus shows that ticket in full beside its drawing, and a choice of another rendering keeps the focus: {focused}"
    );
    let gone = ran(
        &made,
        "praxis",
        &["wui", "--page", &in_tracker("/ticket/px-1")],
    );
    assert_eq!(
        gone.status.code(),
        Some(1),
        "a ticket has no page of its own: {gone:?}"
    );
    let breakdown = themed(&made, "/breakdown");
    assert!(
        breakdown
            .split_once(&ticket(1))
            .is_some_and(|(_, under)| under.contains(&ticket(2)) && under.contains(&ticket(3))),
        "the breakdown lists a ticket above the tickets that it depends on: {breakdown}"
    );
    let graph = themed(&made, "/log");
    let top = |n: usize| -> i64 {
        graph
            .split_once(&format!("<div data-onto=\"px-{n}\""))
            .and_then(|(_, rest)| rest.split_once(";top:"))
            .and_then(|(_, rest)| rest.split_once("px"))
            .and_then(|(y, _)| y.parse().ok())
            .unwrap_or_else(|| panic!("no card of px-{n} on the graph: {graph}"))
    };
    assert!(
        top(1) > top(2) && top(1) > top(3),
        "px-1 is under the tickets that it depends on: {graph}"
    );
    let cards = |page: &str| -> Vec<String> {
        page.split(" class=\"job\">")
            .skip(1)
            .filter_map(|rest| rest.split_once("</article>"))
            .map(|(card, _)| card.to_owned())
            .collect::<std::collections::BTreeSet<String>>()
            .into_iter()
            .collect()
    };
    assert_eq!(
        cards(&graph),
        cards(&board),
        "the graph draws each ticket as the card that the board draws"
    );
    assert!(
        graph.matches(" data-b=\"").count() == 2
            && graph.contains("class=\"scrub\"")
            && !graph.contains("class=\"spot rule"),
        "the graph draws a line from each ticket to the ticket that depends on it, no mark for a claim with premises, and the slider: {graph}"
    );
    assert!(
        graph.contains("the ticket in focus")
            && graph.contains(" depends on ")
            && !graph.contains("<code>claim</code>")
            && !graph.contains("class=\"k rule"),
        "the graph's panel and key say the tracker's words: {graph}"
    );
    assert!(
        graph.contains("<h3>Action 5 of 5</h3>")
            && graph.contains("signed by the key ")
            && graph.contains("Trust: the assignees and the keys of the named view")
            && themed(&made, "/levels").contains(" sets lack a claim with premises"),
        "the panels and the levels say the tracker's words, and SPEC's words where docs/23 lists none for the tracker: {graph}"
    );
    assert!(
        themed(&made, "/").contains("<summary>The tickets that are not closed</summary>"),
        "the tracker's list names its tickets plainly"
    );
    let list = themed(&made, "/?q=(intersect%20tickets%20done)");
    assert!(
        list.contains("<h1>1 ticket</h1>")
            && list.contains("class=\"chip done on\"")
            && list.contains("The tickets that the query selects")
            && list.contains("class=\"item accepted\""),
        "the tracker's list is the one list, with a query, the tracker's sets as chips, and its words: {list}"
    );
    let raw_graph = page(&made, "/log");
    assert!(
        raw_graph.contains("data-onto=\"px-1\"")
            && raw_graph.matches(" class=\"job\">").count() == 3
            && raw_graph.contains("class=\"spot rule "),
        "with no theme, the graph draws each claim without premises as the card that the work board draws, and a claim with premises as a small mark: {raw_graph}"
    );
    let raw = page(&made, "/");
    assert!(
        raw.contains(">board</a>") && raw.contains(">breakdown</a>") && raw.contains("3 claims"),
        "with no theme, the renderings are the same and the list is of claims: {raw}"
    );
    let raw_breakdown = page(&made, "/breakdown");
    assert!(
        raw_breakdown
            .split_once(&ticket(1))
            .is_some_and(|(_, under)| under.contains(&ticket(2)) && under.contains(&ticket(3)))
            && !raw_breakdown.contains("Blocked"),
        "with no theme, the breakdown lists a claim above the premises of the claim that concludes it, in the web UI's own words: {raw_breakdown}"
    );
    let unflagged = ran(
        &made,
        "praxis",
        &["wui", "--theme", "tracker", "--page", "/"],
    );
    assert_eq!(
        unflagged.status.code(),
        Some(1),
        "praxis wui takes no --theme: {unflagged:?}"
    );
    ["raw", "tracker"].iter().for_each(|theme| {
        ["/", "/source", "/log", "/work", "/breakdown", "/levels"]
            .iter()
            .for_each(|rendering| {
                let drawn = ran(
                    &made,
                    "praxis",
                    &["wui", "--page", &format!("{rendering}?theme={theme}")],
                );
                assert!(
                    drawn.status.success(),
                    "the theme {theme} draws the rendering {rendering}: {drawn:?}"
                );
            });
    });
    let goal = ran(&made, "praxis", &["goal", "px-3"]);
    assert!(goal.status.success(), "praxis goal px-3: {goal:?}");
    let planned = themed(&made, "/work");
    assert!(
        lane(&planned, "in-progress").contains(&ticket(3))
            && planned.contains("<dt>Milestones</dt>")
            && planned.contains("<dt>Backlog</dt>")
            && planned.contains("<dt>closed</dt>"),
        "a ticket that a milestone needs is in progress, and the board names the milestones, the backlog, and the tracker's word for a claim set aside: {planned}"
    );
    let raw_board = page(&made, "/work");
    assert!(
        lane(&raw_board, "to-run").contains(&ticket(3))
            && raw_board.contains("<dt>Goals</dt>")
            && raw_board.contains("<dt>Machine order</dt>"),
        "with no theme, a claim that a goal needs is work left, and the board names the goals and the machine order: {raw_board}"
    );
    let aside = ran(&made, "praxis", &["aside", "px-3"]);
    assert!(aside.status.success(), "praxis aside px-3: {aside:?}");
    let closed = themed(&made, "/pane/px-3");
    assert!(
        closed.contains("Closed") && closed.contains("class=\"focus aside\""),
        "a ticket that the named view sets aside is closed: {closed}"
    );
    assert!(
        lane(&page(&made, "/work"), "aside").contains(&ticket(3)),
        "with no theme, a claim set aside is in the lane Set aside"
    );
}

fn focused(fragment: &str) -> BTreeSet<u32> {
    fragment
        .split("focus=px-")
        .skip(1)
        .filter_map(|rest| {
            rest.chars()
                .take_while(char::is_ascii_digit)
                .collect::<String>()
                .parse()
                .ok()
        })
        .collect()
}

fn anchors(fragment: &str) -> impl Iterator<Item = &str> {
    fragment
        .split("<a ")
        .skip(1)
        .filter_map(|tag| tag.split_once('>').map(|(attributes, _)| attributes))
}

fn carded(fragment: &str) -> BTreeSet<u32> {
    anchors(fragment)
        .filter(|attributes| attributes.contains(r#"class="px""#))
        .flat_map(focused)
        .collect()
}

fn toned(page: &str) -> Vec<(u32, String)> {
    anchors(page)
        .filter_map(|attributes| {
            let (_, class) = attributes.split_once(r#"class="item"#)?;
            let (tone, _) = class.split_once('"')?;
            focused(attributes)
                .into_iter()
                .next()
                .map(|number| (number, tone.trim().to_owned()))
        })
        .collect()
}

fn itemized(page: &str) -> BTreeSet<u32> {
    toned(page)
        .into_iter()
        .map(|(number, _)| number)
        .collect()
}

fn headed(page: &str) -> String {
    page.split_once("<h1>")
        .and_then(|(_, rest)| rest.split_once("</h1>"))
        .map_or_else(String::new, |(heading, _)| heading.to_owned())
}

fn planned(board: &str, row: &str) -> String {
    board
        .split_once(&format!("<dt>{row}</dt><dd>"))
        .and_then(|(_, rest)| rest.split_once("</dd>"))
        .map_or_else(|| format!("no row {row}"), |(cell, _)| stripped(cell))
}

fn state(pane: &str) -> (String, String) {
    pane.split_once(r#"<div class="title">"#)
        .and_then(|(_, rest)| rest.split_once(r#"<span class="badge"#))
        .and_then(|(_, badge)| badge.split_once("\">"))
        .and_then(|(tone, inside)| {
            inside.split_once("</span>").map(|(inside, _)| {
                (
                    tone.trim().to_owned(),
                    inside
                        .rsplit_once("</i>")
                        .map_or(inside, |(_, words)| words)
                        .to_owned(),
                )
            })
        })
        .unwrap_or_default()
}

fn between(page: &str, from: &str, to: &str) -> Option<BTreeSet<u32>> {
    page.split_once(from)
        .and_then(|(_, rest)| rest.split_once(to))
        .map(|(part, _)| focused(part))
}

fn compared<T: std::fmt::Debug>(what: &str, got: T, stated: T) -> (String, String, String) {
    (what.to_owned(), format!("{got:?}"), format!("{stated:?}"))
}

#[test]
fn the_four_first_themes_show_each_store_as_its_page_states() {
    let made = scratch("praxis-wui-four", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let other: String =
        ssh_key::PublicKey::from_openssh(&std::fs::read_to_string(made.home.join("other.pub")).unwrap())
            .unwrap()
            .fingerprint(ssh_key::HashAlg::Sha256)
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let named = |pairs: [(&str, &str); 4]| pairs.map(|(tone, words)| (tone.to_owned(), words.to_owned()));
    let owned = |cells: [&str; 3]| cells.map(str::to_owned);
    let read = |store: &str, theme: &str, target: &str| -> String {
        let view = format!("{store}/view");
        let asked = format!(
            "{target}{}theme={theme}",
            if target.contains('?') { "&" } else { "?" }
        );
        let printed = ran(
            &made,
            "praxis",
            &["wui", "--store", store, "--view", &view, "--page", &asked],
        );
        assert!(printed.status.success(), "--page {asked}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    let dinner = |target: &str| read("dinner", "raw", target);
    let tracker = |target: &str| read("tracker", "tracker", target);
    let fleet = |target: &str| read("fleet", "changes", target);
    let decision = |target: &str| read("decision", "argument", target);
    let table: [(&str, &str, usize, usize); 4] = [
        ("dinner", "raw", 16, 11),
        ("tracker", "tracker", 21, 10),
        ("fleet", "changes", 14, 9),
        ("decision", "argument", 20, 20),
    ];
    let counts: Vec<(String, String, String)> = table
        .iter()
        .flat_map(|(store, theme, claims, accepted)| {
            [("*", *claims), ("accepted", *accepted)].map(|(query, count)| {
                let page = read(store, theme, &format!("/?q={query}"));
                compared(
                    &format!("{store} in the theme {theme}, the list of the query {query}"),
                    (itemized(&page).len(), headed(&page)),
                    (count, format!("{count} claims")),
                )
            })
        })
        .collect();

    let meal = dinner("/work");
    let not = dinner("/pane/px-12");
    let tickets = tracker("/work");
    let graph = tracker("/log");
    let gates = fleet("/work");
    let points = decision("/work");
    let trusting = decision(&format!("/work?drop=key:{other}"));
    let checks = [
        compared(
            "the dinner's list, in the log's order, with each claim's state",
            toned(&dinner("/")),
            [
                (1, "accepted"),
                (2, "contradiction"),
                (3, "contradiction"),
                (4, "contradiction"),
                (5, "accepted"),
                (7, "accepted"),
                (8, "accepted"),
                (9, "accepted"),
                (10, "none"),
                (15, "accepted"),
            ]
            .iter()
            .map(|(number, tone)| (*number, (*tone).to_owned()))
            .collect(),
        ),
        compared(
            "the dinner's board: set aside, not proved, not needed, work left",
            ["aside", "not-proved", "not-needed", "to-run"].map(|set| carded(lane(&meal, set))),
            [of(&[6]), of(&[11, 14, 16]), of(&[10]), of(&[])],
        ),
        compared(
            "the dinner's goals and work left",
            [planned(&meal, "Goals"), planned(&meal, "Work left")],
            [
                "none: the named view view has no goals".to_owned(),
                "0 claims".to_owned(),
            ],
        ),
        compared(
            "the dinner's claims set aside, in a contradiction, contested, and in a contradiction with px-6 restored",
            [
                itemized(&dinner("/?q=aside")),
                itemized(&dinner("/?q=contradiction")),
                itemized(&dinner("/?q=contested")),
                itemized(&dinner("/?q=contradiction&restore=px-6")),
            ],
            [
                of(&[6]),
                of(&[2, 3, 4]),
                of(&[12]),
                of(&[2, 3, 4, 5, 6, 7, 9]),
            ],
        ),
        compared(
            "px-12's pane: its state, and its premises in a contradiction",
            (
                state(&not),
                not.contains("This NOT is accepted, and so is each of its premises, so "),
                [2, 3, 4].map(|number| not.contains(&format!(">px-{number}</a>"))),
            ),
            (
                ("contested".to_owned(), "contested".to_owned()),
                true,
                [true; 3],
            ),
        ),
        compared(
            "the states of px-6, px-11, px-14, and px-10 in their panes",
            [6, 11, 14, 10].map(|number| state(&dinner(&format!("/pane/px-{number}")))),
            named([
                ("aside", "set aside"),
                ("rejected", "not proved"),
                ("rejected", "not proved"),
                ("none", "not needed"),
            ]),
        ),
        compared(
            "px-10's pane reads it as not accepted",
            dinner("/pane/px-10").contains(r#"<p class="reads">not accepted</p>"#),
            true,
        ),
        compared(
            "the tracker's list, in the log's order",
            toned(&tracker("/"))
                .into_iter()
                .map(|(number, _)| number)
                .collect::<Vec<u32>>(),
            vec![1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 15, 17, 18, 19, 20],
        ),
        compared(
            "the tracker's milestones, in scope, and backlog",
            ["Milestones", "In scope", "Backlog"].map(|row| planned(&tickets, row)),
            owned(["px-1", "16 claims", "9 claims"]),
        ),
        compared(
            "the tracker's lanes Blocked, To do, In progress, Failed, and Done",
            ["blocked", "to-do", "in-progress", "failed", "done"].map(|set| carded(lane(&tickets, set))),
            [
                of(&[1, 7, 11]),
                of(&[]),
                of(&[6, 15]),
                of(&[9]),
                of(&[2, 4, 5, 8, 10, 17, 18, 19, 20]),
            ],
        ),
        compared(
            "the tracker's claims set aside, work left, and in a contradiction",
            [
                itemized(&tracker("/?q=aside")),
                itemized(&tracker("/?q=work-left")),
                itemized(&tracker("/?q=contradiction")),
            ],
            [
                of(&[3, 14]),
                of(&[1, 6, 7, 9, 11, 12, 13, 15, 16]),
                of(&[17, 18, 19, 20]),
            ],
        ),
        compared(
            "the states of px-3, px-14, px-9, and px-6 in their panes",
            [3, 14, 9, 6].map(|number| state(&tracker(&format!("/pane/px-{number}")))),
            named([
                ("aside", "Closed"),
                ("aside", "Closed"),
                ("not-proved", "Failed"),
                ("", "In progress"),
            ]),
        ),
        compared(
            "the tickets that px-1 depends on",
            between(&tracker("/pane/px-1"), "<h3>Depends on</h3>", "<h3>Needed for</h3>"),
            Some(of(&[2, 7, 11, 15])),
        ),
        compared(
            "no assignee on px-6 and px-15, and px-9 sent back",
            (
                [6, 15].map(|number| {
                    tracker(&format!("/pane/px-{number}"))
                        .split_once("<h3>Assignees</h3>")
                        .and_then(|(_, rest)| rest.split_once("<h3>"))
                        .is_some_and(|(assignees, _)| assignees.contains("None."))
                }),
                tracker("/pane/px-9").contains("sent back"),
            ),
            ([true; 2], true),
        ),
        compared(
            "the conflicts of px-17",
            between(&tracker("/pane/px-17"), "<h3>Conflicts</h3>", "<details"),
            Some(of(&[18, 19, 20])),
        ),
        compared(
            "the second post in progress with the second key not trusted",
            carded(lane(&tracker(&format!("/work?drop=key:{other}")), "in-progress")).contains(&5),
            true,
        ),
        compared(
            "the tracker's words for an action, a key, and a claim with premises: Action, Event, account, check",
            [
                graph.contains("<h3>Action "),
                graph.contains("<h3>Event "),
                tickets.contains("<dt>account</dt>"),
                tickets.contains("<dt>check</dt>"),
            ],
            [true, false, false, false],
        ),
        compared(
            "the fleet's list, in the log's order",
            toned(&fleet("/"))
                .into_iter()
                .map(|(number, _)| number)
                .collect::<Vec<u32>>(),
            vec![2, 3, 6, 7, 8, 10, 12],
        ),
        compared(
            "the fleet's targets, in scope, and to check",
            ["Targets", "In scope", "To check"].map(|row| planned(&gates, row)),
            owned(["px-8", "14 claims", "3 claims"]),
        ),
        compared(
            "the fleet's lanes Pending, Failed, Verified, In a conflict, and Dropped",
            ["pending", "failing", "verified", "conflicting", "dropped"].map(|set| carded(lane(&gates, set))),
            [
                of(&[8]),
                of(&[]),
                of(&[2, 3, 6, 7, 10, 12]),
                of(&[]),
                of(&[1, 4]),
            ],
        ),
        compared(
            "the fleet's claims set aside, work left, and in a contradiction",
            [
                itemized(&fleet("/?q=aside")),
                itemized(&fleet("/?q=work-left")),
                itemized(&fleet("/?q=contradiction")),
            ],
            [of(&[1, 4]), of(&[8, 11, 13]), of(&[])],
        ),
        compared(
            "the states of px-1, px-4, px-11, and px-13 in their panes",
            [1, 4, 11, 13].map(|number| state(&fleet(&format!("/pane/px-{number}")))),
            named([
                ("aside", "Dropped"),
                ("aside", "Dropped"),
                ("not-proved", "Failed"),
                ("not-proved", "Failed"),
            ]),
        ),
        compared(
            "the goal px-8 verified with px-1 and px-4 restored",
            carded(lane(&fleet("/work?restore=px-1,px-4"), "verified")).contains(&8),
            true,
        ),
        compared(
            "the decision's theses, at issue, and unresolved",
            ["Theses", "At issue", "Unresolved"].map(|row| planned(&points, row)),
            owned(["px-10", "14 claims", "0 points"]),
        ),
        compared(
            "the decision's lanes Asserted, Argued, Overruled, Established, and Inconsistent",
            ["asserted", "argued", "overruled", "established", "inconsistent"]
                .map(|set| carded(lane(&points, set))),
            [
                of(&[]),
                of(&[]),
                of(&[]),
                of(&[2, 4, 5, 6, 7, 8, 9, 10, 16]),
                of(&[1, 3, 15, 18]),
            ],
        ),
        compared(
            "the reasons of px-17, px-20, and px-14",
            [17, 20, 14].map(|number| {
                between(
                    &decision(&format!("/pane/px-{number}")),
                    "<h3>Its reasons</h3>",
                    "</div>",
                )
            }),
            [Some(of(&[1, 15])), Some(of(&[3, 18])), Some(of(&[3, 6, 9]))],
        ),
        compared(
            "the decision's claims set aside and in a contradiction",
            [
                itemized(&decision("/?q=aside")),
                itemized(&decision("/?q=contradiction")),
            ],
            [of(&[]), of(&[1, 3, 15, 18])],
        ),
        compared(
            "the decision's lanes with the second key not trusted: Asserted, Argued, Established, Inconsistent, and the contradictions",
            [
                carded(lane(&trusting, "asserted")),
                carded(lane(&trusting, "argued")),
                carded(lane(&trusting, "established")),
                carded(lane(&trusting, "inconsistent")),
                itemized(&decision(&format!("/?q=contradiction&drop=key:{other}"))),
            ],
            [
                of(&[15, 16]),
                of(&[18]),
                of(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
                of(&[]),
                of(&[]),
            ],
        ),
    ];
    let differ: Vec<String> = counts
        .into_iter()
        .chain(checks)
        .filter(|(_, got, stated)| got != stated)
        .map(|(what, got, stated)| format!("{what}: the page shows {got}, and docs/30 states {stated}"))
        .collect();
    assert!(
        differ.is_empty(),
        "the pages differ from docs/30-four-stores.md:\n{}",
        differ.join("\n")
    );
}

#[test]
fn a_page_of_praxis_wui_takes_its_store_and_its_theme_as_arguments() {
    let made = scratch("praxis-wui-choices", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let asked = |target: &str| {
        ran(
            &made,
            "praxis",
            &[
                "wui",
                "--store",
                "fleet",
                "--view",
                "fleet/view",
                "--store",
                "tracker",
                "--view",
                "tracker/view",
                "--page",
                target,
            ],
        )
    };
    let page = |target: &str| {
        let printed = asked(target);
        assert!(printed.status.success(), "--page {target}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    let first = page("/");
    assert!(
        first.contains(r#"href="/log?view=view""#)
            && first.contains(r##"<use href="#mark-radio-button"></use></svg></i>fleet</a>"##)
            && first.contains(r##"<use href="#mark-radio-button"></use></svg></i>raw</a>"##),
        "a page whose address names no store and no theme shows the first store in the raw theme, and its links name neither: {first}"
    );
    assert!(
        first.contains(r#"href="/?view=view&amp;store=tracker""#)
            && first.contains(r#"href="/?view=view&amp;theme=tracker""#)
            && !first.contains("store=fleet"),
        "a choice of another store keeps the theme, a choice of another theme keeps the store, and an address names a store or a theme only where it is no default: {first}"
    );
    assert!(
        first.contains(r#"aria-label="store" class="choice stores""#)
            && first.contains(r#"aria-label="theme" class="choice themes""#),
        "the rows of stores and of themes have the classes by which a canvas swaps them after a move in place: {first}"
    );
    let toggled = page("/?drop=0000");
    assert!(
        toggled.contains(r#"href="/?view=view&amp;drop=0000&amp;theme=tracker""#),
        "a choice of another theme keeps the trust that the page changed: {toggled}"
    );
    let tracker = page("/?store=tracker");
    assert!(
        tracker.contains(r#"href="/breakdown?view=view&amp;store=tracker""#)
            && tracker.contains(r##"<use href="#mark-radio-button"></use></svg></i>raw</a>"##),
        "a store opens in the raw theme, and each link keeps the store: {tracker}"
    );
    let raw = page("/?store=tracker&theme=raw");
    assert!(
        raw.contains(r#"href="/log?view=view&amp;store=tracker""#),
        "a choice of rendering names no theme when the theme is raw: {raw}"
    );
    let themed = page("/breakdown?theme=tracker");
    assert!(
        themed.contains(r#"href="/log?view=view&amp;theme=tracker""#)
            && themed
                .contains(r#"href="/breakdown?view=view&amp;store=tracker&amp;theme=tracker""#)
            && themed.contains(r#"href="/breakdown?view=view""#),
        "a choice of another store or of another theme keeps the rendering: {themed}"
    );
    let focused = page("/work?focus=px-8");
    assert!(
        focused.contains(r#"data-asked="px-8""#)
            && focused.contains(r#"data-pane="/pane/""#)
            && focused.contains(r#"href="?focus=px-9""#),
        "a page whose address names a focus shows that claim in full beside its drawing, and a claim's link puts the focus on the claim and keeps the page: {focused}"
    );
    assert!(
        focused.contains(r#"href="/log?view=view&amp;focus=px-8""#)
            && focused.contains(r#"href="/work?view=view&amp;focus=px-8&amp;theme=tracker""#)
            && focused.contains(r#"href="/work?view=view&amp;store=tracker""#),
        "a choice of another rendering or theme keeps the focus, and a choice of another store drops it: {focused}"
    );
    let pane = page("/pane/px-8");
    assert!(
        pane.contains(r#"data-asked="px-8""#)
            && pane.contains("The fleet serves its peak load")
            && !pane.contains("<header"),
        "the claim in full is a part of a page, which a page fetches for its pane: {pane}"
    );
    let gone = asked("/claim/px-8");
    assert_eq!(gone.status.code(), Some(1), "{gone:?}");
    assert!(
        String::from_utf8(gone.stderr)
            .unwrap()
            .contains("/claim/px-8: 404 Not Found"),
        "a claim has no page of its own"
    );
    [
        (
            "/?store=dinner",
            "no store dinner; the stores are fleet, tracker",
        ),
        (
            "/?theme=kanban",
            "no theme kanban; name one of: raw, tracker, argument, changes, checklist, grid, maps, text, schools, timeline, design",
        ),
    ]
    .iter()
    .for_each(|(target, words)| {
        let refused = asked(target);
        assert_eq!(refused.status.code(), Some(1), "{refused:?}");
        assert!(
            String::from_utf8(refused.stderr).unwrap().contains(words),
            "--page {target} names what it lacks"
        );
    });
    let copy = made.home.join("copy").join("fleet").join(".praxis");
    std::fs::create_dir_all(&copy).unwrap();
    std::fs::copy(
        made.home.join("fleet").join(".praxis").join("praxis.db"),
        copy.join("praxis.db"),
    )
    .unwrap();
    let two = |second: &str, target: &str| {
        ran(
            &made,
            "praxis",
            &[
                "wui",
                "--store",
                "fleet",
                "--store",
                second,
                "--view",
                "fleet/view",
                "--page",
                target,
            ],
        )
    };
    let alike = two("copy/fleet", "/?store=copy%2Ffleet");
    assert!(alike.status.success(), "{alike:?}");
    let alike = String::from_utf8(alike.stdout).unwrap();
    assert!(
        alike.contains(r##"<use href="#mark-radio-button"></use></svg></i>copy/fleet</a>"##)
            && alike.contains(
                r##"<use href="#mark-circle"></use></svg></i>praxis-wui-choices/fleet</a>"##
            )
            && alike.contains(r#"href="/log?view=view&amp;store=copy%2Ffleet""#),
        "two stores whose folders have one name are each named by the shortest end of the path that tells them apart: {alike}"
    );
    let twice = two("./fleet", "/");
    assert_eq!(twice.status.code(), Some(1), "{twice:?}");
    assert!(
        String::from_utf8(twice.stderr)
            .unwrap()
            .contains("twice; name it once"),
        "the command refuses one store named twice"
    );
    let missing = two("nowhere", "/");
    assert_eq!(missing.status.code(), Some(1), "{missing:?}");
    assert!(
        String::from_utf8(missing.stderr)
            .unwrap()
            .contains("--store nowhere: no store in ")
            && !made.home.join("nowhere").exists(),
        "the command refuses a folder that holds no store, and makes none there"
    );
}

#[test]
fn praxis_wui_site_writes_each_store_in_the_theme_named_for_it() {
    let made = scratch(
        "praxis-wui-tracker-site",
        &std::env::var_os("PATH").unwrap(),
    );
    examples(&made);
    let wrote = ran(
        &made,
        "praxis",
        &[
            "wui",
            "--site",
            "site",
            "--store",
            "tracker",
            "--view",
            "tracker/view",
            "--store",
            "fleet",
            "--view",
            "fleet/view",
        ],
    );
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let pages = made.home.join("site").join("tracker").join("tracker");
    let read =
        |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
    let board = read(pages.join("index.html"));
    assert!(
        board.contains("The team blog is launched.") && board.contains("href=\"?focus=px-1\""),
        "the list lists the example's tickets, each with a link that puts the focus on it: {board}"
    );
    assert!(
        !board.contains("class=\"search\"") && !board.contains("Only your tickets"),
        "a written page has no search box and marks nothing as yours: {board}"
    );
    assert!(
        board
            .split_once(r#"aria-label="store" class="choice stores">"#)
            .and_then(|(_, rest)| rest.split_once("</nav>"))
            .is_some_and(|(row, _)| row.contains(r#"href="../../fleet/tracker/""#)
                && row.contains(r#"<a href="../../">all stores</a>"#)),
        "the row of stores keeps the theme, and contains the link to all stores, so a canvas swaps them together after a move in place: {board}"
    );
    assert!(
        board
            .split_once(r#"aria-label="theme" class="choice themes">"#)
            .and_then(|(_, rest)| rest.split_once("</nav>"))
            .is_some_and(
                |(row, _)| row.contains(r#"href="../" "#) && row.contains(r#"href="../tracker/" "#)
            ),
        "a written page has the row of themes, each the same store and rendering: {board}"
    );
    [
        pages.join("breakdown").join("index.html"),
        pages.join("log").join("index.html"),
        pages.join("work").join("index.html"),
        pages.join("source").join("index.html"),
        pages.join("pane").join("px-1").join("index.html"),
    ]
    .iter()
    .for_each(|file| assert!(file.is_file(), "{file:?} is written"));
    assert!(
        read(pages.join("work").join("index.html")).contains("Blocked"),
        "the tracker's board is in the tracker's words"
    );
    let fleet = made.home.join("site").join("fleet");
    let graph = read(fleet.join("log").join("index.html"));
    assert!(
        fleet.join("work").join("index.html").is_file()
            && fleet
                .join("tracker")
                .join("work")
                .join("index.html")
                .is_file()
            && made
                .home
                .join("site")
                .join("tracker")
                .join("work")
                .join("index.html")
                .is_file(),
        "every store is written in every theme"
    );
    assert!(
        graph.contains("href=\"../../tracker/log/\"")
            && graph.contains("href=\"../tracker/log/\"")
            && read(pages.join("breakdown").join("index.html"))
                .contains("href=\"../../../fleet/tracker/breakdown/\""),
        "the rows of stores and of themes keep the rendering: {graph}"
    );
}

#[test]
fn praxis_wui_shows_each_store_in_the_view_that_pairs_with_its_store() {
    let made = scratch("praxis-wui-views", &std::env::var_os("PATH").unwrap());
    [("one", "view", "px-1"), ("two", "trial", "px-2")]
        .iter()
        .for_each(|(store, view, aside)| {
            ["Deploys run only on weekdays", "Each deploy has two approvals"]
                .iter()
                .for_each(|statement| {
                    let claimed = ran(&made, "praxis", &["claim", "--store", store, statement]);
                    assert!(claimed.status.success(), "praxis claim: {claimed:?}");
                });
            let file = format!("{store}/{view}");
            std::fs::write(made.home.join(&file), "").unwrap();
            let set = ran(
                &made,
                "praxis",
                &["aside", "--store", store, "--view", &file, aside],
            );
            assert!(set.status.success(), "praxis aside: {set:?}");
        });
    let paired = [
        "--store",
        "one",
        "--view",
        "one/view",
        "--store",
        "two",
        "--view",
        "two/trial",
    ];
    let wrote = ran(
        &made,
        "praxis",
        &[&["wui", "--site", "site"][..], &paired[..]].concat(),
    );
    assert!(wrote.status.success(), "praxis wui --site: {wrote:?}");
    let written = |store: &str, claim: &str| {
        std::fs::read_to_string(
            made.home
                .join("site")
                .join(store)
                .join("pane")
                .join(claim)
                .join("index.html"),
        )
        .unwrap()
    };
    assert!(
        written("one", "px-1").contains(r#"class="focus aside""#)
            && !written("one", "px-2").contains(r#"class="focus aside""#)
            && written("two", "px-2").contains(r#"class="focus aside""#)
            && !written("two", "px-1").contains(r#"class="focus aside""#),
        "the site shows each store in the view of the --view that pairs with its --store"
    );
    let page = |target: &str| {
        let printed = ran(
            &made,
            "praxis",
            &[&["wui", "--page", target][..], &paired[..]].concat(),
        );
        assert!(printed.status.success(), "--page {target}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    assert!(
        page("/pane/px-1").contains(r#"class="focus aside""#)
            && page("/pane/px-2?store=two").contains(r#"class="focus aside""#)
            && !page("/pane/px-1?store=two").contains(r#"class="focus aside""#),
        "a served page shows its store in the view that pairs with the store"
    );
    let first = page("/");
    assert!(
        first.contains(r#"href="/?view=trial&amp;store=two""#),
        "the row of stores shows each store in its own view: {first}"
    );
    let miscounted = ran(
        &made,
        "praxis",
        &[
            &["wui"][..],
            &paired[..],
            &["--view", "one/view", "--page", "/"][..],
        ]
        .concat(),
    );
    assert_eq!(miscounted.status.code(), Some(1), "{miscounted:?}");
    assert!(
        String::from_utf8(miscounted.stderr)
            .unwrap()
            .contains("3 --view and 2 --store; name one --view, or one --view for each --store"),
        "the command refuses a count of --view that is neither one nor the count of --store"
    );
}

#[test]
fn site_draws_a_vega_chart_and_refuses_what_it_cannot_draw() {
    let made = scratch("praxis-site-chart", &std::env::var_os("PATH").unwrap());
    let rows: Vec<String> = [1, 2, 3]
        .iter()
        .flat_map(|level| {
            [10, 100, 1000].iter().map(move |claims| {
                format!(
                    "{{\"n\": {claims}, \"k\": {level}, \"written\": {}}}",
                    claims * level
                )
            })
        })
        .collect();
    let chart = format!(
        "{{\"width\": 360, \"height\": 200, \"title\": \"Claims a level writes\",\
         \"data\": [{{\"name\": \"levels\", \"values\": [{}]}}],\
         \"scales\": [\
         {{\"name\": \"x\", \"type\": \"log\", \"domain\": {{\"data\": \"levels\", \"field\": \"n\"}}, \"range\": \"width\"}},\
         {{\"name\": \"y\", \"type\": \"log\", \"domain\": {{\"data\": \"levels\", \"field\": \"written\"}}, \"range\": \"height\"}},\
         {{\"name\": \"level\", \"type\": \"ordinal\", \"domain\": {{\"data\": \"levels\", \"field\": \"k\"}}, \"range\": \"category\"}}],\
         \"axes\": [{{\"orient\": \"bottom\", \"scale\": \"x\", \"title\": \"claims in the store\"}},\
         {{\"orient\": \"left\", \"scale\": \"y\", \"title\": \"claims written\"}}],\
         \"legends\": [{{\"stroke\": \"level\", \"title\": \"level\"}}],\
         \"marks\": [{{\"type\": \"group\", \"from\": {{\"facet\": {{\"name\": \"one\", \"data\": \"levels\", \"groupby\": \"k\"}}}},\
         \"marks\": [{{\"type\": \"line\", \"from\": {{\"data\": \"one\"}}, \"encode\": {{\"enter\": {{\
         \"x\": {{\"scale\": \"x\", \"field\": \"n\"}}, \"y\": {{\"scale\": \"y\", \"field\": \"written\"}},\
         \"stroke\": {{\"scale\": \"level\", \"field\": \"k\"}}}}}}}}]}}]}}",
        rows.join(",")
    );
    let wrote = |name: &str, spec: &str| {
        std::fs::write(
            made.home.join(format!("{name}.md")),
            format!("# A chart\n\n```vega\n{spec}\n```\n"),
        )
        .unwrap();
        Command::new(made.release.join("site"))
            .args(["out", "https://example.invalid/source"])
            .arg(format!("{name}.md"))
            .current_dir(&made.home)
            .output()
            .unwrap()
    };
    let drew = wrote("chart", &chart);
    assert!(drew.status.success(), "site: {drew:?}");
    let page = std::fs::read_to_string(made.home.join("out/chart/index.html")).unwrap();
    assert_eq!(
        page.matches("<path d=\"M").count(),
        3,
        "the page draws one line for each level"
    );
    assert!(
        page.contains("claims in the store") && page.contains("claims written"),
        "the page titles both axes"
    );
    let refused = wrote(
        "signal",
        &chart.replacen("\"width\": 360", "\"signals\": [], \"width\": 360", 1),
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("signal.md: a vega block: signals is outside the subset"),
        "the error names the file and the key that the renderer does not draw"
    );
}

#[test]
fn site_draws_every_diagram_of_the_documents() {
    let made = scratch("praxis-site-diagrams", &std::env::var_os("PATH").unwrap());
    let names: std::collections::BTreeSet<String> = std::fs::read_dir("../docs")
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".md"))
        .collect();
    let files: Vec<String> = names
        .iter()
        .map(|name| format!("docs/{name}"))
        .chain(std::iter::once("SPEC.md".to_owned()))
        .collect();
    let out = made.home.join("out");
    let wrote = Command::new(made.release.join("site"))
        .arg(&out)
        .arg("https://example.invalid/source")
        .args(&files)
        .current_dir("..")
        .output()
        .unwrap();
    assert!(wrote.status.success(), "site: {wrote:?}");
    files.iter().for_each(|file| {
        let source = std::fs::read_to_string(PathBuf::from("..").join(file)).unwrap();
        let folders = file
            .trim_end_matches(".md")
            .split('/')
            .filter(|folder| *folder != "README")
            .fold(out.clone(), |into, folder| into.join(folder));
        let page = std::fs::read_to_string(folders.join("index.html")).unwrap();
        assert_eq!(
            page.matches("<svg class=\"flow").count(),
            source.matches("```mermaid").count() + source.matches("```vega").count(),
            "{file}: the page draws each mermaid block and each vega block of the document"
        );
        assert!(
            !page.contains("language-vega"),
            "{file}: the page shows no vega block as code"
        );
        assert!(
            !page.contains("language-mermaid"),
            "{file}: the page shows no mermaid block as code"
        );
    });
}
