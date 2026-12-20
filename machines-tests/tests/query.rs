use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn keyed(name: &str) -> PathBuf {
    let dir = std::fs::canonicalize("../target")
        .expect("the target directory")
        .join("tmp")
        .join(name);
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(dir.join(".ssh")).unwrap();
    let made = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "", "-f"])
        .arg(dir.join(".ssh").join("id_ed25519"))
        .status()
        .unwrap();
    assert!(made.success(), "ssh-keygen: {made}");
    dir
}

fn fed(home: &Path, args: &[&str], input: &[u8]) -> (Option<i32>, String, String) {
    let child = Command::new(std::fs::canonicalize("../target/release/praxis").unwrap())
        .args(args)
        .current_dir(home)
        .env("HOME", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.as_ref().unwrap().write_all(input).unwrap();
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().unwrap();
    (
        status.code(),
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    )
}

#[test]
fn members_that_no_action_names_come_last_in_order_of_their_ids() {
    let dir = keyed("praxis-unnamed-members");
    let wrote = fed(&dir, &["claim", "--store", ".", "2 + 2 = 4"], b"");
    assert_eq!((wrote.0, wrote.2.as_str()), (Some(0), ""), "{wrote:?}");
    let claim = wrote.1.trim_end();
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let views = dir.join(".praxis/views");
    std::fs::create_dir_all(&views).unwrap();
    std::fs::write(
        views.join("default"),
        format!("goal {b}\ngoal {claim}\ngoal {a}\n"),
    )
    .unwrap();
    let statement = "px-1 [not accepted] 2 + 2 = 4\n";
    [
        ("goals", format!("{statement}machine {a}\nmachine {b}\n")),
        (
            "(sort (topo premise) goals)",
            format!("{statement}machine {a}\nmachine {b}\n"),
        ),
        (
            "(intersect goals)",
            format!("{statement}machine {a}\nmachine {b}\n"),
        ),
        ("(intersect)", statement.to_owned()),
        (&format!("\"{b}\""), format!("machine {b}\n")),
    ]
    .iter()
    .for_each(|(query, listed)| {
        assert_eq!(
            fed(&dir, &["query", "--store", ".", query], b""),
            (Some(0), listed.clone(), String::new()),
            "praxis query {query}"
        );
    });
}

#[test]
fn match_reads_each_invalid_byte_of_a_statement_as_a_replacement_character() {
    let dir = keyed("praxis-match-invalid");
    let wrote = fed(&dir, &["claim", "--store", "."], b"x\xf0\x9f\x98y");
    assert_eq!((wrote.0, wrote.2.as_str()), (Some(0), ""), "{wrote:?}");
    [
        (
            "(match \"X\u{FFFD}\u{FFFD}\u{FFFD}Y\")",
            "px-1 [not accepted] x\u{FFFD}y\n",
        ),
        ("(match \"x\u{FFFD}y\")", ""),
    ]
    .iter()
    .for_each(|(query, listed)| {
        assert_eq!(
            fed(&dir, &["query", "--store", ".", query], b""),
            (Some(0), (*listed).to_owned(), String::new()),
            "praxis query {query}"
        );
    });
}

#[test]
fn a_claims_bare_number_or_id_is_a_query_and_no_relation() {
    let dir = keyed("praxis-bare-number");
    let wrote = fed(&dir, &["claim", "--store", ".", "2 + 2 = 4"], b"");
    assert_eq!((wrote.0, wrote.2.as_str()), (Some(0), ""), "{wrote:?}");
    let id = wrote.1.trim_end().to_owned();
    let listed = "px-1 [not accepted] 2 + 2 = 4\n";
    [
        ("px-1", listed),
        (id.as_str(), listed),
        ("(union px-1 px-2)", listed),
        ("px-2", ""),
    ]
    .iter()
    .for_each(|(query, listed)| {
        assert_eq!(
            fed(&dir, &["query", "--store", ".", query], b""),
            (Some(0), (*listed).to_owned(), String::new()),
            "praxis query {query}"
        );
    });
    assert_eq!(
        fed(&dir, &["query", "--store", ".", "(image px-1 *)"], b""),
        (
            Some(1),
            String::new(),
            "praxis: expected a relation, found `px-1` at 7\n".to_owned()
        ),
        "a claim's number is no name of a relation"
    );
}

#[test]
fn a_parse_error_gives_the_expected_input_the_actual_input_and_the_offset() {
    let dir = keyed("praxis-parse-error");
    [
        ("", "expected a set, found the end of the query at 0"),
        ("(union *", "expected a set, found the end of the query at 8"),
        (
            "(intersect *",
            "expected a set or ), found the end of the query at 12",
        ),
        (
            "(match \"ab",
            "expected `\"` closing the literal at 7, found the end of the query at 10",
        ),
        ("* )", "expected the end of the query, found `)` at 2"),
    ]
    .iter()
    .for_each(|(query, error)| {
        assert_eq!(
            fed(&dir, &["query", "--store", ".", query], b""),
            (Some(1), String::new(), format!("praxis: {error}\n")),
            "praxis query {query:?}"
        );
    });
}
