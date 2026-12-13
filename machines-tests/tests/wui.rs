use std::ffi::OsString;
use std::path::PathBuf;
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
        "usage: praxis wui [--store DIR]... [--view NAME|FILE] [--key FILE] [--port PORT] \
         [--page TARGET] [--site DIR]",
        "With --site DIR",
        "a menu at the top of each page links to the same page of each other store",
        "the claims, the sources, the graph, the work, and the levels",
        "as ?view=NAME",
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
            format!("level 1 <b>{}</b> of 3 sets lack a claim", lines(1)),
            format!("level 2 <b>{}</b> of 3 sets lack a claim", lines(2)),
            format!("level 3 <b>{}</b> of 1 sets lack a claim", lines(3)),
        ],
        "each count is the number of lines that level --check prints for its level"
    );
    assert_eq!(
        counted(&after, 2),
        "level 2 <b>0</b> of 3 sets lack a claim"
    );
    assert_eq!(
        counted(&after, 3),
        "level 3 <b>1</b> of 1 sets lack a claim"
    );
    assert!(
        after.contains("libexec/praxis/level\" --store ") && after.contains(" 1 2 3</code>"),
        "the page gives the command for the levels chosen: {after}"
    );
    assert!(
        first.contains(r#"name="level" value="2" checked"#)
            && !first.contains(r#"name="level" value="1" checked"#),
        "with no level chosen, the page chooses level 2"
    );
    assert!(
        first.contains(r#"<nav aria-label="tabs" class="tabs">"#)
            && first.contains(r#"href="/levels?view=default""#),
        "the row of tabs leads to the levels"
    );
    assert_eq!(
        counted(&typed, 4),
        "level 4 <b>0</b> of 0 sets lack a claim",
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
            .contains("praxis wui: praxis-wui-site: "),
        "the command prints the count of pages of each store"
    );
    let site = made.home.join("site");
    let store = site.join("praxis-wui-site");
    let read =
        |file: PathBuf| std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file:?}: {e}"));
    let claims = read(store.join("index.html"));
    let claim = read(store.join("claim").join("px-1").join("index.html"));
    assert!(
        read(site.join("index.html")).contains(r#"href="praxis-wui-site/""#),
        "the first page links to the store"
    );
    assert!(
        claims.contains(r#"import(`${root}"#)
            && claims.contains(r#"("..", "wui""#)
            && claim.contains(r#"("../../..", "wui""#),
        "each page loads the islands from the site's folder, by a path from the page"
    );
    assert!(
        claims.contains("<b>praxis-wui-site</b>"),
        "a page names its store by the folder's name: {claims}"
    );
    [
        (&claims, store.clone()),
        (&claim, store.join("claim").join("px-1")),
    ]
    .iter()
    .for_each(|(page, store)| {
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
                assert!(
                    store.join(link).join("index.html").is_file(),
                    "the link {link} leads to a file"
                );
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
