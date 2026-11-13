//! What a frame shows: a blank flag takes no color, the detail pane lists
//! ids in creation order, time mode prints the event at N, the help pane
//! sits under the list, and the query bar's term is reduced, which Esc steps
//! out of and the toggles edit (PD29); `t` keeps the claims not yet accepted
//! and their roots (P56). No lowercase key writes (PD30). A sort orders the
//! list (PD31).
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

// A store holding px-1 and `parts` parts of it, px-2 onward, and an empty
// focus file in a folder of its own.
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

// Each character of `text` as a key, unmodified.
fn plain(text: &str) -> Vec<KeyEvent> {
    text.chars()
        .map(|c| KeyEvent::from(KeyCode::Char(c)))
        .collect()
}

fn press(conn: &mut Connection, focus: &Path, state: State, keys: &[KeyEvent]) -> State {
    // No key here runs a machine, so no `praxis` is there to start.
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
    // The cursor's row, the first under the bar, reverses each cell's
    // colors, so a blank with a color draws as a block of it.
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
    // Too long for the bar, it starts a space after the query and loses its
    // end.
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

// The help pane follows Shift once the terminal reports it, under the kitty
// keyboard protocol (P57): until Shift or a release arrives, it lists every
// key; Shift held, the keys typed with it; released, the rest, in the same
// rows. A release acts on nothing else; a repeat acts as its press.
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
    // The help pane, its rule and its rows, to the foot of the screen.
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
    // `?`'s release leaves the pane open, and shows the terminal reports
    // releases: the keys typed without Shift.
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
    // Shift's rows are the whole table's, so the list above keeps its height.
    assert_eq!(held.lines().count(), all.lines().count());
    let state = press(&mut conn, &focus, state, &[shift(KeyEventKind::Release)]);
    assert_eq!(pane(&state), released);
    // A repeat of `?` acts as its press: the pane closes.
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
    // Neither claim accepted, so `t` keeps both, and Space has px-1 to focus.
    let (mut conn, focus) = store("narrow", 1);
    let term = |state: &State| {
        bar(state, 200)
            .strip_prefix(" part  dep  supersede   ")
            .and_then(|rest| rest.split("  ").next())
            .unwrap()
            .to_owned()
    };
    // Each toggle joins one intersection, and `*` drops from it.
    let state = home(&conn, &focus);
    let state = press(&mut conn, &focus, state, &plain("t"));
    assert_eq!(term(&state), "(minus * true)");
    let state = press(&mut conn, &focus, state, &plain(" f"));
    assert_eq!(term(&state), "(intersect (minus * true) focus)");
    // `>` replaces the base and keeps the narrowing (PD56); Esc steps out to
    // the base before it and keeps the narrowing, and with no `>` left to
    // step out of does nothing.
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
    // A toggle takes its term off a typed query too.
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

// `t` narrows to the claims not yet accepted (P56). A true claim's parts are
// true (`accept_needs_true_parts`), so every claim left keeps its parent, and
// `part`'s tree its roots.
#[test]
fn t_narrows_to_the_claims_not_yet_accepted_and_keeps_their_roots() {
    let (mut conn, focus) = store("unaccepted", 2);
    store::prove(&mut conn, "px-2", b"a test", b"done", 0.0).unwrap();
    store::accept(&mut conn, "px-2").unwrap();
    // The list's line holding `row`, and the column it starts at.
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
    // px-1 alone and proved, so an accept or a reject under the cursor would
    // land; each letter but `q` (quit), then Esc to close any prompt it
    // opened.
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
    // The capitals write: back on `*`, past the toggles' narrowing, `A`
    // accepts.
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
    // px-1's parts px-2, px-3, px-4: px-2 depends on px-3, px-3 on px-4.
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
    // Each part's row, top to bottom.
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
    // What each depends on first.
    let state = press(
        &mut conn,
        &focus,
        state,
        &typed("(sort (topo (converse dep)) *)"),
    );
    assert!(bar(&state, 120).contains("supersede   (sort (topo (converse dep)) *) "));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(four < three && three < two);
    // A search narrows the set; the sort stays outermost, and the parts,
    // roots now, keep its order.
    let state = press(
        &mut conn,
        &focus,
        state,
        &[plain("/part"), vec![KeyEvent::from(KeyCode::Enter)]].concat(),
    );
    assert!(bar(&state, 120).contains("(sort (topo (converse dep)) (match \"part\")) "));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(four < three && three < two);
    // A typed query with no sort has none.
    let state = press(&mut conn, &focus, state, &typed("*"));
    let [two, three, four]: [usize; 3] = parts(&state).try_into().unwrap();
    assert!(two < three && three < four);
    std::fs::remove_dir_all(focus.parent().unwrap()).unwrap();
}

// A word that names a state, or an event or an end that makes one, takes the
// state's color wherever it is printed (P52): in the query, the `:` prompt,
// the detail pane's states, history, and work. The rest is plain, and a name
// the world lacks is red as it is typed.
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
            // px-1 alone, so the detail pane is px-1's.
            plain(r#"(sort created (union "px-1" (minus focus (image part true))))"#),
            vec![KeyEvent::from(KeyCode::Enter)],
        ]
        .concat(),
    );
    // The color of the cell `skip` characters into the first `needle` in the
    // frame, read cell by cell, top to bottom.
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
        // The detail pane: the claim's state, then its history and work.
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

// The bar names the open store before its clock (PD53), and drops the name,
// never the badge, when the bar has no room for both.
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
