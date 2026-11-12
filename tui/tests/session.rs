//! A person's session, key by key, through the shell against a store: create
//! in each relation, prove, accept, revise, search, focus, query, step back
//! in time. The screen is read back as text from a drawn frame.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::query::Name;
use praxis_core::store;
use praxis_tui::shell::{perform, read};
use praxis_tui::{Input, State, Time};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use ratatui::widgets::Widget;
use std::path::Path;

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
                perform(&mut conn, &focus, MACHINE, state, Input::Key(key)).expect("no key here quits")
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

    // Space folds the root over its two parts, and unfolds it.
    let state = go(state, &[Text("g"), Text(" ")]);
    assert!(shows(&state, "(+2)"));
    assert!(!shows(&state, "Draw the list"));
    let state = go(state, &[Text(" ")]);
    assert!(shows(&state, "Draw the list"));

    // In `dep`, drawn in layers, a new claim the cursor's claim depends on.
    // The three claims have no dep yet, so each is a component on its own
    // shelf, and j reaches the next one down.
    let state = go(
        state,
        &[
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
    // the request.
    assert!(shows(&state, "◉ px-4"));
    assert!(shows(&state, "│Design the two panes"));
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

    // Focus the root; the focus toggle narrows to it.
    let state = go(state, &[Text("m"), Text("f")]);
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
    assert!(perform(&mut conn, &focus, MACHINE, state, Input::Key(quit)).is_none());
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
        perform(&mut conn, &focus, MACHINE, state, input).expect("no input here quits")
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
