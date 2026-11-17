#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::Name;
use praxis_core::store::{self, Compose, Connection, Ref};
use praxis_tui::shell::{Shell, perform, read};
use praxis_tui::{Input, State, Time};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

fn area(width: u16) -> Rect {
    Rect {
        x: 0,
        y: 0,
        width,
        height: 30,
    }
}

fn frame(state: &State, area: Rect) -> Buffer {
    let mut buf = Buffer::empty(area);
    state.render(area, &mut buf);
    buf
}

fn lines(buf: &Buffer) -> Vec<String> {
    (0..buf.area.height)
        .map(|y| {
            (0..buf.area.width)
                .filter_map(|x| buf.cell((x, y)).map(|cell| cell.symbol().to_owned()))
                .collect()
        })
        .collect()
}

fn bar(state: &State, width: u16) -> String {
    lines(&frame(state, area(width)))
        .into_iter()
        .next()
        .unwrap()
}

fn store(name: &str, parts: usize) -> (Connection, PathBuf) {
    let dir = std::env::temp_dir().join(format!("praxis-tui-view-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let focus = dir.join("focus");
    std::fs::write(&focus, "").unwrap();
    let mut conn = store::open(Path::new(":memory:")).unwrap();
    let root = store::claim(&mut conn, "Ship the TUI").unwrap();
    store::compose(
        &mut conn,
        &root,
        &Compose {
            claims: (0..parts).map(|n| format!("part {n}")).collect(),
            parts: (0..parts)
                .map(|n| (Ref::New(n), Ref::Existing(root.clone())))
                .collect(),
            ..Compose::default()
        },
    )
    .unwrap();
    (conn, focus)
}

fn home(conn: &Connection, focus: &Path) -> State {
    State::new(
        read(conn, focus, Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    )
}

fn plain(text: &str) -> Vec<KeyEvent> {
    text.chars()
        .map(|c| KeyEvent::from(KeyCode::Char(c)))
        .collect()
}

fn press(conn: &mut Connection, focus: &Path, state: State, keys: &[KeyEvent]) -> State {
    let shell = Shell {
        praxis: focus.with_file_name("praxis"),
        root: focus.with_file_name("root"),
        home: focus.with_file_name("home"),
        focus: focus.to_owned(),
        machine: b"a test".to_vec(),
        ran: mpsc::channel().0,
        page: mpsc::channel().0,
    };
    keys.iter().fold(state, |state, key| {
        perform(conn, &shell, state, Input::Key(*key)).expect("no key here quits")
    })
}

#[test]
fn a_blank_flag_takes_no_color() {
    let (conn, focus) = store("flag", 0);
    let buf = frame(&home(&conn, &focus), area(120));
    let colored: Vec<(usize, Color)> = (0..120)
        .filter_map(|x| buf.cell((x, 1)))
        .enumerate()
        .filter(|(_, cell)| {
            cell.symbol() == " "
                && [Color::Cyan, Color::Yellow, Color::Red, Color::Magenta].contains(&cell.fg)
        })
        .map(|(x, cell)| (x, cell.fg))
        .collect();
    assert!(
        lines(&buf)
            .get(1)
            .is_some_and(|row| row.contains("px-1 Ship the TUI"))
    );
    assert_eq!(colored, []);
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn the_detail_pane_lists_ids_in_creation_order() {
    let (conn, focus) = store("ids", 9);
    let shown = lines(&frame(&home(&conn, &focus), area(200)));
    assert!(
        shown
            .iter()
            .any(|line| line.contains("has part px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10")),
        "{shown:#?}"
    );
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn time_mode_prints_the_event_at_n_beside_the_query() {
    let (mut conn, focus) = store("time", 9);
    store::prove(&mut conn, "px-2", b"a test", b"drawn", 0.0).unwrap();
    store::accept(&mut conn, "px-2").unwrap();
    store::prove(&mut conn, "px-3", b"a test", b"drawn", 0.0).unwrap();
    let state = home(&conn, &focus);
    let state = press(&mut conn, &focus, state, &plain("["));
    assert!(
        bar(&state, 200).ends_with("at #4 of #5, read-only accept px-2"),
        "{}",
        bar(&state, 200)
    );
    let state = press(&mut conn, &focus, state, &plain("[["));
    assert!(
        bar(&state, 200).ends_with(
            "at #2 of #5, read-only compose px-1 + px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 \
             px-10 · px-2 px-3 px-4 px-5 px-6 px-7 px-8 px-9 px-10 part of px-1"
        ),
        "{}",
        bar(&state, 200)
    );
    assert!(
        bar(&state, 80).starts_with(" part  dep  supersede   * at #2 of #5, read-only compose"),
        "{}",
        bar(&state, 80)
    );
    let state = press(&mut conn, &focus, state, &plain("["));
    assert!(bar(&state, 200).ends_with("at #1 of #5, read-only claim px-1 Ship the TUI"));
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn the_help_pane_sits_under_the_list() {
    let (mut conn, focus) = store("help", 1);
    let state = home(&conn, &focus);
    let state = press(&mut conn, &focus, state, &plain("?"));
    let shown = lines(&frame(&state, area(120)));
    let keys = shown
        .iter()
        .position(|line| line.starts_with(" keys "))
        .expect("a rule titled keys at the left edge");
    let list = shown
        .iter()
        .position(|line| line.contains("px-2 part 0"))
        .expect("the list's rows");
    assert!(list < keys, "{shown:#?}");
    assert!(shown.iter().skip(keys).any(|line| line.contains("Ctrl-C")));
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn the_help_pane_follows_shift_once_the_terminal_reports_it() {
    let (mut conn, focus) = store("shift", 0);
    let key = |code, kind| KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind);
    let shift = |kind| {
        KeyEvent::new_with_kind(
            KeyCode::Modifier(ModifierKeyCode::LeftShift),
            KeyModifiers::SHIFT,
            kind,
        )
    };
    let pane = |state: &State| -> String {
        lines(&frame(state, area(120)))
            .into_iter()
            .skip_while(|line| !line.starts_with(" keys"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let state = home(&conn, &focus);
    let state = press(&mut conn, &focus, state, &plain("?"));
    let all = pane(&state);
    assert!(all.starts_with(" keys ─"), "{all}");
    assert!(all.contains("next claim or row") && all.contains("new claim, on its own"));
    let state = press(
        &mut conn,
        &focus,
        state,
        &[key(KeyCode::Char('?'), KeyEventKind::Release)],
    );
    let released = pane(&state);
    assert!(
        released.starts_with(" keys; hold Shift for the capitals ─"),
        "{released}"
    );
    assert!(released.contains("next claim or row") && released.contains("Ctrl-C"));
    assert!(!released.contains("new claim, on its own"), "{released}");
    let state = press(&mut conn, &focus, state, &[shift(KeyEventKind::Press)]);
    let held = pane(&state);
    assert!(held.starts_with(" keys with Shift held ─"), "{held}");
    [
        "new claim, on its own",
        "previous relation",
        "last claim or row",
        "accept",
    ]
    .into_iter()
    .for_each(|help| assert!(held.contains(help), "{help}: {held}"));
    assert!(!held.contains("next claim or row"), "{held}");
    assert_eq!(held.lines().count(), all.lines().count());
    let state = press(&mut conn, &focus, state, &[shift(KeyEventKind::Release)]);
    assert_eq!(pane(&state), released);
    let state = press(
        &mut conn,
        &focus,
        state,
        &[key(KeyCode::Char('?'), KeyEventKind::Repeat)],
    );
    assert_eq!(pane(&state), "");
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn esc_steps_out_of_going_in_and_keeps_the_narrowing() {
    let (mut conn, focus) = store("narrow", 1);
    let term = |state: &State| {
        bar(state, 200)
            .strip_prefix(" part  dep  supersede   ")
            .and_then(|rest| rest.split("  ").next())
            .unwrap()
            .to_owned()
    };
    let state = home(&conn, &focus);
    let state = press(&mut conn, &focus, state, &plain("t"));
    assert_eq!(term(&state), "(minus * true)");
    let state = press(&mut conn, &focus, state, &plain(" f"));
    assert_eq!(term(&state), "(intersect (minus * true) focus)");
    let enter = KeyEvent::from(KeyCode::Char('>'));
    let esc = KeyEvent::from(KeyCode::Esc);
    let state = press(&mut conn, &focus, state, &[enter]);
    assert_eq!(
        term(&state),
        "(intersect (union \"px-1\" (image (closure (converse part)) \"px-1\")) (minus * true) focus)"
    );
    let state = press(&mut conn, &focus, state, &[esc]);
    assert_eq!(term(&state), "(intersect (minus * true) focus)");
    let state = press(&mut conn, &focus, state, &[esc]);
    assert_eq!(term(&state), "(intersect (minus * true) focus)");
    let state = press(&mut conn, &focus, state, &plain("t"));
    assert_eq!(term(&state), "focus");
    let state = press(
        &mut conn,
        &focus,
        state,
        &[
            plain(":"),
            vec![KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)],
            plain("(intersect (minus * true) focus)"),
            vec![KeyEvent::from(KeyCode::Enter)],
            plain("t"),
        ]
        .concat(),
    );
    assert_eq!(term(&state), "focus");
    let state = press(&mut conn, &focus, state, &plain("f"));
    assert_eq!(term(&state), "*");
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn t_narrows_to_the_claims_not_yet_accepted_and_keeps_their_roots() {
    let (mut conn, focus) = store("unaccepted", 2);
    store::prove(&mut conn, "px-2", b"a test", b"done", 0.0).unwrap();
    store::accept(&mut conn, "px-2").unwrap();
    let row = |state: &State, row: &str| {
        lines(&frame(state, area(120)))
            .into_iter()
            .enumerate()
            .find_map(|(y, line)| {
                let list: String = line.chars().take(60).collect();
                list.find(row).map(|x| (y, list[..x].chars().count()))
            })
    };
    let state = home(&conn, &focus);
    assert!(row(&state, "px-2 part 0").is_some());
    let state = press(&mut conn, &focus, state, &plain("t"));
    assert_eq!(row(&state, "px-2 part 0"), None);
    let (root, under) = row(&state, "px-1 Ship").unwrap();
    let (part, inset) = row(&state, "px-3 part 1").unwrap();
    assert!(
        root < part && under < inset,
        "{:#?}",
        lines(&frame(&state, area(120)))
    );
    let state = press(&mut conn, &focus, state, &plain("t"));
    assert!(row(&state, "px-2 part 0").is_some());
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn no_lowercase_key_writes_to_the_log() {
    let (mut conn, focus) = store("lowercase", 0);
    store::prove(&mut conn, "px-1", b"a test", b"done", 0.0).unwrap();
    let before = store::log(&conn).unwrap();
    let state = home(&conn, &focus);
    let keys: Vec<KeyEvent> = ('a'..='z')
        .filter(|c| *c != 'q')
        .flat_map(|c| {
            [
                KeyEvent::from(KeyCode::Char(c)),
                KeyEvent::from(KeyCode::Esc),
            ]
        })
        .collect();
    let state = press(&mut conn, &focus, state, &keys);
    assert_eq!(store::log(&conn).unwrap(), before);
    press(
        &mut conn,
        &focus,
        state,
        &[
            plain(":"),
            vec![KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)],
            plain("*"),
            vec![
                KeyEvent::from(KeyCode::Enter),
                KeyEvent::from(KeyCode::Char('A')),
            ],
        ]
        .concat(),
    );
    assert_eq!(
        store::log(&conn)
            .unwrap()
            .last()
            .map(|entry| (entry.claim.as_str(), entry.event.kind())),
        Some(("px-1", "accept"))
    );
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn a_typed_sort_orders_the_list_and_outlasts_a_search() {
    let (mut conn, focus) = store("sort", 3);
    [("px-2", "px-3"), ("px-3", "px-4")]
        .into_iter()
        .for_each(|(claim, on)| {
            store::compose(
                &mut conn,
                claim,
                &Compose {
                    deps: vec![(
                        Ref::Existing(claim.to_owned()),
                        Ref::Existing(on.to_owned()),
                    )],
                    ..Compose::default()
                },
            )
            .unwrap();
        });
    let typed = |text: &str| {
        [
            plain(":"),
            vec![KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)],
            plain(text),
            vec![KeyEvent::from(KeyCode::Enter)],
        ]
        .concat()
    };
    let parts = |state: &State| -> Vec<usize> {
        let shown = lines(&frame(state, area(120)));
        ["px-2 part", "px-3 part", "px-4 part"]
            .into_iter()
            .map(|row| shown.iter().position(|line| line.contains(row)).unwrap())
            .collect()
    };
    let state = home(&conn, &focus);
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(two < three && three < four);
    let state = press(
        &mut conn,
        &focus,
        state,
        &typed("(sort (topo (converse dep)) *)"),
    );
    assert!(bar(&state, 120).contains("supersede   (sort (topo (converse dep)) *) "));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(four < three && three < two);
    let state = press(
        &mut conn,
        &focus,
        state,
        &[plain("/part"), vec![KeyEvent::from(KeyCode::Enter)]].concat(),
    );
    assert!(bar(&state, 120).contains("(sort (topo (converse dep)) (match \"part\")) "));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(four < three && three < two);
    let state = press(&mut conn, &focus, state, &typed("*"));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(two < three && three < four);
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn a_meaning_word_takes_its_states_color_and_the_rest_stays_plain() {
    let (mut conn, focus) = store("colors", 0);
    store::prove(&mut conn, "px-1", b"a test", b"done", 0.0).unwrap();
    store::accept(&mut conn, "px-1").unwrap();
    store::reject(&mut conn, "px-1").unwrap();
    let clear = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL);
    let state = home(&conn, &focus);
    let state = press(
        &mut conn,
        &focus,
        state,
        &[
            plain(":"),
            vec![clear],
            plain(r#"(sort created (union "px-1" (minus focus (image part true))))"#),
            vec![KeyEvent::from(KeyCode::Enter)],
        ]
        .concat(),
    );
    let color = |state: &State, needle: &str, skip: u16| {
        let buf = frame(state, area(200));
        (0..30)
            .flat_map(|y| (0..200).map(move |x| (x, y)))
            .find(|&(x, y)| {
                needle.chars().zip(x..).all(|(c, x)| {
                    buf.cell((x, y))
                        .is_some_and(|cell| cell.symbol() == c.to_string())
                })
            })
            .and_then(|(x, y)| buf.cell((x + skip, y)).map(|cell| cell.fg))
            .unwrap()
    };
    [
        ("(sort", 0, Color::Reset),
        ("(sort", 1, Color::Reset),
        ("created", 0, Color::Reset),
        ("union \"px-1\"", 6, Color::Reset),
        ("minus focus", 6, Color::Magenta),
        ("image part", 6, Color::Reset),
        ("part true", 5, Color::Green),
        ("open", 0, Color::DarkGray),
        ("claim   Ship", 0, Color::Reset),
        ("prove   ", 0, Color::Yellow),
        ("accept  ", 0, Color::Green),
        ("reject  ", 0, Color::Red),
        ("answered", 0, Color::Yellow),
    ]
    .into_iter()
    .for_each(|(needle, skip, expected)| {
        assert_eq!(color(&state, needle, skip), expected, "{needle} +{skip}");
    });
    let state = press(
        &mut conn,
        &focus,
        state,
        &[plain(":"), vec![clear], plain("(union tr")].concat(),
    );
    assert_eq!(color(&state, "(union tr▏", 1), Color::Reset);
    assert_eq!(color(&state, "(union tr▏", 7), Color::Red);
    let state = press(&mut conn, &focus, state, &plain("ue"));
    assert_eq!(color(&state, "(union true▏", 7), Color::Green);
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

#[test]
fn the_bar_names_the_open_store_when_it_fits() {
    let (conn, focus) = store("named", 0);
    let state = home(&conn, &focus);
    assert!(
        bar(&state, 120).ends_with("~/a-test/.praxis  live #2"),
        "{}",
        bar(&state, 120)
    );
    let narrow = bar(&state, 40);
    assert!(!narrow.contains("~/a-test"), "{narrow}");
    assert!(narrow.ends_with("live #2"), "{narrow}");
}
