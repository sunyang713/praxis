use praxis::work::{End, run};
use praxis_core::{Claim, Machine, Revision, Store, Verdict};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(60);

fn keyed(home: &Path) -> praxis::Person {
    std::fs::create_dir_all(home.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "tester", "-f"])
        .arg(home.join(".ssh/id_ed25519"))
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    praxis::person(home).unwrap()
}

fn root(name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-cli-{name}"));
    root.exists()
        .then(|| std::fs::remove_dir_all(&root).unwrap());
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn praxis(root: &Path, start: &Path, args: &[&str]) -> (String, String, Option<i32>) {
    let ran = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .args(args)
        .current_dir(start)
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    (
        String::from_utf8(ran.stdout).unwrap(),
        String::from_utf8(ran.stderr).unwrap(),
        ran.status.code(),
    )
}

fn stated(text: &str) -> Claim {
    Claim {
        statement: text.as_bytes().to_vec(),
        ..Claim::default()
    }
}

fn gives(premises: &[&String], conclusion: Option<&String>) -> Claim {
    Claim {
        statement: Vec::new(),
        premises: premises.iter().map(|id| (*id).clone()).collect(),
        conclusion: conclusion.cloned(),
    }
}

fn claim(store: &mut Store, me: &praxis::Person, entry: &Claim) -> String {
    praxis::by(me, |by| praxis_core::claim(store, entry, by)).unwrap()
}

fn accepts(store: &Store, machine: &str, key: &str) -> BTreeSet<(String, String)> {
    praxis_core::reconcile(
        store,
        &praxis_core::last(store).unwrap(),
        &BTreeSet::new(),
        &BTreeSet::from([machine.to_owned()]),
        &BTreeSet::from([key.to_owned()]),
    )
    .unwrap()
    .accept
}

fn last(store: &Store) -> String {
    praxis_core::last(store)
        .unwrap()
        .into_iter()
        .next()
        .unwrap()
}

#[test]
fn trust_assign_and_work_find_the_store_from_where_they_start() {
    let root = root("work");
    let me = keyed(&root.join("home"));
    let project = root.join("project");
    let deep = project.join("a/b");
    std::fs::create_dir_all(&deep).unwrap();
    let mut store = praxis_core::open(&project).unwrap();
    let [first, second, third] = ["Peak load is 60,000", "Capacity is 100,000", "2 + 2 = 5"]
        .map(|statement| claim(&mut store, &me, &stated(statement)));
    let script = "#!/bin/sh\ncat >/dev/null\nexit 0\n";
    std::fs::write(deep.join("accepts"), script).unwrap();
    let machine = praxis_core::hash(script.as_bytes());
    let (trusted, err, code) = praxis(&root, &deep, &["trust", "accepts"]);
    assert_eq!(
        (
            trusted.lines().map(str::to_owned).collect::<BTreeSet<_>>(),
            code
        ),
        (
            BTreeSet::from([
                format!("machine {}", me.id),
                format!("machine {machine}"),
                format!("key {}", me.key)
            ]),
            Some(0)
        ),
        "{err}"
    );
    let (idle, _, _) = praxis(&root, &deep, &["work"]);
    assert_eq!(idle, "nothing to work\n");
    let (assigned, err, code) = praxis(&root, &deep, &["assign", "px-1", "accepts"]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(assigned.trim(), last(&store));
    let (worked, err, code) = praxis(&root, &deep, &["work"]);
    assert_eq!(
        (worked, err.as_str(), code),
        (format!("px-1 {}: accepted\n", &machine[..8]), "", Some(0))
    );
    assert_eq!(
        accepts(&store, &machine, &me.key),
        BTreeSet::from([(first, machine.clone())]),
        "the worker signed the machine's verdict with the person's key"
    );
    assert_eq!(
        accepts(&store, &machine, &praxis_core::hash(b"another key")),
        BTreeSet::new(),
        "a signed verdict counts only where its key is trusted"
    );
    let (again, _, code) = praxis(&root, &deep, &["work"]);
    assert_eq!((again.as_str(), code), ("nothing to work\n", Some(0)));
    let (dropped, _, _) = praxis(&root, &deep, &["distrust", &machine]);
    assert_eq!(
        dropped,
        format!("machine {}\nkey {}\n", me.id, me.key),
        "a bare hash names a machine"
    );
    let rejects = "#!/bin/sh\ncat >/dev/null\necho 'the sum is 4' >&2\nexit 1\n";
    let neither = "#!/bin/sh\ncat >/dev/null\necho 'no model answered' >&2\nexit 3\n";
    std::fs::write(deep.join("rejects"), rejects).unwrap();
    std::fs::write(deep.join("neither"), neither).unwrap();
    let [rejecting, silent] = [rejects, neither].map(|script| praxis_core::hash(script.as_bytes()));
    let (_, err, code) = praxis(&root, &deep, &["trust", "rejects", "neither"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, err, code) = praxis(&root, &deep, &["assign", "px-3", "rejects"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, err, code) = praxis(&root, &deep, &["assign", "px-2", "neither"]);
    assert_eq!(code, Some(0), "{err}");
    let (worked, err, code) = praxis(&root, &deep, &["work"]);
    assert_eq!(
        (worked, err.as_str(), code),
        (
            format!(
                "px-2 {}: no verdict, exit 3\nno model answered\npx-3 {}: rejected\nthe sum is 4\n",
                &silent[..8],
                &rejecting[..8]
            ),
            "",
            Some(0)
        ),
        "each line is followed by the machine's trace"
    );
    let read = praxis_core::reconcile(
        &store,
        &praxis_core::last(&store).unwrap(),
        &BTreeSet::new(),
        &BTreeSet::from([rejecting.clone(), silent.clone()]),
        &BTreeSet::from([me.key.clone()]),
    )
    .unwrap();
    assert_eq!(
        (read.reject, read.accept),
        (BTreeSet::from([(third, rejecting)]), BTreeSet::new()),
        "a run that gives no verdict signs nothing"
    );
    assert!(
        read.assignment.contains(&(second, silent)),
        "{:?}",
        read.assignment
    );
}

#[test]
fn diff_prints_each_claim_made_worse_with_its_reason_and_its_cause() {
    let root = root("diff");
    let me = keyed(&root.join("home"));
    let mut store = praxis_core::open(&root).unwrap();
    let accept = |store: &mut Store, id: &String| {
        praxis::by(&me, |by| praxis_core::assign(store, id, &me.machine, by)).unwrap();
        praxis::by(&me, |by| {
            praxis_core::sign(store, id, &me.machine, Verdict::Accept, by)
        })
        .unwrap();
    };
    let [hundred, rate, capacity, peak, serves] = [
        "The fleet has 100 nodes",
        "Each node serves 1,000",
        "Capacity is 100,000",
        "Peak load is 60,000",
        "The fleet serves peak load",
    ]
    .map(|statement| claim(&mut store, &me, &stated(statement)));
    let product = claim(&mut store, &me, &gives(&[&hundred, &rate], Some(&capacity)));
    let margin = claim(&mut store, &me, &gives(&[&capacity, &peak], Some(&serves)));
    [&hundred, &rate, &peak, &product, &margin]
        .into_iter()
        .for_each(|id| accept(&mut store, id));
    let before = last(&store);
    let ten = praxis::by(&me, |by| {
        praxis_core::revise(
            &mut store,
            &Revision::Claim(stated("The fleet has 10 nodes")),
            &[hundred],
            by,
        )
    })
    .unwrap();
    accept(&mut store, &ten);
    let after = last(&store);
    let (printed, err, code) = praxis(&root, &root, &["diff", &before, &after]);
    let by = format!("(accepted by {:.8})", me.id);
    let capacity_worse = format!(
        "Capacity is 100,000\n  no longer follows\n  cause: The fleet has 10 nodes\n  \
         provenance: The fleet has 100 nodes {by} · Each node serves 1,000 {by} · \
         px-6 {by}\n"
    );
    let serves_worse = format!(
        "The fleet serves peak load\n  no longer follows\n  cause: The fleet has 10 nodes\n  \
         provenance: The fleet has 100 nodes {by} · Each node serves 1,000 {by} · \
         Peak load is 60,000 {by} · px-6 {by} · px-7 {by}\n"
    );
    assert_eq!(
        (printed.as_str(), code),
        (format!("{capacity_worse}{serves_worse}").as_str(), Some(1)),
        "{err}"
    );
    let (narrowed, err, code) = praxis(
        &root,
        &root,
        &["diff", "--narrow", "\"px-3\"", &before, &after],
    );
    assert_eq!(
        (narrowed, code),
        (capacity_worse, Some(1)),
        "a person narrows what is shown to chosen claims: {err}"
    );
    let (to_now, _, _) = praxis(&root, &root, &["diff", &before]);
    assert_eq!(to_now, printed);
    let (none, _, code) = praxis(&root, &root, &["diff", &after, &after]);
    assert_eq!((none.as_str(), code), ("nothing made worse\n", Some(0)));
}

#[test]
fn a_persons_machine_carries_the_key_id_and_asks_at_a_terminal() {
    let root = root("person");
    let me = keyed(&root.join("home"));
    let other = keyed(&root.join("other"));
    assert_ne!(me.key, other.key);
    assert_ne!(
        me.id, other.id,
        "a machine meant for one person is another machine than any other person's"
    );
    let Machine::Bytes(bytes) = &me.machine else {
        panic!("{:?}", me.machine)
    };
    assert_eq!(
        bytes.get(bytes.len() - 64..),
        Some(me.key.as_bytes()),
        "the person's name, the key's id, ends the machine's bytes"
    );
    let mut store = praxis_core::open(&root).unwrap();
    let first = claim(&mut store, &me, &stated("The fleet has 100 nodes"));
    praxis::by(&me, |by| {
        praxis_core::assign(&mut store, &first, &me.machine, by)
    })
    .unwrap();
    let context = b"statement 23\nThe fleet has 100 nodes\n".to_vec();
    let alone = {
        let held = praxis_core::lease(&mut store, &first, &me.id).unwrap();
        run(&store.dir, bytes, context, LIMIT, None, &held.file).unwrap()
    };
    assert_eq!(
        alone.end,
        End::Exit(2),
        "with no terminal no person answers: {}",
        String::from_utf8_lossy(&alone.trace)
    );
    let asked = Command::new("expect")
        .arg("-c")
        .arg(format!(
            "set timeout 20\nspawn {} work --store {}\n\
             expect \"The fleet has 100 nodes\"\nexpect \"accept or reject? \"\n\
             send \"accept\\r\"\nexpect eof\n",
            env!("CARGO_BIN_EXE_praxis"),
            root.display()
        ))
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&asked.stdout).into_owned();
    assert!(
        shown.contains(&format!("the holder of the key {}", me.key))
            && shown.contains(&format!("px-1 {}: accepted", &me.id[..8])),
        "{shown}"
    );
    assert_eq!(
        accepts(&store, &me.id, &me.key),
        BTreeSet::from([(first, me.id.clone())])
    );
}

#[test]
fn a_hybrid_post_quantum_key_is_chosen_first_and_signs_an_action_the_log_writes() {
    let root = root("hybrid");
    let home = root.join("home");
    let earlier = keyed(&home);
    let made = Command::new("ssh-keygen")
        .args([
            "-q",
            "-t",
            "mldsa44-ed25519",
            "-N",
            "",
            "-C",
            "tester",
            "-f",
        ])
        .arg(home.join(".ssh/id_mldsa44_ed25519"))
        .output()
        .unwrap();
    assert_eq!(
        made.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let me = praxis::person(&home).unwrap();
    assert_eq!(
        (me.file.clone(), me.key == earlier.key),
        (home.join(".ssh/id_mldsa44_ed25519"), false)
    );
    let mut store = praxis_core::open(&root).unwrap();
    let written = claim(&mut store, &me, &stated("Peak load is 60,000"));
    let (trusted, err, code) = praxis(&root, &root, &["trust", "home/.ssh/id_mldsa44_ed25519.pub"]);
    assert_eq!(code, Some(0), "{err}");
    assert!(trusted.contains(&format!("key {}", me.key)), "{trusted}");
    assert_eq!(written.len(), 64, "{written}");
    assert_eq!(praxis_core::last(&store).unwrap().len(), 1);
}

#[test]
fn a_key_with_a_passphrase_signs_through_ssh_agent_and_never_asks_for_it() {
    let root = root("passphrase");
    let key = root.join("home/.ssh/id_ed25519");
    std::fs::create_dir_all(key.parent().unwrap()).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "secret", "-C", "tester", "-f"])
        .arg(&key)
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    praxis_core::open(&root).unwrap();
    let claim = format!(
        "spawn {} claim --store {} \"The fleet has 100 nodes\"",
        env!("CARGO_BIN_EXE_praxis"),
        root.display()
    );
    let signed = Command::new("ssh-agent")
        .args(["-a", "agent.sock", "expect", "-c"])
        .arg(format!(
            "set timeout 20\n\
             {claim}\nexpect {{\n\"Enter passphrase\" {{exit 3}}\ntimeout {{exit 4}}\neof\n}}\n\
             puts \"\\nbefore ssh-add: [lindex [wait] 3]\"\n\
             spawn ssh-add {}\nexpect \"passphrase\"\nsend \"secret\\r\"\nexpect eof\nwait\n\
             {claim}\nexpect {{\ntimeout {{exit 4}}\neof\n}}\n\
             puts \"\\nafter ssh-add: [lindex [wait] 3]\"\n",
            key.display()
        ))
        .current_dir(&root)
        .env("HOME", root.join("home"))
        .output()
        .unwrap();
    let shown = String::from_utf8_lossy(&signed.stdout);
    assert!(
        signed.status.success()
            && shown.contains("before ssh-add: 1")
            && shown.contains(&format!(
                "A key with a passphrase signs through ssh-agent, after `ssh-add {}`",
                key.display()
            ))
            && shown.contains("after ssh-add: 0"),
        "{shown}{}",
        String::from_utf8_lossy(&signed.stderr)
    );
}

#[test]
fn a_store_of_an_earlier_schema_is_refused_and_left_unwritten() {
    let root = root("earlier");
    std::fs::create_dir_all(root.join(".praxis")).unwrap();
    let db = root.join(".praxis/praxis.db");
    let made = Command::new("sqlite3")
        .arg(&db)
        .arg("CREATE TABLE event (seq INTEGER PRIMARY KEY);")
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let before = std::fs::read(&db).unwrap();
    let (out, err, code) = praxis(&root, &root, &["work"]);
    assert_eq!((out.as_str(), code), ("", Some(1)), "{err}");
    assert!(err.contains("earlier schema"), "{err}");
    assert_eq!(std::fs::read(&db).unwrap(), before);
}

#[test]
fn a_run_holds_its_lease_after_its_worker_is_killed() {
    let root = root("orphan");
    let me = keyed(&root.join("home"));
    let mut store = praxis_core::open(&root).unwrap();
    let first = claim(&mut store, &me, &stated("The fleet has 100 nodes"));
    let script = "#!/bin/sh\ncat >/dev/null\ntouch started\nsleep 3\n";
    std::fs::write(root.join("sleeps"), script).unwrap();
    let (_, err, code) = praxis(&root, &root, &["trust", "sleeps"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, err, code) = praxis(&root, &root, &["assign", "px-1", "sleeps"]);
    assert_eq!(code, Some(0), "{err}");
    let pair = BTreeSet::from([(first, praxis_core::hash(script.as_bytes()))]);
    let mut worker = Command::new(env!("CARGO_BIN_EXE_praxis"))
        .args(["work", "--store"])
        .arg(&root)
        .current_dir(&root)
        .env("HOME", root.join("home"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let within = |done: &dyn Fn() -> bool| {
        std::iter::repeat_with(|| {
            std::thread::sleep(Duration::from_millis(50));
            done()
        })
        .take(1200)
        .any(|done| done)
    };
    assert!(within(&|| root.join("started").exists()), "the run starts");
    worker.kill().unwrap();
    worker.wait().unwrap();
    assert_eq!(
        praxis_core::leases(&store).unwrap(),
        pair,
        "the run holds the lease after its worker is killed"
    );
    assert!(
        within(&|| praxis_core::leases(&store).unwrap().is_empty()),
        "the lease ends when the run ends"
    );
}

#[test]
fn claim_revise_withdraw_and_query_are_the_logs_acts_and_a_read_at_the_command_line() {
    let root = root("acts");
    keyed(&root.join("home"));
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    praxis_core::open(&project).unwrap();
    let run = |args: &[&str]| {
        let (out, err, code) = praxis(&root, &project, args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
        out.trim_end().to_owned()
    };
    let hashed = |id: &str| id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit());
    assert!(
        [
            run(&["claim", "The fleet has 100 nodes"]),
            run(&["claim", "Capacity is 100,000"]),
            run(&["claim", "--premise", "px-1", "--conclusion", "px-2"]),
        ]
        .iter()
        .all(|id| hashed(id))
    );
    assert_eq!(
        run(&["query", "*"]),
        "px-1 [not accepted] The fleet has 100 nodes\n\
         px-2 [not accepted] Capacity is 100,000\n\
         px-3 [not accepted] {px-1} ⇒ px-2"
    );
    assert!(hashed(&run(&[
        "revise",
        "The fleet has 10 nodes",
        "--supersedes",
        "px-1"
    ])));
    assert_eq!(
        run(&["query", "current"]),
        "px-2 [not accepted] Capacity is 100,000\n\
         px-4 [not accepted] The fleet has 10 nodes\n\
         px-5 [not accepted] {px-4} ⇒ px-2",
        "the revision replaces the claim it supersedes, and the claim that named it is built again"
    );
    let script = "#!/bin/sh\nexit 0\n";
    std::fs::write(project.join("accepts"), script).unwrap();
    run(&["trust", "accepts"]);
    let assigned = run(&["assign", "px-4", "accepts"]);
    assert_eq!(
        run(&["query", "(image assignment \"px-4\")"]),
        format!("machine {}", praxis_core::hash(script.as_bytes()))
    );
    assert!(hashed(&run(&["withdraw", &assigned])));
    assert_eq!(run(&["query", "(image assignment \"px-4\")"]), "");
    let (_, err, code) = praxis(&root, &project, &["revise", "The fleet has 5 nodes"]);
    assert!(
        code == Some(1) && err.contains("usage: praxis claim"),
        "a revision names what it supersedes: {err}"
    );
}

#[test]
fn a_revision_signed_by_a_key_kept_for_a_what_if_counts_only_where_that_key_is_trusted() {
    let root = root("what-if-key");
    keyed(&root.join("home"));
    let project = root.join("project");
    std::fs::create_dir_all(&project).unwrap();
    praxis_core::open(&project).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "what-if", "-f"])
        .arg(project.join("supposing"))
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    std::fs::write(project.join("accepts"), "#!/bin/sh\nexit 0\n").unwrap();
    let run = |args: &[&str]| {
        let (out, err, code) = praxis(&root, &project, args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
        out.trim_end().to_owned()
    };
    run(&["claim", "The fleet has 100 nodes"]);
    run(&["assign", "px-1", "accepts"]);
    run(&["trust", "accepts"]);
    assert_eq!(
        run(&["work"]),
        format!(
            "px-1 {:.8}: accepted",
            praxis_core::hash(b"#!/bin/sh\nexit 0\n")
        )
    );
    run(&[
        "revise",
        "--key",
        "supposing",
        "The fleet has 10 nodes",
        "--supersedes",
        "px-1",
    ]);
    assert_eq!(
        run(&["query", "(union unsigned replaced)"]),
        "",
        "a tag without the what-if's key reads no revision made under it, and no assignment through one"
    );
    run(&["trust", "--tag", "supposed", "accepts", "supposing.pub"]);
    assert_eq!(
        run(&["query", "--tag", "supposed", "unsigned"]),
        "px-2 [not accepted, unsigned] The fleet has 10 nodes",
        "where the what-if's key is trusted, the revision counts and has the machine of the claim it supersedes"
    );
}

#[test]
fn an_assignment_by_hash_names_the_callers_machine_or_one_the_store_holds() {
    let root = root("held");
    let me = keyed(&root.join("home"));
    let store = praxis_core::open(&root).unwrap();
    let script = "#!/bin/sh\nexit 0\n";
    std::fs::write(root.join("accepts"), script).unwrap();
    let accepts = praxis_core::hash(script.as_bytes());
    let run = |args: &[&str]| {
        let (out, err, code) = praxis(&root, &root, args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
        out.trim_end().to_owned()
    };
    run(&["claim", "The fleet has 100 nodes"]);
    let (_, err, code) = praxis(&root, &root, &["assign", "px-1", &accepts]);
    assert_eq!(
        (err, code),
        (
            format!(
                "praxis: the store holds no bytes of the machine {accepts}: name the machine's file\n"
            ),
            Some(1)
        )
    );
    run(&["assign", "px-1", &me.id]);
    assert!(
        praxis_core::reconcile(
            &store,
            &praxis_core::last(&store).unwrap(),
            &BTreeSet::new(),
            &BTreeSet::from([me.id.clone()]),
            &BTreeSet::new(),
        )
        .unwrap()
        .bytes
        .contains_key(&me.id),
        "the caller's machine is assigned with its bytes, so a worker can run it"
    );
    run(&["assign", "px-1", "accepts"]);
    run(&["assign", "px-1", &accepts]);
}

#[test]
fn a_machines_revision_moves_each_tag_that_trusts_the_earlier_machine() {
    let root = root("tag-moves");
    keyed(&root.join("home"));
    praxis_core::open(&root).unwrap();
    let earlier = "#!/bin/sh\nexit 0\n";
    let later = "#!/bin/sh\n\nexit 0\n";
    std::fs::write(root.join("judge"), earlier).unwrap();
    let run = |args: &[&str]| {
        let (out, err, code) = praxis(&root, &root, args);
        assert_eq!(code, Some(0), "{args:?}: {err}");
        out.trim_end().to_owned()
    };
    run(&["claim", "The fleet has 100 nodes"]);
    run(&["assign", "px-1", "judge"]);
    run(&["trust", "judge"]);
    run(&["trust", "--tag", "second", "judge"]);
    run(&["trust", "--tag", "third", "home/.ssh/id_ed25519.pub"]);
    run(&["work"]);
    std::fs::write(root.join("judge"), later).unwrap();
    assert_eq!(run(&["work"]), "nothing to work");
    let revision = run(&[
        "revise",
        "--machine",
        "judge",
        "--supersedes",
        &praxis_core::hash(earlier.as_bytes()),
    ]);
    assert_eq!(revision, praxis_core::hash(later.as_bytes()));
    let owed = "px-1 [accepted, unsigned] The fleet has 100 nodes";
    assert_eq!(
        (
            run(&["query", "unsigned"]),
            run(&["query", "--tag", "second", "unsigned"]),
            run(&["query", "--tag", "third", "unsigned"]),
        ),
        (owed.to_owned(), owed.to_owned(), String::new()),
        "each tag that trusted the earlier machine trusts its revision, whose verdict is owed, and a tag that did not is left as it was"
    );
}

#[test]
fn a_key_in_a_file_of_any_name_signs_and_reads_when_the_file_is_named() {
    let root = root("named-key");
    std::fs::create_dir_all(root.join("home")).unwrap();
    praxis_core::open(&root).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "worker", "-f"])
        .arg(root.join("worker"))
        .status()
        .unwrap();
    assert_eq!(made.code(), Some(0));
    let (_, err, code) = praxis(&root, &root, &["claim", "Peak load is 60,000"]);
    assert!(
        code == Some(1) && err.starts_with("praxis: no SSH public key"),
        "{err}"
    );
    let (id, err, code) = praxis(
        &root,
        &root,
        &["claim", "--key", "worker", "Peak load is 60,000"],
    );
    assert_eq!((id.trim_end().len(), code), (64, Some(0)), "{err}");
    let (read, err, code) = praxis(&root, &root, &["query", "--key", "worker.pub", "*"]);
    assert_eq!(
        (read.as_str(), code),
        ("px-1 [not accepted] Peak load is 60,000\n", Some(0)),
        "{err}"
    );
}

#[test]
fn gits_hook_file_revises_the_claim_of_a_branchs_commit_assigned_to_gits_machine() {
    let root = root("hook");
    let me = keyed(&root.join("home"));
    let project = root.join("project");
    let repository = root.join("repository");
    std::fs::create_dir_all(&project).unwrap();
    std::fs::create_dir_all(&repository).unwrap();
    let bin = root.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_praxis"), bin.join("praxis")).unwrap();
    let searched = std::env::join_paths(
        std::iter::once(bin).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let git = |args: &[&str]| -> String {
        let ran = Command::new("git")
            .arg("-C")
            .arg(&repository)
            .args([
                "-c",
                "user.name=praxis",
                "-c",
                "user.email=praxis@example.com",
            ])
            .args(args)
            .env("HOME", root.join("home"))
            .env("PATH", &searched)
            .output()
            .unwrap();
        assert!(ran.status.success(), "git {args:?}: {ran:?}");
        String::from_utf8(ran.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q", "-b", "master"]);
    git(&["commit", "-q", "--allow-empty", "-m", "first"]);
    let first = git(&["rev-parse", "HEAD"]);
    let common = git(&["rev-parse", "--path-format=absolute", "--git-common-dir"]);
    let mut store = praxis_core::open(&project).unwrap();
    let reaching = |commit: &str| format!("master of {common} has reached commit {commit}");
    let reached = claim(&mut store, &me, &stated(&reaching(&first)));
    let unassigned = claim(&mut store, &me, &stated(&reaching(&"0".repeat(40))));
    let conclusion = claim(&mut store, &me, &stated("run takes no lease"));
    let premised = claim(&mut store, &me, &gives(&[&reached], Some(&conclusion)));
    let script = "#!/bin/sh\nexit 0\n";
    std::fs::write(project.join("git"), script).unwrap();
    let machine = praxis_core::hash(script.as_bytes());
    let (_, err, code) = praxis(&root, &project, &["trust", "git"]);
    assert_eq!(code, Some(0), "{err}");
    let (_, err, code) = praxis(&root, &project, &["assign", &reached, "git"]);
    assert_eq!(code, Some(0), "{err}");
    let hook = Path::new(&common).join("hooks/reference-transaction");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("machines/git/reference-transaction"),
        &hook,
    )
    .unwrap();
    git(&["config", "praxis.store", &project.display().to_string()]);
    git(&[
        "config",
        "praxis.machine",
        &project.join("git").display().to_string(),
    ]);
    git(&["commit", "-q", "--allow-empty", "-m", "second"]);
    let second = git(&["rev-parse", "HEAD"]);
    let read = praxis_core::reconcile(
        &store,
        &praxis_core::last(&store).unwrap(),
        &BTreeSet::new(),
        &BTreeSet::from([machine.clone()]),
        &BTreeSet::from([me.key.clone()]),
    )
    .unwrap();
    let made: Vec<&String> = read
        .claims
        .iter()
        .filter(|(_, entry)| entry.statement == reaching(&second).into_bytes())
        .map(|(id, _)| id)
        .collect();
    let [made] = made.as_slice() else {
        panic!("one claim states the second commit: {made:?}")
    };
    assert!(
        read.revision.contains(&((*made).clone(), reached.clone()))
            && !read
                .revision
                .contains(&((*made).clone(), unassigned.clone())),
        "the revision supersedes the claim assigned to git's machine alone: {:?}",
        read.revision
    );
    assert!(
        read.premise
            .iter()
            .any(|(claim, premise)| premise == *made && *claim != premised),
        "the claim that named the earlier commit is built again with the revision"
    );
    assert!(
        read.assignment
            .contains(&((*made).clone(), machine.clone()))
    );
}
