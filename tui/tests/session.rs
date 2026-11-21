#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::Name;
use praxis_core::standing;
use praxis_core::store::{self, Connection, Detail, Execution, Parts};
use praxis_tui::shell::{Shell, perform, read};
use praxis_tui::{Input, Page, State, Time};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::Widget;
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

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

fn stated(text: &str) -> Parts {
    Parts {
        statement: text.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn script(dir: &Path, name: &str, bytes: &[u8]) {
    let machine = dir.join(".praxis").join("machines").join(name);
    std::fs::write(&machine, bytes).unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn opened(conn: &Connection, focus: &Path) -> State {
    State::new(
        read(conn, focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    )
}

fn executed(conn: &Connection) -> (String, Execution) {
    store::log(conn)
        .unwrap()
        .into_iter()
        .rev()
        .find_map(|event| match event.detail {
            Detail::Execute(execution) => Some((event.claim, execution)),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .unwrap()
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
    let state = opened(&conn, &focus);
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
    assert!(screen(&state).contains("not accepted px-1 Ship the TUI"));
    let state = go(
        state,
        &[Text("C"), Text("Draw the list"), Code(KeyCode::Enter)],
    );
    assert!(screen(&state).contains("px-2  not accepted"));
    let state = go(state, &[Text("A")]);
    assert!(screen(&state).contains("accepted     px-2 Draw the list"));
    assert!(screen(&state).contains("px-2  accepted"));

    let state = go(
        state,
        &[
            Text("E"),
            Control('u'),
            Text("Draw the rows"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("accepted     px-2 Draw the list"));
    assert!(screen(&state).contains("not accepted px-3 Draw the rows"));
    let state = go(state, &[Text("A")]);
    assert!(!screen(&state).contains("px-2 Draw the list"));
    assert!(screen(&state).contains("accepted     px-3 Draw the rows"));
    assert!(screen(&state).contains("revise  of px-2"));

    let state = go(state, &[Code(KeyCode::Tab), Text(">")]);
    assert!(screen(&state).contains("(union \"px-3\" (image (closure premise) \"px-3\"))"));
    let state = go(state, &[Code(KeyCode::Esc), Code(KeyCode::BackTab)]);

    let state = go(state, &[Text("/"), Text("rows"), Code(KeyCode::Enter)]);
    assert!(screen(&state).contains("premise   (match \"rows\")"));
    assert!(screen(&state).contains("px-3 Draw the rows"));
    assert!(!screen(&state).contains("Ship the TUI"));
    let state = go(state, &[Text("/")]);
    assert!(screen(&state).contains("search: rows"));
    let state = go(state, &[Control('u'), Code(KeyCode::Enter)]);
    assert!(screen(&state).contains("premise   * "));
    assert!(screen(&state).contains("Ship the TUI"));

    let state = go(state, &[Text(" "), Text("f")]);
    assert_eq!(
        std::fs::read_to_string(&focus).unwrap(),
        format!("{}\n", stated("Draw the rows").id())
    );
    assert!(screen(&state).contains("premise   focus "));
    assert!(!screen(&state).contains("Ship the TUI"));
    let state = go(state, &[Text("f")]);
    assert!(screen(&state).contains("Ship the TUI"));

    let state = go(
        state,
        &[
            Text(":"),
            Control('u'),
            Text("(image premise"),
            Code(KeyCode::Enter),
        ],
    );
    assert!(screen(&state).contains("expected a set, found the end of the query"));
    let state = go(state, &[Code(KeyCode::Esc)]);

    let state = go(state, &[Text("[")]);
    assert!(screen(&state).contains("at #5 of #6, read-only"));
    assert!(screen(&state).contains("not accepted focus px-3 Draw the rows"));
    let state = go(state, &[Text("A")]);
    assert!(screen(&state).contains("time mode is read-only"));
    let state = go(state, &[Text("]")]);
    assert!(screen(&state).contains("live #6"));

    let state = go(state, &[Text("?")]);
    assert!(screen(&state).contains(" keys "));
    assert!(screen(&state).contains("Ctrl-C"));
    let quit = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(perform(&mut conn, &shell(&focus), state, Input::Key(quit)).is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_accept_is_the_tuis_execution_exiting_0() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-accept-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let focus = dir.join("focus");
    std::fs::write(&focus, "").unwrap();
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let claim = store::claim(&mut conn, &stated("a claim")).unwrap();
    let state = opened(&conn, &focus);
    let accept = Input::Key(KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT));
    perform(&mut conn, &shell(&focus), state, accept).expect("A does not quit");
    let (on, execution) = executed(&conn);
    assert_eq!((on, execution.code), (claim, 0));
    assert_eq!(
        store::blob(&conn, &execution.work.machine).unwrap(),
        MACHINE
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn m_queues_the_claim_and_w_reconciles_it_in_the_background() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-run-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let shell = running(&dir, ran, mpsc::channel().0);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, &stated("say who ran you")).unwrap();
    let state = opened(&conn, &shell.focus);
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
    assert!(screen(&state).contains("no machine in"));
    assert!(store::live(&conn).unwrap().queued.is_empty());
    script(
        &dir,
        "says-who",
        b"#!/bin/sh\nprintf '%s %s' \"$PPID\" \"$(/usr/bin/python3 -c 'import os, sys; print(os.getpgid(int(sys.argv[1])))' \"$PPID\")\"\n",
    );
    let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
    assert!(screen(&state).contains("queued px-1"));
    assert!(screen(&state).contains("px-1  not accepted · queued"));
    assert!(screen(&state).contains("not accepted queued px-1 say who ran you"));
    let state = perform(&mut conn, &shell, state, key('W')).expect("W does not quit");
    assert!(screen(&state).contains("reconciling"));
    let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
    let state = perform(&mut conn, &shell, state, end).expect("an end does not quit");
    assert!(screen(&state).contains("px-1 says-who: accepted"));
    assert!(screen(&state).contains("px-1  accepted"));
    let (on, execution) = executed(&conn);
    assert_eq!(on, claim);
    let answer = String::from_utf8(store::blob(&conn, &execution.work.answer).unwrap()).unwrap();
    let ids: Vec<&str> = answer.split(' ').collect();
    assert!(
        matches!(ids.as_slice(), [pid, group] if pid == group && !pid.is_empty()),
        "{answer:?}"
    );
    assert!(store::live(&conn).unwrap().queued.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn space_selects_m_queues_the_focus_set_and_one_w_reconciles_it() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-drain-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let shell = running(&dir, ran, mpsc::channel().0);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let first = store::claim(&mut conn, &stated("say first")).unwrap();
    let then = store::claim(&mut conn, &stated("say then")).unwrap();
    script(&dir, "the-machine", b"#!/bin/sh\nprintf done\n");
    let machine = store::Hash::of(b"#!/bin/sh\nprintf done\n").to_string();
    let state = [' ', 'j', ' ', 'M']
        .into_iter()
        .fold(opened(&conn, &shell.focus), |state, c| {
            perform(
                &mut conn,
                &shell,
                state,
                Input::Key(KeyEvent::from(KeyCode::Char(c))),
            )
            .expect("no key here quits")
        });
    assert_eq!(
        store::live(&conn).unwrap().queued,
        [
            (first.clone(), machine.clone()),
            (then.clone(), machine.clone())
        ]
    );
    let reconcile = Input::Key(KeyEvent::from(KeyCode::Char('W')));
    let state = perform(&mut conn, &shell, state, reconcile).expect("W does not quit");
    let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
    let state = perform(&mut conn, &shell, state, end).expect("an end does not quit");
    assert!(
        screen(&state).contains("px-1 the-machine: accepted; px-2 the-machine: accepted"),
        "{}",
        screen(&state)
    );
    assert_eq!(
        standing::at(&store::log(&conn).unwrap(), i64::MAX, &|_| true).accepted,
        [first.clone(), then.clone()].into()
    );
    assert_eq!(
        std::fs::read_to_string(&shell.focus)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
        [first, then].into()
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_detail_pane_lists_the_executions_and_w_pages_a_trace() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-page-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let (page, pages) = mpsc::channel();
    let shell = running(&dir, ran, page);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    store::claim(&mut conn, &stated("say done")).unwrap();
    let state = opened(&conn, &shell.focus);
    let key = |c: char| Input::Key(KeyEvent::from(KeyCode::Char(c)));
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains("px-1 has no execution"));
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let accepts: &[u8] = b"#!/bin/sh\nprintf done\nprintf traced >&2\n";
    let state = [fails, accepts].into_iter().fold(state, |state, bytes| {
        script(&dir, "the-machine", bytes);
        let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
        let state = perform(&mut conn, &shell, state, key('W')).expect("W does not quit");
        let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
        perform(&mut conn, &shell, state, end).expect("an end does not quit")
    });
    let now = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap()
        + 125;
    let state =
        perform(&mut conn, &shell, state, Input::Tick { now }).expect("a tick does not quit");
    let rows = [
        format!("#3 {}   2m  accepted", store::abbrev(accepts)),
        format!("#2 {}   2m  exit 1", store::abbrev(fails)),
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
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"failed".to_vec()));
    let state = perform(&mut conn, &shell, state, key('[')).expect("[ does not quit");
    assert!(screen(&state).contains("at #1 of #3, read-only"));
    assert!(rows.iter().all(|row| !screen(&state).contains(row)));
    let state = perform(&mut conn, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains("px-1 has no execution"));
    assert!(pages.try_recv().is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_claim_in_flight_frames_the_detail_pane_and_moves_no_text() {
    let dir = std::env::temp_dir().join(format!("praxis-tui-flight-{}", std::process::id()));
    let (ran, ends) = mpsc::channel();
    let (page, pages) = mpsc::channel();
    let shell = running(&dir, ran, page);
    let mut conn = store::open(&dir.join(".praxis").join("praxis.db")).unwrap();
    let claim = store::claim(&mut conn, &stated("say done, slowly")).unwrap();
    script(&dir, "slow", b"#!/bin/sh\nsleep 2\nprintf done\n");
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
    let state = opened(&conn, &shell.focus);
    let heading = "px-1  not accepted";
    let (before, none) = look(&state, heading);
    assert!(before.is_some());
    assert_eq!(none, None);
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut conn, &shell, state, key('M')).expect("M does not quit");
    let state = perform(&mut conn, &shell, state, key('W')).expect("W does not quit");
    let tick = |state: State, conn: &mut Connection| {
        std::thread::sleep(Duration::from_millis(50));
        perform(conn, &shell, state, Input::Tick { now: 0 }).expect("a tick does not quit")
    };
    let state = (0..40).fold(state, |state, _| {
        if look(&state, heading).1.is_some() {
            state
        } else {
            tick(state, &mut conn)
        }
    });
    let (during, first) = look(&state, heading);
    assert_eq!(during, before);
    assert!(screen(&state).contains("in flight ─"));
    assert!(screen(&state).contains("px-1  not accepted · in flight"));
    let state = tick(state, &mut conn);
    let (_, second) = look(&state, heading);
    assert!(
        matches!(
            [first, second],
            [Some(Color::Cyan), Some(Color::DarkGray)] | [Some(Color::DarkGray), Some(Color::Cyan)]
        ),
        "{first:?} {second:?}"
    );
    let w = Input::Key(KeyEvent::from(KeyCode::Char('w')));
    let state = perform(&mut conn, &shell, state, w.clone()).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Follow(claim));
    let end = ends.recv_timeout(Duration::from_secs(10)).unwrap();
    let state = perform(&mut conn, &shell, state, end).expect("an end does not quit");
    let (after, gone) = look(&state, "px-1  accepted");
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
    store::claim(&mut conn, &stated("say a lot")).unwrap();
    let state = opened(&conn, &shell.focus);
    let key = |code: KeyCode| Input::Key(KeyEvent::from(code));
    let char = |c: char| key(KeyCode::Char(c));
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let accepts: &[u8] = b"#!/bin/sh\nprintf done\nprintf traced >&2\n";
    let state = [fails, accepts].into_iter().fold(state, |state, bytes| {
        script(&dir, "the-machine", bytes);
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
    let press = |state: State, input: Input, conn: &mut Connection| {
        perform(conn, &shell, state, input).expect("no key here quits")
    };
    assert_eq!(marked(&state), None);
    let state = press(state, key(KeyCode::Enter), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.starts_with("px-1")));
    let state = press(state, char('j'), &mut conn);
    assert_eq!(marked(&state).as_deref(), Some("say a lot"));
    let state = press(state, char('G'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.ends_with("exit 1")));
    let state = press(state, char('w'), &mut conn);
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"failed".to_vec()));
    let state = press(state, char('k'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.ends_with("accepted")));
    let state = press(state, char('g'), &mut conn);
    let state = press(state, char('k'), &mut conn);
    assert!(marked(&state).is_some_and(|row| row.starts_with("px-1")));
    let state = press(state, key(KeyCode::Esc), &mut conn);
    assert_eq!(marked(&state), None);
    press(state, char('w'), &mut conn);
    assert_eq!(pages.try_recv().unwrap(), Page::Bytes(b"traced".to_vec()));
    std::fs::remove_dir_all(&dir).unwrap();
}
