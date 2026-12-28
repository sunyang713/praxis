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
fn the_panel_draws_its_lamps_and_switches_at_each_focus_and_position() {
    let made = scratch("praxis-wui-panel", &std::env::var_os("PATH").unwrap());
    [
        vec!["init"],
        vec!["key", "me"],
        vec!["key", "other"],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; The tests pass at commit 4f2a.\n(declare-fun pass (String) Bool)\n\
             (assert (pass \"4f2a\"))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--",
            "; If the tests pass at commit 4f2a, release 12 may ship.\n\
             (declare-fun pass (String) Bool)\n(declare-fun may-ship (Int) Bool)\n\
             (assert (=> (pass \"4f2a\") (may-ship 12)))",
        ],
        vec![
            "claim",
            "--key",
            "other",
            "--",
            "; Release 12 may ship.\n(declare-fun may-ship (Int) Bool)\n(assert (may-ship 12))",
        ],
        vec![
            "claim",
            "--key",
            "me",
            "--premise",
            "px-1",
            "--premise",
            "px-2",
            "--conclusion",
            "px-3",
        ],
        vec!["wui", "--scene", "view=panel"],
        vec!["wui", "--scene", "view=panel&focus=px-3"],
        vec!["view", "trust", "me"],
        vec!["view", "name", "me", "the author"],
        vec!["wui", "--scene", "view=panel"],
        vec!["wui", "--scene", "view=panel&focus=px-3"],
        vec!["wui", "--scene", "view=panel&focus=px-1"],
        vec!["wui", "--scene", "view=panel&focus=px-3&at=3&order=log"],
    ]
    .iter()
    .for_each(|line| {
        let did = ran(&made, "praxis", line);
        assert!(did.status.success(), "praxis {line:?}: {did:?}");
    });
}

#[test]
fn the_inference_draws_the_step_of_the_goal_in_the_state_that_each_trust_gives_it() {
    let made = scratch("praxis-wui-inference", &std::env::var_os("PATH").unwrap());
    let machine = made
        .release
        .join("smt-decides")
        .into_os_string()
        .into_string()
        .unwrap();
    let run = |line: &[&str]| {
        let did = ran(&made, "praxis", line);
        assert!(did.status.success(), "praxis {line:?}: {did:?}");
    };
    let drawn = |name: &str, marks: &[&str]| {
        let scene = made.home.join(name);
        let printed = ran(&made, "praxis", &["wui", "--scene", "view=inference"]);
        assert!(printed.status.success(), "the scene {name}: {printed:?}");
        std::fs::write(&scene, &printed.stdout).unwrap();
        marks.iter().for_each(|mark| {
            assert!(
                Command::new("grep")
                    .arg("-E")
                    .arg("-q")
                    .arg("-e")
                    .arg(mark)
                    .arg(&scene)
                    .status()
                    .unwrap()
                    .success(),
                "the scene {name} has no line of {mark}: {printed:?}"
            );
        });
    };
    [
        &["init"][..],
        &["key", "plato"],
        &["key", "skeptic"],
        &["key", "scribe"],
        &["view", "machine", machine.as_str()],
        &[
            "view",
            "assign",
            machine.as_str(),
            "(image (converse premise) *)",
        ],
        &[
            "claim",
            "--key",
            "plato",
            "--",
            "; Socrates is a man.\n(declare-sort Person 0)\n(declare-const socrates Person)\n\
             (declare-fun man (Person) Bool)\n(assert (man socrates))",
        ],
        &[
            "claim",
            "--key",
            "plato",
            "--",
            "; All men are mortal.\n(declare-sort Person 0)\n(declare-fun man (Person) Bool)\n\
             (declare-fun mortal (Person) Bool)\n\
             (assert (forall ((x Person)) (=> (man x) (mortal x))))",
        ],
        &[
            "claim",
            "--key",
            "scribe",
            "--",
            "; Socrates is mortal.\n(declare-sort Person 0)\n(declare-const socrates Person)\n\
             (declare-fun mortal (Person) Bool)\n(assert (mortal socrates))",
        ],
        &[
            "claim",
            "--key",
            "scribe",
            "--premise",
            "px-1",
            "--premise",
            "px-2",
            "--conclusion",
            "px-3",
        ],
        &["work", "px-4"],
        &[
            "claim",
            "--key",
            "skeptic",
            "--",
            "; Socrates is immortal.\n(declare-sort Person 0)\n(declare-const socrates Person)\n\
             (declare-fun mortal (Person) Bool)\n(assert (not (mortal socrates)))",
        ],
        &[
            "claim", "--key", "scribe", "--premise", "px-3", "--premise", "px-5",
        ],
        &["work", "px-6"],
        &["view", "goal", "px-3"],
    ]
    .iter()
    .for_each(|line| run(line));
    drawn(
        "scene-none",
        &[
            "button\\.said\\.open key=px-1 ",
            "button\\.said\\.open key=px-2 ",
            "button\\.bar\\.open key=px-4 ",
            "button\\.said\\.open key=px-3 ",
            "button\\.said\\.open key=px-5 ",
        ],
    );
    run(&["view", "trust", "plato"]);
    drawn(
        "scene-plato",
        &[
            "button\\.said\\.accepted key=px-1 ",
            "button\\.said\\.accepted key=px-2 ",
            "button\\.bar\\.open key=px-4 ",
            "button\\.said\\.open key=px-3 ",
        ],
    );
    run(&["view", "trust", machine.as_str()]);
    drawn(
        "scene-machine",
        &[
            "button\\.bar\\.accepted[.a-z]* key=px-4 ",
            "button\\.said\\.accepted\\.derived key=px-3 ",
            "button\\.said\\.open key=px-5 ",
        ],
    );
    run(&["view", "trust", "skeptic"]);
    drawn(
        "scene-skeptic",
        &[
            "button\\.said\\.contradiction[.a-z]* key=px-3 ",
            "button\\.said\\.contradiction[.a-z]* key=px-5 ",
            "button\\.sign[.a-z]*\\.live key=",
        ],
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
