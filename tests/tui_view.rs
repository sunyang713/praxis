use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, State, Time};
use praxis_core::{
    Action, At, Claim, Machine, Name, Place, Revision, Set, Store, Term, Type, Verdict,
};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

const TABS: &str = " conclusion  premise   ";

fn fixed() -> SystemTime {
    UNIX_EPOCH
}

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

fn stated(text: &str) -> Claim {
    Claim {
        statement: text.as_bytes().to_vec(),
        ..Claim::default()
    }
}

fn another() -> Machine {
    Machine::Bytes(b"#!/bin/sh\ntail -n 1 | grep -q yes\n".to_vec())
}

fn tester(dir: &Path) -> praxis::Person {
    praxis::person(&dir.join("home")).unwrap()
}

fn judged(conn: &mut Store, dir: &Path, claim: &str, machine: &Machine, verdict: Verdict) {
    praxis::by(&tester(dir), |by| {
        praxis_core::assign(conn, claim, machine, by)
            .and_then(|_| praxis_core::sign(conn, claim, machine, verdict, by))
    })
    .unwrap();
}

fn actions(conn: &Store) -> Vec<Action> {
    praxis_core::reconcile(conn, &At::Now(fixed), &BTreeSet::new(), &BTreeSet::new())
        .unwrap()
        .actions
}

fn written(conn: &mut Store, me: &praxis::Person, entry: &Claim) -> String {
    praxis::by(me, |by| praxis_core::claim(conn, entry, by))
        .unwrap()
        .id
}

fn store(name: &str, premises: usize) -> (Store, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-tui-view-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let mut conn = praxis_core::open(Place::At(&dir)).unwrap();
    std::fs::create_dir_all(dir.join("home/.ssh")).unwrap();
    let keyed = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "tester", "-f"])
        .arg(dir.join("home/.ssh/id_ed25519"))
        .status()
        .unwrap();
    assert_eq!(keyed.code(), Some(0));
    let me = tester(&dir);
    praxis::trust(
        &dir.join("home"),
        praxis::TAG,
        &praxis::Trusted {
            machines: BTreeSet::from([me.id.clone(), praxis::id(&another())]),
            keys: BTreeSet::from([me.key.clone()]),
        },
    )
    .unwrap();
    let root = written(&mut conn, &me, &stated("Ship the TUI"));
    let made: Vec<String> = (0..premises)
        .map(|n| written(&mut conn, &me, &stated(&format!("part {n}"))))
        .collect();
    let concluding: Vec<String> = made
        .into_iter()
        .map(|part| {
            written(
                &mut conn,
                &me,
                &Claim {
                    statement: Vec::new(),
                    premises: [part].into(),
                    conclusion: Some(root.clone()),
                },
            )
        })
        .collect();
    assert_eq!(concluding.len(), premises);
    (conn, dir)
}

fn id(conn: &Store, name: &str) -> String {
    praxis_core::query(
        &praxis_core::reconcile(conn, &At::Now(fixed), &BTreeSet::new(), &BTreeSet::new()).unwrap(),
        &Term::Set(Set::Literal(name.to_owned())),
    )
    .unwrap()
    .into_iter()
    .next()
    .unwrap()
}

fn shell(dir: &Path, work: mpsc::Sender<Vec<String>>) -> Shell {
    Shell {
        praxis: dir.join("praxis"),
        root: dir.join("root"),
        home: dir.join("home"),
        start: dir.to_owned(),
        person: praxis::person(&dir.join("home")),
        clock: fixed,
        work,
    }
}

fn home(conn: &Store, dir: &Path) -> State {
    State::new(
        read(
            conn,
            &shell(dir, mpsc::channel().0),
            praxis::TAG,
            &Time::Live,
        )
        .unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        praxis::TAG.to_owned(),
    )
}

fn plain(text: &str) -> Vec<KeyEvent> {
    text.chars()
        .map(|c| KeyEvent::from(KeyCode::Char(c)))
        .collect()
}

fn typed(text: &str) -> Vec<KeyEvent> {
    [
        plain(":"),
        vec![KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL)],
        plain(text),
        vec![KeyEvent::from(KeyCode::Enter)],
    ]
    .concat()
}

fn worked(
    conn: &mut Store,
    dir: &Path,
    state: State,
    keys: &[KeyEvent],
) -> (State, Vec<Vec<String>>) {
    let (work, sent) = mpsc::channel();
    let shell = shell(dir, work);
    let state = keys.iter().fold(state, |state, key| {
        perform(conn, &shell, state, Input::Key(*key)).expect("no key here quits")
    });
    (state, sent.try_iter().collect())
}

fn press(conn: &mut Store, dir: &Path, state: State, keys: &[KeyEvent]) -> State {
    worked(conn, dir, state, keys).0
}

#[test]
fn a_claim_not_accepted_takes_no_color() {
    let (conn, dir) = store("plain", 0);
    let buf = frame(&home(&conn, &dir), area(120));
    let colored: Vec<(usize, Color)> = (0..120)
        .filter_map(|x| buf.cell((x, 1)))
        .enumerate()
        .filter(|(_, cell)| {
            [
                Color::Green,
                Color::Blue,
                Color::Cyan,
                Color::Yellow,
                Color::Red,
                Color::Magenta,
            ]
            .contains(&cell.fg)
        })
        .map(|(x, cell)| (x, cell.fg))
        .collect();
    let row = lines(&buf).get(1).cloned().unwrap();
    assert!(row.starts_with("         px-1 Ship the TUI"), "{row}");
    assert_eq!(colored, []);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_detail_pane_lists_claims_in_creation_order() {
    let (conn, dir) = store("ids", 9);
    let shown = lines(&frame(&home(&conn, &dir), area(200)));
    assert!(
        shown.iter().any(|line| line
            .contains("concluded by px-11 px-12 px-13 px-14 px-15 px-16 px-17 px-18 px-19")),
        "{shown:#?}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn time_mode_prints_the_action_read_beside_the_query() {
    let (mut conn, dir) = store("time", 2);
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let root = id(&conn, "px-1");
    praxis::by(&tester(&dir), |by| {
        praxis_core::revise(
            &mut conn,
            &Revision::Claim(stated("Ship the TUI soon")),
            &[root],
            by,
        )
    })
    .unwrap();
    let line: Vec<String> = actions(&conn)
        .iter()
        .map(|action| praxis::short(&action.id))
        .collect();
    let live = line.last().cloned().unwrap();
    let at = |n: usize| format!("at {} of {live}, read-only", line.get(n).unwrap());
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = bar(&state, 200);
    assert!(
        shown.ends_with(&format!("{} claim px-6 Ship the TUI soon", at(7))),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = bar(&state, 200);
    assert!(
        shown.contains(&format!(
            "{} sign px-2 {} accepted",
            at(6),
            praxis::short(&tester(&dir).id)
        )),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = bar(&state, 200);
    assert!(
        shown.contains(&format!("{} assign px-2", at(5))),
        "the assign written before the signed verdict it was missing for: {shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("[["));
    let shown = bar(&state, 200);
    assert!(
        shown.ends_with(&format!("{} claim px-4 {{px-2}} ⇒ px-1", at(3))),
        "{shown}"
    );
    let narrow = bar(&state, 60);
    assert!(narrow.ends_with(&at(3)), "{narrow}");
    let state = press(&mut conn, &dir, state, &plain("[[["));
    let shown = bar(&state, 200);
    assert!(
        shown.ends_with(&format!("{} claim px-1 Ship the TUI", at(0))),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("]"));
    let shown = bar(&state, 200);
    assert!(shown.contains(&at(1)), "{shown}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_help_pane_sits_under_the_list() {
    let (mut conn, dir) = store("help", 1);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("?"));
    let shown = lines(&frame(
        &state,
        Rect {
            height: 60,
            ..area(120)
        },
    ));
    let keys = shown
        .iter()
        .position(|line| line.starts_with(" keys "))
        .expect("a rule titled keys at the left edge");
    let list = shown.iter().position(|line| line.contains("px-2 part 0"));
    assert!(list.is_some_and(|list| list < keys), "{shown:#?}");
    assert!(
        shown.iter().skip(keys).any(|line| line.contains("Ctrl-C")),
        "{shown:#?}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_help_pane_follows_shift_once_the_terminal_reports_it() {
    let (mut conn, dir) = store("shift", 0);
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
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("?"));
    let all = pane(&state);
    assert!(all.starts_with(" keys ─"), "{all}");
    assert!(
        all.contains("next claim, row, or machine") && all.contains("new claim, on its own"),
        "{all}"
    );
    let state = press(
        &mut conn,
        &dir,
        state,
        &[key(KeyCode::Char('?'), KeyEventKind::Release)],
    );
    let released = pane(&state);
    assert!(
        released.starts_with(" keys; hold Shift for the capitals ─"),
        "{released}"
    );
    assert!(
        released.contains("next claim, row, or machine") && released.contains("Ctrl-C"),
        "{released}"
    );
    assert!(!released.contains("new claim, on its own"), "{released}");
    let state = press(&mut conn, &dir, state, &[shift(KeyEventKind::Press)]);
    let held = pane(&state);
    assert!(held.starts_with(" keys with Shift held ─"), "{held}");
    [
        "new claim, on its own",
        "previous relation",
        "last claim, row, or machine",
        "judge the claim yourself",
        "work the claims on screen",
    ]
    .into_iter()
    .for_each(|help| assert!(held.contains(help), "{help}: {held}"));
    assert!(!held.contains("next claim, row, or machine"), "{held}");
    assert_eq!(held.lines().count(), all.lines().count());
    let state = press(&mut conn, &dir, state, &[shift(KeyEventKind::Release)]);
    assert_eq!(pane(&state), released);
    let state = press(
        &mut conn,
        &dir,
        state,
        &[key(KeyCode::Char('?'), KeyEventKind::Repeat)],
    );
    assert_eq!(pane(&state), "");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn esc_steps_out_of_going_in_and_keeps_the_narrowing() {
    let (mut conn, dir) = store("narrow", 1);
    let term = |state: &State| {
        bar(state, 200)
            .strip_prefix(TABS)
            .and_then(|rest| rest.split("  ").next())
            .unwrap()
            .to_owned()
    };
    let state = home(&conn, &dir);
    assert_eq!(term(&state), "current");
    let state = press(&mut conn, &dir, state, &plain("t"));
    assert_eq!(term(&state), "(intersect current (minus * accepted))");
    let state = press(&mut conn, &dir, state, &plain(" f"));
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let enter = KeyEvent::from(KeyCode::Char('>'));
    let esc = KeyEvent::from(KeyCode::Esc);
    let state = press(&mut conn, &dir, state, &[enter]);
    assert_eq!(
        term(&state),
        "(intersect (union \"px-1\" (image (closure (converse conclusion)) \"px-1\")) (minus * accepted) focus)"
    );
    let state = press(&mut conn, &dir, state, &[esc]);
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let state = press(&mut conn, &dir, state, &[esc]);
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let state = press(&mut conn, &dir, state, &plain("t"));
    assert_eq!(term(&state), "(intersect current focus)");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[typed("(intersect (minus * accepted) focus)"), plain("t")].concat(),
    );
    assert_eq!(term(&state), "focus");
    let state = press(&mut conn, &dir, state, &plain("f"));
    assert_eq!(term(&state), "*");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn t_narrows_to_the_claims_not_yet_accepted() {
    let (mut conn, dir) = store("unaccepted", 2);
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let shown = |state: &State| lines(&frame(state, area(120)));
    let shows = |state: &State, row: &str| {
        shown(state)
            .iter()
            .any(|line| line.chars().take(60).collect::<String>().contains(row))
    };
    let state = home(&conn, &dir);
    assert!(
        shows(&state, "accepted px-2 part 0"),
        "{:#?}",
        shown(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("t"));
    assert!(!shows(&state, "px-2 part 0"), "{:#?}", shown(&state));
    assert!(
        shows(&state, "         px-1 Ship") && shows(&state, "px-3 part 1"),
        "{:#?}",
        shown(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("t"));
    assert!(shows(&state, "px-2 part 0"), "{:#?}", shown(&state));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn no_lowercase_key_writes_to_the_log() {
    let (mut conn, dir) = store("lowercase", 0);
    let before = actions(&conn);
    let state = home(&conn, &dir);
    let keys: Vec<KeyEvent> = ('a'..='z')
        .filter(|c| *c != 'q')
        .flat_map(|c| {
            [
                KeyEvent::from(KeyCode::Char(c)),
                KeyEvent::from(KeyCode::Esc),
            ]
        })
        .collect();
    let (state, sent) = worked(&mut conn, &dir, state, &keys);
    assert_eq!((actions(&conn), sent), (before, Vec::new()));
    let (_, sent) = worked(
        &mut conn,
        &dir,
        state,
        &[typed("*"), vec![KeyEvent::from(KeyCode::Char('A'))]].concat(),
    );
    let claim = id(&conn, "px-1");
    assert_eq!(
        (
            actions(&conn)
                .last()
                .map(|action| (action.r#type.clone(), action.key.clone())),
            sent
        ),
        (
            Some((
                Type::Assign {
                    claim: claim.clone(),
                    machine: tester(&dir).id
                },
                tester(&dir).key
            )),
            vec![vec![claim]]
        )
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_typed_sort_orders_the_list_and_outlasts_a_search() {
    let (mut conn, dir) = store("sort", 3);
    let rows = |state: &State| -> Vec<usize> {
        let shown = lines(&frame(state, area(120)));
        ["px-1 Ship the TUI", "px-4 part 2"]
            .into_iter()
            .map(|row| shown.iter().position(|line| line.contains(row)).unwrap())
            .collect()
    };
    let state = home(&conn, &dir);
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(earlier < later, "{earlier} {later}");
    let state = press(&mut conn, &dir, state, &typed("(sort (topo conclusion) *)"));
    let shown = bar(&state, 120);
    assert!(
        shown.contains("premise   (sort (topo conclusion) *) "),
        "{shown}"
    );
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(later < earlier, "{earlier} {later}");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[plain("/p"), vec![KeyEvent::from(KeyCode::Enter)]].concat(),
    );
    let shown = bar(&state, 120);
    assert!(
        shown.contains("(sort (topo conclusion) (match \"p\")) "),
        "{shown}"
    );
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(later < earlier, "{earlier} {later}");
    let state = press(&mut conn, &dir, state, &typed("*"));
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(earlier < later, "{earlier} {later}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_meaning_word_takes_its_states_color_and_the_rest_stays_plain() {
    let (mut conn, dir) = store("colors", 0);
    let claim = id(&conn, "px-1");
    judged(
        &mut conn,
        &dir,
        &claim,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    judged(&mut conn, &dir, &claim, &another(), Verdict::Reject);
    let state = home(&conn, &dir);
    let state = press(
        &mut conn,
        &dir,
        state,
        &typed(r#"(sort created (union "px-1" (minus focus (image premise accepted))))"#),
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
            .ok_or_else(|| lines(&buf).join("\n"))
    };
    [
        ("(sort".to_owned(), 0, Color::Reset),
        ("(sort".to_owned(), 1, Color::Reset),
        ("created".to_owned(), 0, Color::Reset),
        ("union \"px-1\"".to_owned(), 6, Color::Reset),
        ("minus focus".to_owned(), 6, Color::Reset),
        ("image premise".to_owned(), 6, Color::Reset),
        ("premise accepted".to_owned(), 8, Color::Reset),
        ("accepted contested px-1".to_owned(), 0, Color::Green),
        ("accepted contested px-1".to_owned(), 9, Color::Yellow),
        ("accepted · contested".to_owned(), 0, Color::Green),
        ("accepted · contested".to_owned(), 11, Color::Yellow),
        ("claim    px-1".to_owned(), 0, Color::Reset),
        ("sign     px-1".to_owned(), 0, Color::Reset),
        (
            format!("{}  accepted", praxis::short(&tester(&dir).id)),
            10,
            Color::Green,
        ),
        (
            format!("{}  rejected", praxis::short(&praxis::id(&another()))),
            10,
            Color::Red,
        ),
    ]
    .into_iter()
    .for_each(|(needle, skip, expected)| {
        assert_eq!(
            color(&state, &needle, skip),
            Ok(expected),
            "{needle} +{skip}"
        );
    });
    let clear = KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL);
    let state = press(
        &mut conn,
        &dir,
        state,
        &[plain(":"), vec![clear], plain("(union acc")].concat(),
    );
    assert_eq!(color(&state, "(union acc▏", 1), Ok(Color::Reset));
    assert_eq!(color(&state, "(union acc▏", 7), Ok(Color::Reset));
    let state = press(&mut conn, &dir, state, &plain("epted"));
    assert_eq!(color(&state, "(union accepted▏", 7), Ok(Color::Reset));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_bar_names_the_open_store_when_it_fits() {
    let (conn, dir) = store("named", 0);
    let tail = format!(
        "tag default · live {}",
        praxis::short(&actions(&conn).last().unwrap().id)
    );
    let state = home(&conn, &dir);
    let wide = bar(&state, 120);
    assert!(
        wide.ends_with(&format!("~/a-test/.praxis  {tail}")),
        "{wide}"
    );
    let narrow = bar(&state, 40);
    assert!(!narrow.contains("~/a-test"), "{narrow}");
    assert!(narrow.ends_with(&tail), "{narrow}");
    std::fs::remove_dir_all(dir).unwrap();
}
