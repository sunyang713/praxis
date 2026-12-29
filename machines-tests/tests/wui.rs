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
        vec!["wui", "--scene", "view=score"],
        vec!["wui", "--scene", "view=score&focus=px-8"],
        vec!["wui", "--scene", "view=score&focus=px-10"],
        vec!["wui", "--scene", "view=score&focus=px-11"],
        vec!["wui", "--scene", "view=score&focus=px-9&at=4&order=log"],
    ]
    .iter()
    .for_each(|line| {
        let did = ran(&made, "praxis", line);
        assert!(did.status.success(), "praxis {line:?}: {did:?}");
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
fn the_doors_open_by_the_keys_whose_word_the_view_takes() {
    let made = scratch("praxis-wui-doors", &std::env::var_os("PATH").unwrap());
    let did = |line: &[&str]| -> String {
        let done = ran(&made, "praxis", line);
        assert!(done.status.success(), "praxis {line:?}: {done:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    let printed: Vec<String> = [
        vec!["init"],
        vec!["key", "left-guard"],
        vec!["key", "right-guard"],
        vec!["key", "traveller"],
        vec!["key", "hearing"],
        vec!["view", "name", "left-guard", "the left guard"],
        vec!["view", "name", "right-guard", "the right guard"],
        vec!["view", "name", "traveller", "the traveller"],
        vec!["view", "name", "hearing", "the transcript of the hearing"],
        vec!["claim", "--key", "traveller", "Exactly one door is safe."],
        vec!["claim", "--key", "left-guard", "The left door is safe."],
        vec!["claim", "--key", "right-guard", "The right door is safe."],
        vec![
            "claim",
            "--key",
            "traveller",
            "Asked which door the other guard would call safe, the left guard answers: the left \
             door.",
        ],
        vec![
            "claim",
            "--key",
            "traveller",
            "Asked which door the other guard would call safe, the right guard answers: the \
             left door.",
        ],
        vec![
            "claim",
            "--key",
            "traveller",
            "A guard asked which door the other guard would call safe always names the unsafe \
             door.",
        ],
        vec![
            "claim",
            "--key",
            "traveller",
            "--premise",
            "px-1",
            "--premise",
            "px-2",
            "--premise",
            "px-3",
        ],
        vec![
            "claim",
            "--key",
            "traveller",
            "--premise",
            "px-1",
            "--premise",
            "px-6",
            "--premise",
            "px-4",
            "--conclusion",
            "px-3",
        ],
        vec![
            "claim",
            "--key",
            "traveller",
            "--premise",
            "px-1",
            "--premise",
            "px-6",
            "--premise",
            "px-5",
            "--conclusion",
            "px-3",
        ],
        vec!["sign", "--key", "hearing", "px-4", "0"],
        vec!["sign", "--key", "hearing", "px-5", "0"],
        vec!["view", "goal", "px-3"],
    ]
    .iter()
    .map(|line| did(line.as_slice()))
    .collect();
    std::fs::write(
        made.home.join("render"),
        format!(
            "doors\nexactly-one {}left-door {}right-door {}left-answer {}right-answer {}rule {}",
            printed[9], printed[10], printed[11], printed[12], printed[13], printed[14]
        ),
    )
    .unwrap();
    let counts = [
        vec![vec!["wui", "--scene", ""]],
        vec![
            vec!["view", "trust", "left-guard", "right-guard", "traveller"],
            vec!["wui", "--scene", ""],
        ],
        vec![
            vec!["view", "trust", "--remove", "left-guard", "right-guard"],
            vec!["view", "trust", "hearing"],
            vec!["wui", "--scene", ""],
        ],
    ]
    .map(|lines| {
        std::fs::write(
            made.home.join("scene"),
            lines
                .iter()
                .map(|line| did(line.as_slice()))
                .collect::<String>(),
        )
        .unwrap();
        [
            "title praxis-wui-doors · doors",
            "button.portal.shut key=px-2",
            "button.portal.shut key=px-3",
            "button.portal.swung key=px-3",
            "button.portal.swung.barred key=px-2",
            "button.portal.swung.barred key=px-3",
            "button.uttered.believed.barred key=px-1",
            "button.impossible.met key=px-7",
            "line.thread.taut",
            "button.crossbar.taut key=px-",
            "□ the left guard",
            "■ the traveller",
            "■ the transcript of the hearing",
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
            [
                "1\n", "1\n", "1\n", "0\n", "0\n", "0\n", "0\n", "0\n", "0\n", "0\n", "1\n",
                "0\n", "0\n"
            ],
            [
                "1\n", "0\n", "0\n", "0\n", "1\n", "1\n", "1\n", "1\n", "8\n", "2\n", "0\n",
                "4\n", "0\n"
            ],
            [
                "1\n", "1\n", "0\n", "1\n", "0\n", "0\n", "0\n", "0\n", "8\n", "2\n", "1\n",
                "4\n", "2\n"
            ],
        ],
        "the count of the scene's lines with each part: with no key trusted, the store opens \
         on the page that its render file names and both doors are shut; with both guards and \
         the traveller trusted, both doors are open and in a contradiction; with the \
         transcript's key and the traveller trusted, the right door is open by the two steps \
         and the left door is shut"
    );
}

#[test]
fn the_deduction_draws_each_cell_that_the_render_file_names() {
    let made = scratch("praxis-wui-deduction", &std::env::var_os("PATH").unwrap());
    let did = |line: &[&str]| -> String {
        let done = ran(&made, "praxis", line);
        assert!(done.status.success(), "praxis {line:?}: {done:?}");
        String::from_utf8(done.stdout).unwrap()
    };
    let printed: Vec<String> = [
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
    ]
    .iter()
    .map(|line| did(line.as_slice()))
    .collect();
    let counts = [
        String::new(),
        format!(
            "deduction\ncell-1-1-8 {}cell-1-2-3 {}cell-2-2-5 {}goal {}",
            printed[3], printed[4], printed[5], printed[6]
        ),
    ]
    .map(|render| {
        std::fs::write(made.home.join("render"), render).unwrap();
        std::fs::write(made.home.join("scene"), did(&["wui", "--scene", ""])).unwrap();
        [
            "title praxis-wui-deduction · deduction",
            "div.cell",
            "button.digit.accepted key=px-1 text=\"8\"",
            "button.digit.open key=px-2 text=\"3\"",
            "button.digit.accepted key=px-3 text=\"5\"",
            "title=\"The cell at row 2, column 1: no digit of it is in the log at this position",
            "button.goal.open",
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
            ["0\n"; 7],
            ["1\n", "4\n", "1\n", "1\n", "1\n", "1\n", "1\n"],
        ],
        "the count of the scene's lines with each part: with an empty render file, the store \
         does not open on the deduction and no digit is drawn; with a render file that names \
         the page, three cells, and the goal, the store opens on the deduction, whose board \
         has two rows and two columns, the two cells that a trusted key signed as accepted \
         digits, the third as a digit not yet accepted, the fourth cell empty, and the goal \
         as the frame"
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
