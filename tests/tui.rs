#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, Page, State, Time};
use praxis_core::{Detail, Execution, Interface, Name, Of, Parts, Place, Point, Store};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::Widget;
use sha2::{Digest, Sha256};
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

fn store(dir: &Path) -> Store {
    dir.exists().then(|| std::fs::remove_dir_all(dir).unwrap());
    let store = praxis_core::open(Place::At(dir)).unwrap();
    std::fs::create_dir_all(store.dir.join("machines")).unwrap();
    std::fs::write(store.dir.join("focus"), "").unwrap();
    store
}

fn shell(store: &Store, page: mpsc::Sender<Page>) -> Shell {
    let root = store.dir.parent().unwrap().to_owned();
    Shell {
        praxis: Path::new(env!("CARGO_BIN_EXE_praxis")).to_owned(),
        home: root.clone(),
        root,
        focus: store.dir.join("focus"),
        by: Interface {
            name: "tui".to_owned(),
            abbrev: "3f9a2c".to_owned(),
            client: None,
        },
        page,
    }
}

fn stated(text: &str) -> Parts {
    Parts {
        statement: text.as_bytes().to_vec(),
        ..Parts::default()
    }
}

fn script(store: &Store, name: &str, bytes: &[u8]) {
    let machine = store.dir.join("machines").join(name);
    std::fs::write(&machine, bytes).unwrap();
    std::fs::set_permissions(&machine, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn opened(store: &Store, focus: &Path) -> State {
    State::new(
        read(store, focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    )
}

fn executions(store: &Store) -> Vec<(String, Execution)> {
    praxis_core::at(store, Point::Live, &|_| true)
        .unwrap()
        .events
        .into_iter()
        .filter_map(|event| match event.detail {
            Detail::Execute(execution) => Some((event.claim, execution)),
            Detail::Claim(_) | Detail::Revise { .. } => None,
        })
        .collect()
}

fn traced(store: &Store, execution: &Execution) -> Vec<u8> {
    let mut bytes = Vec::new();
    praxis_core::trace(
        store,
        &Of::Execution(execution.id.clone()),
        Duration::from_millis(50),
        &mut bytes,
    )
    .unwrap();
    bytes
}

fn settled(store: &mut Store, shell: &Shell, state: State) -> Result<State, String> {
    match (0..200).try_fold(state, |state, _| {
        std::thread::sleep(Duration::from_millis(50));
        let graph = praxis_core::at(store, Point::Live, &|_| true).unwrap();
        let read =
            perform(store, shell, state, Input::Tick { now: 0 }).expect("a tick does not quit");
        if graph.queued.is_empty() && graph.leased.is_empty() {
            Err(read)
        } else {
            Ok(read)
        }
    }) {
        Err(settled) => Ok(settled),
        Ok(state) => Err(format!(
            "reconciliation did not settle:\n{}",
            screen(&state)
        )),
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
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-session-{}", std::process::id())));
    let shell = shell(&store, mpsc::channel().0);
    let focus = shell.focus.clone();
    let state = opened(&store, &focus);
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
                perform(&mut store, &shell, state, Input::Key(key)).expect("no key here quits")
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
    assert!(perform(&mut store, &shell, state, Input::Key(quit)).is_none());
}

#[test]
fn an_accept_is_the_tuis_execution_exiting_0() {
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-accept-{}", std::process::id())));
    let shell = shell(&store, mpsc::channel().0);
    let claim = praxis_core::claim(&mut store, &stated("a claim")).unwrap();
    let state = opened(&store, &shell.focus);
    let accept = Input::Key(KeyEvent::new(KeyCode::Char('A'), KeyModifiers::SHIFT));
    perform(&mut store, &shell, state, accept).expect("A does not quit");
    let [(on, execution)]: [(String, Execution); 1] = executions(&store).try_into().unwrap();
    assert_eq!((on, execution.code), (claim, 0));
    assert_eq!(
        execution.work.machine,
        Sha256::digest(b"interface 10\ntui 3f9a2c\n")
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
}

#[test]
fn m_queues_the_claim_and_w_reconciles_it_in_a_process_of_its_own() {
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-work-{}", std::process::id())));
    let shell = shell(&store, mpsc::channel().0);
    let claim = praxis_core::claim(&mut store, &stated("say who started you")).unwrap();
    let state = opened(&store, &shell.focus);
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut store, &shell, state, key('M')).expect("M does not quit");
    assert!(screen(&state).contains("no machine in"));
    assert!(
        praxis_core::at(&store, Point::Live, &|_| true)
            .unwrap()
            .queued
            .is_empty()
    );
    script(
        &store,
        "says-who",
        b"#!/bin/sh\nprintf '%s %s' \"$PPID\" \"$(/usr/bin/python3 -c 'import os, sys; print(os.getpgid(int(sys.argv[1])))' \"$PPID\")\" >&2\n",
    );
    let state = perform(&mut store, &shell, state, key('M')).expect("M does not quit");
    assert!(screen(&state).contains("queued px-1"));
    assert!(screen(&state).contains("px-1  not accepted · queued"));
    assert!(screen(&state).contains("not accepted queued px-1 say who started you"));
    let state = perform(&mut store, &shell, state, key('W')).expect("W does not quit");
    assert!(screen(&state).contains("reconciling"));
    let state = settled(&mut store, &shell, state).unwrap();
    assert!(screen(&state).contains("px-1  accepted"));
    let [(on, execution)]: [(String, Execution); 1] = executions(&store).try_into().unwrap();
    assert_eq!(on, claim);
    let trace = String::from_utf8(traced(&store, &execution)).unwrap();
    let ids: Vec<&str> = trace.split(' ').collect();
    assert!(
        matches!(ids.as_slice(), [pid, group] if pid == group && !pid.is_empty()),
        "the machine's parent leads its own process group: {trace:?}"
    );
}

#[test]
fn space_selects_m_queues_the_focus_set_and_one_w_reconciles_it() {
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-focus-{}", std::process::id())));
    let shell = shell(&store, mpsc::channel().0);
    let first = praxis_core::claim(&mut store, &stated("say first")).unwrap();
    let then = praxis_core::claim(&mut store, &stated("say then")).unwrap();
    script(&store, "the-machine", b"#!/bin/sh\nprintf done\n");
    let machine = praxis_core::at(&store, Point::Live, &|_| true)
        .unwrap()
        .machines
        .into_keys()
        .next()
        .unwrap();
    let focus = shell.focus.clone();
    let state = [' ', 'j', ' ', 'M']
        .into_iter()
        .fold(opened(&store, &focus), |state, c| {
            perform(
                &mut store,
                &shell,
                state,
                Input::Key(KeyEvent::from(KeyCode::Char(c))),
            )
            .expect("no key here quits")
        });
    assert_eq!(
        praxis_core::at(&store, Point::Live, &|_| true)
            .unwrap()
            .queued,
        [
            (first.clone(), machine.clone()),
            (then.clone(), machine.clone())
        ]
    );
    let reconcile = Input::Key(KeyEvent::from(KeyCode::Char('W')));
    let state = perform(&mut store, &shell, state, reconcile).expect("W does not quit");
    let state = settled(&mut store, &shell, state).unwrap();
    assert!(
        screen(&state).contains("accepted     focus px-1 say first"),
        "{}",
        screen(&state)
    );
    assert_eq!(
        praxis_core::at(&store, Point::Live, &|_| true)
            .unwrap()
            .accepted,
        [first.clone(), then.clone()].into()
    );
    assert_eq!(
        std::fs::read_to_string(&focus)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
        [first, then].into()
    );
}

#[test]
fn the_detail_pane_lists_the_executions_and_w_pages_a_trace() {
    let (page, pages) = mpsc::channel();
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-page-{}", std::process::id())));
    let shell = shell(&store, page);
    praxis_core::claim(&mut store, &stated("say done")).unwrap();
    let state = opened(&store, &shell.focus);
    let key = |c: char| Input::Key(KeyEvent::from(KeyCode::Char(c)));
    let state = perform(&mut store, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains("px-1 has no execution"));
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let accepts: &[u8] = b"#!/bin/sh\nprintf done\nprintf traced >&2\n";
    let state = [fails, accepts].into_iter().fold(state, |state, bytes| {
        script(&store, "the-machine", bytes);
        let state = perform(&mut store, &shell, state, key('M')).expect("M does not quit");
        let state = perform(&mut store, &shell, state, key('W')).expect("W does not quit");
        settled(&mut store, &shell, state).unwrap()
    });
    let [(_, failed), (_, accepted)]: [(String, Execution); 2] =
        executions(&store).try_into().unwrap();
    assert_eq!(
        (traced(&store, &failed), traced(&store, &accepted)),
        (b"failed".to_vec(), b"traced".to_vec())
    );
    let now = i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap()
        + 125;
    let state =
        perform(&mut store, &shell, state, Input::Tick { now }).expect("a tick does not quit");
    let rows = [
        format!("#3 {}   2m  accepted", praxis::abbrev(accepts)),
        format!("#2 {}   2m  exit 1", praxis::abbrev(fails)),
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
    let state = perform(&mut store, &shell, state, key('w')).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Execution(accepted.id));
    let state = perform(&mut store, &shell, state, key('[')).expect("[ does not quit");
    let state = perform(&mut store, &shell, state, key('w')).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Execution(failed.id));
    let state = perform(&mut store, &shell, state, key('[')).expect("[ does not quit");
    assert!(screen(&state).contains("at #1 of #3, read-only"));
    assert!(rows.iter().all(|row| !screen(&state).contains(row)));
    let state = perform(&mut store, &shell, state, key('w')).expect("w does not quit");
    assert!(screen(&state).contains("px-1 has no execution"));
    assert!(pages.try_recv().is_err());
}

#[test]
fn a_claim_in_flight_frames_the_detail_pane_and_moves_no_text() {
    let (page, pages) = mpsc::channel();
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-flight-{}", std::process::id())));
    let shell = shell(&store, page);
    let claim = praxis_core::claim(&mut store, &stated("say done, slowly")).unwrap();
    script(&store, "slow", b"#!/bin/sh\nsleep 2\nprintf done\n");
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
    let state = opened(&store, &shell.focus);
    let heading = "px-1  not accepted";
    let (before, none) = look(&state, heading);
    assert!(before.is_some());
    assert_eq!(none, None);
    let key = |c: char| Input::Key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::SHIFT));
    let state = perform(&mut store, &shell, state, key('M')).expect("M does not quit");
    let state = perform(&mut store, &shell, state, key('W')).expect("W does not quit");
    let tick = |state: State, store: &mut Store| {
        std::thread::sleep(Duration::from_millis(50));
        perform(store, &shell, state, Input::Tick { now: 0 }).expect("a tick does not quit")
    };
    let state = (0..40).fold(state, |state, _| {
        if look(&state, heading).1.is_some() {
            state
        } else {
            tick(state, &mut store)
        }
    });
    let (during, first) = look(&state, heading);
    assert_eq!(during, before);
    assert!(screen(&state).contains("in flight ─"));
    assert!(screen(&state).contains("px-1  not accepted · in flight"));
    let state = tick(state, &mut store);
    let (_, second) = look(&state, heading);
    assert!(
        matches!(
            [first, second],
            [Some(Color::Cyan), Some(Color::DarkGray)] | [Some(Color::DarkGray), Some(Color::Cyan)]
        ),
        "{first:?} {second:?}"
    );
    let w = Input::Key(KeyEvent::from(KeyCode::Char('w')));
    let state = perform(&mut store, &shell, state, w.clone()).expect("w does not quit");
    assert_eq!(pages.try_recv().unwrap(), Page::Follow(claim));
    let state = settled(&mut store, &shell, state).unwrap();
    let (after, gone) = look(&state, "px-1  accepted");
    assert_eq!(after, before);
    assert_eq!(gone, None);
    perform(&mut store, &shell, state, w).expect("w does not quit");
    let [(_, execution)]: [(String, Execution); 1] = executions(&store).try_into().unwrap();
    assert_eq!(pages.try_recv().unwrap(), Page::Execution(execution.id));
}

#[test]
fn enter_moves_a_cursor_over_the_detail_panes_rows() {
    let (page, pages) = mpsc::channel();
    let mut store =
        store(&std::env::temp_dir().join(format!("praxis-tui-rows-{}", std::process::id())));
    let shell = shell(&store, page);
    praxis_core::claim(&mut store, &stated("say a lot")).unwrap();
    let state = opened(&store, &shell.focus);
    let key = |code: KeyCode| Input::Key(KeyEvent::from(code));
    let char = |c: char| key(KeyCode::Char(c));
    let fails: &[u8] = b"#!/bin/sh\nprintf failed >&2\nexit 1\n";
    let accepts: &[u8] = b"#!/bin/sh\nprintf done\nprintf traced >&2\n";
    let state = [fails, accepts].into_iter().fold(state, |state, bytes| {
        script(&store, "the-machine", bytes);
        let state = perform(&mut store, &shell, state, char('M')).expect("M does not quit");
        let state = perform(&mut store, &shell, state, char('W')).expect("W does not quit");
        settled(&mut store, &shell, state).unwrap()
    });
    let [(_, failed), (_, accepted)]: [(String, Execution); 2] =
        executions(&store).try_into().unwrap();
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
    let press = |state: State, input: Input, store: &mut Store| {
        perform(store, &shell, state, input).expect("no key here quits")
    };
    assert_eq!(marked(&state), None);
    let state = press(state, key(KeyCode::Enter), &mut store);
    assert!(marked(&state).is_some_and(|row| row.starts_with("px-1")));
    let state = press(state, char('j'), &mut store);
    assert_eq!(marked(&state).as_deref(), Some("say a lot"));
    let state = press(state, char('G'), &mut store);
    assert!(marked(&state).is_some_and(|row| row.ends_with("exit 1")));
    let state = press(state, char('w'), &mut store);
    assert_eq!(pages.try_recv().unwrap(), Page::Execution(failed.id));
    let state = press(state, char('k'), &mut store);
    assert!(marked(&state).is_some_and(|row| row.ends_with("accepted")));
    let state = press(state, char('g'), &mut store);
    let state = press(state, char('k'), &mut store);
    assert!(marked(&state).is_some_and(|row| row.starts_with("px-1")));
    let state = press(state, key(KeyCode::Esc), &mut store);
    assert_eq!(marked(&state), None);
    press(state, char('w'), &mut store);
    assert_eq!(pages.try_recv().unwrap(), Page::Execution(accepted.id));
}
