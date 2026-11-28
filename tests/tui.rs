use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, State, Time};
use praxis_core::{Act, Clock, Name, Place, Store};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::widgets::Widget;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

const AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 140,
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

fn store(name: &str) -> (Store, PathBuf) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("praxis-tui-{name}"));
    dir.exists().then(|| std::fs::remove_dir_all(&dir).unwrap());
    std::fs::create_dir_all(dir.join("home/.ssh")).unwrap();
    let keyed = Command::new("ssh-keygen")
        .args(["-q", "-t", "ed25519", "-N", "", "-C", "tester", "-f"])
        .arg(dir.join("home/.ssh/id_ed25519"))
        .status()
        .unwrap();
    assert_eq!(keyed.code(), Some(0));
    (praxis_core::open(Place::At(&dir)).unwrap(), dir)
}

fn shell(dir: &Path, page: mpsc::Sender<String>, clock: Clock) -> Shell {
    Shell {
        praxis: Path::new(env!("CARGO_BIN_EXE_praxis")).to_owned(),
        root: dir.to_owned(),
        home: dir.join("home"),
        start: dir.to_owned(),
        person: praxis::person(&dir.join("home")),
        clock,
        page,
    }
}

fn opened(store: &Store, shell: &Shell) -> State {
    State::new(
        read(store, shell, praxis::TAG, &Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        praxis::TAG.to_owned(),
    )
}

fn members(state: &State, set: &str) -> BTreeSet<String> {
    state.graph().sets.get(set).cloned().unwrap()
}

enum K {
    Code(KeyCode),
    Text(&'static str),
}

fn press(store: &mut Store, shell: &Shell, state: State, keys: &[K]) -> State {
    keys.iter()
        .flat_map(|key| match key {
            K::Code(code) => vec![KeyEvent::from(*code)],
            K::Text(text) => text
                .chars()
                .map(|c| KeyEvent::from(KeyCode::Char(c)))
                .collect(),
        })
        .fold(state, |state, key| {
            perform(store, shell, state, Input::Key(key)).expect("no key here quits")
        })
}

#[test]
fn a_person_claims_then_accepts_and_rejects_by_a_signed_word() {
    let (mut store, dir) = store("first");
    let shell = shell(&dir, mpsc::channel().0, SystemTime::now);
    let state = opened(&store, &shell);
    assert_eq!(
        state.graph().machines,
        BTreeSet::from([praxis::person(&dir.join("home")).unwrap().id]),
        "the first set holds the person's machine"
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("C"),
            K::Text("a claim"),
            K::Code(KeyCode::Enter),
            K::Text("A"),
            K::Text("C"),
            K::Text("another"),
            K::Code(KeyCode::Enter),
            K::Text("R"),
        ],
    );
    assert_eq!(
        (
            state.graph().claims.len(),
            members(&state, "accepted").len(),
            state.graph().reject.len()
        ),
        (2, 1, 1),
        "{}",
        screen(&state)
    );
    assert!(
        screen(&state).contains("accepted     px-1 a claim")
            && screen(&state).contains("not accepted px-2 another"),
        "{}",
        screen(&state)
    );
    let again = press(&mut store, &shell, state, &[K::Text("A")]);
    assert!(
        screen(&again).contains("already has an execution on the claim"),
        "{}",
        screen(&again)
    );
}

#[test]
fn m_assigns_the_focused_claims_and_w_works_the_claims_on_screen() {
    let (mut store, dir) = store("work");
    let script = "#!/bin/sh\ncat >/dev/null\nprintf 'said' >&2\n";
    std::fs::write(dir.join("say"), script).unwrap();
    let (page, pages) = mpsc::channel();
    let shell = shell(&dir, page, SystemTime::now);
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("D"),
            K::Text("say"),
            K::Code(KeyCode::Enter),
            K::Text("C"),
            K::Text("say first"),
            K::Code(KeyCode::Enter),
            K::Text("C"),
            K::Text("say then"),
            K::Code(KeyCode::Enter),
            K::Text("g "),
            K::Code(KeyCode::Down),
            K::Text(" M"),
            K::Text("say"),
            K::Code(KeyCode::Enter),
        ],
    );
    let machine = praxis_core::hash(script.as_bytes());
    assert_eq!(
        (
            state
                .graph()
                .assignment
                .iter()
                .map(|(_, by)| by.clone())
                .collect::<Vec<_>>(),
            members(&state, "unexecuted").len()
        ),
        (vec![machine.clone(), machine.clone()], 2),
        "{}",
        screen(&state)
    );
    let state = press(&mut store, &shell, state, &[K::Text("W")]);
    let state = (0..200)
        .try_fold(state, |state, _| {
            std::thread::sleep(Duration::from_millis(50));
            let read =
                perform(&mut store, &shell, state, Input::Tick).expect("a tick does not quit");
            if members(&read, "unexecuted").is_empty() && read.graph().lease.is_empty() {
                std::ops::ControlFlow::Break(read)
            } else {
                std::ops::ControlFlow::Continue(read)
            }
        })
        .break_value()
        .expect("the work settles within ten seconds");
    let executions: Vec<(String, String)> = state
        .graph()
        .actions
        .iter()
        .filter_map(|action| match &action.act {
            Act::Execute { claim, .. } if action.by == machine => {
                Some((claim.clone(), action.id.clone()))
            }
            Act::Claim { .. }
            | Act::Revise { .. }
            | Act::Execute { .. }
            | Act::Assign { .. }
            | Act::Unassign { .. } => None,
        })
        .collect();
    assert_eq!(
        (members(&state, "accepted").len(), executions.len()),
        (2, 2),
        "{}",
        screen(&state)
    );
    let state = press(&mut store, &shell, state, &[K::Text("gw")]);
    let first = executions
        .iter()
        .find(|(claim, _)| Some(claim) == state.graph().order.first())
        .map(|(_, action)| action.clone())
        .unwrap();
    assert_eq!(pages.try_recv(), Ok(first.clone()));
    let (trace, traced) = mpsc::channel();
    praxis_core::trace(&store, &first, Sent(trace)).unwrap();
    assert_eq!(traced.iter().collect::<Vec<_>>().concat(), b"said");
}

#[test]
fn brackets_step_back_through_the_actions_and_forward_to_live() {
    let (mut store, dir) = store("time");
    let shell = shell(&dir, mpsc::channel().0, SystemTime::now);
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("C"),
            K::Text("one"),
            K::Code(KeyCode::Enter),
            K::Text("C"),
            K::Text("two"),
            K::Code(KeyCode::Enter),
        ],
    );
    let head = state.head().map(str::to_owned).unwrap();
    let back = press(&mut store, &shell, state, &[K::Text("[")]);
    assert!(screen(&back).contains("read-only"), "{}", screen(&back));
    assert_eq!(back.graph().claims.len(), 1);
    let refused = press(&mut store, &shell, back, &[K::Text("C")]);
    assert!(
        screen(&refused).contains("time mode is read-only"),
        "{}",
        screen(&refused)
    );
    let live = press(&mut store, &shell, refused, &[K::Text("]")]);
    assert_eq!(
        (live.head(), live.graph().claims.len()),
        (Some(head.as_str()), 2)
    );
    assert!(
        screen(&live).contains(&format!("live {}", &head[..8])),
        "{}",
        screen(&live)
    );
}

#[test]
fn e_reads_in_the_next_tag() {
    let (mut store, dir) = store("tags");
    let shell = shell(&dir, mpsc::channel().0, SystemTime::now);
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("C"),
            K::Text("seen by the tester"),
            K::Code(KeyCode::Enter),
            K::Text("A"),
        ],
    );
    praxis::hold(
        &dir.join("home"),
        "other",
        &BTreeSet::from([praxis_core::hash(b"somebody else")]),
    )
    .unwrap();
    let state = perform(&mut store, &shell, state, Input::Tick).unwrap();
    assert_eq!(members(&state, "accepted").len(), 1);
    let switched = press(&mut store, &shell, state, &[K::Text("e")]);
    assert_eq!(
        (switched.tag(), members(&switched, "accepted").len()),
        ("other", 0)
    );
    let back = press(&mut store, &shell, switched, &[K::Text("e")]);
    assert_eq!(
        (back.tag(), members(&back, "accepted").len()),
        (praxis::TAG, 1)
    );
}

struct Sent(mpsc::Sender<Vec<u8>>);

impl std::io::Write for Sent {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .send(bytes.to_vec())
            .map(|()| bytes.len())
            .map_err(std::io::Error::other)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
