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

fn screen(state: &State) -> String {
    let mut buf = Buffer::empty(AREA);
    state.render(AREA, &mut buf);
    (0..AREA.height)
        .map(|y| {
            (0..AREA.width)
                .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_owned()))
                .chain(["\n".to_owned()])
                .collect::<String>()
        })
        .collect()
}

const MACHINE: &[u8] = b"interface 17\npraxis-tui 3f9a2c\n";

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
    assert!(screen(&state).contains("No claims here. C makes one."));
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

    let state = go(
        state,
        &[Text("C"), Text("Ship the TUI"), Code(KeyCode::Enter)],
    );
    assert!(screen(&state).contains("px-1 Ship the TUI"));
    let state = go(
        state,
        &[Text("N"), Text("Draw the list"), Code(KeyCode::Enter)],
    );
    assert!(screen(&state).contains("└─ ○"));
    let state = go(
        state,
        &[
            Text("k"),
            Text("N"),
            Text("Write the pane"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("├─ ○"));
    assert!(screen(&state).contains("px-3 Write the pane"));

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
    assert!(screen(&state).contains("needed by px-3"));
    let state = go(state, &[Code(KeyCode::Tab), Text("U")]);
    assert!(screen(&state).contains("supersede has no converse create"));
    let state = go(state, &[Code(KeyCode::BackTab)]);

    let state = go(
        state,
        &[Text("P"), Text("a two-pane layout"), Code(KeyCode::Enter)],
    );
    assert!(screen(&state).contains("◉"));
    assert!(screen(&state).contains("a two-pane layout"));
    let state = go(state, &[Text("A")]);
    assert!(screen(&state).contains("● "));

    let state = go(
        state,
        &[
            Text("E"),
            Control('u'),
            Text("Design the two panes"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("◉ px-4"));
    assert!(screen(&state).contains("│ Design the two panes"));
    assert!(screen(&state).contains("proved · stale"));

    let state = go(
        state,
        &[Code(KeyCode::Tab), Code(KeyCode::Tab), Text("g"), Text("A")],
    );
    assert!(screen(&state).contains("unresolved parts block accept"));

    let state = go(state, &[Text("/"), Text("pane"), Code(KeyCode::Enter)]);
    assert!(screen(&state).contains("supersede   (match \"pane\")"));
    assert!(screen(&state).contains("px-3 Write the pane"));
    assert!(!screen(&state).contains("Draw the list"));
    let state = go(state, &[Text("/")]);
    assert!(screen(&state).contains("search: pane"));
    let state = go(state, &[Control('u'), Code(KeyCode::Enter)]);
    assert!(screen(&state).contains("supersede   * "));
    assert!(screen(&state).contains("Draw the list"));

    let state = go(state, &[Text(" "), Text("f")]);
    assert_eq!(std::fs::read_to_string(&focus).unwrap(), "px-1\n");
    assert!(screen(&state).contains("supersede   focus "));
    assert!(!screen(&state).contains("Draw the list"));
    let state = go(state, &[Text("f")]);
    assert!(screen(&state).contains("Draw the list"));

    let state = go(
        state,
        &[
            Text(":"),
            Control('u'),
            Text("(image part"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("expected a set, found the end of the query"));
    let state = go(state, &[Code(KeyCode::Esc)]);

    let state = go(state, &[Text("[")]);
    assert!(screen(&state).contains("at #6 of #7, read-only"));
    assert!(screen(&state).contains("px-4 Design the pane"));
    let state = go(state, &[Text("A")]);
    assert!(screen(&state).contains("time mode is read-only"));
    let state = go(state, &[Text("]")]);
    assert!(screen(&state).contains("live #7"));

    let state = go(
        state,
        &[
            Text("G"),
            Text("U"),
            Text("Ship the panes"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("└─ ◉"));
    assert!(screen(&state).contains("px-5 Ship the panes"));

    let state = go(state, &[Text("?")]);
    assert!(screen(&state).contains(" keys "));
    assert!(screen(&state).contains("Ctrl-C"));
    let quit = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(perform(&mut conn, &shell(&focus), state, Input::Key(quit)).is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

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
    assert!(screen(&state).contains(&format!("queued {claim}")));
    assert!(screen(&state).contains(&format!("{claim}  open · queued")));
    assert!(screen(&state).contains("○ ◌"));
    let end = |state: State, conn: &mut store::Connection| {
        let state = perform(conn, &shell, state, key('W')).expect("W does not quit");
        assert!(screen(&state).contains("draining the queue"));
        let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
        perform(conn, &shell, state, end).expect("an end does not quit")
    };
    let state = end(state, &mut conn);
    assert!(screen(&state).contains(&format!("praxis: 0 machines in {}", dir.display())));
    assert_eq!(store::snapshot(&conn).unwrap().queued, [claim.clone()]);
    let machine = dir.join(".praxis").join("machines").join("says-who");
    std::fs::write(
        &machine,
        "#!/bin/sh\nprintf '%s %s' \"$PPID\" \"$(/usr/bin/python3 -c 'import os, sys; print(os.getpgid(int(sys.argv[1])))' \"$PPID\")\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
    let state = end(state, &mut conn);
    assert!(screen(&state).contains(&format!("{claim}: answered, proved, accepted")));
    assert!(screen(&state).contains("● "));
    assert!(screen(&state).contains(&format!("{claim}  true")));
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
    assert!(screen(&state).contains(&format!(
        "{first}: answered, proved, accepted; {then}: answered, proved, accepted"
    )));
    let snapshot = store::snapshot(&conn).unwrap();
    assert_eq!(snapshot.truth, [first.clone(), then.clone()].into());
    assert_eq!(snapshot.proof.len(), 2);
    assert_eq!(
        std::fs::read_to_string(&shell.focus).unwrap(),
        format!("{first}\n{then}\n")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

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
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains(&format!("{claim} has no proof")));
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
    let state = perform(&mut conn, &shell, state, key('[')).expect("[ does not quit");
    let state = perform(&mut conn, &shell, state, key('[')).expect("[ does not quit");
    assert!(screen(&state).contains("at #1 of #3, read-only"));
    assert!(rows.iter().all(|row| !screen(&state).contains(row)));
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains(&format!("{claim} has no proof")));
    assert!(pages.try_recv().is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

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
    assert!(screen(&state).contains("in flight ─"));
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
    let state = press(state, char('j'), &mut conn);
    assert_eq!(marked(&state).as_deref(), Some("say a lot"));
    let state = press(state, char('G'), &mut conn);
    assert_eq!(marked(&state).as_deref(), Some("line 60"));
    let state = press(state, char('g'), &mut conn);
    let state = press(state, char('k'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.starts_with(&claim)));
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
    let state = press(state, key(KeyCode::Esc), &mut conn);
    assert_eq!(marked(&state), None);
    press(state, char('w'), &mut conn);
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"traced".to_vec()));
    std::fs::remove_dir_all(&dir).unwrap();
}
