//! A person's session, key by key, through the shell against a store: create
//! in each relation, prove, accept, revise, search, focus, query, step back
//! in time. The screen is read back as text from a drawn frame.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::Name;
use praxis_core::store;
use praxis_tui::shell::{Shell, perform, read};
use praxis_tui::{Input, Page, State, Time};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::Widget;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

const AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 120,
    height: 30,
};

// Whether the drawn frame holds `text` on one line.
fn shows(state: &State, text: &str) -> bool {
    let mut buf = Buffer::empty(AREA);
    state.render(AREA, &mut buf);
    (0..AREA.height).any(|y| {
        (0..AREA.width)
            .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_owned()))
            .collect::<String>()
            .contains(text)
    })
}

// The machine the shell records for a person's proof, as `main` would
// build it for an executable whose abbrev is 3f9a2c.
const MACHINE: &[u8] = b"interface 17\npraxis-tui 3f9a2c\n";

// A shell over a store in memory: no machine runs there.
fn shell(focus: &Path) -> Shell {
    Shell {
        praxis: focus.with_file_name("praxis"),
        root: focus.with_file_name("root"),
        home: focus.with_file_name("home"),
        focus: focus.to_owned(),
        machine: MACHINE.to_vec(),
        ran: mpsc::channel().0,
        page: mpsc::channel().0,
    }
}

// A shell over the store in `dir/.praxis/`, with `dir` as HOME too, so a run
// reads its machine from `dir/.praxis/machines/`, created here. `M` starts
// the `praxis` beside `praxis-tui` in the build, as `main` finds it; make
// builds it there before these tests (`bins/praxis-cli`).
fn running(dir: &Path, ran: mpsc::Sender<Input>, page: mpsc::Sender<Page>) -> Shell {
    std::fs::create_dir_all(dir.join(".praxis").join("machines")).unwrap();
    std::fs::write(dir.join(".praxis").join("focus"), "").unwrap();
    Shell {
        praxis: Path::new(env!("CARGO_BIN_EXE_praxis-tui")).with_file_name("praxis"),
        root: dir.to_owned(),
        home: dir.to_owned(),
        focus: dir.join(".praxis").join("focus"),
        machine: MACHINE.to_vec(),
        ran,
        page,
    }
}

enum K {
    Code(KeyCode),
    Control(char),
    Text(&'static str),
}

#[test]
fn a_person_builds_a_graph_and_reads_it_back() {
    use K::{Code, Control, Text};
    let dir = std::env::temp_dir().join(format!("praxis-tui-session-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let focus = dir.join("focus");
    std::fs::write(&focus, "").unwrap();
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let state = State::new(
        read(&conn, &focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    assert!(shows(&state, "No claims here. C makes one."));
    let mut go = |state: State, keys: &[K]| {
        keys.iter()
            .flat_map(|key| match key {
                K::Code(code) => vec![KeyEvent::new(*code, KeyModifiers::NONE)],
                K::Control(c) => vec![KeyEvent::new(KeyCode::Char(*c), KeyModifiers::CONTROL)],
                K::Text(text) => text
                    .chars()
                    .map(|c| {
                        KeyEvent::new(
                            KeyCode::Char(c),
                            if c.is_uppercase() {
                                KeyModifiers::SHIFT
                            } else {
                                KeyModifiers::NONE
                            },
                        )
                    })
                    .collect(),
            })
            .fold(state, |state, key| {
                perform(&mut conn, &shell(&focus), state, Input::Key(key))
                    .expect("no key here quits")
            })
    };

    // A claim on its own, then two parts of it: the cursor follows each new
    // claim.
    let state = go(
        state,
        &[Text("C"), Text("Ship the TUI"), Code(KeyCode::Enter)],
    );
    assert!(shows(&state, "px-1 Ship the TUI"));
    let state = go(
        state,
        &[Text("N"), Text("Draw the list"), Code(KeyCode::Enter)],
    );
    assert!(shows(&state, "└─ ○"));
    let state = go(
        state,
        &[
            Text("k"),
            Text("N"),
            Text("Write the pane"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(shows(&state, "├─ ○"));
    assert!(shows(&state, "px-3 Write the pane"));

    // In `dep`, drawn in layers, a new claim the cursor's claim depends on.
    // The three claims have no dep yet, so each is a component on its own
    // shelf, and j reaches the next one down from the root.
    let state = go(
        state,
        &[
            Text("g"),
            Code(KeyCode::Tab),
            Text("j"),
            Text("j"),
            Text("N"),
            Text("Design the pane"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(shows(&state, "needed by px-3"));
    // In `supersede` there is no converse create.
    let state = go(state, &[Code(KeyCode::Tab), Text("U")]);
    assert!(shows(&state, "supersede has no converse create"));
    let state = go(state, &[Code(KeyCode::BackTab)]);

    // Prove px-4 with typed text, then accept it.
    let state = go(
        state,
        &[Text("P"), Text("a two-pane layout"), Code(KeyCode::Enter)],
    );
    assert!(shows(&state, "◉"));
    assert!(shows(&state, "a two-pane layout"));
    let state = go(state, &[Text("A")]);
    assert!(shows(&state, "● "));

    // Revise it: its truth clears and its proof goes stale.
    let state = go(
        state,
        &[
            Text("E"),
            Control('u'),
            Text("Design the two panes"),
            Code(KeyCode::Enter),
        ],
    );
    // In layers a box is the claim's glyph and id; the detail pane holds
    // the request, a cell inside its rule (P49).
    assert!(shows(&state, "◉ px-4"));
    assert!(shows(&state, "│ Design the two panes"));
    assert!(shows(&state, "proved · stale"));

    // Back in `part`, the root refuses accept: its parts are open.
    let state = go(
        state,
        &[Code(KeyCode::Tab), Code(KeyCode::Tab), Text("g"), Text("A")],
    );
    assert!(shows(&state, "unresolved parts block accept"));

    // Search narrows the query; `/` opens on that search, and an empty one
    // clears it.
    let state = go(state, &[Text("/"), Text("pane"), Code(KeyCode::Enter)]);
    assert!(shows(&state, "supersede   (match \"pane\")"));
    assert!(shows(&state, "px-3 Write the pane"));
    assert!(!shows(&state, "Draw the list"));
    let state = go(state, &[Text("/")]);
    assert!(shows(&state, "search: pane"));
    let state = go(state, &[Control('u'), Code(KeyCode::Enter)]);
    assert!(shows(&state, "supersede   * "));
    assert!(shows(&state, "Draw the list"));

    // Space focuses the root; the focus toggle narrows to it.
    let state = go(state, &[Text(" "), Text("f")]);
    assert_eq!(std::fs::read_to_string(&focus).unwrap(), "px-1\n");
    assert!(shows(&state, "supersede   focus "));
    assert!(!shows(&state, "Draw the list"));
    let state = go(state, &[Text("f")]);
    assert!(shows(&state, "Draw the list"));

    // A typed query that does not parse stays open with its error.
    let state = go(
        state,
        &[
            Text(":"),
            Control('u'),
            Text("(image part"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(shows(&state, "expected a set, found the end of the query"));
    let state = go(state, &[Code(KeyCode::Esc)]);

    // One event back is the store before the revise, read-only.
    let state = go(state, &[Text("[")]);
    assert!(shows(&state, "at #6 of #7, read-only"));
    assert!(shows(&state, "px-4 Design the pane"));
    let state = go(state, &[Text("A")]);
    assert!(shows(&state, "time mode is read-only"));
    let state = go(state, &[Text("]")]);
    assert!(shows(&state, "live #7"));

    // The converse create in `part`: a new whole for a claim that has none.
    let state = go(
        state,
        &[
            Text("G"),
            Text("U"),
            Text("Ship the panes"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(shows(&state, "└─ ◉"));
    assert!(shows(&state, "px-5 Ship the panes"));

    // The help pane lists every key; q quits.
    let state = go(state, &[Text("?")]);
    assert!(shows(&state, " keys "));
    assert!(shows(&state, "Ctrl-C"));
    let quit = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(perform(&mut conn, &shell(&focus), state, Input::Key(quit)).is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

// `P` stamps the work's start when its prompt opens (PD44): a tick while
// the person types moves the clock and not the start. The TUI names itself
// as the machine, and the text is the trace and the answer.
#[test]
fn a_typed_prove_records_the_tui_and_when_its_prompt_opened() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-work-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let focus = dir.join("focus");
    std::fs::write(&focus, "").unwrap();
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let claim = store::claim(&mut conn, "a claim").unwrap();
    let state = State::new(
        read(&conn, &focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        1_700_000_000,
    );
    let char = |c: char, modifiers| Input::Key(KeyEvent::new(KeyCode::Char(c), modifiers));
    [
        char('P', KeyModifiers::SHIFT),
        Input::Tick { now: 1_700_000_090 },
        char('d', KeyModifiers::NONE),
        char('o', KeyModifiers::NONE),
        char('n', KeyModifiers::NONE),
        char('e', KeyModifiers::NONE),
        Input::Key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
    ]
    .into_iter()
    .fold(state, |state, input| {
        perform(&mut conn, &shell(&focus), state, input).expect("no input here quits")
    });
    // Each hash read back through the CAS's blobs.
    let row: (String, Vec<u8>, Vec<u8>, Vec<u8>, String, i64, String) = conn
        .query_row(
            "SELECT w.claim, m.content, t.content, a.content, w.\"end\", w.code, w.started
             FROM work w
             JOIN blobs m ON m.hash = w.machine
             JOIN blobs t ON t.hash = w.trace
             JOIN blobs a ON a.hash = w.answer",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        row,
        (
            claim,
            MACHINE.to_vec(),
            b"done".to_vec(),
            b"done".to_vec(),
            "answered".into(),
            0,
            "2023-11-14T22:13:20.000Z".into()
        )
    );
}

// `M` queues the cursor's claim (PD58), and `W` starts `praxis work`, the
// drain, a process of its own (PD51, PD60): what it printed comes back on
// the channel as the drain's end, a folder with no machine refused, which
// leaves the claim queued, and the answer of the folder's one machine is the
// claim's proof, which the drain accepts. The machine answers with its
// parent's pid and process group: `praxis work` leads a group of its own,
// out of reach of what a terminal sends the TUI's.
#[test]
fn m_queues_the_claim_and_w_drains_it_in_the_background() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-run-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let shell = running(&dir, ran, mpsc::channel().0);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, "say who ran you").unwrap();
    let state = State::new(
        read(&conn, &shell.focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
    assert!(shows(&state, &format!("queued {claim}")));
    assert!(shows(&state, &format!("{claim}  open · queued")));
    assert!(shows(&state, "○ ◌"));
    let end = |state: State, conn: &mut store::Connection| {
        let state = perform(conn, &shell, state, key('W')).expect("W does not quit");
        assert!(shows(&state, "draining the queue"));
        let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
        perform(conn, &shell, state, end).expect("an end does not quit")
    };
    let state = end(state, &mut conn);
    assert!(shows(
        &state,
        &format!("praxis: 0 machines in {}", dir.display())
    ));
    assert_eq!(store::snapshot(&conn).unwrap().queued, [claim.clone()]);
    let machine = dir.join(".praxis").join("machines").join("says-who");
    std::fs::write(
        &machine,
        "#!/bin/sh\nprintf '%s %s' \"$PPID\" \"$(ps -o pgid= -p \"$PPID\" | tr -d ' ')\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    let state = end(state, &mut conn);
    assert!(shows(
        &state,
        &format!("{claim}: answered, proved, accepted")
    ));
    // The end re-reads the store: the row's glyph is the true one, and the
    // run used the entry up.
    assert!(shows(&state, "● "));
    assert!(shows(&state, &format!("{claim}  true")));
    let answer = store::proofs(&conn, &store::snapshot(&conn).unwrap())
        .unwrap()
        .get(&claim)
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .unwrap();
    let ids: Vec<&str> = answer.split(' ').collect();
    assert!(
        matches!(ids.as_slice(), [pid, group] if pid == group && !pid.is_empty()),
        "{answer:?}"
    );
    let snapshot = store::snapshot(&conn).unwrap();
    assert_eq!(snapshot.truth, [claim].into());
    assert!(snapshot.queued.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

// Space focuses claims, the selector of many (PD59); `M` queues the focus
// set, in creation order, and the focus stays; one `W` drains both, the
// claim that depends on the other after it, each proved and accepted.
#[test]
fn space_selects_m_queues_the_focus_set_and_one_w_drains_it() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-drain-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let shell = running(&dir, ran, mpsc::channel().0);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let first = store::claim(&mut conn, "say first").unwrap();
    let then = store::compose(
        &mut conn,
        &first,
        &store::Compose {
            claims: vec!["say then".into()],
            deps: vec![(store::Ref::New(0), store::Ref::Existing(first.clone()))],
            ..store::Compose::default()
        },
    )
    .unwrap()
    .concat();
    let machine = dir.join(".praxis").join("machines").join("the-machine");
    std::fs::write(&machine, "#!/bin/sh\nprintf done\n").unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    let state = State::new(
        read(&conn, &shell.focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    let state = [' ', 'j', ' ', 'M', 'W']
        .into_iter()
        .fold(state, |state, c| {
            perform(
                &mut conn,
                &shell,
                state,
                Input::Key(KeyEvent::from(KeyCode::Char(c))),
            )
            .expect("no key here quits")
        });
    assert_eq!(
        store::snapshot(&conn).unwrap().queued,
        [first.clone(), then.clone()]
    );
    let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
    let state = perform(&mut conn, &shell, state, end).expect("an end does not quit");
    assert!(shows(
        &state,
        &format!("{first}: answered, proved, accepted; {then}: answered, proved, accepted")
    ));
    let snapshot = store::snapshot(&conn).unwrap();
    assert_eq!(snapshot.truth, [first.clone(), then.clone()].into());
    assert_eq!(snapshot.proof.len(), 2);
    assert_eq!(
        std::fs::read_to_string(&shell.focus).unwrap(),
        format!("{first}\n{then}\n")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

// The detail pane lists the claim's work, newest first: each execution's id,
// its machine's abbrev (PD47), how long ago it ended, and how. `w`, a read,
// hands the proof's trace to `main` to page. In time mode, the work is what
// had ended by event N, and the proof N's.
#[test]
fn the_detail_pane_lists_the_work_and_w_pages_the_proofs_trace() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-page-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let (page, pages) = mpsc::channel();
    let shell = running(&dir, ran, page);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, "say done").unwrap();
    let state = State::new(
        read(&conn, &shell.focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    let key = |c: char| Input::Key(KeyEvent::from(KeyCode::Char(c)));
    // `w` before any proof.
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(shows(&state, &format!("{claim} has no proof")));
    // Two runs of the folder's one machine, each queued and drained: the
    // first exits 1, the second answers, and the drain accepts it.
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let answers: &[u8] = b"#!/bin/sh\nprintf done\nprintf traced >&2\n";
    let machine = dir.join(".praxis").join("machines").join("the-machine");
    let state = [fails, answers].into_iter().fold(state, |state, script| {
        std::fs::write(&machine, script).unwrap();
        std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
        let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
        let state = perform(&mut conn, &shell, state, key('W')).expect("W does not quit");
        let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
        perform(&mut conn, &shell, state, end).expect("an end does not quit")
    });
    // A tick 125 s on, by the database's clock.
    let now = store::now(&conn).unwrap() as i64 + 125;
    let state =
        perform(&mut conn, &shell, state, Input::Tick { now }).expect("a tick does not quit");
    let rows = [
        format!("#2 {}   2m  answered", store::abbrev(answers)),
        format!("#1 {}   2m  exit 1", store::abbrev(fails)),
    ];
    let mut buf = Buffer::empty(AREA);
    state.render(AREA, &mut buf);
    let shown: Vec<String> = (0..AREA.height)
        .map(|y| {
            (0..AREA.width)
                .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_owned()))
                .collect()
        })
        .collect();
    let at: Vec<Option<usize>> = rows
        .iter()
        .map(|row| shown.iter().position(|line| line.contains(row.as_str())))
        .collect();
    assert!(
        matches!(at.as_slice(), [Some(newer), Some(older)] if newer < older),
        "{shown:#?}"
    );
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"traced".to_vec()));
    // Two events back, past the accept and the prove, is event 1, the claim:
    // no work had ended and no proof stood.
    let state = perform(&mut conn, &shell, state, key('[')).expect("[ does not quit");
    let state = perform(&mut conn, &shell, state, key('[')).expect("[ does not quit");
    assert!(shows(&state, "at #1 of #3, read-only"));
    assert!(rows.iter().all(|row| !shows(&state, row)));
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(shows(&state, &format!("{claim} has no proof")));
    assert!(pages.try_recv().is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

// A claim in flight frames the detail pane in its margin (P49): rounded,
// titled with the spinner, its color alternating with the tick. The pane's
// text stands where it stood before the run, during it, and after it. `w`
// on it follows its live trace (P47); after the run, `w` pages the proof's.
#[test]
fn a_claim_in_flight_frames_the_detail_pane_and_moves_no_text() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-flight-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let (page, pages) = mpsc::channel();
    let shell = running(&dir, ran, page);
    let focus = shell.focus.clone();
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, "say done, slowly").unwrap();
    let machine = dir.join(".praxis").join("machines").join("slow");
    std::fs::write(&machine, "#!/bin/sh\nsleep 2\nprintf done\n").unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Where `text` starts in the drawn frame, as a cell; and the detail
    // pane's frame corner's color, if it has one (the pane starts at 60).
    let look = |state: &State, text: &str| {
        let mut buf = Buffer::empty(AREA);
        state.render(AREA, &mut buf);
        let cells = || (0..AREA.height).flat_map(|y| (0..AREA.width).map(move |x| (x, y)));
        let at = cells().find(|&(x, y)| {
            text.chars().zip(x..).all(|(c, x)| {
                buf.cell((x, y))
                    .is_some_and(|cell| cell.symbol() == c.to_string())
            })
        });
        let corner = cells()
            .filter(|&(x, _)| x >= 60)
            .find_map(|(x, y)| buf.cell((x, y)).filter(|cell| cell.symbol() == "╭"))
            .map(|cell| cell.fg);
        (at, corner)
    };
    let state = State::new(
        read(&conn, &focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    let heading = format!("{claim}  open");
    let (before, none) = look(&state, &heading);
    assert!(before.is_some());
    assert_eq!(none, None);
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
    let state = perform(&mut conn, &shell, state, key('W')).expect("W does not quit");
    // Ticks re-read the store until the run's lease shows.
    let tick = |state: State, conn: &mut store::Connection| {
        std::thread::sleep(Duration::from_millis(50));
        perform(conn, &shell, state, Input::Tick { now: 0 }).expect("a tick does not quit")
    };
    let state = (0..40).fold(state, |state, _| {
        if look(&state, &heading).1.is_some() {
            state
        } else {
            tick(state, &mut conn)
        }
    });
    let (during, first) = look(&state, &heading);
    assert_eq!(during, before);
    assert!(shows(&state, "in flight ─"));
    let state = tick(state, &mut conn);
    let (_, second) = look(&state, &heading);
    assert!(
        matches!(
            [first, second],
            [Some(Color::Cyan), Some(Color::DarkGray)] | [Some(Color::DarkGray), Some(Color::Cyan)]
        ),
        "{first:?} {second:?}"
    );
    let w = Input::Key(KeyEvent::from(KeyCode::Char('w')));
    let state = perform(&mut conn, &shell, state, w.clone()).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Follow(claim.clone()));
    let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
    let state = perform(&mut conn, &shell, state, end).expect("an end does not quit");
    let (after, gone) = look(&state, &format!("{claim}  true"));
    assert_eq!(after, before);
    assert_eq!(gone, None);
    perform(&mut conn, &shell, state, w).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(Vec::new()));
    std::fs::remove_dir_all(&dir).unwrap();
}

// Enter moves a cursor into the detail pane (PD56): `j` and `k` step over its
// rows and pass its gaps, `G` reaches the last row in a window that keeps it
// in view, `w` on a work row pages that work's trace, and Esc gives the keys
// back to the list, where `w` pages the proof's.
#[test]
fn enter_moves_a_cursor_over_the_detail_panes_rows() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-rows-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let (page, pages) = mpsc::channel();
    let shell = running(&dir, ran, page);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, "say a lot").unwrap();
    let state = State::new(
        read(&conn, &shell.focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    );
    let key = |code: KeyCode| Input::Key(KeyEvent::from(code));
    let char = |c: char| key(KeyCode::Char(c));
    // A run that fails, then one whose answer, the proof, is 60 lines long.
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let answers: &[u8] = b"#!/bin/sh\nseq 1 60 | sed 's/^/line /'\nprintf traced >&2\n";
    let machine = dir.join(".praxis").join("machines").join("the-machine");
    let state = [fails, answers].into_iter().fold(state, |state, script| {
        std::fs::write(&machine, script).unwrap();
        std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
        let state = perform(&mut conn, &shell, state, char('M')).expect("M does not quit");
        let state = perform(&mut conn, &shell, state, char('W')).expect("W does not quit");
        let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
        perform(&mut conn, &shell, state, end).expect("an end does not quit")
    });
    // The text of the detail pane's row drawn reversed, if one is.
    let marked = |state: &State| {
        let mut buf = Buffer::empty(AREA);
        state.render(AREA, &mut buf);
        (0..AREA.height).find_map(|y| {
            let cells: Vec<_> = (61..AREA.width).filter_map(|x| buf.cell((x, y))).collect();
            cells
                .iter()
                .any(|cell| cell.modifier.contains(Modifier::REVERSED))
                .then(|| {
                    cells
                        .iter()
                        .map(|cell| cell.symbol())
                        .collect::<String>()
                        .trim()
                        .to_owned()
                })
        })
    };
    let press = |state: State, input: Input, conn: &mut store::Connection| {
        perform(conn, &shell, state, input).expect("no key here quits")
    };
    assert_eq!(marked(&state), None);
    let state = press(state, key(KeyCode::Enter), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.starts_with(&claim)));
    // The blank under the claim's states is a gap; the request is next.
    let state = press(state, char('j'), &mut conn);
    assert_eq!(marked(&state).as_deref(), Some("say a lot"));
    let state = press(state, char('G'), &mut conn);
    assert_eq!(marked(&state).as_deref(), Some("line 60"));
    let state = press(state, char('g'), &mut conn);
    let state = press(state, char('k'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.starts_with(&claim)));
    // Down to the failed run's row; its trace, then the answered run's.
    let state = (0..30).fold(state, |state, _| {
        if marked(&state).is_some_and(|row| row.ends_with("exit 1")) {
            state
        } else {
            press(state, char('j'), &mut conn)
        }
    });
    assert!(marked(&state).is_some_and(|row| row.ends_with("exit 1")));
    let state = press(state, char('w'), &mut conn);
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"failed".to_vec()));
    let state = press(state, char('k'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.ends_with("answered")));
    // Esc: the keys are the list's again, and `w` pages the proof's trace.
    let state = press(state, key(KeyCode::Esc), &mut conn);
    assert_eq!(marked(&state), None);
    press(state, char('w'), &mut conn);
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"traced".to_vec()));
    std::fs::remove_dir_all(&dir).unwrap();
}
