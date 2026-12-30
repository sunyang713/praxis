use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::time::Duration;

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
    std::fs::create_dir_all(&home).unwrap();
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
        .env("PATH", &scratch.path)
        .output()
        .unwrap()
}

fn records(stream: &[u8]) -> Vec<(String, Vec<u8>)> {
    std::iter::successors(Some((String::new(), Vec::new(), stream)), |(_, _, rest)| {
        let line = rest.iter().position(|byte| *byte == b'\n')?;
        let (head, length) = std::str::from_utf8(&rest[..line]).ok()?.split_once(' ')?;
        let end = line + 1 + length.parse::<usize>().ok()?;
        Some((head.to_owned(), rest[line + 1..end].to_vec(), &rest[end..]))
    })
    .skip(1)
    .map(|(head, bytes, _)| (head, bytes))
    .collect()
}

#[test]
fn the_logic_kit_relates_each_smt_lib_statement_by_the_rules_of_its_page() {
    let made = scratch("praxis-logic-kit", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    assert!(ran(&made, "praxis", &["key", "me"]).status.success());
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
        let wrote = ran(&made, "praxis", &["claim", "--key", "me", "--", statement]);
        assert!(wrote.status.success(), "praxis claim: {wrote:?}");
    });
    let listed = |query: &str| {
        let address = format!("q={}", query.replace(' ', "%20").replace('"', "%22"));
        let printed = ran(&made, "praxis", &["wui", "--scene", &address]);
        assert!(printed.status.success(), "--scene {address}: {printed:?}");
        String::from_utf8(printed.stdout).unwrap()
    };
    [
        "(image declares \"px-2\")",
        "(image (converse uses) \"approvals\")",
        "(image approvals \"px-1\")",
        "(image reading *)",
        "(image declares \"px-3\")",
        "(image (converse uses) \"queue length\")",
        "(image f \"px-4\")",
        "(image (converse uses) \"f-1\")",
        "(image declares \"px-6\")",
        "(image uses \"px-6\")",
        "(image uses \"px-7\")",
        "(image declares \"px-8\")",
        "(image declares \"px-9\")",
        "(image uses \"px-9\")",
    ]
    .into_iter()
    .for_each(|query| {
        listed(query);
    });
}

#[test]
fn the_score_draws_a_week_of_garments_at_each_focus_and_position() {
    let made = scratch("praxis-wui-score", &std::env::var_os("PATH").unwrap());
    [
        vec!["init"],
        vec!["key", "me"],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; Day 1 of the week is Monday 15 March 2027.\n(declare-fun date (Int) Int)\n\
             (assert (= (date 1) 20270315))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; At 8:00 on Monday 15 March 2027 the temperature is 7 degrees Celsius.\n\
             (declare-fun temp (Int Int) Int)\n(assert (= (temp 1 8) 7))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; On Monday 15 March 2027, 2 mm of rain falls.\n(declare-fun rain (Int) Int)\n\
             (assert (= (rain 1) 2))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; The navy jumper is worn on the torso.\n(declare-sort Garment 0)\n\
             (declare-sort Layer 0)\n(declare-const navy-jumper Garment)\n\
             (declare-const torso Layer)\n(declare-fun layer (Garment) Layer)\n\
             (assert (= (layer navy-jumper) torso))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; The navy jumper has warmth 4.\n(declare-sort Garment 0)\n\
             (declare-const navy-jumper Garment)\n(declare-fun warmth (Garment) Int)\n\
             (assert (= (warmth navy-jumper) 4))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; The wearer does the laundry on the evening of day 1.\n\
             (declare-const laundry Int)\n(assert (= laundry 1))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; On Monday the wearer wants to wear the navy jumper.\n(declare-sort Garment 0)\n\
             (declare-const navy-jumper Garment)\n(declare-fun wants (Int) Garment)\n\
             (assert (= (wants 1) navy-jumper))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; On Monday 15 March 2027 the wearer wears the navy jumper on the torso.\n\
             (declare-sort Garment 0)\n(declare-const navy-jumper Garment)\n\
             (declare-fun top (Int) Garment)\n(assert (= (top 1) navy-jumper))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; Wishes worn: what the wearer wants to wear on day 1 is its top.\n\
             (declare-sort Garment 0)\n(declare-fun top (Int) Garment)\n\
             (declare-fun wants (Int) Garment)\n(assert (= (top 1) (wants 1)))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--premise",
            "px-7",
            "--premise",
            "px-9",
            "--conclusion",
            "px-8",
        ],
        vec!["claim", "--key", "me", "--premise", "px-2", "--premise", "px-7"],
    ]
    .iter()
    .for_each(|line| {
        let did = ran(&made, "praxis", line);
        assert!(did.status.success(), "praxis {line:?}: {did:?}");
    });
    [
        "view=score",
        "view=score&focus=px-8",
        "view=score&focus=px-10",
        "view=score&focus=px-11",
        "view=score&focus=px-9&at=4&order=log",
    ]
    .iter()
    .for_each(|address| {
        let drew = ran(&made, "../pages/examples-wui", &["--scene", address]);
        assert!(drew.status.success(), "examples-wui --scene {address}: {drew:?}");
    });
}

#[test]
fn the_argument_draws_the_proof_tree_of_a_goal_under_each_trust() {
    let made = scratch("praxis-wui-argument", &std::env::var_os("PATH").unwrap());
    std::fs::write(made.home.join("rules"), "#!/bin/sh\nexit 0\n").unwrap();
    std::fs::set_permissions(
        made.home.join("rules"),
        <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700),
    )
    .unwrap();
    [
        &["init"][..],
        &["view", "machine", "./rules"],
        &["view", "name", "./rules", "the rules of loading"],
        &["view", "assign", "./rules", "(image (converse premise) *)"],
        &["key", "surveyor"],
        &["key", "checker"],
        &["key", "clerk"],
        &["claim", "--key", "clerk", "The lorry may cross the bridge."],
        &["claim", "--key", "surveyor", "The bridge bears forty tonnes."],
        &["claim", "--key", "surveyor", "The lorry weighs thirty tonnes."],
        &[
            "claim",
            "--key",
            "checker",
            "--premise",
            "px-2",
            "--premise",
            "px-3",
            "--conclusion",
            "px-1",
        ],
        &["work", "px-4"],
        &["claim", "--key", "clerk", "The bridge is closed for repair."],
        &["claim", "--key", "clerk", "--premise", "px-1", "--premise", "px-5"],
        &["view", "name", "surveyor", "the surveyor"],
        &["view", "name", "checker", "the load checker"],
        &["view", "name", "clerk", "the council clerk"],
    ]
    .iter()
    .for_each(|line| {
        let did = ran(&made, "praxis", line);
        assert!(did.status.success(), "praxis {line:?}: {did:?}");
    });
    let scenes = [
        &["view", "goal", "px-1"][..],
        &["view", "trust", "surveyor", "checker"],
        &["view", "trust", "clerk"],
    ]
    .map(|change| {
        let changed = ran(&made, "praxis", change);
        let drawn = ran(&made, "praxis", &["wui", "--scene", "view=argument"]);
        assert!(
            changed.status.success() && drawn.status.success(),
            "praxis {change:?}: {changed:?} {drawn:?}"
        );
        drawn.stdout
    });
    let counts = |scene: &[u8]| -> Vec<usize> {
        [
            "title praxis-wui-argument · argument",
            "div.notes key=notes",
            "button.statement.goal.open key=px-1",
            "button.statement.goal.accepted",
            "button.statement.goal.contradiction.accepted key=px-1",
            "span.state text=\"not accepted\"",
            "span.state text=\"accepted\"",
            "span.state text=\"in a contradiction\"",
            "div.figure.step.open key=px-4",
            "div.figure.step.accepted.upheld key=px-4",
            "div.figure.not.open key=px-6",
            "div.figure.not.accepted.upheld key=px-6",
            "text=\"□ the surveyor\"",
            "text=\"■ the surveyor\"",
            "text=\"□ the load checker\"",
            "text=\"■ the load checker\"",
            "text=\"□ the council clerk\"",
            "text=\"■ the council clerk\"",
            "button.voice.says.heard key=",
            "to=?view=argument&add=key:",
            "to=?view=argument&drop=key:",
            "span.absurd text=\"⊥ These cannot all be true.\"",
            "button.statement.premise.",
            "span.machine text=\"machine\"",
            "button.switch.key.machine key=",
            "the rules of loading, a machine,",
            "button.pointer.",
            "button.pointer.contradiction.accepted key=px-1",
            "span.letter text=\"a\"",
        ]
        .iter()
        .map(|part| {
            let sought = Vec::from(*part);
            scene
                .windows(sought.len())
                .filter(|window| *window == sought.as_slice())
                .count()
        })
        .collect()
    };
    scenes
        .iter()
        .zip([
            (
                "with no key trusted, the page has no column of notes, the goal is drawn once \
                 with the letter a and the NOT points to it by that letter, the goal, the step \
                 and the NOT are not accepted, each name has □, each of the four switches of \
                 the shell and of the seven names of the page adds its key's trust, and the \
                 machine is marked as one beside the step's bar, on its switch and in the \
                 description of each",
                vec![
                    1, 0, 1, 0, 0, 4, 0, 0, 1, 0, 1, 0, 2, 0, 1, 0, 3, 0, 0, 11, 0, 1, 3, 1, 1,
                    2, 1, 0, 2,
                ],
            ),
            (
                "with the premises' key and the step's key trusted, the goal is accepted by \
                 the step, whose bar holds, the NOT is not accepted, and two switches of the \
                 shell and three names of the page have ■ and remove their keys' trust",
                vec![
                    1, 0, 0, 1, 0, 1, 3, 0, 0, 1, 1, 0, 0, 2, 0, 1, 3, 0, 3, 6, 5, 1, 3, 1, 1,
                    2, 1, 0, 2,
                ],
            ),
            (
                "with every key trusted, the NOT holds, and the goal and the statement that \
                 it cannot be true with are in a contradiction, as is the NOT's pointer to the \
                 goal; the machine's key is not trusted",
                vec![
                    1, 0, 0, 0, 1, 0, 2, 2, 0, 1, 0, 1, 0, 2, 0, 1, 0, 3, 6, 2, 9, 1, 3, 1, 1,
                    2, 1, 1, 2,
                ],
            ),
        ])
        .for_each(|(scene, (said, counted))| {
            assert_eq!(
                counts(scene),
                counted,
                "{said}:\n{}",
                String::from_utf8_lossy(scene)
            );
        });
}

#[test]
fn the_deduction_draws_each_cell_that_a_statement_of_the_store_names() {
    let made = scratch("praxis-wui-deduction", &std::env::var_os("PATH").unwrap());
    [
        vec!["init"],
        vec!["key", "player"],
        vec!["key", "printed"],
        vec![
            "claim",
            "--key",
            "player",
            "The cell at row 1, column 1 of the puzzle holds 8.",
        ],
        vec![
            "claim",
            "--key",
            "player",
            "The cell at row 1, column 2 of the puzzle holds 3.",
        ],
        vec![
            "claim",
            "--key",
            "player",
            "The cell at row 2, column 2 of the puzzle holds 5.",
        ],
        vec![
            "claim",
            "--key",
            "player",
            "The cells of the puzzle hold a solution of it.",
        ],
        vec!["sign", "--key", "printed", "px-1", "0"],
        vec!["sign", "--key", "printed", "px-3", "0"],
        vec!["view", "trust", "printed"],
        vec!["view", "goal", "px-4"],
    ]
    .iter()
    .for_each(|line| {
        let done = ran(&made, "praxis", line);
        assert!(done.status.success(), "praxis {line:?}: {done:?}");
    });
    let counts = [
        ("praxis", vec!["wui", "--scene", ""]),
        ("../pages/examples-wui", vec!["--scene", ""]),
    ]
    .map(|(program, line)| {
        let done = ran(&made, program, &line);
        assert!(done.status.success(), "{program} {line:?}: {done:?}");
        std::fs::write(made.home.join("scene"), &done.stdout).unwrap();
        [
            "title praxis-wui-deduction · argument",
            "title praxis-wui-deduction · deduction",
            "div.cell",
            "button.digit.accepted key=px-1 text=\"8\"",
            "button.digit.open key=px-2 text=\"3\"",
            "button.digit.accepted key=px-3 text=\"5\"",
            "title=\"The cell at row 2, column 1: no digit of it is in the log at this position",
            "key=px-4 title=\"The goal: The cells of the puzzle hold a solution of it.",
        ]
        .map(|part| {
            String::from_utf8(
                ran(&made, "/usr/bin/grep", &["-c", "-F", "-e", part, "scene"]).stdout,
            )
            .unwrap()
        })
    });
    assert_eq!(
        counts,
        [
            ["1\n", "0\n", "0\n", "0\n", "0\n", "0\n", "0\n", "0\n"],
            ["0\n", "1\n", "4\n", "1\n", "1\n", "1\n", "1\n", "1\n"],
        ],
        "the count of the scene's lines with each part: the program praxis opens the store on \
         the argument and draws no cell, and the examples' application, the program \
         examples-wui, opens it on the deduction, whose board has two rows and two columns, \
         the two cells that a trusted key signed as accepted digits, the third as a digit not \
         yet accepted, the fourth cell empty, and the goal of the view as the frame"
    );
    let site = [
        ("../pages/examples-wui", vec!["--site", "site"]),
        (
            "/usr/bin/grep",
            vec!["-q", "-F", "-e", ".puzzle .goal.open {", "site/index.html"],
        ),
        (
            "/usr/bin/grep",
            vec![
                "-q",
                "-F",
                "-e",
                "import init, {  } from \"./praxis_islands.js\";",
                "site/index.html",
            ],
        ),
        (
            "/usr/bin/cmp",
            vec!["site/praxis_islands.js", "../../pages/examples-pages.js"],
        ),
        (
            "/usr/bin/cmp",
            vec![
                "site/praxis_islands_bg.wasm",
                "../../pages/examples-pages_bg.wasm",
            ],
        ),
    ]
    .map(|(program, line)| ran(&made, program, &line).status.success());
    assert_eq!(
        site,
        [true; 5],
        "the examples' application writes a site: its page has the sheet of the deduction and \
         imports no function of the module, which starts itself, and the module and its loader \
         are the files that the build bound from the examples' pages"
    );
}

fn counted(
    lines: &[&[&str]],
    parts: &[&str],
    run: impl Fn(&str, &[&str]) -> (i32, Vec<u8>, Vec<u8>),
    home: impl Fn() -> PathBuf,
    write: impl Fn(PathBuf, &[u8]),
) -> Vec<String> {
    lines.iter().for_each(|line| {
        let (code, _, said) = run("praxis", line);
        assert_eq!(code, 0, "praxis {line:?}: {}", String::from_utf8_lossy(&said));
    });
    let (code, scene, said) = run("../pages/examples-wui", &["--scene", ""]);
    assert_eq!(code, 0, "examples-wui --scene: {}", String::from_utf8_lossy(&said));
    write(home().join("scene"), &scene);
    parts
        .iter()
        .map(|part| {
            String::from_utf8(run("/usr/bin/grep", &["-c", "-F", "-e", part, "scene"]).1).unwrap()
        })
        .collect()
}

#[test]
fn the_terrain_draws_each_statement_by_the_schools_that_hold_it() {
    let made = scratch("praxis-wui-terrain", &std::env::var_os("PATH").unwrap());
    assert_eq!(
        counted(
            &[
                &["init"][..],
                &["key", "student"],
                &["key", "incompatibilist"],
                &["key", "compatibilist"],
                &["key", "solver"],
                &[
                    "claim",
                    "--key",
                    "student",
                    "--",
                    "; Determinism is true: every actual act is determined.\n\
                     (declare-sort Case 0)\n(declare-fun actual (Case) Bool)\n\
                     (declare-fun determined (Case) Bool)\n\
                     (assert (forall ((c Case)) (=> (actual c) (determined c))))",
                ],
                &[
                    "claim",
                    "--key",
                    "student",
                    "--",
                    "; Someone has free will: some actual act is done freely.\n\
                     (declare-sort Case 0)\n(declare-fun actual (Case) Bool)\n\
                     (declare-fun free (Case) Bool)\n\
                     (assert (exists ((c Case)) (and (actual c) (free c))))",
                ],
                &[
                    "claim",
                    "--key",
                    "student",
                    "--",
                    "; Free will is incompatible with determinism: no determined act is done \
                     freely.\n(declare-sort Case 0)\n(declare-fun determined (Case) Bool)\n\
                     (declare-fun free (Case) Bool)\n\
                     (assert (forall ((c Case)) (=> (determined c) (not (free c)))))",
                ],
                &[
                    "claim",
                    "--key",
                    "student",
                    "--",
                    "; Free will is compatible with determinism: some determined act is done \
                     freely.\n(declare-sort Case 0)\n(declare-fun determined (Case) Bool)\n\
                     (declare-fun free (Case) Bool)\n\
                     (assert (exists ((c Case)) (and (determined c) (free c))))",
                ],
                &["claim", "--key", "student", "--premise", "px-3", "--premise", "px-4"],
                &["sign", "--key", "incompatibilist", "px-1", "0"],
                &["sign", "--key", "incompatibilist", "px-3", "0"],
                &["sign", "--key", "compatibilist", "px-4", "0"],
                &["sign", "--key", "solver", "px-5", "0"],
                &["view", "trust", "incompatibilist", "compatibilist", "solver"],
                &["view", "name", "incompatibilist", "the incompatibilist school"],
                &["view", "name", "compatibilist", "the compatibilist school"],
                &["view", "name", "student", "the student"],
            ],
            &[
                "title praxis-wui-terrain · terrain",
                "button.school.",
                "line.spoke ",
                "button.school.middle key=",
                "button.school.east.on key=",
                "button.school.west.on key=",
                "text=\"the student\" title=\"The student: it holds 4 statements and denies 0 \
                 statements",
                "text=\"the incompatibilist school\" title=\"The incompatibilist school: it holds \
                 2 statements and denies 0 statements",
                "text=\"the compatibilist school\" title=\"The compatibilist school: it holds 1 \
                 statement and denies 0 statements",
                "line.spoke.on ",
                "line.notch.on ",
                "button.mark.accepted key=px-1",
                "button.mark.open key=px-2",
                "button.mark.contradiction.accepted key=px-3",
                "button.mark.contradiction.accepted key=px-4",
                "svg.fault.live.near key=px-5",
            ],
            |program, line| {
                let did = ran(&made, program, line);
                (did.status.code().unwrap(), did.stdout, did.stderr)
            },
            || made.home.clone(),
            |file, bytes| std::fs::write(file, bytes).unwrap(),
        ),
        [
            "1\n", "3\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "2\n", "3\n", "1\n",
            "1\n", "1\n", "1\n", "1\n"
        ],
        "the count of the scene's lines with each part: the examples' application opens the \
         store on the terrain, whose map has three schools: the key that wrote the four \
         statements, which the view does not trust and whose spoke is the one that is not \
         dark, and the two keys that sign statements, each trusted and named, with a dark \
         spoke to each and a dark tick on each of the three statements that its ground holds; \
         the statement that one trusted school holds is an accepted mark, the \
         statement that no school holds is a mark not accepted, the two statements that the \
         schools hold against each other are marks in a contradiction, and the NOT of the two \
         is a live fault line"
    );
}

#[test]
fn the_elimination_draws_each_item_of_evidence_and_the_hypothesis_that_it_refutes() {
    let made = scratch("praxis-wui-elimination", &std::env::var_os("PATH").unwrap());
    assert_eq!(
        counted(
            &[
                &["init"][..],
                &["key", "investigator"],
                &["key", "recorder"],
                &["key", "solver"],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; A bird strike stopped the left engine.\n(declare-fun cause (Int) Bool)\n\
                     (assert (= (cause 1) true))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; No bird strike stopped the left engine.\n(declare-fun cause (Int) Bool)\n\
                     (assert (= (cause 1) false))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; A bird strike entails that the crew heard a bang as the power went.\n\
                     (declare-fun entails (Int Int) Bool)\n(declare-fun observed (String) Int)\n\
                     (assert (= (entails 1 1) (>= (observed \"bangs heard by the crew\") 1)))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; The crew heard no bang as the power went.\n\
                     (declare-fun observed (String) Int)\n\
                     (assert (= (observed \"bangs heard by the crew\") 0))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; Two fan blades have impact damage.\n(declare-fun observed (String) Int)\n\
                     (assert (= (observed \"fan blades with impact damage\") 2))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; The left tank's fuel holds 40 ppm of water.\n\
                     (declare-fun observed (String) Int)\n\
                     (assert (= (observed \"water in the left tank's fuel, ppm\") 40))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--",
                    "; The left tank's fuel holds 300 ppm of water.\n\
                     (declare-fun observed (String) Int)\n\
                     (assert (= (observed \"water in the left tank's fuel, ppm\") 300))",
                ],
                &[
                    "claim",
                    "--key",
                    "investigator",
                    "--premise",
                    "px-3",
                    "--premise",
                    "px-4",
                    "--conclusion",
                    "px-2",
                ],
                &["claim", "--key", "investigator", "--premise", "px-6", "--premise", "px-7"],
                &["sign", "--key", "recorder", "px-4", "0"],
                &["sign", "--key", "recorder", "px-6", "0"],
                &["sign", "--key", "recorder", "px-7", "0"],
                &["sign", "--key", "solver", "px-3", "0"],
                &["sign", "--key", "solver", "px-8", "0"],
                &["sign", "--key", "solver", "px-9", "0"],
                &["view", "trust", "recorder", "solver"],
            ],
            &[
                "title praxis-wui-elimination · elimination",
                "button.evidence.accepted key=px-4",
                "button.evidence.open key=px-5",
                "button.evidence.contradiction.accepted.premise.lit key=px-6",
                "button.evidence.contradiction.accepted.premise.lit key=px-7",
                "line.arc.contradiction.lit ",
                "line.blade.live key=px-8",
                "div.body.fallen key=body-1",
                "button.core.accepted.derived key=px-2",
                "button.facet.accepted.cut key=px-3",
                "button.name.open key=px-1 text=\"A bird strike stopped the left engine.\"",
                "line.side.cut ",
                "line.slash ",
                "span.hub key=hub text=\"none stands\"",
            ],
            |program, line| {
                let did = ran(&made, program, line);
                (did.status.code().unwrap(), did.stdout, did.stderr)
            },
            || made.home.clone(),
            |file, bytes| std::fs::write(file, bytes).unwrap(),
        ),
        [
            "1\n", "1\n", "1\n", "1\n", "1\n", "20\n", "1\n", "1\n", "1\n", "1\n", "1\n",
            "2\n", "1\n", "1\n"
        ],
        "the count of the scene's lines with each part: the examples' application opens the \
         store on the elimination, whose rim has the item that a trusted source confirmed as \
         accepted evidence, the item that no source confirmed as evidence not accepted, and the \
         two items that cannot both be true as evidence in a contradiction, joined by an arc \
         of eighteen pieces and two ends; the accepted item's line cuts the one side of the one \
         hypothesis, which is drawn broken in two with a slash, and the hypothesis's body has \
         fallen with its denial derived, and the hub says that none stands"
    );
}

#[test]
fn the_airframe_draws_the_drone_from_the_parts_that_the_store_states() {
    let made = scratch("praxis-wui-airframe", &std::env::var_os("PATH").unwrap());
    assert_eq!(
        counted(
            &[
                &["init"][..],
                &["key", "builder"],
                &["key", "datasheets"],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The drone's frame is the 5-inch frame.\n(declare-sort Part 0)\n\
                     (declare-const |the 5-inch frame| Part)\n(declare-const frame Part)\n\
                     (assert (= frame |the 5-inch frame|))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The 5-inch frame has 4 arms.\n(declare-sort Part 0)\n\
                     (declare-const |the 5-inch frame| Part)\n(declare-fun arms (Part) Real)\n\
                     (assert (= (arms |the 5-inch frame|) 4))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; Each arm of the 5-inch frame holds its motor 110 mm from the frame's \
                     centre.\n(declare-sort Part 0)\n(declare-const |the 5-inch frame| Part)\n\
                     (declare-fun arm-length (Part) Real)\n\
                     (assert (= (arm-length |the 5-inch frame|) 110))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The drone's propellers are the 5-inch propeller.\n(declare-sort Part 0)\n\
                     (declare-const |the 5-inch propeller| Part)\n\
                     (declare-const propellers Part)\n\
                     (assert (= propellers |the 5-inch propeller|))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The 5-inch propeller is 5 inches across.\n(declare-sort Part 0)\n\
                     (declare-const |the 5-inch propeller| Part)\n\
                     (declare-fun diameter (Part) Real)\n\
                     (assert (= (diameter |the 5-inch propeller|) 5))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The drone's full thrust is 1800 g.\n(declare-const full-thrust Real)\n\
                     (assert (= full-thrust 1800))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The drone's all-up mass is 480 g.\n(declare-const all-up-mass Real)\n\
                     (assert (= all-up-mass 480))",
                ],
                &[
                    "claim",
                    "--key",
                    "builder",
                    "--",
                    "; The drone's all-up mass is 520 g.\n(declare-const all-up-mass Real)\n\
                     (assert (= all-up-mass 520))",
                ],
                &["claim", "--key", "builder", "--premise", "px-7", "--premise", "px-8"],
                &["sign", "--key", "datasheets", "px-1", "0"],
                &["sign", "--key", "datasheets", "px-6", "0"],
                &["sign", "--key", "datasheets", "px-7", "0"],
                &["sign", "--key", "datasheets", "px-8", "0"],
                &["sign", "--key", "datasheets", "px-9", "0"],
                &["view", "trust", "datasheets"],
            ],
            &[
                "title praxis-wui-airframe · airframe",
                "svg.frame.part.accepted key=px-1",
                "button.chip.part.accepted key=px-1 text=\"frame\"",
                "line.arm ",
                "button.rotor.part.open key=px-4",
                "button.figure.part.accepted key=px-6",
                "button.value.part.accepted key=px-6 text=\"▮ 1800\"",
                "button.limit.part.contradiction.accepted.premise key=px-7",
                "button.limit.part.contradiction.accepted.premise key=px-8",
                "button.value.part.contradiction.accepted.premise key=px-7 text=\"— 480\"",
                "button.value.part.contradiction.accepted.premise key=px-8 text=\"— 520\"",
                "svg.fault.part.accepted.subject.now.live key=px-9",
                "line.crack ",
            ],
            |program, line| {
                let did = ran(&made, program, line);
                (did.status.code().unwrap(), did.stdout, did.stderr)
            },
            || made.home.clone(),
            |file, bytes| std::fs::write(file, bytes).unwrap(),
        ),
        [
            "1\n", "1\n", "1\n", "4\n", "4\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n",
            "1\n"
        ],
        "the count of the scene's lines with each part: the examples' application opens the \
         store on the airframe, which draws the accepted frame with its chip and its four arms, \
         the propellers that no trusted key signed as a rotor not accepted at each of the four \
         arms, the accepted full thrust as a bar of the lift column with its value, the two \
         all-up masses that cannot both be true as limits and values in a contradiction, and \
         the NOT of the two as a live fault of one line"
    );
}

#[test]
fn the_dispatch_draws_each_report_at_the_place_that_the_store_states() {
    let made = scratch("praxis-wui-dispatch", &std::env::var_os("PATH").unwrap());
    assert_eq!(
        counted(
            &[
                &["init"][..],
                &["key", "planner"],
                &["key", "telemetry"],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The depot is 17 km east of the map's south-west corner.\n\
                     (declare-sort Place 0)\n(declare-const depot Place)\n\
                     (declare-fun east (Place) Int)\n(assert (= (east depot) 17))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The depot is 11 km north of the map's south-west corner.\n\
                     (declare-sort Place 0)\n(declare-const depot Place)\n\
                     (declare-fun north (Place) Int)\n(assert (= (north depot) 11))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; At 06:00, the van Kestrel is at the depot.\n(declare-sort Vehicle 0)\n\
                     (declare-sort Place 0)\n(declare-const kestrel Vehicle)\n\
                     (declare-const depot Place)\n(declare-fun at (Vehicle Int) Place)\n\
                     (assert (= (at kestrel 360) depot))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; At 06:00, the van Kestrel has 32 km of range left.\n\
                     (declare-sort Vehicle 0)\n(declare-const kestrel Vehicle)\n\
                     (declare-fun range (Vehicle Int) Int)\n\
                     (assert (= (range kestrel 360) 32))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; At 06:00, the van Kestrel has 30 km of range left.\n\
                     (declare-sort Vehicle 0)\n(declare-const kestrel Vehicle)\n\
                     (declare-fun range (Vehicle Int) Int)\n\
                     (assert (= (range kestrel 360) 30))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; At 06:00, the van Heron is at the depot.\n(declare-sort Vehicle 0)\n\
                     (declare-sort Place 0)\n(declare-const heron Vehicle)\n\
                     (declare-const depot Place)\n(declare-fun at (Vehicle Int) Place)\n\
                     (assert (= (at heron 360) depot))",
                ],
                &["claim", "--key", "planner", "--premise", "px-4", "--premise", "px-5"],
                &["sign", "--key", "telemetry", "px-1", "0"],
                &["sign", "--key", "telemetry", "px-2", "0"],
                &["sign", "--key", "telemetry", "px-3", "0"],
                &["sign", "--key", "telemetry", "px-4", "0"],
                &["sign", "--key", "telemetry", "px-5", "0"],
                &["sign", "--key", "telemetry", "px-7", "0"],
                &["view", "trust", "telemetry"],
            ],
            &[
                "title praxis-wui-dispatch · dispatch",
                "button.stroke.east.accepted key=px-1",
                "button.stroke.north.accepted key=px-2",
                "button.glyph.accepted key=px-3",
                "button.glyph.open key=px-6",
                "button.token.contradiction.accepted.premise key=px-4 text=\"32 km\"",
                "button.token.contradiction.accepted.premise key=px-5 text=\"30 km\"",
                "span.reach.contradiction.accepted.premise key=px-",
                "button.conflict.contradiction.accepted.subject.now key=px-7",
            ],
            |program, line| {
                let did = ran(&made, program, line);
                (did.status.code().unwrap(), did.stdout, did.stderr)
            },
            || made.home.clone(),
            |file, bytes| std::fs::write(file, bytes).unwrap(),
        ),
        ["1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "2\n", "1\n"],
        "the count of the scene's lines with each part: the examples' application opens the \
         store on the dispatch, whose map has the depot as a cross of its two accepted \
         coordinates, the report that a trusted key signed as an accepted disc, the report \
         that no trusted key signed as a disc not accepted, the two ranges of one van at one \
         time as tokens and rings in a contradiction, and the NOT of the two as a conflict"
    );
}

#[test]
fn the_approach_draws_each_claim_that_the_goal_needs_at_its_state() {
    let made = scratch("praxis-wui-approach", &std::env::var_os("PATH").unwrap());
    assert_eq!(
        counted(
            &[
                &["init"][..],
                &["key", "planner"],
                &["key", "ana"],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The team blog is live with its first post.\n\
                     (declare-fun done (String) Bool)\n\
                     (assert (= (done \"blog launch\") true))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The blog's domain points at the web host.\n\
                     (declare-fun done (String) Bool)\n(assert (= (done \"domain\") true))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The blog uses the default theme of its site generator.\n\
                     (declare-fun done (String) Bool)\n\
                     (assert (= (done \"default theme\") true))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The blog's first post is published.\n(declare-fun done (String) Bool)\n\
                     (assert (= (done \"first post\") true))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--",
                    "; The blog's first post is not published.\n\
                     (declare-fun done (String) Bool)\n\
                     (assert (= (done \"first post\") false))",
                ],
                &[
                    "claim",
                    "--key",
                    "planner",
                    "--premise",
                    "px-2",
                    "--premise",
                    "px-3",
                    "--premise",
                    "px-4",
                    "--conclusion",
                    "px-1",
                ],
                &["claim", "--key", "planner", "--premise", "px-4", "--premise", "px-5"],
                &["sign", "--key", "ana", "px-2", "0"],
                &["sign", "--key", "ana", "px-4", "0"],
                &["sign", "--key", "ana", "px-5", "0"],
                &["sign", "--key", "ana", "px-6", "0"],
                &["sign", "--key", "ana", "px-7", "0"],
                &["view", "trust", "ana"],
                &["view", "goal", "px-1"],
            ],
            &[
                "title praxis-wui-approach · approach",
                "button.goal.open key=px-1 text=\"blog launch\"",
                "button.item.flight.landed.accepted key=px-2",
                "button.item.flight.ready.open key=px-3",
                "button.item.dot.blocked.open key=px-1",
                "button.item.flight.conflict.contradiction.accepted key=px-4",
                "button.item.flight.conflict.contradiction.accepted key=px-5",
                "button.item.flight.conflict.accepted key=px-7",
            ],
            |program, line| {
                let did = ran(&made, program, line);
                (did.status.code().unwrap(), did.stdout, did.stderr)
            },
            || made.home.clone(),
            |file, bytes| std::fs::write(file, bytes).unwrap(),
        ),
        ["1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n", "1\n"],
        "the count of the scene's lines with each part: the examples' application opens the \
         store on the approach, whose one band is the goal, not accepted; the claim that a \
         trusted key signed has landed, the claim that nothing waits on is ready, the goal \
         waits as a blocked dot, and the two claims that cannot both be true are in a \
         contradiction at the top with the NOT of the two"
    );
}

#[test]
fn an_action_appended_to_a_served_store_reaches_the_stream() {
    let made = scratch("praxis-wui-live", &std::env::var_os("PATH").unwrap());
    assert!(ran(&made, "praxis", &["init"]).status.success());
    assert!(
        ran(&made, "praxis", &["key", "me"]).status.success()
            && ran(
                &made,
                "praxis",
                &["claim", "--key", "me", "Deploys run only on weekdays"]
            )
            .status
            .success()
    );
    let me: String = std::fs::read(made.home.join(".praxis/keys/me"))
        .unwrap()
        .into_iter()
        .skip(32)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    std::fs::create_dir_all(made.home.join(".praxis/views")).unwrap();
    std::fs::write(made.home.join(".praxis/views/trial"), "").unwrap();
    assert!(
        ran(
            &made,
            "praxis",
            &["view", "trust", "--view", "trial", &me]
        )
        .status
        .success()
    );
    let get = |target: &str| -> (Child, UnixStream) {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        let served = Command::new(made.release.join("praxis"))
            .args(["wui", "--store", ".", "--view", "trial"])
            .current_dir(&made.home)
            .env("PATH", &made.path)
            .stdin(Stdio::from(OwnedFd::from(theirs)))
            .spawn()
            .unwrap();
        ours.set_read_timeout(Some(Duration::from_secs(60)))
            .unwrap();
        write!(ours, "GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        (served, ours)
    };
    let body = |target: &str| -> Vec<u8> {
        let mut bytes = Vec::new();
        let (mut answered, mut stream) = get(target);
        stream.read_to_end(&mut bytes).unwrap();
        answered.wait().unwrap();
        let end = bytes
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .unwrap();
        assert!(
            bytes.starts_with(b"HTTP/1.1 200 OK"),
            "{target}: {}",
            String::from_utf8_lossy(&bytes)
        );
        bytes[end + 4..].to_vec()
    };
    let stores = String::from_utf8(body("/stores")).unwrap();
    let before = body("/praxis-wui-live.log");
    let view = String::from_utf8(body("/praxis-wui-live.view")).unwrap();
    let page = String::from_utf8(body("/")).unwrap();
    let module = body("/praxis_islands_bg.wasm");
    let (mut served, listening) = get(&format!(
        "/events?store=praxis-wui-live&after={}",
        before.len()
    ));
    let events = BufReader::new(listening);
    assert!(
        ran(
            &made,
            "praxis",
            &["claim", "--key", "me", "Each deploy has two approvals"]
        )
        .status
        .success()
    );
    let data = events
        .lines()
        .map(Result::unwrap)
        .find(|line| line.starts_with("data: "))
        .unwrap();
    let after = body("/praxis-wui-live.log");
    served.kill().unwrap();
    served.wait().unwrap();
    let (offset, hex) = data
        .strip_prefix("data: ")
        .unwrap()
        .split_once(' ')
        .unwrap();
    let more: Vec<u8> = (0..hex.len() / 2)
        .map(|at| u8::from_str_radix(&hex[2 * at..2 * at + 2], 16).unwrap())
        .collect();
    assert_eq!(stores, "praxis-wui-live\n", "the served list names the store");
    assert!(
        view.starts_with("trust ") && page.contains("./praxis_islands.js"),
        "the command serves the view's file and the application's page"
    );
    assert!(
        module.starts_with(b"\0asm"),
        "the command serves the application's module"
    );
    assert_eq!(
        offset,
        before.len().to_string(),
        "an event names the place in the log's stream at which its bytes begin"
    );
    assert_eq!(
        [before.as_slice(), more.as_slice()].concat(),
        after,
        "the bytes of the event are those that the log gained"
    );
    assert_eq!(
        records(&more).iter().map(|(head, _)| head.as_str()).collect::<Vec<_>>(),
        ["claim", "action"]
    );
}
