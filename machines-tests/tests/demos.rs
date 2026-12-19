use std::collections::BTreeSet;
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
