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

fn examples(made: &Scratch) {
    let tmp = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp");
    std::fs::create_dir_all(&tmp).unwrap();
    let inputs: String = ssh_key::HashAlg::Sha256
        .digest(
            &[Path::new("../examples"), Path::new("../sample")]
                .iter()
                .flat_map(|folder| files(folder))
                .chain(["praxis", "smt-decides"].map(|program| made.release.join(program)))
                .collect::<BTreeSet<PathBuf>>()
                .iter()
                .flat_map(|file| {
                    file.to_string_lossy()
                        .bytes()
                        .chain(ssh_key::HashAlg::Sha256.digest(&std::fs::read(file).unwrap()))
                        .collect::<Vec<u8>>()
                })
                .collect::<Vec<u8>>(),
        )
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let lock = std::fs::File::create(tmp.join("praxis-wui-examples.lock")).unwrap();
    lock.lock().unwrap();
    let shared = tmp.join("praxis-wui-examples");
    let marker = shared.join(".inputs");
    (std::fs::read_to_string(&marker).ok().as_deref() != Some(inputs.as_str())).then(|| {
        let built = scratch("praxis-wui-examples", &made.path);
        let wrote = Command::new(std::fs::canonicalize("../examples/make").unwrap())
            .arg(&built.home)
            .current_dir(&built.home)
            .env("HOME", &built.home)
            .env("PATH", &built.path)
            .output()
            .unwrap();
        assert!(wrote.status.success(), "examples/make: {wrote:?}");
        std::fs::write(&marker, &inputs).unwrap();
    });
    std::fs::read_dir(&shared)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .for_each(|entry| {
            std::os::unix::fs::symlink(entry.path(), made.home.join(entry.file_name())).unwrap();
        });
}

fn page(scratch: &Scratch, target: &str) -> String {
    let printed = ran(scratch, "praxis", &["wui", "--page", target]);
    assert!(
        printed.status.success(),
        "praxis wui --page {target}: {printed:?}"
    );
    String::from_utf8(printed.stdout).unwrap()
}

fn stored(scratch: &Scratch, store: &str, target: &str) -> String {
    let view = format!("{store}/view");
    let printed = ran(
        scratch,
        "praxis",
        &["wui", "--store", store, "--view", &view, "--page", target],
    );
    assert!(
        printed.status.success(),
        "--store {store} --page {target}: {printed:?}"
    );
    String::from_utf8(printed.stdout).unwrap()
}

fn counted(page: &str, k: usize) -> String {
    let opening = format!("name=\"level\" value=\"{k}\"");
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
        "only the views that apply to the store",
        "it serves every store at the one port that --port names",
        "one set of controls that every view draws",
        "the views list, sources, graph, board, breakdown, and levels",
        "grid where the statements name cells",
        "such as ?store=NAME&view=NAME&named=NAME",
        "the address names it as at=N",
        "The levels' page offers levels 1, 2, and 3 and any level typed in",
        "the page itself writes nothing",
        "With --page TARGET",
    ]
    .iter()
    .for_each(|words| assert!(text.contains(words), "{words:?} is not in: {text}"));
    assert!(!text.contains("tag"), "the manual says tag: {text}");
    assert!(
        !text.contains("theme") && !text.contains("rendering"),
        "the manual names a theme or a rendering, and the web UI has views alone: {text}"
    );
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
    let address = "/?view=levels&named=default&level=1&level=2&level=3";
    let before = page(&made, address);
    let checked =
        String::from_utf8(ran(&made, "level", &["--check", "1", "2", "3"]).stdout).unwrap();
    assert!(ran(&made, "level", &["2"]).status.success());
    let after = page(&made, address);
    let first = page(&made, "/?view=levels");
    let typed = page(&made, "/?view=levels&named=default&level=4");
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
        first.contains(r#"aria-label="views""#)
            && first.contains(r#"href="/?view=levels&amp;named=default""#)
            && !first.contains(r#"role="radio"#),
        "the row of views leads to the levels, and is no row of radio buttons: {first}"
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
        String::from_utf8(wrote.stdout).unwrap().lines().any(|line| {
            line.starts_with("praxis wui: praxis-wui-site: ")
                && line.ends_with(" pages in the views list, sources, graph, board, breakdown")
        }),
        "the command prints the count of pages of each store and the views that it wrote"
    );
    let site = made.home.join("site");
    let store = site.join("praxis-wui-site");
    let read =
        |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
    let claims = read(store.join("index.html"));
    let graph = read(store.join("graph").join("index.html"));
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
        claims.contains(">praxis-wui-site</summary>")
            && !claims.contains(r#"role="radio"#)
            && !claims.contains(r##"href="#mark-radio-button""##),
        "a page names its store by the folder's name, in a menu and with no radio button: {claims}"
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
        (&graph, store.join("graph")),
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
                    "{property}: a view's sheet arranges; the web UI's own sheet declares {property}"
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
    let graph = page(&made, "/?view=graph");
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
    [page(&made, "/?view=breakdown")]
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
fn a_store_without_a_view_of_its_own_has_the_six_views_the_raw_words_and_every_control() {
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
    let views = ["list", "sources", "graph", "board", "breakdown", "levels"];
    let first = shown("/");
    assert!(
        first.contains("The claims without premises that the named view does not set aside")
            && first.contains(r#"class="wording on""#)
            && views
                .iter()
                .all(|view| first.contains(&format!(r#"href="/?view={view}&amp;named=default""#))),
        "a store that no kit reads opens in the list, in the raw words, and links to its six views: {first}"
    );
    views.iter().for_each(|view| {
        let drawn = shown(&format!("/?view={view}&at=1"));
        assert!(
            [
                r#"class="menu stores""#,
                r#"class="scrub""#,
                r#"type="range""#,
                "1 / 4",
                r#"data-step="1""#,
                r#"class="play""#,
                r#"class="menu trustbox""#,
                r#"class="menu asides""#,
                r#"class="menu goals""#,
                r#"class="search""#,
            ]
            .iter()
            .all(|control| drawn.contains(control))
                && !drawn.contains(r#"role="radio"#)
                && (*view == "graph" || !drawn.contains("The bridge holds 12 tons")),
            "the view {view} draws the store menu and every shared control, no radio button, and the store as it was after its first action"
        );
    });
    let stepped = shown("/?view=board&at=2");
    assert!(
        stepped.contains(r#"href="/?view=board&amp;named=default&amp;at=1""#)
            && stepped.contains(r#"href="/?view=board&amp;named=default&amp;at=3""#)
            && stepped.contains(r#"href="/?view=list&amp;named=default&amp;at=2""#)
            && stepped.contains("The beams of the bridge are rated for 12 tons")
            && !stepped.contains("The bridge holds 12 tons"),
        "the step back and the step forward change at= alone, another view keeps the position, and the board shows the store after two actions: {stepped}"
    );
    let pane = shown("/pane/px-2");
    assert!(
        pane.contains("Claims with the premise px-2") && pane.contains("<h3>Machines</h3>"),
        "a claim's pane is in the raw words: {pane}"
    );
    let board = shown("/?view=board");
    assert!(
        ["Not needed", "Work left", "Not proved", "Set aside"]
            .iter()
            .all(|lane| board.contains(lane)),
        "the board has the four lanes of the work: {board}"
    );
    assert!(
        shown("/?view=breakdown")
            .contains("each claim above the premises of each claim with premises that concludes it"),
        "the breakdown says the raw words"
    );
    [
        (
            "/?view=grid",
            "no view grid of this store; its views are list, sources, graph, board, breakdown, levels",
        ),
        ("/work", "no page /work; name a view in the address"),
        ("/log", "no page /log; name a view in the address"),
    ]
    .iter()
    .for_each(|(target, words)| {
        let refused = ran(&made, "praxis", &["wui", "--page", target]);
        assert_eq!(refused.status.code(), Some(1), "{refused:?}");
        assert!(
            String::from_utf8(refused.stderr).unwrap().contains(words),
            "--page {target} names what the store lacks: {words}"
        );
    });
    let focused = shown("/?view=board&focus=px-4");
    assert!(
        focused.contains("set aside px-4")
            && focused.contains("aside=px-4")
            && focused.contains("add px-4")
            && focused.contains("goal=px-4")
            && focused.contains("focus px-4"),
        "with a claim in focus, the shared controls set it aside, make it a goal, and name the focus: {focused}"
    );
    let changed = shown("/?view=board&aside=px-4&goal=px-1");
    assert!(
        changed.contains("view changed")
            && changed.contains(">restore</a>")
            && changed.contains(">remove</a>")
            && lane(&changed, "aside").contains("focus=px-4\" data-claim"),
        "the address sets a claim aside and adds a goal on that page alone, and the controls restore the one and remove the other: {changed}"
    );
    let aside = ran(&made, "praxis", &["aside", "px-4"]);
    assert!(aside.status.success(), "praxis aside px-4: {aside:?}");
    let set = shown("/pane/px-4");
    assert!(
        set.contains("class=\"focus aside\""),
        "the pane marks a claim that the named view sets aside: {set}"
    );
    let board = shown("/?view=board");
    assert!(
        lane(&board, "aside").contains("focus=px-4\" data-claim")
            && !lane(&board, "not-needed").contains("focus=px-4\" data-claim"),
        "the board puts a claim set aside in the lane Set aside alone: {board}"
    );
    let listed = shown("/");
    assert!(
        !listed.contains(r#"<span class="text">The bridge holds 12 tons"#)
            && shown("/?q=aside").contains(r#"<span class="text">The bridge holds 12 tons"#),
        "the list leaves out a claim set aside, and the set aside lists it"
    );
}

fn lane<'a>(board: &'a str, set: &str) -> &'a str {
    board
        .split_once(&format!("The set {set}: "))
        .and_then(|(_, rest)| rest.split_once("</section>"))
        .map(|(lane, _)| lane)
        .unwrap_or_else(|| panic!("no lane {set} in {board}"))
}

#[test]
fn a_views_sheet_arranges_and_declares_no_type_colour_or_line() {
    let made = scratch("praxis-wui-sheet", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let sheet = |page: String| {
        page.split_once("class=\"theme\">")
            .and_then(|(_, rest)| rest.split_once("</style>"))
            .map(|(sheet, _)| sheet.to_owned())
            .unwrap_or_else(|| panic!("no view's sheet in {page}"))
    };
    [
        ("sudoku", "grid", ".puzzle"),
        ("weather", "maps", ".maps"),
        ("constitution", "text", ".law"),
        ("music", "timeline", ".timeline"),
        ("drone", "design", ".design"),
    ]
    .iter()
    .for_each(|(store, view, part)| {
        let own = sheet(stored(&made, store, "/"));
        assert_eq!(
            arranged(&own),
            Ok(""),
            "the sheet of the view {view} is in the language of arrangement"
        );
        assert!(
            own.contains(part) && !own.contains(".branch"),
            "the sheet of the view {view} arranges the view's own parts, and no view that every store has: {own}"
        );
        assert_eq!(
            sheet(stored(&made, store, "/?view=board&words=raw")),
            own,
            "every view of the store {store} carries the sheet of its view {view}, in either words"
        );
    });
    assert!(
        sheet(stored(&made, "drone", "/")).contains("flex-wrap: wrap"),
        "the sheet of the view design wraps its columns"
    );
    assert_eq!(
        sheet(stored(&made, "dinner", "/")),
        "",
        "a store with no view of its own has the web UI's own sheet alone"
    );
    let raw = stored(&made, "dinner", "/");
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

#[test]
fn the_picnic_is_read_by_the_views_that_every_store_has() {
    let made = scratch("praxis-wui-picnic", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let shown = |target: &str| stored(&made, "picnic", target);
    let of = |numbers: &[u32]| numbers.iter().copied().collect::<BTreeSet<u32>>();
    let but = |numbers: &[u32]| {
        (1..=17)
            .filter(|number| !numbers.contains(number))
            .collect::<BTreeSet<u32>>()
    };
    let accepted = "(intersect%20accepted%20(minus%20*%20(image%20(converse%20premise)%20*)))";
    let wrong = "(intersect%20contradiction%20(minus%20*%20(image%20(converse%20premise)%20*)))";
    let rows = [
        ("the view's file, which sets px-2 aside", "", but(&[2, 4, 6, 8]), of(&[])),
        ("px-2 restored", "&restore=px-2", but(&[]), of(&[2, 9])),
        (
            "px-2 restored and px-9 set aside",
            "&restore=px-2&aside=px-9",
            but(&[9, 11, 13, 15]),
            of(&[]),
        ),
        (
            "px-2 and px-9 set aside",
            "&aside=px-9",
            of(&[1, 3, 5, 7, 10, 12, 14, 17]),
            of(&[]),
        ),
    ];
    rows.iter().for_each(|(row, change, checked, clashing)| {
        assert_eq!(
            (
                itemized(&shown(&format!("/?q={accepted}{change}"))),
                itemized(&shown(&format!("/?q={wrong}{change}"))),
            ),
            (checked.clone(), clashing.clone()),
            "the list of {row} holds the accepted statements and those in a contradiction that docs/27 states"
        );
    });
    let first = shown("/");
    assert!(
        first.contains(r#"class="wording on""#)
            && first.contains(r#"href="/?view=board&amp;named=view""#)
            && !first.contains("checklist"),
        "the picnic opens in the list, in the raw words, with no view of its own: {first}"
    );
    let restored = shown("/?restore=px-2");
    assert!(
        restored.contains("view changed"),
        "a page whose address restores px-2 says that the view changed: {restored}"
    );
    let refused = ran(
        &made,
        "praxis",
        &[
            "wui",
            "--store",
            "picnic",
            "--view",
            "picnic/view",
            "--page",
            "/?view=checklist",
        ],
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
    assert!(
        String::from_utf8(refused.stderr)
            .unwrap()
            .contains("no view checklist of this store"),
        "the picnic has no view checklist"
    );
}

fn claims_of(claims: &str) -> Vec<String> {
    claims.lines().fold(Vec::new(), |written: Vec<String>, line| {
        match (line.strip_prefix(' '), line.strip_prefix("statement ")) {
            (Some(more), _) => match written.split_last() {
                Some((last, earlier)) => earlier
                    .iter()
                    .cloned()
                    .chain([format!("{last}\n{more}")])
                    .collect(),
                None => panic!("the line {line:?} continues no statement"),
            },
            (None, Some(text)) => written.into_iter().chain([text.to_owned()]).collect(),
            (None, None) if line.starts_with("premises ") => {
                written.into_iter().chain([line.to_owned()]).collect()
            }
            (None, None) => written,
        }
    })
}

fn valued(page: &str) -> BTreeSet<String> {
    page.split(r#"class="item value""#)
        .skip(1)
        .filter_map(|item| {
            item.split_once(r#"<span class="px">"#)
                .and_then(|(_, rest)| rest.split_once("</span>"))
                .map(|(value, _)| value.to_owned())
        })
        .collect()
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
    let bare = std::env::join_paths(std::env::split_paths(&made.path).filter(|dir| {
        !["claude", "z3"]
            .iter()
            .any(|program| dir.join(program).exists())
    }))
    .unwrap();
    let built = Command::new(alone.join("make"))
        .arg(made.home.join("alone").join("stores"))
        .current_dir(&made.home)
        .env("HOME", &made.home)
        .env("PATH", &bare)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "examples/make of the Sudoku alone, with no claude and no z3 on PATH: {built:?}"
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
    std::fs::write(made.home.join("smt"), "").unwrap();
    let smt = made.release.join("smt-decides");
    let trusted = ran(
        &made,
        "praxis",
        &["trust", "--view", "./smt", smt.to_str().unwrap()],
    );
    assert!(trusted.status.success(), "praxis trust: {trusted:?}");
    let decides = std::fs::read_to_string(made.home.join("smt"))
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("machine "))
        .map(str::to_owned)
        .unwrap_or_else(|| panic!("no machine in the view of smt-decides"));
    let store = made.home.join("alone").join("stores").join("sudoku");
    let queried = |query: &str| -> Vec<String> {
        let listed = Command::new(made.release.join("praxis"))
            .args(["query", "--store"])
            .arg(&store)
            .arg("--view")
            .arg(store.join("view"))
            .arg(query)
            .env("HOME", &made.home)
            .output()
            .unwrap();
        assert!(listed.status.success(), "praxis query {query}: {listed:?}");
        String::from_utf8(listed.stdout)
            .unwrap()
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .map(str::to_owned)
            .collect()
    };
    let steps = claims
        .lines()
        .filter(|line| line.starts_with("premises "))
        .count();
    assert_eq!(
        (
            queried("(image (converse premise) *)").len(),
            queried(&format!(
                "(minus (image (converse premise) *) (image (converse accept) \"{decides}\"))"
            )),
        ),
        (steps, Vec::<String>::new()),
        "a sign of smt-decides proves each of the Sudoku's {steps} claims with premises"
    );
    let written = claims_of(&claims);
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
    let aside = steered(&sudoku(&made, "/pane/px-83"));
    let pages = [
        sudoku(&made, "/"),
        sudoku(&made, &aside),
        sudoku(&made, &format!("/?drop=machine:{hash}")),
        sudoku(&made, &format!("/?at={printed_at}")),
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
        let (_, cell) = written
            .get(number.checked_sub(1)?)?
            .split_once("(assert (= (cell ")?;
        let (row, rest) = cell.split_once(' ')?;
        Some((row.parse().ok()?, rest.split_once(')')?.0.parse().ok()?))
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
    let focused = sudoku(&made, "/?focus=px-23");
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
    let listed = |query: &str| {
        sudoku(
            &made,
            &format!(
                "/?view=list&q={}",
                query.replace(' ', "%20").replace('"', "%22")
            ),
        )
    };
    let row = listed("(image (converse cell-1) \"3\")");
    assert!(
        row.contains("<h1>10 facts</h1>")
            && row.matches("The cell at row 3, column").count() == 10,
        "the query (image (converse cell-1) \"3\") lists the ten claims of row 3: {row}"
    );
    let number = listed("(image cell-1 \"px-23\")");
    assert!(
        number.contains("<h1>0 facts and 1 value</h1>")
            && number.contains(r#"<span class="px">3</span>"#),
        "a named relation's member that is no claim is a member of a query's answer: {number}"
    );
    let traversed: [(&str, BTreeSet<u32>, &[&str]); 6] = [
        (
            "(image (converse cell-1) \"3\")",
            (20..=28).chain([83]).collect(),
            &[],
        ),
        (
            "(image premise (image (converse conclusion) (intersect (image (converse cell-1) \"3\") \
             (image (converse cell-2) \"4\"))))",
            [1, 5, 6, 7, 14, 15, 16, 25, 32].into(),
            &[],
        ),
        ("(image (converse uses) \"cell\")", (1..=83).collect(), &[]),
        (
            "(intersect (image (converse uses) \"cell\") (image (converse cell) (image cell *)))",
            (2..=83).collect(),
            &[],
        ),
        ("(image cell \"px-23\")", BTreeSet::new(), &["3"]),
        ("(image declares \"px-1\")", BTreeSet::new(), &["cell"]),
    ];
    traversed.iter().for_each(|(query, claims, values)| {
        let page = listed(query);
        assert_eq!(
            (itemized(&page), valued(&page)),
            (
                claims.clone(),
                values
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<BTreeSet<String>>()
            ),
            "the query {query} gives what docs/36-logic-kit.md states: {page}"
        );
    });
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
    let root = made.home.join("site").join("sudoku");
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
}

#[test]
fn smt_decides_proves_a_sudoku_step_from_all_its_premises_and_not_from_fewer_or_from_another_digit_in_its_cell()
 {
    let made = scratch("praxis-sudoku-steps", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    let claims = std::fs::read_to_string("../examples/sudoku/claims").unwrap();
    let written = claims_of(&claims);
    let text = |number: usize| -> String {
        written
            .get(number.wrapping_sub(1))
            .cloned()
            .unwrap_or_else(|| panic!("the Sudoku has no px-{number}"))
    };
    let numbers = |line: &str| -> Vec<usize> {
        line.split_whitespace()
            .filter_map(|word| word.strip_prefix("px-"))
            .filter_map(|number| number.parse().ok())
            .collect()
    };
    let place = |number: usize| -> Option<String> {
        text(number)
            .split_once("(assert (= (cell ")
            .and_then(|(_, rest)| rest.split_once(')'))
            .map(|(place, _)| place.to_owned())
    };
    let digit = |number: usize| -> Option<String> {
        text(number)
            .split_once("(assert (= (cell ")
            .and_then(|(_, rest)| rest.split_once(") "))
            .and_then(|(_, rest)| rest.trim_end().strip_suffix("))").map(str::to_owned))
    };
    let guess = claims
        .lines()
        .find_map(|line| line.strip_prefix("run machines/guess other "))
        .and_then(|rest| numbers(rest).first().copied())
        .unwrap_or_else(|| panic!("no run of guess in the Sudoku"));
    let steps: Vec<Vec<usize>> = written
        .iter()
        .filter(|line| line.starts_with("premises ") && line.contains(" conclusion "))
        .map(|line| numbers(line))
        .collect();
    let first = steps
        .first()
        .unwrap_or_else(|| panic!("no step in the Sudoku"));
    let guessed = steps
        .iter()
        .find(|step| step.last().and_then(|last| place(*last)) == place(guess))
        .unwrap_or_else(|| panic!("no step concludes the cell of px-{guess}"));
    let ids: std::collections::BTreeMap<usize, String> = first
        .iter()
        .chain(guessed)
        .chain([&guess])
        .map(|number| {
            let wrote = ran(&made, "praxis", &["claim", "--store", ".", "--", &text(*number)]);
            assert!(wrote.status.success(), "praxis claim: {wrote:?}");
            (
                *number,
                String::from_utf8(wrote.stdout).unwrap().trim_end().to_owned(),
            )
        })
        .collect();
    let record = |kind: &str, statement: &str| format!("{kind} {}\n{statement}", statement.len());
    let decided = |premises: &[usize], conclusion: usize| -> (Option<i32>, String) {
        let input: String = premises
            .iter()
            .map(|number| (ids.get(number).cloned().unwrap_or_default(), text(*number)))
            .collect::<BTreeSet<(String, String)>>()
            .into_iter()
            .map(|(_, premise)| record("premise", &premise))
            .chain([record("conclusion", &text(conclusion))])
            .collect();
        let mut child = Command::new(made.release.join("smt-decides"))
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), input.as_bytes()).unwrap();
        let ended = child.wait_with_output().unwrap();
        (ended.status.code(), String::from_utf8(ended.stderr).unwrap())
    };
    let (conclusion, premises) = first
        .split_last()
        .unwrap_or_else(|| panic!("the first step names no claim"));
    let (code, trace) = decided(premises, *conclusion);
    assert_eq!(
        code,
        Some(0),
        "smt-decides proves the first step from its {} premises: {trace}",
        premises.len()
    );
    premises.iter().for_each(|left| {
        let fewer: Vec<usize> = premises
            .iter()
            .copied()
            .filter(|number| number != left)
            .collect();
        let (code, trace) = decided(&fewer, *conclusion);
        assert_eq!(
            code,
            Some(1),
            "smt-decides does not prove the first step without px-{left}: {trace}"
        );
    });
    let (cell, reasons) = guessed
        .split_last()
        .unwrap_or_else(|| panic!("the step of px-{guess}'s cell names no claim"));
    let swapped: Vec<usize> = reasons
        .iter()
        .map(|number| match digit(*number) == digit(guess) {
            true => guess,
            false => *number,
        })
        .collect();
    assert!(
        swapped.contains(&guess) && !reasons.contains(&guess),
        "a premise of the step for px-{cell} holds the digit of px-{guess}: {reasons:?}"
    );
    let (code, trace) = decided(&swapped, *cell);
    assert_eq!(
        code,
        Some(1),
        "smt-decides does not prove px-{cell} from premises of which px-{guess} holds another digit \
         in px-{cell}'s own cell, a step that the machine rules of earlier builds proved: {trace}"
    );
}

#[test]
fn the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page() {
    let made = scratch("praxis-logic-kit", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    [
        "; The deploy has 2 approvals.\n(declare-const approvals Int)\n(assert (= approvals 2))",
        "; A deploy with 2 approvals or more ships.\n(declare-const approvals Int)\n\
         (declare-const ships Bool)\n(assert (=> (>= approvals 2) ships))",
        ";; Queue A holds 7 jobs.\n(declare-fun |queue length| (String) Int)\n\
         (assert (= (|queue length| \"A\") 7))",
        "(declare-fun f (Int) Int)\n(assert (= (f 1) 2))",
        "; f-1 is 5.\n(declare-const f-1 Int)\n(assert (= f-1 5))",
        "; g is the identity.\n(declare-fun g (Int) Int)\n(declare-const x Int)\n\
         (assert (forall ((x Int)) (= (g x) x)))",
        "; uses is 3.\n(declare-const uses Int)\n(assert (= uses 3))",
        "The deploy ships.",
        "; The parent of each person is Ada Lovelace, and y is above 0.\n\
         (declare-sort Person 0)\n(declare-fun parent (Person) Person)\n\
         (declare-const |Ada Lovelace| Person)\n(declare-const x Int)\n(declare-const y Int)\n\
         (assert (forall ((x Person)) (= (parent x) |Ada Lovelace|)))\n\
         (assert (let ((z y)) (> z 0)))",
    ]
    .iter()
    .for_each(|statement| {
        let wrote = ran(&made, "praxis", &["claim", "--", statement]);
        assert!(wrote.status.success(), "praxis claim: {wrote:?}");
    });
    let listed = |query: &str| {
        page(
            &made,
            &format!(
                "/?view=list&q={}",
                query.replace(' ', "%20").replace('"', "%22")
            ),
        )
    };
    let rows: [(&str, &[u32], &[&str]); 14] = [
        ("(image declares \"px-2\")", &[], &["approvals", "ships"]),
        ("(image (converse uses) \"approvals\")", &[1, 2], &[]),
        ("(image approvals \"px-1\")", &[], &["2"]),
        (
            "(image reading *)",
            &[],
            &[
                "The deploy has 2 approvals.",
                "A deploy with 2 approvals or more ships.",
                "Queue A holds 7 jobs.",
                "f-1 is 5.",
                "g is the identity.",
                "uses is 3.",
                "The parent of each person is Ada Lovelace, and y is above 0.",
            ],
        ),
        ("(image declares \"px-3\")", &[], &["queue length"]),
        ("(image (converse uses) \"queue length\")", &[3], &[]),
        ("(image f \"px-4\")", &[], &["2"]),
        ("(image (converse uses) \"f-1\")", &[5], &[]),
        ("(image declares \"px-6\")", &[], &["g", "x"]),
        ("(image uses \"px-6\")", &[], &["g"]),
        ("(image uses \"px-7\")", &[], &["uses"]),
        ("(image declares \"px-8\")", &[], &[]),
        (
            "(image declares \"px-9\")",
            &[],
            &["Ada Lovelace", "Person", "parent", "x", "y"],
        ),
        (
            "(image uses \"px-9\")",
            &[],
            &["Ada Lovelace", "Person", "parent", "y"],
        ),
    ];
    rows.iter().for_each(|(query, claims, values)| {
        let page = listed(query);
        assert_eq!(
            (itemized(&page), valued(&page)),
            (
                claims.iter().copied().collect::<BTreeSet<u32>>(),
                values
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<BTreeSet<String>>()
            ),
            "the query {query} gives what docs/36-logic-kit.md states: {page}"
        );
    });
    ["f-1", "g"].iter().for_each(|name| {
        let page = listed(&format!("(image {name} *)"));
        assert!(
            page.contains(&format!("no relation is named {name}")),
            "the logic kit gives no relation {name}: {page}"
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
    let aside = steered(&weather(&made, "/pane/px-13"));
    let pages = [
        weather(&made, "/"),
        weather(&made, &format!("/?drop=key:{second}")),
        weather(&made, &format!("/?drop=key:{first}")),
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
        "/?view=list&q=%28image%20%28converse%20sky%29%20%22rain%22%29",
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
    let root = made.home.join("site").join("weather");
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
                attributes.contains(r#"aria-current="true""#),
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
    let first = constitution(&made, "/");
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
                .contains("Trust: the records and the clerks of the named view view"),
        "the text of 1913 counts its entries in the plural of entry, and its control of the trust says the text's words: {enacted}"
    );
    let restored = steered(&constitution(&made, "/pane/px-3"));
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
        "/?view=list&q=%28image%20%28converse%20year%29%20%221933%22%29",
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
    let root = std::fs::canonicalize(made.home.join("site").join("constitution"))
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

#[test]
fn the_schools_are_read_by_the_views_that_every_store_has_under_each_trust() {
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
    let all: BTreeSet<u32> = (1..=9).collect();
    let seven = of(&[1, 2, 3, 4, 5, 8, 9]);
    let statements = "(minus%20*%20(image%20(converse%20premise)%20*))";
    let table = [
        (
            "hard-determinist",
            vec![&libertarian, &compatibilist],
            of(&[1, 2, 4, 7, 8]),
            of(&[]),
            of(&[]),
        ),
        (
            "libertarian",
            vec![&determinist, &compatibilist],
            of(&[2, 3, 5, 7, 9]),
            of(&[]),
            of(&[]),
        ),
        (
            "compatibilist",
            vec![&determinist, &libertarian],
            of(&[1, 3, 6, 7, 9]),
            of(&[]),
            of(&[]),
        ),
        (
            "hard-determinist, libertarian",
            vec![&compatibilist],
            &all - &of(&[6]),
            seven.clone(),
            of(&[1, 9]),
        ),
        (
            "hard-determinist, compatibilist",
            vec![&libertarian],
            all.clone(),
            seven.clone(),
            of(&[2, 9]),
        ),
        (
            "libertarian, compatibilist",
            vec![&determinist],
            all.clone(),
            seven.clone(),
            of(&[1, 2]),
        ),
        (
            "all three, the view file",
            Vec::new(),
            all.clone(),
            seven.clone(),
            of(&[1, 2, 9]),
        ),
    ];
    let differ: Vec<String> = table
        .iter()
        .flat_map(|(named, dropped, accepted, wrong, contested)| {
            let drop = if dropped.is_empty() {
                String::new()
            } else {
                format!(
                    "&drop={}",
                    dropped
                        .iter()
                        .map(|machine| format!("machine:{machine}"))
                        .collect::<Vec<String>>()
                        .join(",")
                )
            };
            let listed = |set: &str| {
                itemized(&stored(
                    &made,
                    "schools",
                    &format!("/?q=(intersect%20{set}%20{statements}){drop}"),
                ))
            };
            [
                compared(
                    &format!("the accepted statements with {named}"),
                    listed("accepted"),
                    accepted.clone(),
                ),
                compared(
                    &format!("the statements in a contradiction with {named}"),
                    listed("contradiction"),
                    wrong.clone(),
                ),
                compared(
                    &format!("the contested statements with {named}"),
                    listed("contested"),
                    contested.clone(),
                ),
            ]
        })
        .filter(|(_, got, wanted)| got != wanted)
        .map(|(what, got, wanted)| format!("{what}: the list shows {got}, and docs/32 states {wanted}"))
        .collect();
    assert!(
        differ.is_empty(),
        "the pages differ from docs/32-schools.md:\n{}",
        differ.join("\n")
    );
    let first = stored(&made, "schools", "/");
    assert!(
        first.contains(r#"class="wording on""#)
            && first.contains(r#"class="menu trustbox""#)
            && first.contains(&format!("drop=machine%3A{libertarian}")),
        "the schools open in the list, in the raw words, and the control of the trust drops each machine: {first}"
    );
    let refused = ran(
        &made,
        "praxis",
        &[
            "wui",
            "--store",
            "schools",
            "--view",
            "schools/view",
            "--page",
            "/?view=schools",
        ],
    );
    assert_eq!(refused.status.code(), Some(1), "{refused:?}");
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
    let first = music(&made, "/");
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
        let pane = music(&made, &format!("/pane/px-{number}"));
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
        "/?view=list&q=%28image%20%28converse%20by%29%20%22Joseph%20Haydn%22%29",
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
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let site = made.home.join("site");
    let theme = std::fs::canonicalize(site.join("music")).unwrap();
    let folder_of = |from: &Path, href: &str| -> PathBuf {
        let path = href.split_once('?').map_or(href, |(path, _)| path);
        std::fs::canonicalize(from.join(path))
            .unwrap_or_else(|e| panic!("{href} from {}: {e}", from.display()))
    };
    let pages: BTreeSet<PathBuf> = files(&theme)
        .into_iter()
        .filter(|file| {
            file.ends_with("index.html")
                && !file.starts_with(theme.join("raw"))
                && !file.starts_with(theme.join("at"))
                && read(file).contains(r#"<section class="timeline">"#)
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
                "the written pages of timeline at the log's end, each linked from the timeline in the view's file or from the pane of a composer, and the control at each change that returns to its composer's page",
                (
                    pages.len(),
                    pages == reached,
                    rooted_pages.len(),
                    changed_pages.len(),
                    restored == rooted_pages,
                ),
                (31, true, 15, 15, true),
            ),
        ])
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
    let first = drone(&made, "/");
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
        (&[1, 3, 5], true, false, &[]),
        (&[1, 3, 6], true, false, &[]),
        (&[1, 4, 5], true, false, &[]),
        (&[1, 4, 6], true, false, &[1, 4, 6, 8]),
        (&[2, 3, 5], false, false, &[]),
        (&[2, 3, 6], false, true, &[2, 3, 6, 8]),
        (&[2, 4, 5], true, false, &[]),
        (&[2, 4, 6], true, true, &[2, 4, 6, 7, 8]),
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
            "3 of 3 slots filled, 1 of 2 goals reached, no statement in a contradiction".to_owned(),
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
            ((of(&[2, 4, 6]), true, true, of(&[2, 4, 6, 7])), of(&[8])),
        ),
        compared(
            "the design of px-2, px-4, and px-6 with px-7 and px-8 set aside: its marks, and the limits set aside",
            (shown(&free), classed(&carried(&free, "limits"), "aside")),
            ((of(&[2, 4, 6]), true, true, of(&[])), of(&[7, 8])),
        ),
    ];
    let steps: Vec<(String, String)> = [11, 12, 13]
        .iter()
        .map(|number| state(&drone(&made, &format!("/pane/px-{number}"))))
        .collect();
    let listed = drone(
        &made,
        "/?view=list&q=%28image%20%28converse%20slot%29%20%22battery%22%29",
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
    let read = |file: &Path| {
        std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
    };
    let theme = std::fs::canonicalize(made.home.join("site").join("drone")).unwrap();
    let folder_of = |from: &Path, href: &str| -> PathBuf {
        let path = href.split_once('?').map_or(href, |(path, _)| path);
        std::fs::canonicalize(from.join(path))
            .unwrap_or_else(|e| panic!("{href} from {}: {e}", from.display()))
    };
    let pages: BTreeSet<PathBuf> = files(&theme)
        .into_iter()
        .filter(|file| {
            file.ends_with("index.html")
                && !file.starts_with(theme.join("raw"))
                && !file.starts_with(theme.join("at"))
                && read(file).contains(r#"<section class="design">"#)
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
                [("accepted", "accepted"); 3]
                .iter()
                .map(|(tone, words)| ((*tone).to_owned(), (*words).to_owned()))
                .collect::<Vec<(String, String)>>(),
            ),
            compared(
                "the written pages of board at the log's end, each reached by the controls from the board of the view's file, and the folder of the panes of each",
                (pages.len(), reached == pages, paned),
                (32, true, BTreeSet::from([theme.join("pane")])),
            ),
        ])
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
fn the_board_sorts_each_claim_that_is_not_accepted_into_one_lane() {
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
    let board = page(&made, "/?view=board");
    let ticket = |n: usize| format!("focus=px-{n}\" data-claim");
    assert!(
        lane(&board, "not-needed").contains(&ticket(1))
            && lane(&board, "not-needed").contains(&ticket(3))
            && !board.contains(&ticket(2)),
        "a claim that no goal needs is in the lane Not needed, and an accepted claim is in no lane: {board}"
    );
    assert!(
        board.contains(">board</a>")
            && board.contains(">breakdown</a>")
            && board.contains(">sources</a>"),
        "the row of views names the views: {board}"
    );
    let launch = page(&made, "/pane/px-1");
    assert!(
        launch.contains("Claims that conclude px-1") && !launch.contains("<header"),
        "a claim in full lists the claims that conclude it, and is a part of a page: {launch}"
    );
    let focused = page(&made, "/?view=breakdown&focus=px-2");
    assert!(
        focused.contains(r#"data-asked="px-2""#)
            && focused.contains(r#"href="/?view=graph&amp;named=default&amp;focus=px-2""#),
        "a page whose address names a focus shows that claim in full beside its drawing, and a choice of another view keeps the focus: {focused}"
    );
    let graph = page(&made, "/?view=graph");
    assert!(
        graph.contains("data-onto=\"px-1\"")
            && graph.matches(" class=\"job\">").count() == 3
            && graph.contains("class=\"spot rule ")
            && graph.contains("class=\"scrub\"")
            && graph.contains("<h3>Action 5 of 5</h3>")
            && graph.contains("signed by the key ")
            && graph.contains("Trust: the machines and the keys of the named view"),
        "the graph draws each claim without premises as the card that the board draws, a claim with premises as a small mark, the action of its position, and the shared controls: {graph}"
    );
    let listed = page(&made, "/");
    assert!(
        listed.contains(">board</a>") && listed.contains(">breakdown</a>") && listed.contains("3 claims"),
        "the list is of claims: {listed}"
    );
    let breakdown = page(&made, "/?view=breakdown");
    assert!(
        breakdown
            .split_once(&ticket(1))
            .is_some_and(|(_, under)| under.contains(&ticket(2)) && under.contains(&ticket(3))),
        "the breakdown lists a claim above the premises of the claim that concludes it: {breakdown}"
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
    ["list", "sources", "graph", "board", "breakdown", "levels"]
        .iter()
        .for_each(|view| {
            let drawn = ran(
                &made,
                "praxis",
                &["wui", "--page", &format!("/?view={view}")],
            );
            assert!(drawn.status.success(), "the view {view} is drawn: {drawn:?}");
        });
    let goal = ran(&made, "praxis", &["goal", "px-3"]);
    assert!(goal.status.success(), "praxis goal px-3: {goal:?}");
    let planned = page(&made, "/?view=board");
    assert!(
        lane(&planned, "to-run").contains(&ticket(3))
            && planned.contains("<dt>Goals</dt>")
            && planned.contains("<dt>Machine order</dt>"),
        "a claim that a goal needs is work left, and the board names the goals and the machine order: {planned}"
    );
    let aside = ran(&made, "praxis", &["aside", "px-3"]);
    assert!(aside.status.success(), "praxis aside px-3: {aside:?}");
    assert!(
        lane(&page(&made, "/?view=board"), "aside").contains(&ticket(3)),
        "a claim set aside is in the lane Set aside"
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
fn the_four_first_stores_show_in_the_views_of_every_store_what_their_page_states() {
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
    let dinner = |target: &str| stored(&made, "dinner", target);
    let tracker = |target: &str| stored(&made, "tracker", target);
    let fleet = |target: &str| stored(&made, "fleet", target);
    let decision = |target: &str| stored(&made, "decision", target);
    let table: [(&str, usize, usize); 4] = [
        ("dinner", 16, 11),
        ("tracker", 21, 10),
        ("fleet", 14, 9),
        ("decision", 20, 20),
    ];
    let counts: Vec<(String, String, String)> = table
        .iter()
        .flat_map(|(store, claims, accepted)| {
            [("*", *claims), ("accepted", *accepted)].map(|(query, count)| {
                let page = stored(&made, store, &format!("/?q={query}"));
                compared(
                    &format!("{store}, the list of the query {query}"),
                    (itemized(&page).len(), headed(&page)),
                    (count, format!("{count} claims")),
                )
            })
        })
        .collect();

    let meal = dinner("/?view=board");
    let not = dinner("/pane/px-12");
    let tickets = tracker("/?view=board");
    let gates = fleet("/?view=board");
    let points = decision("/?view=board");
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
            "the tracker's goals, needed, and work left",
            ["Goals", "Needed", "Work left"].map(|row| planned(&tickets, row)),
            owned(["px-1", "16 claims", "9 claims"]),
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
                ("aside", "set aside"),
                ("aside", "set aside"),
                ("rejected", "not proved"),
                ("ready", "work left"),
            ]),
        ),
        compared(
            "the second post work left with the second key not trusted",
            carded(lane(
                &tracker(&format!("/?view=board&drop=key:{other}")),
                "to-run",
            ))
            .contains(&5),
            true,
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
            "the fleet's goals, needed, and work left",
            ["Goals", "Needed", "Work left"].map(|row| planned(&gates, row)),
            owned(["px-8", "14 claims", "3 claims"]),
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
                ("aside", "set aside"),
                ("aside", "set aside"),
                ("rejected", "not proved"),
                ("rejected", "not proved"),
            ]),
        ),
        compared(
            "the goal px-8 accepted with px-1 and px-4 restored",
            itemized(&fleet("/?q=accepted&restore=px-1,px-4")).contains(&8),
            true,
        ),
        compared(
            "the decision's goals, needed, and work left",
            ["Goals", "Needed", "Work left"].map(|row| planned(&points, row)),
            owned(["px-10", "14 claims", "0 claims"]),
        ),
        compared(
            "the premises of px-17, px-20, and px-14",
            [17, 20, 14].map(|number| {
                between(
                    &decision(&format!("/pane/px-{number}")),
                    "Its premises",
                    "</section>",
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
            "the decision's contradictions with the second key not trusted",
            itemized(&decision(&format!("/?q=contradiction&drop=key:{other}"))),
            of(&[]),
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
fn a_page_of_praxis_wui_takes_its_store_and_its_view_as_arguments() {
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
        first.contains(r#"href="/?view=graph&amp;named=view""#)
            && first.contains(">fleet</summary>")
            && first.contains(r#"class="menu stores""#),
        "a page whose address names no store and no view shows the first store in its first view, and its links name no store: {first}"
    );
    assert!(
        first.contains(r#"href="/?named=view&amp;store=tracker""#)
            && !first.contains("store=fleet")
            && !first.contains(r#"role="radio"#),
        "the menu of stores leads to each store, an address names a store only where it is not the first, and no row is of radio buttons: {first}"
    );
    let toggled = page("/?drop=0000");
    assert!(
        toggled.contains("trust changed")
            && toggled.contains(r#"href="/?view=board&amp;named=view&amp;drop=0000""#),
        "a choice of another view keeps the trust that the page changed: {toggled}"
    );
    let tracker = page("/?store=tracker");
    assert!(
        tracker.contains(r#"href="/?view=breakdown&amp;named=view&amp;store=tracker""#)
            && tracker.contains(">tracker</summary>"),
        "each link of a store that is not the first keeps the store: {tracker}"
    );
    let focused = page("/?view=board&focus=px-8");
    assert!(
        focused.contains(r#"data-asked="px-8""#)
            && focused.contains(r#"data-pane="/pane/""#)
            && focused.contains(r#"href="?view=board&amp;focus=px-9""#),
        "a page whose address names a focus shows that claim in full beside its drawing, and a claim's link puts the focus on the claim and keeps the page: {focused}"
    );
    assert!(
        focused.contains(r#"href="/?view=graph&amp;named=view&amp;focus=px-8""#)
            && focused.contains(r#"href="/?named=view&amp;store=tracker""#),
        "a choice of another view keeps the focus, and a choice of another store drops it: {focused}"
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
            "/?view=kanban",
            "no view kanban of this store; its views are list, sources, graph, board, breakdown, levels",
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
        alike.contains(">copy/fleet</summary>")
            && alike.contains(">praxis-wui-choices/fleet</a>")
            && alike.contains(r#"href="/?view=graph&amp;named=view&amp;store=copy%2Ffleet""#),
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
fn praxis_wui_site_writes_for_each_store_only_the_views_that_apply() {
    let made = scratch("praxis-wui-views-site", &std::env::var_os("PATH").unwrap());
    examples(&made);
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
    let site = made.home.join("site");
    let read =
        |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
    let own = [
        ("constitution", "text"),
        ("drone", "design"),
        ("music", "timeline"),
        ("sudoku", "grid"),
        ("weather", "maps"),
    ];
    let every = ["list", "sources", "graph", "board", "breakdown"];
    let gone = [
        "grid",
        "maps",
        "text",
        "timeline",
        "design",
        "tracker",
        "argument",
        "changes",
        "checklist",
        "schools",
        "levels",
        "log",
        "work",
    ];
    let counts: Vec<(&str, usize)> = stores
        .iter()
        .map(|store| {
            let first = own
                .iter()
                .find(|(named, _)| named == store)
                .map(|(_, view)| *view);
            let offered: Vec<&str> = first.into_iter().chain(every).collect();
            let start = format!("praxis wui: {store}: ");
            let end = format!(" pages in the views {}", offered.join(", "));
            let count: usize = printed
                .lines()
                .find_map(|line| line.strip_prefix(start.as_str()))
                .and_then(|rest| rest.strip_suffix(end.as_str()))
                .and_then(|count| count.parse().ok())
                .unwrap_or_else(|| panic!("no line of {store} with the views {offered:?}: {printed}"));
            let folder = site.join(store);
            let written = files(&folder)
                .into_iter()
                .filter(|file| file.ends_with("index.html"))
                .count();
            let index = read(folder.join("index.html"));
            let shelves: Vec<PathBuf> = std::iter::once(folder.clone())
                .chain(first.map(|_| folder.join("raw")))
                .collect();
            assert!(
                written == count && count <= 2_500,
                "{store}: the command counts the {written} pages that it wrote, {count}, and a store holds at most 2,500"
            );
            assert!(
                shelves.iter().all(|shelf| {
                    every
                        .iter()
                        .filter(|view| first.is_some() || **view != "list")
                        .all(|view| shelf.join(view).join("index.html").is_file())
                        && gone.iter().all(|view| !shelf.join(view).exists())
                }) && folder.join("raw").exists() == first.is_some()
                    && folder.join("list").exists() == first.is_some(),
                "{store}: the site holds each view that applies, in the raw words too where the store has a view of its own, and no folder of another view"
            );
            assert!(
                !index.contains(r#"role="radio"#)
                    && index.contains(r#"class="menu stores""#)
                    && index.contains(r#"class="scrub""#)
                    && index.contains(r#"class="menu trustbox""#)
                    && index.contains(r#"class="menu asides""#)
                    && index.contains(r#"class="menu goals""#),
                "{store}: a written page has the menu of stores and the shared controls, and no radio button: {index}"
            );
            let total = placed_at(&index).map_or(0, |(_, total)| total);
            let unstepped: Vec<String> = shelves
                .iter()
                .flat_map(|shelf| {
                    steps(shelf, total)
                        .into_iter()
                        .chain(steps(&shelf.join("graph"), total))
                        .chain(
                            every
                                .iter()
                                .filter(|view| {
                                    **view != "graph" && (first.is_some() || **view != "list")
                                })
                                .filter_map(|view| {
                                    let page = shelf.join(view);
                                    let written = read(page.join("index.html"));
                                    let scrub = scrubbed(&written);
                                    let home = linked(scrub, "href=")
                                        .and_then(|href| canonical(&page.join(href)))
                                        .is_some_and(|got| Some(got) == canonical(shelf));
                                    (!scrub.contains("written at the end")
                                        || scrub.contains(r#"type="range""#)
                                        || !home)
                                        .then(|| {
                                            format!(
                                                "{} does not say that it is written at the end and lead to the first view: {scrub}",
                                                page.display()
                                            )
                                        })
                                })
                                .collect::<Vec<String>>(),
                        )
                        .collect::<Vec<String>>()
                })
                .collect();
            assert!(
                total > 1 && unstepped.is_empty(),
                "{store}: the written first view and the written graph step through each of the {total} actions, and every other view is written at the end and leads to the first view:\n{}",
                unstepped.join("\n")
            );
            match first {
                Some(view) => assert!(
                    index
                        .find(&format!(">{view}</a>"))
                        .zip(index.find(">list</a>"))
                        .is_some_and(|(own, list)| own < list)
                        && index.contains(r#"href="raw/""#)
                        && read(folder.join("raw").join("index.html")).contains(r#"class="wording on""#),
                    "{store}: the view {view} is first in the row and is the store's first page, and the link raw words leads to the same view in the raw words: {index}"
                ),
                None => assert!(
                    index.contains(r#"class="wording on""#) && index.contains(r#"class="listing""#),
                    "{store}: a store with no view of its own opens in the list, in the raw words: {index}"
                ),
            }
            (store.as_str(), count)
        })
        .collect();
    let stated: [(&str, usize); 11] = [
        ("constitution", 559),
        ("decision", 138),
        ("dinner", 121),
        ("drone", 346),
        ("fleet", 100),
        ("music", 1_266),
        ("picnic", 173),
        ("schools", 139),
        ("sudoku", 1_932),
        ("tracker", 131),
        ("weather", 490),
    ];
    assert_eq!(
        counts,
        stated.to_vec(),
        "each store's written pages number what docs/23 states"
    );
}

fn placed_at(page: &str) -> Option<(usize, usize)> {
    page.split_once(r#"<span class="at">"#)
        .and_then(|(_, rest)| rest.split_once("</span>"))
        .and_then(|(at, _)| at.split_once(" / "))
        .and_then(|(at, total)| Some((at.parse().ok()?, total.parse().ok()?)))
}

fn scrubbed(page: &str) -> &str {
    page.find(r#"class="scrub""#)
        .and_then(|at| page.get(..at))
        .and_then(|before| before.rfind('<'))
        .and_then(|start| page.get(start..))
        .and_then(|rest| rest.split_once("</nav>"))
        .map_or("", |(scrub, _)| scrub)
}

fn linked<'a>(fragment: &'a str, mark: &str) -> Option<&'a str> {
    anchors(fragment)
        .find(|attributes| attributes.contains(mark))
        .and_then(|attributes| attributes.split_once(r#"href=""#))
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(href, _)| href)
}

fn canonical(path: &Path) -> Option<PathBuf> {
    std::fs::canonicalize(path).ok()
}

fn steps(folder: &Path, total: usize) -> Vec<String> {
    let at = |n: usize| folder.join("at").join(n.to_string());
    std::iter::once((folder.to_path_buf(), total))
        .chain((1..=total).map(|n| (at(n), n)))
        .flat_map(|(page, n)| {
            let written = std::fs::read_to_string(page.join("index.html")).unwrap_or_default();
            let scrub = scrubbed(&written);
            let leads = |mark: &str, to: usize| {
                linked(scrub, mark)
                    .and_then(|href| canonical(&page.join(href)))
                    .is_some_and(|got| Some(got) == canonical(&at(to)))
            };
            let positions = scrub
                .split_once(r#"data-at=""#)
                .and_then(|(_, rest)| rest.split_once('"'))
                .map_or("", |(positions, _)| positions);
            [
                ("names its position", placed_at(&written) == Some((n, total))),
                (
                    "names the folder of the positions",
                    !positions.is_empty()
                        && canonical(&page.join(positions))
                            .is_some_and(|got| Some(got) == canonical(&folder.join("at"))),
                ),
                (
                    "leads back to the action before",
                    n == 1 || leads(r#"data-step="-1""#, n - 1),
                ),
                (
                    "leads on to the action after",
                    n == total || leads(r#"data-step="1""#, n + 1),
                ),
                (
                    "plays from the action after, or from the first at the last",
                    leads(r#"class="play""#, if n < total { n + 1 } else { 1 }),
                ),
            ]
            .into_iter()
            .filter(|(_, held)| !held)
            .map(|(what, _)| format!("{}: the page does not hold that it {what}", page.display()))
            .collect::<Vec<String>>()
        })
        .collect()
}

fn classes(fragment: &str) -> BTreeSet<String> {
    fragment
        .split(r#"class=""#)
        .skip(1)
        .filter_map(|rest| rest.split_once('"'))
        .flat_map(|(names, _)| {
            names
                .split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<String>>()
        })
        .collect()
}

fn selected(selector: &str) -> BTreeSet<String> {
    selector
        .split('.')
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

fn rules(sheet: &str) -> Vec<(String, String)> {
    sheet.split_once('{').map_or_else(Vec::new, |(prelude, rest)| {
        let prelude = prelude
            .trim_start_matches(|c: char| c == '}' || c.is_whitespace())
            .trim();
        match (prelude.starts_with("@media"), rest.split_once('}')) {
            (true, _) => rules(rest),
            (false, Some((body, after))) => {
                std::iter::once((prelude.to_owned(), body.trim().to_owned()))
                    .chain(rules(after))
                    .collect()
            }
            (false, None) => Vec::new(),
        }
    })
}

fn sheeted(page: &str) -> Vec<(String, String, String)> {
    page.split("<style")
        .skip(1)
        .filter_map(|rest| rest.split_once('>'))
        .filter_map(|(attributes, rest)| {
            rest.split_once("</style>")
                .map(|(sheet, _)| (attributes, rules(sheet)))
        })
        .flat_map(|(attributes, rules)| {
            rules
                .into_iter()
                .flat_map(|(prelude, body)| {
                    prelude
                        .split(',')
                        .map(|selector| {
                            (
                                attributes.trim().to_owned(),
                                selector.trim().to_owned(),
                                body.clone(),
                            )
                        })
                        .collect::<Vec<(String, String, String)>>()
                })
                .collect::<Vec<(String, String, String)>>()
        })
        .collect()
}

#[test]
fn the_top_of_a_page_lays_its_parts_in_two_rows_and_no_sheet_lays_one_over_another() {
    let made = scratch("praxis-wui-top", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let differ: Vec<String> = ["sudoku", "weather", "constitution", "music", "drone", "dinner"]
        .iter()
        .flat_map(|store| {
            let page = stored(&made, store, "/?focus=px-1");
            let header = page
                .split_once("<header>")
                .and_then(|(_, rest)| rest.split_once("</header>"))
                .map_or("", |(header, _)| header);
            let named = classes(header);
            let around: BTreeSet<String> = page
                .split_once("<body")
                .and_then(|(_, rest)| rest.split_once('>'))
                .map_or_else(BTreeSet::new, |(body, _)| classes(body))
                .union(&named)
                .cloned()
                .collect();
            let reaches = |selector: &str, within: &BTreeSet<String>| {
                let wanted = selected(selector);
                selector.starts_with("header") || (!wanted.is_empty() && wanted.is_subset(within))
            };
            let misplaced = |body: &str| {
                body.split(';')
                    .filter_map(|declaration| declaration.split_once(':'))
                    .any(|(property, value)| {
                        let (property, value) = (property.trim(), value.trim());
                        (property == "position" && ["absolute", "fixed"].contains(&value))
                            || (property.starts_with("margin")
                                && (value.contains("calc(-")
                                    || value.split_whitespace().any(|word| {
                                        word.starts_with('-') && !word.starts_with("--")
                                    })))
                    })
            };
            let sheets = sheeted(&page);
            let own: Vec<(String, String)> = sheets
                .iter()
                .filter(|(attributes, ..)| !attributes.contains(r#"class="theme""#))
                .map(|(_, selector, body)| (selector.clone(), body.clone()))
                .collect();
            let placed = own
                .iter()
                .filter(|(selector, body)| {
                    let wanted = selected(selector);
                    reaches(selector.as_str(), &named)
                        && !wanted.contains("drop")
                        && !wanted.contains("found")
                        && misplaced(body.as_str())
                })
                .map(|(selector, body)| {
                    format!(
                        "{store}: {selector} {{ {body} }} places a part of the top of the page by an absolute position or a negative margin"
                    )
                })
                .collect::<Vec<String>>();
            let reached = sheets
                .iter()
                .filter(|(attributes, selector, _)| {
                    attributes.contains(r#"class="theme""#) && reaches(selector.as_str(), &around)
                })
                .map(|(_, selector, _)| {
                    format!("{store}: the view's sheet reaches the top of the page by {selector}")
                })
                .collect::<Vec<String>>();
            let declared = |selector: &str| -> BTreeSet<String> {
                own.iter()
                    .filter(|(named, _)| named == selector)
                    .flat_map(|(_, body)| {
                        body.split(';')
                            .map(|declaration| declaration.trim().to_owned())
                            .filter(|declaration| !declaration.is_empty())
                            .collect::<Vec<String>>()
                    })
                    .collect()
            };
            let sized = [
                (".scrub input", "flex: 1 1 0"),
                (".scrub input", "min-width: calc(8 * var(--u))"),
                (".bar > .scrub", "min-width: min-content"),
                (".scrub > *", "flex: 0 0 auto"),
                (".scrub .at", "min-width: 9ch"),
                (".bar.controls", "flex-wrap: wrap"),
            ]
            .into_iter()
            .filter(|&(selector, declaration)| !declared(selector).contains(declaration))
            .map(|(selector, declaration)| {
                format!("{store}: the web UI's sheet does not declare {declaration} for {selector}")
            })
            .collect::<Vec<String>>();
            let rows: Vec<&str> = header.split(r#"<div class="bar"#).skip(1).collect();
            let ordered = |row: &str, parts: &[&str]| {
                parts
                    .iter()
                    .map(|part| row.find(part))
                    .collect::<Option<Vec<usize>>>()
                    .is_some_and(|found| found.windows(2).all(|pair| pair[0] < pair[1]))
            };
            let laid = (rows.len() != 2
                || !rows[1].starts_with(r#" controls">"#)
                || !ordered(
                    rows[0],
                    &[
                        r#"class="brand""#,
                        r#"class="menu stores""#,
                        r#"class="views""#,
                        r#"class="wording"#,
                    ],
                )
                || !ordered(
                    rows[1],
                    &[
                        r#"class="scrub""#,
                        r#"class="menu trustbox""#,
                        r#"class="held""#,
                        r#"class="search""#,
                    ],
                ))
            .then(|| {
                format!(
                    "{store}: the top of the page is not the name, the stores, the views, and the words on one row, and the position, the trust, the claims set aside and the goals, and the search on a second: {header}"
                )
            });
            placed
                .into_iter()
                .chain(reached)
                .chain(sized)
                .chain(laid)
                .collect::<Vec<String>>()
        })
        .collect();
    assert!(
        differ.is_empty(),
        "the top of a page is two rows of its parts, each part beside the next and none placed over another, the slider at least 160 points wide, and no view's sheet reaches it:\n{}",
        differ.join("\n")
    );
}

#[test]
fn each_view_of_each_example_store_shows_the_store_after_the_actions_that_its_address_names() {
    let made = scratch("praxis-wui-positions", &std::env::var_os("PATH").unwrap());
    examples(&made);
    let own = [
        ("constitution", "text"),
        ("drone", "design"),
        ("music", "timeline"),
        ("sudoku", "grid"),
        ("weather", "maps"),
    ];
    let stores: Vec<String> = std::fs::read_dir("../examples")
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect();
    let differ: Vec<String> = stores
        .iter()
        .flat_map(|store| {
            let total = placed_at(&stored(&made, store, "/")).map_or(0, |(_, total)| total);
            let views: Vec<&str> = own
                .iter()
                .filter(|(named, _)| named == store)
                .map(|(_, view)| *view)
                .chain(["list", "sources", "graph", "board", "breakdown", "levels"])
                .collect();
            [1, total / 2, total]
                .into_iter()
                .filter(|at| *at > 0)
                .collect::<BTreeSet<usize>>()
                .into_iter()
                .flat_map(|at| {
                    let written = itemized(&stored(&made, store, &format!("/?q=*&at={at}")));
                    let first = (at == 1 && written != BTreeSet::from([1])).then(|| {
                        format!(
                            "{store}: the list of every claim after the first action holds {written:?}, and the first action writes px-1 alone"
                        )
                    });
                    first
                        .into_iter()
                        .chain(
                            views
                                .iter()
                                .filter_map(|view| {
                                    let page =
                                        stored(&made, store, &format!("/?view={view}&at={at}"));
                                    let drawn = page
                                        .split_once(r#"<div class="drawing">"#)
                                        .and_then(|(_, rest)| rest.split_once(r#"class="inspector""#))
                                        .map_or("", |(drawn, _)| drawn);
                                    let beyond: BTreeSet<u32> =
                                        focused(drawn).difference(&written).copied().collect();
                                    let shown = match *view {
                                        "graph" => page.contains(&format!(" {at} of {total}</h3>")),
                                        _ => beyond.is_empty(),
                                    };
                                    (placed_at(&page) != Some((at, total))
                                        || !page.contains(&format!(r#"max="{total}" value="{at}""#))
                                        || !shown)
                                        .then(|| {
                                            format!(
                                                "{store}, the view {view} at at={at} of {total}: the position {:?}, and the claims drawn that the first {at} actions do not write {beyond:?}",
                                                placed_at(&page)
                                            )
                                        })
                                })
                                .collect::<Vec<String>>(),
                        )
                        .collect::<Vec<String>>()
                })
                .collect::<Vec<String>>()
        })
        .collect();
    assert!(
        differ.is_empty(),
        "each view of each example store, at an address with at=N, shows the store after N actions, with the slider and the text of the position at N:\n{}",
        differ.join("\n")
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
        first.contains(r#"href="/?named=trial&amp;store=two""#),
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
