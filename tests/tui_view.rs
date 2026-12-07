use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, State, Time};
use praxis_core::{
    Action, Claim, Machine, Name, Reconciliation, Revision, Set, Store, Term, Type, Verdict,
};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, ModifierKeyCode};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::Widget;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

const RENDERINGS: [&str; 8] = [
    "flat", "outline", "layered", "matrix", "columns", "sentence", "formula", "rails",
];

fn now(conn: &Store) -> Reconciliation {
    praxis_core::reconcile(
        conn,
        &praxis_core::last(conn).unwrap(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
    .unwrap()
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

fn term(state: &State) -> String {
    lines(&frame(state, area(260)))
        .get(28)
        .map(|line| line.chars().take(130).collect::<String>().trim().to_owned())
        .unwrap()
}

fn place(buf: &Buffer, needle: &str) -> Option<(u16, u16)> {
    (0..buf.area.height)
        .flat_map(|y| (0..buf.area.width).map(move |x| (x, y)))
        .find(|&(x, y)| {
            needle.chars().zip(x..).all(|(c, x)| {
                buf.cell((x, y))
                    .is_some_and(|cell| cell.symbol() == c.to_string())
            })
        })
}

fn marked(buf: &Buffer, modifier: Modifier) -> Vec<(u16, u16)> {
    (0..buf.area.height)
        .flat_map(|y| (0..buf.area.width).map(move |x| (x, y)))
        .filter(|at| {
            buf.cell(*at)
                .is_some_and(|cell| cell.modifier.contains(modifier))
        })
        .collect()
}

fn detailed(state: &State) -> Vec<(u16, u16)> {
    marked(&frame(state, area(120)), Modifier::REVERSED)
        .into_iter()
        .filter(|(x, _)| *x >= 60)
        .collect()
}

fn bold(buf: &Buffer, y: u16, width: u16) -> String {
    (0..width)
        .filter_map(|x| buf.cell((x, y)))
        .map(|cell| {
            if cell.modifier.contains(Modifier::BOLD) {
                cell.symbol().to_owned()
            } else {
                " ".to_owned()
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn chosen(state: &State, names: &[&'static str]) -> Vec<&'static str> {
    let buf = frame(state, area(200));
    let shown = lines(&buf).into_iter().next().unwrap();
    names
        .iter()
        .copied()
        .filter(|name| {
            shown
                .find(&format!(" {name} "))
                .map(|byte| shown.get(..byte).unwrap().chars().count() + 1)
                .and_then(|x| buf.cell((u16::try_from(x).unwrap(), 0)))
                .is_some_and(|cell| cell.modifier.contains(Modifier::BOLD))
        })
        .collect()
}

fn rendering(state: &State) -> &'static str {
    chosen(state, &RENDERINGS)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{}", bar(state, 200)))
}

fn relation(state: &State) -> String {
    chosen(
        state,
        &[
            "conclusion",
            "premise",
            "derivation",
            "assignment",
            "revision",
        ],
    )
    .join(" ")
}

fn caption(state: &State) -> String {
    lines(&frame(state, area(200)))
        .get(1)
        .map(|line| {
            line.chars()
                .take(100)
                .collect::<String>()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap()
}

fn told(state: &State, width: u16) -> String {
    lines(&frame(state, area(width)))
        .last()
        .map(|line| line.trim_end().to_owned())
        .unwrap()
}

fn under(state: &State) -> String {
    lines(&frame(state, area(200)))
        .get(2)
        .and_then(|line| {
            line.chars()
                .skip(100)
                .collect::<String>()
                .split_whitespace()
                .find(|word| word.starts_with("px-"))
                .map(str::to_owned)
        })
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
    now(conn).actions
}

fn written(conn: &mut Store, me: &praxis::Person, entry: &Claim) -> String {
    praxis::by(me, |by| praxis_core::claim(conn, entry, by)).unwrap()
}

fn store(name: &str, premises: usize) -> (Store, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-tui-view-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    let mut conn = praxis_core::open(&dir).unwrap();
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
    praxis_core::query(&now(conn), &Term::Set(Set::Literal(name.to_owned())))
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
        work,
        answer: mpsc::channel().0,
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
        .filter_map(|x| buf.cell((x, 2)))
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
    let row = lines(&buf).get(2).cloned().unwrap();
    assert!(row.starts_with(" px-1 Ship the TUI"), "{row}");
    assert_eq!(colored, []);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_detail_pane_lists_claims_in_creation_order() {
    let (conn, dir) = store("ids", 9);
    let shown = lines(&frame(&home(&conn, &dir), area(200)));
    let listed: Vec<String> = shown
        .iter()
        .skip_while(|line| !line.contains("conclusion of"))
        .take(9)
        .map(|line| line.chars().skip(101).collect::<String>())
        .filter_map(|row| {
            row.split_whitespace()
                .find(|word| word.starts_with("px-"))
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(
        listed,
        (11..20).map(|n| format!("px-{n}")).collect::<Vec<_>>(),
        "{shown:#?}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn time_mode_prints_the_action_read_on_the_bottom_line() {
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
        .map(|action| praxis::abbrev(&action.id))
        .collect();
    let live = line.last().cloned().unwrap();
    let at = |n: usize| format!("at {} of {live}, read-only", line.get(n).unwrap());
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = told(&state, 200);
    assert!(
        shown.contains(&format!("{} claim px-6 Ship the TUI soon", at(7))),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = told(&state, 200);
    assert!(
        shown.contains(&format!(
            "{} sign px-2 {} accept",
            at(6),
            praxis::abbrev(&tester(&dir).id)
        )),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("["));
    let shown = told(&state, 200);
    assert!(
        shown.contains(&format!("{} assign px-2", at(5))),
        "the assign written before the signed verdict it was missing for: {shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("[["));
    let shown = told(&state, 200);
    assert!(
        shown.contains(&format!("{} claim px-4 px-2 → px-1", at(3))),
        "{shown}"
    );
    let narrow = told(&state, 60);
    assert!(narrow.contains(&at(3)), "{narrow}");
    let state = press(&mut conn, &dir, state, &plain("[[["));
    let shown = told(&state, 200);
    assert!(
        shown.contains(&format!("{} claim px-1 Ship the TUI", at(0))),
        "{shown}"
    );
    let state = press(&mut conn, &dir, state, &plain("]"));
    let shown = told(&state, 200);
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
    let enter = KeyEvent::from(KeyCode::Enter);
    let esc = KeyEvent::from(KeyCode::Esc);
    let narrowed = |text: &str| [plain("n"), plain(text), vec![enter]].concat();
    let state = home(&conn, &dir);
    assert_eq!(term(&state), "current");
    let state = press(&mut conn, &dir, state, &narrowed("(minus * accepted)"));
    assert_eq!(term(&state), "(intersect current (minus * accepted))");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[plain(" "), narrowed("focus")].concat(),
    );
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let state = press(&mut conn, &dir, state, &[enter]);
    assert_eq!(
        term(&state),
        "(intersect (union \"px-1\" (image (closure (union (converse conclusion) premise)) \"px-1\")) (minus * accepted) focus)"
    );
    let state = press(&mut conn, &dir, state, &[esc]);
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let state = press(&mut conn, &dir, state, &[esc]);
    assert_eq!(term(&state), "(intersect current (minus * accepted) focus)");
    let state = press(&mut conn, &dir, state, &narrowed("(minus * accepted)"));
    assert_eq!(term(&state), "(intersect current focus)");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[
            typed("(intersect (minus * accepted) focus)"),
            narrowed("(minus * accepted)"),
        ]
        .concat(),
    );
    assert_eq!(term(&state), "focus");
    let state = press(&mut conn, &dir, state, &narrowed("fo"));
    assert_eq!(term(&state), "*");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[narrowed("uns"), narrowed("lea")].concat(),
    );
    assert_eq!(term(&state), "(intersect unsigned leased)");
    let state = press(&mut conn, &dir, state, &[plain("n"), vec![enter]].concat());
    assert_eq!(term(&state), "*");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn enter_goes_in_shift_enter_goes_in_by_the_converse_and_a_reference_takes_the_same_keys() {
    let (mut conn, dir) = store("in", 1);
    let enter = KeyEvent::from(KeyCode::Enter);
    let esc = KeyEvent::from(KeyCode::Esc);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &[enter]);
    assert_eq!(
        term(&state),
        "(union \"px-1\" (image (closure (union (converse conclusion) premise)) \"px-1\"))"
    );
    let state = press(
        &mut conn,
        &dir,
        state,
        &[esc, KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)],
    );
    assert_eq!(
        term(&state),
        "(union \"px-1\" (image (closure (converse (union (converse conclusion) premise))) \"px-1\"))"
    );
    let state = press(
        &mut conn,
        &dir,
        state,
        &[vec![esc], plain("ljjj"), vec![enter]].concat(),
    );
    assert_eq!(
        term(&state),
        "(union \"px-3\" (image (closure (union (converse conclusion) premise)) \"px-3\"))",
        "Enter on the row of px-3 in the detail pane of px-1"
    );
    let state = press(
        &mut conn,
        &dir,
        state,
        &[vec![esc], plain("ljjjh")].concat(),
    );
    let state = press(&mut conn, &dir, state, &[enter]);
    assert_eq!(
        term(&state),
        "(union \"px-3\" (image (closure (union (converse conclusion) premise)) \"px-3\"))",
        "h leaves the detail pane's rows, where the cursor was on px-3"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn v_cycles_the_renderings_and_each_draws_each_relation() {
    let (mut conn, dir) = store("renderings", 3);
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let keys = [
        "", "v", "v", "v", "v", "v", "v", "v", "v", "r", "v", "v", "v", "v", "v", "v", "v", "v",
        "r", "v", "v", "v", "v", "v", "v", "v", "v", "r", "v", "v", "v", "v", "v", "v", "v", "v",
    ];
    let expected =
        |keys: &[&str], relations: &[&'static str]| -> Vec<(String, &'static str, bool)> {
            (1..=keys.len())
                .map(|pressed| {
                    let count = |key: &str| {
                        keys.iter()
                            .take(pressed)
                            .filter(|pressed| **pressed == key)
                            .count()
                    };
                    (
                        (*relations.get(count("r") % relations.len()).unwrap()).to_owned(),
                        *RENDERINGS.get((1 + count("v")) % RENDERINGS.len()).unwrap(),
                        true,
                    )
                })
                .collect()
        };
    let state = home(&conn, &dir);
    let (state, seen) = keys.into_iter().fold(
        (state, Vec::new()),
        |(state, seen): (State, Vec<(String, &str, bool)>), keys| {
            let state = press(&mut conn, &dir, state, &plain(keys));
            let drawn = lines(&frame(&state, area(200)))
                .iter()
                .take(28)
                .any(|line| line.chars().take(100).collect::<String>().contains("px-1"));
            let row = (relation(&state), rendering(&state), drawn);
            (state, seen.into_iter().chain([row]).collect())
        },
    );
    assert_eq!(
        seen,
        expected(
            &keys,
            &["derivation", "conclusion", "premise", "assignment"]
        ),
        "r turns the relation and leaves the rendering; v steps the rendering and leaves the relation"
    );
    let state = press(&mut conn, &dir, state, &plain("V"));
    assert_eq!(
        (relation(&state), rendering(&state)),
        ("assignment".to_owned(), "flat"),
        "V steps back from outline"
    );
    let state = press(&mut conn, &dir, state, &plain("R"));
    assert_eq!(
        (relation(&state), rendering(&state)),
        ("premise".to_owned(), "flat"),
        "R turns back to premise and leaves flat"
    );
    let machine = praxis::abbrev(&tester(&dir).id);
    let across = press(&mut conn, &dir, state, &[KeyEvent::from(KeyCode::BackTab)]);
    let keys = [
        "", "v", "v", "v", "v", "v", "v", "v", "v", "r", "v", "v", "v", "v", "v", "v", "v", "v",
    ];
    let (across, drawn) = keys.into_iter().fold(
        (across, Vec::new()),
        |(state, drawn): (State, Vec<(String, &str, bool)>), keys| {
            let state = press(&mut conn, &dir, state, &plain(keys));
            let listed = lines(&frame(&state, area(200)))
                .iter()
                .take(28)
                .any(|line| {
                    line.chars()
                        .take(100)
                        .collect::<String>()
                        .contains(&machine)
                });
            let row = (relation(&state), rendering(&state), listed);
            (state, drawn.into_iter().chain([row]).collect())
        },
    );
    assert_eq!(
        drawn,
        expected(&keys, &["revision", "assignment"]),
        "the machines side opens in outline, whatever the claims side was left in"
    );
    let back = press(&mut conn, &dir, across, &[KeyEvent::from(KeyCode::BackTab)]);
    assert_eq!(
        (relation(&back), rendering(&back)),
        ("premise".to_owned(), "flat"),
        "the claims side as it was left"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_cursor_stays_on_its_member_when_the_rendering_or_the_relation_changes() {
    let (mut conn, dir) = store("stays", 3);
    let keys = [
        "v", "v", "v", "v", "v", "v", "r", "v", "v", "v", "r", "V", "V", "r", "v", "r",
    ];
    let walked = |conn: &mut Store, state: State| -> Vec<String> {
        keys.into_iter()
            .fold(
                (state, Vec::new()),
                |(state, seen): (State, Vec<String>), key| {
                    let state = press(conn, &dir, state, &plain(key));
                    let member = under(&state);
                    (state, seen.into_iter().chain([member]).collect())
                },
            )
            .1
    };
    let state = home(&conn, &dir);
    assert_eq!(under(&state), "px-1");
    assert_eq!(
        walked(&mut conn, state.clone()),
        keys.map(|_| "px-1".to_owned()),
        "a cursor that was never moved stays on the member it opened on"
    );
    let state = press(&mut conn, &dir, state, &plain("G"));
    let last = under(&state);
    assert_ne!(last, "px-1");
    assert_eq!(walked(&mut conn, state), keys.map(|_| last.clone()));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn n_narrows_to_the_claims_not_yet_accepted() {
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
    let narrowed = [
        plain("n(minus * accepted)"),
        vec![KeyEvent::from(KeyCode::Enter)],
    ]
    .concat();
    let state = home(&conn, &dir);
    assert!(
        shown(&state).iter().any(|line| {
            let row = line.chars().take(60).collect::<String>();
            row.contains(" px-2 part 0") && row.ends_with(" accepted")
        }) && shows(&state, " px-1 Ship"),
        "{:#?}",
        shown(&state)
    );
    let state = press(&mut conn, &dir, state, &narrowed);
    assert!(!shows(&state, "px-2 part 0"), "{:#?}", shown(&state));
    assert!(
        shown(&state)
            .iter()
            .any(|line| line.starts_with(" px-1 Ship"))
            && shows(&state, "px-3 part 1"),
        "{:#?}",
        shown(&state)
    );
    let state = press(&mut conn, &dir, state, &narrowed);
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
            .map(|row| {
                shown
                    .iter()
                    .position(|line| line.chars().take(60).collect::<String>().contains(row))
                    .unwrap()
            })
            .collect()
    };
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("V"));
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(earlier < later, "{earlier} {later}");
    let state = press(&mut conn, &dir, state, &typed("(sort (topo conclusion) *)"));
    assert_eq!(term(&state), "(sort (topo conclusion) *)");
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(later < earlier, "{earlier} {later}");
    let state = press(
        &mut conn,
        &dir,
        state,
        &[plain("/p"), vec![KeyEvent::from(KeyCode::Enter)]].concat(),
    );
    assert_eq!(term(&state), "(sort (topo conclusion) (match \"p\"))");
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(later < earlier, "{earlier} {later}");
    let state = press(&mut conn, &dir, state, &typed("*"));
    let [earlier, later]: [usize; 2] = rows(&state).try_into().unwrap();
    assert!(earlier < later, "{earlier} {later}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_label_takes_its_claims_truth_color_and_the_rest_stays_plain() {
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
        place(&buf, needle)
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
        (" px-1 Ship".to_owned(), 1, Color::Yellow),
        (" px-1 Ship".to_owned(), 6, Color::Reset),
        (" contested ".to_owned(), 1, Color::Reset),
        ("claim    px-1".to_owned(), 0, Color::Reset),
        ("claim    px-1".to_owned(), 9, Color::Yellow),
        ("sign     px-1".to_owned(), 0, Color::Reset),
        ("sign     px-1".to_owned(), 9, Color::Yellow),
        (" accept counts".to_owned(), 1, Color::Reset),
        (" accept counts".to_owned(), 8, Color::Reset),
        (" reject counts".to_owned(), 8, Color::Reset),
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
fn the_detail_pane_names_the_open_store_at_its_foot_and_the_bottom_line_the_tag_and_the_time() {
    let (conn, dir) = store("named", 0);
    let tail = format!(
        " , . tag default  [ ] live {}",
        praxis::abbrev(&actions(&conn).last().unwrap().id)
    );
    let state = home(&conn, &dir);
    let foot = |width: u16| {
        lines(&frame(&state, area(width)))
            .get(28)
            .map(|line| line.trim_end().to_owned())
            .unwrap()
    };
    [160, 120, 40].into_iter().for_each(|width| {
        let shown = bar(&state, width);
        assert!(
            !shown.contains("~/a-test") && !shown.contains("tag"),
            "{shown}"
        );
        assert!(
            told(&state, width).starts_with(&tail),
            "{}",
            told(&state, width)
        );
        assert!(
            foot(width).ends_with(" ~/a-test/.praxis"),
            "{}",
            foot(width)
        );
    });
    assert!(
        told(&state, 120).ends_with("1 of 1 · ? keys"),
        "{}",
        told(&state, 120)
    );
    assert!(foot(30).ends_with("│ …est/.praxis"), "{}", foot(30));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn both_sides_take_one_bar_and_the_query_is_the_list_panes_last_line() {
    let (mut conn, dir) = store("bars", 1);
    let live = praxis::abbrev(&actions(&conn).last().unwrap().id);
    let asked = |state: &State| {
        lines(&frame(state, area(120)))
            .get(28)
            .map(|line| line.chars().take(60).collect::<String>().trim().to_owned())
            .unwrap()
    };
    let bolded = |state: &State| {
        let buf = frame(state, area(120));
        (bold(&buf, 0, 120), bold(&buf, 29, 120))
    };
    let dim = |state: &State, key: &str| {
        let buf = frame(state, area(120));
        place(&buf, key).and_then(|at| buf.cell(at).map(|cell| cell.fg))
    };
    let state = home(&conn, &dir);
    let claims = bar(&state, 140);
    assert_eq!(
        claims.trim_end(),
        " Tab claims machines  r derivation conclusion premise assignment  o of  v flat outline layered matrix columns sentence formula rails",
        "the bar lists every value of each dimension, the renderings among them"
    );
    assert_eq!(asked(&state), "current");
    assert_eq!(
        bolded(&state),
        (
            "claims derivation outline".to_owned(),
            format!("default live {live}")
        ),
        "the current value of each dimension is bold, and one rendering alone"
    );
    assert_eq!(
        [" Tab ", " r ", " o ", " v ", ", . tag ", "[ ] "].map(|key| dim(&state, key)),
        [Some(Color::DarkGray); 6],
        "each dimension is led by its key"
    );
    assert_eq!(
        [100, 80, 44].map(|width| bar(&state, width).trim_end().to_owned()),
        [
            " Tab claims machines  r derivation conclusion premise assignment  o of  v flat outline layered …",
            " Tab claims machines  r derivation  o of  v outline",
            " Tab claims  r derivation  o of  v outline"
        ],
        "a bar too narrow shows the renderings about the current one, then drops the other relations, then the other side"
    );
    let across = press(&mut conn, &dir, state, &[KeyEvent::from(KeyCode::BackTab)]);
    let machines = bar(&across, 120);
    assert_eq!(
        machines.trim_end(),
        " Tab claims machines  r revision assignment  o of  v flat outline layered matrix columns sentence formula rails"
    );
    assert_eq!(asked(&across), "machines");
    assert_eq!(
        bolded(&across),
        (
            "machines revision of outline".to_owned(),
            format!("default live {live}")
        )
    );
    let state = press(
        &mut conn,
        &dir,
        across,
        &[
            KeyEvent::from(KeyCode::BackTab),
            KeyEvent::from(KeyCode::Enter),
        ],
    );
    assert_eq!(
        asked(&state),
        "(union \"px-1\" (image (closure (union (converse conclusion)…",
        "a query longer than the pane is cut, and the cut is marked"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_matrix_puts_members_down_the_side_and_what_they_reach_across_the_top() {
    let (mut conn, dir) = store("matrix", 2);
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let machine = praxis::abbrev(&tester(&dir).id);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("rrrvv"));
    let shown = lines(&frame(&state, area(120)));
    assert_eq!(
        shown
            .iter()
            .skip(2)
            .take(3)
            .map(|line| line.chars().take(36).collect::<String>())
            .collect::<Vec<_>>(),
        [
            format!("{:24}{machine}{:4}", " assignment", ""),
            format!("{:36}", " px-1 Ship the TUI"),
            format!("{:24}accept{:6}", " px-2 part 0", ""),
        ],
        "the corner names the relation, and a claim's row has SPEC's word under the machine: {shown:#?}"
    );
    let state = press(&mut conn, &dir, state, &plain("r"));
    let shown = lines(&frame(&state, area(160)));
    assert_eq!(
        shown
            .iter()
            .skip(2)
            .take(2)
            .map(|line| line.chars().take(76).collect::<String>())
            .collect::<Vec<_>>(),
        [
            format!(
                "{:32}{:11}{:11}{:11}{:11}",
                " derivation", "px-2", "px-3", "px-4", "px-5"
            ),
            format!(
                "{:32}{:22}{:11}{:11}",
                " px-1 Ship the TUI", "", "derivation", "derivation"
            ),
        ],
        "px-1's derivation is px-4 and px-5, and each cell says so: {shown:#?}"
    );
    assert!(
        told(&state, 120).ends_with("px-1, px-2: no derivation · 1 of 5 · ? keys"),
        "{}",
        told(&state, 120)
    );
    let narrow = lines(&frame(&state, area(60)));
    assert!(
        narrow
            .get(2)
            .is_some_and(|line| line.starts_with(&format!("{:12}{:11}+3", " derivation", "px-2"))),
        "three columns are off a list of 30 columns: {narrow:#?}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_matrix_cursor_moves_by_cell_and_the_columns_scroll_to_keep_it_on_screen() {
    let (mut conn, dir) = store("cells", 6);
    let shown = |state: &State| lines(&frame(state, area(120)));
    let head = |state: &State| {
        shown(state)
            .get(2)
            .unwrap()
            .chars()
            .take(60)
            .collect::<String>()
            .trim_end()
            .to_owned()
    };
    let status = |state: &State| told(state, 120);
    let lit = |state: &State, text: &str, y: u16, modifier: Modifier| {
        let buf = frame(state, area(120));
        lines(&buf)
            .get(usize::from(y))
            .and_then(|line| line.find(text))
            .and_then(|x| buf.cell((u16::try_from(x).unwrap(), y)))
            .map(|cell| cell.modifier.contains(modifier))
    };
    let first = format!("{:24}{:11}{:11}+10", " derivation", "px-2", "px-3");
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("vv"));
    assert_eq!(head(&state), first);
    assert!(
        status(&state).ends_with("px-1, px-2: no derivation · 1 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    assert_eq!(
        (
            lit(&state, "px-2", 2, Modifier::BOLD),
            lit(&state, "px-3", 2, Modifier::BOLD),
            lit(&state, "px-1", 3, Modifier::BOLD),
            lit(&state, "px-2", 4, Modifier::BOLD),
            marked(&frame(&state, area(120)), Modifier::REVERSED)
        ),
        (
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            (24..34).map(|x| (x, 3)).collect()
        ),
        "the column's head and the row's label are bold, and the cell alone is reversed: {:#?}",
        shown(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("llll"));
    assert_eq!(
        head(&state),
        format!("{:24}+3  {:11}{:11}+7", " derivation", "px-5", "px-6"),
        "the columns scroll, and both edges say how many are off screen"
    );
    assert!(
        status(&state).ends_with("px-1, px-6: no derivation · 1 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    assert_eq!(
        (
            lit(&state, "px-5", 2, Modifier::BOLD),
            lit(&state, "px-6", 2, Modifier::BOLD)
        ),
        (Some(false), Some(true))
    );
    let state = press(&mut conn, &dir, state, &plain("j"));
    assert!(
        status(&state).ends_with("px-2, px-6: no derivation · 2 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("kh"));
    assert!(
        status(&state).ends_with("px-1, px-5: no derivation · 1 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("llllllll"));
    assert_eq!(
        head(&state),
        format!("{:24}+10 {:11}px-13", " derivation", "px-12")
    );
    assert!(
        status(&state).ends_with("px-1's derivation: px-13 px-7 → px-1 · 1 of 13 · ? keys"),
        "the pair under the cursor reads as a sentence: {}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("l"));
    assert!(
        !detailed(&state).is_empty(),
        "l at the last column goes into the detail pane: {}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("h"));
    assert!(
        status(&state).ends_with("px-1's derivation: px-13 px-7 → px-1 · 1 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("G"));
    assert!(
        status(&state).ends_with("px-13, px-13: no derivation · 13 of 13 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("hhhhhhhhhhhh"));
    assert_eq!(head(&state), first);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn columns_put_what_reaches_the_cursor_and_what_it_reaches_on_either_side() {
    let (mut conn, dir) = store("columns", 1);
    let shown = |state: &State| lines(&frame(state, area(160)));
    let status = |state: &State| shown(state).last().cloned().unwrap();
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("vvv"));
    let rows = shown(&state);
    assert_eq!(
        rows.iter()
            .skip(1)
            .take(2)
            .map(|line| line.chars().take(80).collect::<String>())
            .collect::<Vec<_>>(),
        [
            format!(
                "{:20} {:38} {:20}",
                " derivation of", " the set", " derivation"
            ),
            format!("{:20}│{:38}│{:20}", "", " px-1 Ship the TUI", " px-3 →"),
        ],
        "{rows:#?}"
    );
    assert!(
        status(&state).ends_with("1 of 3 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("l"));
    let rows = shown(&state);
    assert!(
        status(&state).ends_with("3 of 3 · ? keys")
            && rows
                .get(2)
                .is_some_and(|line| line.starts_with(" px-1 Ship the TUI")),
        "l steps to px-3, which px-1 reaches, and px-1 is then to its left: {rows:#?}"
    );
    let state = press(&mut conn, &dir, state, &plain("h"));
    assert!(
        status(&state).ends_with("1 of 3 · ? keys"),
        "{}",
        status(&state)
    );
    let state = press(&mut conn, &dir, state, &plain("jl"));
    assert!(
        !detailed(&state).is_empty(),
        "px-2 reaches nothing, so l goes into the detail pane: {}",
        status(&state)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_sentence_writes_a_claim_with_premises_in_its_premises_words() {
    let (mut conn, dir) = store("sentence", 1);
    let premises = [id(&conn, "px-1"), id(&conn, "px-2")];
    written(
        &mut conn,
        &tester(&dir),
        &Claim {
            statement: Vec::new(),
            premises: premises.into(),
            conclusion: None,
        },
    );
    let listed = |state: &State, width: u16, rows: usize| -> Vec<String> {
        lines(&frame(state, area(width)))
            .iter()
            .skip(2)
            .take(rows)
            .map(|line| {
                line.chars()
                    .take(usize::from(width / 2))
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect()
    };
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("VVVV"));
    assert_eq!(
        listed(&state, 120, 4),
        [
            " px-1 Ship the TUI",
            " px-2 part 0",
            " px-3 part 0 → Ship the TUI",
            " px-4 Ship the TUI ∧ part 0 → ⊥",
        ]
    );
    assert_eq!(
        listed(&state, 40, 6),
        [
            " px-1 Ship the TUI",
            " px-2 part 0",
            " px-3 part 0 → Ship",
            "      the TUI",
            " px-4 Ship the TUI ∧",
            "      part 0 → ⊥",
        ],
        "a sentence wraps under its own words"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn derivation_runs_from_a_conclusion_to_what_concludes_it_and_on_to_the_premises() {
    let (mut conn, dir) = store("derivation", 1);
    let listed = |state: &State| -> Vec<String> {
        lines(&frame(state, area(120)))
            .iter()
            .skip(2)
            .take(3)
            .map(|line| {
                line.chars()
                    .take(60)
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect()
    };
    let enter = KeyEvent::from(KeyCode::Enter);
    let state = home(&conn, &dir);
    assert_eq!(
        listed(&state),
        [" px-1 Ship the TUI", " └─ ← px-3", "    └─ px-2 part 0",]
    );
    let state = press(&mut conn, &dir, state, &[enter]);
    assert_eq!(
        term(&state),
        "(union \"px-1\" (image (closure (union (converse conclusion) premise)) \"px-1\"))"
    );
    assert_eq!(
        listed(&state),
        [" px-1 Ship the TUI", " └─ ← px-3", "    └─ px-2 part 0",],
        "px-1's derivation holds its claim with premises and that claim's premise"
    );
    let state = press(
        &mut conn,
        &dir,
        state,
        &[vec![KeyEvent::from(KeyCode::Esc)], plain("jj"), vec![enter]].concat(),
    );
    assert_eq!(listed(&state), [" px-2 part 0", "", ""]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_label_inside_a_claim_with_premises_wears_its_claims_truth_color() {
    let (mut conn, dir) = store("clause", 1);
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let state = home(&conn, &dir);
    let outline = frame(&state, area(120));
    let buf = frame(&press(&mut conn, &dir, state, &plain("V")), area(120));
    let color = |needle: &str, skip: u16| {
        place(&buf, needle)
            .and_then(|(x, y)| buf.cell((x + skip, y)).map(|cell| cell.fg))
            .ok_or_else(|| lines(&buf).join("\n"))
    };
    assert_eq!(
        place(&outline, "└─ ← px-3").map(|(x, y)| {
            [0, 3, 5].map(|skip| outline.cell((x + skip, y)).map(|cell| cell.fg))
        }),
        Some([Color::DarkGray, Color::DarkGray, Color::Reset].map(Some)),
        "in the outline the tree's line and the arrow on it are dim: {:#?}",
        lines(&outline)
    );
    [
        (" px-3 px-2 → px-1", 1, Color::Reset),
        (" px-3 px-2 → px-1", 6, Color::Green),
        (" px-3 px-2 → px-1", 11, Color::DarkGray),
        (" px-3 px-2 → px-1", 13, Color::Reset),
        (" px-2 part 0", 1, Color::Green),
        (" px-2 part 0", 6, Color::Reset),
        (" accepted", 1, Color::Reset),
        ("conclusion of", 0, Color::DarkGray),
        ("claim    px-3 px-2", 14, Color::Green),
    ]
    .into_iter()
    .for_each(|(needle, skip, expected)| {
        assert_eq!(color(needle, skip), Ok(expected), "{needle} +{skip}");
    });
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn one_region_is_reversed_for_the_cursor_and_no_cell_is_underlined() {
    let (mut conn, dir) = store("cursor", 2);
    let state = home(&conn, &dir);
    let reversed = |state: &State| marked(&frame(state, area(120)), Modifier::REVERSED);
    assert_eq!(
        reversed(&state),
        (0..60).map(|x| (x, 2)).collect::<Vec<_>>(),
        "the list's row under the cursor"
    );
    let inside = press(&mut conn, &dir, state, &plain("lj"));
    let rows: BTreeSet<u16> = reversed(&inside).into_iter().map(|(_, y)| y).collect();
    assert!(
        rows.len() == 1 && reversed(&inside).iter().all(|(x, _)| *x >= 60),
        "the detail pane's row alone: {:?}",
        reversed(&inside)
    );
    let away = frame(&inside, area(120));
    assert_eq!(
        (0..60)
            .filter_map(|x| away.cell((x, 2)).map(|cell| cell.bg))
            .collect::<Vec<_>>(),
        vec![Color::DarkGray; 60],
        "the list's row is gray while the cursor is in the detail pane"
    );
    let underlined: Vec<Vec<(u16, u16)>> = ["", "h ", "v", "v", "v", "v", "v", "?"]
        .into_iter()
        .fold(
            (inside, Vec::new()),
            |(state, seen): (State, Vec<Vec<(u16, u16)>>), keys| {
                let state = press(&mut conn, &dir, state, &plain(keys));
                let found = marked(&frame(&state, area(120)), Modifier::UNDERLINED);
                (state, seen.into_iter().chain([found]).collect())
            },
        )
        .1;
    assert_eq!(underlined, vec![Vec::new(); 8]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_focused_row_carries_the_gutter_bar_and_a_bold_label() {
    let (mut conn, dir) = store("focused", 1);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain(" j"));
    let buf = frame(&state, area(120));
    let shown = lines(&buf);
    assert_eq!(
        shown
            .iter()
            .skip(2)
            .take(3)
            .map(|line| line.chars().take(6).collect::<String>())
            .collect::<Vec<_>>(),
        ["▌px-1 ", " └─ ← ", "    └─"],
        "{shown:#?}"
    );
    assert_eq!(bold(&buf, 2, 60), "px-1", "the focused label alone is bold");
    assert_eq!(
        (bold(&buf, 3, 60), bold(&buf, 4, 60)),
        (String::new(), String::new()),
        "no other label is bold"
    );
    let flat = frame(&press(&mut conn, &dir, state, &plain("V")), area(120));
    assert_eq!(
        (2..5).map(|y| bold(&flat, y, 60)).collect::<Vec<_>>(),
        ["px-1", "", "px-1"],
        "px-1 is bold where another claim names it: {:#?}",
        lines(&flat)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_rows_text_runs_to_the_edge_and_the_detail_keeps_its_columns_and_one_line_for_each_action() {
    let (mut conn, dir) = store("edges", 0);
    let me = tester(&dir);
    let long = "a statement long enough to pass the column where another row's word begins";
    let [signed, bare] = [format!("{long}, signed"), format!("{long}, bare")]
        .map(|statement| written(&mut conn, &me, &stated(&statement)));
    judged(&mut conn, &dir, &signed, &me.machine, Verdict::Accept);
    assert_eq!(id(&conn, "px-3"), bare);
    let state = home(&conn, &dir);
    let listed: Vec<String> = lines(&frame(&state, area(120)))
        .iter()
        .skip(3)
        .take(2)
        .map(|line| line.chars().take(60).collect::<String>())
        .collect();
    assert_eq!(
        listed,
        [
            " px-2 a statement long enough to pass the column w… accepted",
            " px-3 a statement long enough to pass the column where anot…",
        ],
        "a row clips its text before a word of its own and nowhere else"
    );
    let state = press(&mut conn, &dir, state, &typed("\"px-2\""));
    let shown = lines(&frame(&state, area(120)));
    let detail: Vec<String> = shown
        .iter()
        .filter_map(|line| line.split_once('│'))
        .map(|(_, row)| {
            row.chars()
                .skip(1)
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect();
    let field = |label: &str| {
        detail
            .iter()
            .position(|row| row.starts_with(&format!(" {label} ")))
            .unwrap_or_else(|| panic!("no field {label}: {detail:#?}"))
    };
    let history = field("history");
    let acted = detail
        .iter()
        .skip(history)
        .take_while(|row| !row.is_empty())
        .count();
    assert_eq!(
        detail
            .iter()
            .skip(history)
            .take(acted)
            .zip(["claim", "assign", "sign"])
            .map(|(row, word)| row
                .split_whitespace()
                .find(|part| *part == word)
                .unwrap_or_default())
            .collect::<Vec<_>>(),
        ["claim", "assign", "sign"],
        "each action of the history is one line: {detail:#?}"
    );
    assert_eq!(acted, 3, "{detail:#?}");
    assert!(
        detail
            .get(history)
            .is_some_and(|row| row.ends_with('…') && row.chars().count() == 57),
        "a long action is cut at the pane's edge: {detail:#?}"
    );
    let column = |label: &str| {
        detail
            .get(field(label))
            .and_then(|row| row.strip_prefix(&format!(" {label}")).map(str::to_owned))
            .map(|rest| label.chars().count() + rest.chars().take_while(|c| *c == ' ').count())
    };
    assert_eq!(
        (column("signed verdict"), column("id"), column("assignment")),
        (Some(15), Some(15), Some(15)),
        "every value starts one gap after the widest label: {detail:#?}"
    );
    assert!(
        detail
            .iter()
            .skip(1)
            .take(2)
            .all(|row| row.starts_with(" px-2 ") || row.starts_with(" a statement")),
        "the head starts at the labels' edge: {detail:#?}"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn o_turns_the_relation_alone_and_the_caption_says_what_each_rendering_draws() {
    let (mut conn, dir) = store("turn", 1);
    let listed = |state: &State| -> Vec<String> {
        lines(&frame(state, area(120)))
            .iter()
            .skip(2)
            .take(3)
            .map(|line| {
                line.chars()
                    .take(60)
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect()
    };
    let of = |state: &State| bold(&frame(state, area(200)), 0, 200).contains(" of ");
    let state = home(&conn, &dir);
    assert_eq!(
        (caption(&state), of(&state), listed(&state)),
        (
            "under each, its derivation".to_owned(),
            false,
            vec![
                " px-1 Ship the TUI".to_owned(),
                " └─ ← px-3".to_owned(),
                "    └─ px-2 part 0".to_owned(),
            ]
        )
    );
    let turned = press(&mut conn, &dir, state.clone(), &plain("o"));
    assert_eq!(
        (
            caption(&turned),
            of(&turned),
            listed(&turned),
            relation(&turned),
            rendering(&turned),
            under(&turned)
        ),
        (
            "under each, what it is derivation of".to_owned(),
            true,
            vec![
                " px-2 part 0".to_owned(),
                " └─ px-3".to_owned(),
                "    └─ → px-1 Ship the TUI".to_owned(),
            ],
            "derivation".to_owned(),
            "outline",
            "px-1".to_owned()
        ),
        "o turns the outline over and leaves the relation, the rendering, and the cursor"
    );
    let stepped = press(&mut conn, &dir, turned.clone(), &plain("rv"));
    assert_eq!(
        (of(&stepped), relation(&stepped), rendering(&stepped)),
        (true, "conclusion".to_owned(), "layered"),
        "r and v leave the direction"
    );
    let enter = KeyEvent::from(KeyCode::Enter);
    let inside = press(&mut conn, &dir, turned.clone(), &[enter]);
    assert_eq!(
        term(&inside),
        "(union \"px-1\" (image (closure (converse (union (converse conclusion) premise))) \"px-1\"))",
        "Enter goes in by the relation as it is shown"
    );
    let other = press(
        &mut conn,
        &dir,
        turned,
        &[KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)],
    );
    assert_eq!(
        term(&other),
        "(union \"px-1\" (image (closure (union (converse conclusion) premise)) \"px-1\"))",
        "Shift-Enter goes in by the other direction"
    );
    let captions: Vec<(&str, String, String)> = ["", "v", "v", "v", "v", "v", "v", "v"]
        .into_iter()
        .fold(
            (state, Vec::new()),
            |(state, seen): (State, Vec<(&str, String, String)>), keys| {
                let state = press(&mut conn, &dir, state, &plain(keys));
                let turned = press(&mut conn, &dir, state.clone(), &plain("o"));
                let row = (rendering(&state), caption(&state), caption(&turned));
                (state, seen.into_iter().chain([row]).collect())
            },
        )
        .1;
    assert_eq!(
        captions,
        [
            (
                "outline",
                "under each, its derivation",
                "under each, what it is derivation of"
            ),
            (
                "layered",
                "below each, its derivation",
                "below each, what it is derivation of"
            ),
            (
                "matrix",
                "row's derivation is column",
                "row is derivation of column"
            ),
            (
                "columns",
                "derivation of the set derivation",
                "derivation the set derivation of"
            ),
            ("sentence", "in words", "in words"),
            (
                "formula",
                "each from its derivation",
                "each to what it is derivation of"
            ),
            (
                "rails",
                "each above its derivation",
                "each above what it is derivation of"
            ),
            ("flat", "in the query's order", "in the query's order"),
        ]
        .map(|(name, forward, back)| (name, forward.to_owned(), back.to_owned()))
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn the_detail_pairs_each_relation_with_its_of_and_a_clause_is_drawn_in_horn_form_everywhere() {
    let (mut conn, dir) = store("pairs", 1);
    let premises = [id(&conn, "px-1"), id(&conn, "px-2")];
    written(
        &mut conn,
        &tester(&dir),
        &Claim {
            statement: Vec::new(),
            premises: premises.into(),
            conclusion: None,
        },
    );
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let labels = |state: &State| -> Vec<String> {
        lines(&frame(state, area(120)))
            .iter()
            .map(|line| line.chars().skip(63).take(14).collect::<String>())
            .skip_while(|label| !label.starts_with("id "))
            .map(|label| label.trim().to_owned())
            .filter(|label| !label.is_empty() && !label.starts_with('~'))
            .collect()
    };
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("j"));
    assert_eq!(
        labels(&state),
        [
            "id",
            "premise",
            "premise of",
            "conclusion",
            "conclusion of",
            "revision",
            "revision of",
            "assignment",
            "signed verdict",
            "history"
        ],
        "{:#?}",
        lines(&frame(&state, area(120)))
    );
    let shown = lines(&frame(&state, area(120)));
    assert!(
        shown
            .iter()
            .any(|line| line.contains("conclusion of") && line.contains("px-3 px-2 → px-1"))
            && shown
                .iter()
                .any(|line| line.contains("premise of") && line.contains("px-4 px-1 ∧ px-2 → ⊥")),
        "px-1 is the conclusion of px-3 and a premise of the NOT px-4: {shown:#?}"
    );
    let across = press(
        &mut conn,
        &dir,
        state.clone(),
        &[KeyEvent::from(KeyCode::BackTab)],
    );
    let on = across;
    let machines = lines(&frame(&on, area(120)));
    assert_eq!(
        labels(&on),
        [
            "id",
            "revision",
            "revision of",
            "assignment of",
            "signed verdict",
            "verdicts",
            "history"
        ],
        "{machines:#?}"
    );
    assert!(
        machines.iter().any(|line| line.contains("assignment of")
            && line.contains("px-2 part 0")
            && line.trim_end().ends_with("accepted accept")),
        "a machine is the assignment of the claim it judged: {machines:#?}"
    );
    let marks = ["{", "}", "⇒", "give", "are not all true"];
    let found: Vec<(String, &str, String)> = (0..64)
        .map(|n| match (n % 8, n % 32) {
            (0, 0) => "ov",
            (0, _) => "rv",
            (_, _) => "v",
        })
        .fold(
            (state, Vec::new()),
            |(state, found): (State, Vec<(String, &str, String)>), keys| {
                let state = press(&mut conn, &dir, state, &plain(keys));
                let offending: Vec<(String, &str, String)> = lines(&frame(&state, area(120)))
                    .into_iter()
                    .skip(1)
                    .take(28)
                    .filter(|line| marks.iter().any(|mark| line.contains(mark)))
                    .map(|line| (relation(&state), rendering(&state), line))
                    .collect();
                (state, found.into_iter().chain(offending).collect())
            },
        )
        .1;
    assert_eq!(
        found,
        [],
        "no rendering of any relation in either direction writes a clause in braces or in words"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_geometric_rendering_leaves_out_of_a_clause_what_its_positions_show() {
    let (mut conn, dir) = store("placed", 2);
    let premises = [id(&conn, "px-2"), id(&conn, "px-3")];
    written(
        &mut conn,
        &tester(&dir),
        &Claim {
            statement: Vec::new(),
            premises: premises.into(),
            conclusion: None,
        },
    );
    written(
        &mut conn,
        &tester(&dir),
        &stated("The matrix keeps a readable share for its row heads"),
    );
    let part = id(&conn, "px-2");
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let listed = |state: &State| -> Vec<String> {
        lines(&frame(state, area(160)))
            .iter()
            .skip(2)
            .take(26)
            .map(|line| {
                line.chars()
                    .take(80)
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect()
    };
    let clause = |state: &State, label: &str| -> Vec<String> {
        listed(state)
            .iter()
            .filter_map(|line| line.find(label).map(|at| line.split_at(at).1.to_owned()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let state = home(&conn, &dir);
    let seen = ["", "r", "rr", "rrr"].map(|keys| {
        let state = press(&mut conn, &dir, state.clone(), &plain(keys));
        (
            relation(&state),
            rendering(&state),
            clause(&state, "px-4"),
            clause(&state, "px-6"),
        )
    });
    assert_eq!(
        seen,
        [
            ("derivation", vec!["px-4"], vec!["px-6 ⊥"]),
            (
                "conclusion",
                vec!["px-4 px-2 →"],
                vec!["px-6 px-2 ∧ px-3 → ⊥"]
            ),
            ("premise", vec!["px-4 → px-1"], vec!["px-6 → ⊥"]),
            (
                "assignment",
                vec!["px-4 px-2 → px-1"],
                vec!["px-6 px-2 ∧ px-3 → ⊥"]
            ),
        ]
        .map(|(relation, with, not)| (
            relation.to_owned(),
            "outline",
            with.into_iter().map(str::to_owned).collect::<Vec<_>>(),
            not.into_iter().map(str::to_owned).collect::<Vec<_>>()
        )),
        "the outline writes of a clause only what the relation in view does not place"
    );
    let matrix = press(&mut conn, &dir, state.clone(), &plain("vv"));
    let heads: Vec<String> = listed(&matrix)
        .iter()
        .map(|line| line.chars().take(32).collect::<String>().trim().to_owned())
        .filter(|head| head.starts_with("px-4 ") || head.starts_with("px-6 "))
        .collect();
    assert_eq!(
        (rendering(&matrix), heads),
        ("matrix", vec!["px-4 →".to_owned(), "px-6 → ⊥".to_owned()]),
        "{:#?}",
        listed(&matrix)
    );
    assert!(
        listed(&matrix)
            .iter()
            .any(|line| line.starts_with(" px-7 The matrix keeps a read")),
        "a row's head shows its label and more than 20 columns of its text: {:#?}",
        listed(&matrix)
    );
    let flat = press(&mut conn, &dir, state, &plain("V"));
    assert_eq!(
        (
            rendering(&flat),
            clause(&flat, "px-4"),
            clause(&flat, "px-6")
        ),
        (
            "flat",
            vec!["px-4 px-2 → px-1".to_owned()],
            vec!["px-6 px-2 ∧ px-3 → ⊥".to_owned()]
        ),
        "an algebraic rendering writes the clause whole"
    );
    let on = press(&mut conn, &dir, flat, &plain("j"));
    let wide = lines(&frame(&on, area(160)));
    assert!(
        wide.iter().any(|line| line.contains(" assignment ")
            && line.trim_end().ends_with("yours trusted accept")),
        "in px-2's detail its machine's row ends in the machine's words and then the verdict: {wide:#?}"
    );
    let across = press(&mut conn, &dir, on, &[KeyEvent::from(KeyCode::BackTab)]);
    assert!(
        listed(&across).first().is_some_and(|row| row
            .split_whitespace()
            .rev()
            .take(2)
            .eq(["trusted", "yours"])),
        "a machine's row is its label, its counts, and its words at the right: {:#?}",
        listed(&across)
    );
    std::fs::remove_dir_all(dir).unwrap();
}

fn derived(name: &str) -> (Store, PathBuf) {
    let (mut conn, dir) = store(name, 2);
    let premises = [id(&conn, "px-2"), id(&conn, "px-3")];
    let root = id(&conn, "px-1");
    written(
        &mut conn,
        &tester(&dir),
        &Claim {
            statement: Vec::new(),
            premises: premises.into(),
            conclusion: Some(root),
        },
    );
    (conn, dir)
}

fn drawn_rows(state: &State, rows: usize) -> Vec<String> {
    lines(&frame(state, area(120)))
        .iter()
        .skip(2)
        .take(rows)
        .map(|line| {
            line.chars()
                .take(60)
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

#[test]
fn the_outline_of_derivation_carries_each_operator_on_its_wire() {
    let (mut conn, dir) = derived("wires");
    let state = home(&conn, &dir);
    assert_eq!(
        drawn_rows(&state, 8),
        [
            " px-1 Ship the TUI",
            " ├─ ← px-4",
            " │  └─ px-2 part 0",
            " ├─ ← px-5",
            " │  └─ px-3 part 1",
            " └─ ← px-6",
            "    ├─ ∧ px-2 part 0",
            "    └─ ∧ px-3 part 1",
        ],
        "two ← under px-1 read as OR, two ∧ under px-6 as AND, and a clause's row is its label alone"
    );
    let turned = press(&mut conn, &dir, state, &plain("o"));
    assert_eq!(
        drawn_rows(&turned, 5),
        [
            " px-2 part 0",
            " ├─   px-4",
            " │  └─ → px-1 Ship the TUI",
            " └─ ∧ px-6",
            "    └─ → px-1 Ship the TUI",
        ],
        "with o the arrowhead points down at the conclusion"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_formula_writes_each_conclusion_as_the_sum_of_its_derivations() {
    let (mut conn, dir) = derived("formula");
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("VVV"));
    assert_eq!(rendering(&state), "formula");
    assert_eq!(
        drawn_rows(&state, 6),
        [
            " px-1 ← px-2 ∨ px-3 ∨ (px-2 ∧ px-3)",
            " px-2 part 0",
            " px-3 part 1",
            " px-4 ← px-2",
            " px-5 ← px-3",
            " px-6 ← px-2 ∧ px-3",
        ]
    );
    let buf = frame(&state, area(120));
    assert_eq!(
        place(&buf, "px-6 ← px-2 ∧")
            .map(|(x, y)| { [5, 7, 12].map(|skip| buf.cell((x + skip, y)).map(|cell| cell.fg)) }),
        Some([Color::DarkGray, Color::Reset, Color::DarkGray].map(Some)),
        "the operators are dim and the labels are not"
    );
    assert_eq!(
        lines(&frame(&state, area(40)))
            .get(2)
            .map(|line| line.chars().take(20).collect::<String>()),
        Some(" px-1 ← px-2 ∨ px-3…".to_owned()),
        "a formula is cut at the pane's edge"
    );
    let turned = press(&mut conn, &dir, state, &plain("o"));
    assert_eq!(
        drawn_rows(&turned, 2),
        [" px-1 Ship the TUI", " px-2 → px-1 ∨ px-1"],
        "with o the arrow turns, and px-2 reaches px-1 by two clauses"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rails_draw_the_relation_in_lanes_as_git_log_graph_does() {
    let (mut conn, dir) = store("chain", 1);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("VV"));
    assert_eq!(rendering(&state), "rails");
    assert_eq!(
        drawn_rows(&state, 3),
        [" • px-1 Ship the TUI", " • px-3 →", " • px-2 part 0"],
        "a chain runs down one lane"
    );
    std::fs::remove_dir_all(dir).unwrap();
    let (mut conn, dir) = store("fork", 2);
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("VV"));
    assert_eq!(
        drawn_rows(&state, 5),
        [
            " •─╮ px-1 Ship the TUI",
            " • │ px-4 →",
            " • │ px-2 part 0",
            "   • px-5 →",
            "   • px-3 part 1",
        ],
        "a member that reaches two opens a second lane"
    );
    std::fs::remove_dir_all(dir).unwrap();
    let (mut conn, dir) = derived("merge");
    let state = home(&conn, &dir);
    let state = press(&mut conn, &dir, state, &plain("VVo"));
    assert_eq!(
        drawn_rows(&state, 6),
        [
            " •─╮     px-2 part 0",
            " │ │ •─╮ px-3 part 1",
            " • │ │ │ px-4 →",
            " │ │ • │ px-5 →",
            " │ •─┼─╯ px-6 →",
            " •─┴─╯   px-1 Ship the TUI",
        ],
        "lanes that reach one member merge into it"
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_machines_verdict_reads_accept_or_reject_on_every_screen() {
    let (mut conn, dir) = store("verdicts", 1);
    let part = id(&conn, "px-2");
    let root = id(&conn, "px-1");
    let untrusted = Machine::Bytes(b"#!/bin/sh\nexit 0\n".to_vec());
    judged(&mut conn, &dir, &part, &untrusted, Verdict::Accept);
    judged(&mut conn, &dir, &root, &another(), Verdict::Reject);
    let machines = [
        praxis::abbrev(&praxis::id(&untrusted)),
        praxis::abbrev(&praxis::id(&another())),
    ];
    let cycle = |first: &str| -> Vec<Vec<KeyEvent>> {
        (0..RENDERINGS.len())
            .map(|at| plain(if at == 0 { first } else { "v" }))
            .collect()
    };
    let steps: Vec<Vec<KeyEvent>> = [
        vec![plain("G")],
        cycle(""),
        cycle("r"),
        cycle("r"),
        cycle("r"),
        cycle("o"),
        vec![plain("["), plain("]"), vec![KeyEvent::from(KeyCode::Tab)]],
        cycle(""),
        cycle("r"),
        cycle("o"),
    ]
    .concat();
    let state = home(&conn, &dir);
    let (_, verdicts, offending) = steps.iter().fold(
        (state, Vec::new(), Vec::new()),
        |(state, verdicts, offending): (State, Vec<String>, Vec<String>), keys| {
            let state = press(&mut conn, &dir, state, keys);
            let shown = lines(&frame(&state, area(160)));
            let beside: Vec<String> = shown
                .iter()
                .take(29)
                .flat_map(|line| {
                    [
                        line.chars().take(80).collect::<String>(),
                        line.chars().skip(80).collect(),
                    ]
                })
                .chain(shown.last().cloned())
                .filter(|line| {
                    machines
                        .iter()
                        .any(|machine| line.contains(machine.as_str()))
                })
                .collect();
            let worded = |words: [&str; 2]| -> Vec<String> {
                beside
                    .iter()
                    .filter(|line| line.split_whitespace().any(|word| words.contains(&word)))
                    .cloned()
                    .collect()
            };
            (
                state,
                verdicts
                    .into_iter()
                    .chain(worded(["accept", "reject"]))
                    .collect(),
                offending
                    .into_iter()
                    .chain(worded(["accepted", "rejected"]))
                    .collect(),
            )
        },
    );
    assert!(
        verdicts.iter().any(|line| line.contains(" accept"))
            && verdicts.iter().any(|line| line.contains(" reject")),
        "{verdicts:#?}"
    );
    assert_eq!(
        offending,
        Vec::<String>::new(),
        "no machine's verdict is written as a claim's reading"
    );
    judged(
        &mut conn,
        &dir,
        &part,
        &tester(&dir).machine,
        Verdict::Accept,
    );
    let state = home(&conn, &dir);
    let matrix = press(&mut conn, &dir, state, &plain("rrrvv"));
    let cells: Vec<Vec<String>> = lines(&frame(&matrix, area(160)))
        .iter()
        .map(|line| line.chars().take(80).collect::<String>())
        .filter(|line| line.starts_with(" px-1 ") || line.starts_with(" px-2 "))
        .map(|line| {
            line.split_whitespace()
                .filter(|word| ["accept", "reject", "accepted", "rejected"].contains(word))
                .map(str::to_owned)
                .collect()
        })
        .collect();
    assert_eq!(
        (rendering(&matrix), cells),
        (
            "matrix",
            vec![vec!["reject".to_owned()], vec!["accept".to_owned()]]
        ),
        "the matrix on assignment writes each machine's verdict"
    );
    std::fs::remove_dir_all(dir).unwrap();
}
