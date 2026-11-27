use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, Page, State, Time};
use praxis_core::{Machine, Name, Place, Store};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::widgets::Widget;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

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
    (praxis_core::open(Place::At(&dir)).unwrap(), dir)
}

fn shell(dir: &Path, page: mpsc::Sender<Page>) -> Shell {
    Shell {
        praxis: Path::new(env!("CARGO_BIN_EXE_praxis")).to_owned(),
        root: dir.to_owned(),
        home: dir.join("home"),
        start: dir.to_owned(),
        person: Ok(praxis_core::hash(b"tester")),
        page,
    }
}

fn opened(store: &Store) -> State {
    State::new(
        read(store, None, None, &Time::Live).unwrap(),
        "focus".parse::<Name>().unwrap(),
        "~/a-test/.praxis".to_owned(),
        0,
    )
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
fn a_person_declares_a_first_environment_then_claims_and_accepts() {
    let (mut store, dir) = store("first");
    let shell = shell(&dir, mpsc::channel().0);
    let state = opened(&store);
    assert!(
        screen(&state).contains("no environment, so nothing reads as accepted"),
        "{}",
        screen(&state)
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[K::Text("D"), K::Code(KeyCode::Enter)],
    );
    assert_eq!(
        state.graph().machines.iter().cloned().collect::<Vec<_>>(),
        [praxis_core::hash(b"tester")]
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
        ],
    );
    let graph = state.graph();
    assert_eq!(
        (graph.order.len(), graph.accepted.len()),
        (1, 1),
        "{}",
        screen(&state)
    );
    assert!(
        screen(&state).contains("accepted     px-1 a claim"),
        "{}",
        screen(&state)
    );
}

#[test]
fn m_assigns_the_focused_claims_and_w_reconciles_the_claims_on_screen() {
    let (mut store, dir) = store("reconcile");
    let script = "#!/bin/sh\ncat\nprintf 'said' >&2\n";
    std::fs::write(dir.join("say"), script).unwrap();
    let (page, pages) = mpsc::channel();
    let shell = shell(&dir, page);
    let state = opened(&store);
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
        ],
    );
    let machine = praxis_core::hash(script.as_bytes());
    assert_eq!(
        state
            .graph()
            .pending
            .iter()
            .map(|(_, by)| by.clone())
            .collect::<Vec<_>>(),
        [machine.clone(), machine.clone()],
        "{}",
        screen(&state)
    );
    let state = press(&mut store, &shell, state, &[K::Text("W")]);
    let state = (0..200)
        .try_fold(state, |state, _| {
            std::thread::sleep(Duration::from_millis(50));
            let read = perform(&mut store, &shell, state, Input::Tick { now: 0 })
                .expect("a tick does not quit");
            let graph = read.graph();
            if graph.pending.is_empty() && graph.leases.is_empty() {
                std::ops::ControlFlow::Break(read)
            } else {
                std::ops::ControlFlow::Continue(read)
            }
        })
        .break_value()
        .expect("reconciliation settles within ten seconds");
    let graph = state.graph();
    assert_eq!(
        (
            graph.accepted.len(),
            graph
                .executions
                .iter()
                .filter(|execution| execution.machine == machine)
                .count()
        ),
        (2, 2),
        "{}",
        screen(&state)
    );
    let state = press(&mut store, &shell, state, &[K::Text("gw")]);
    let first = state
        .graph()
        .executions
        .iter()
        .find(|execution| Some(&execution.claim) == state.graph().order.first())
        .map(|execution| execution.id.clone())
        .unwrap();
    assert_eq!(pages.try_recv(), Ok(Page::Execution(first)));
}

#[test]
fn brackets_step_back_through_the_events_and_forward_to_live() {
    let (mut store, dir) = store("time");
    let shell = shell(&dir, mpsc::channel().0);
    let state = opened(&store);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("D"),
            K::Code(KeyCode::Enter),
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
    assert_eq!(back.graph().order.len(), 1);
    let refused = press(&mut store, &shell, back, &[K::Text("C")]);
    assert!(
        screen(&refused).contains("time mode is read-only"),
        "{}",
        screen(&refused)
    );
    let live = press(&mut store, &shell, refused, &[K::Text("]")]);
    assert_eq!(
        (live.head(), live.graph().order.len()),
        (Some(head.as_str()), 2)
    );
    assert!(
        screen(&live).contains(&format!("live {}", &head[..8])),
        "{}",
        screen(&live)
    );
}

#[test]
fn e_reads_in_the_next_environment() {
    let (mut store, dir) = store("environments");
    let shell = shell(&dir, mpsc::channel().0);
    let state = opened(&store);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("D"),
            K::Code(KeyCode::Enter),
            K::Text("C"),
            K::Text("seen by the tester"),
            K::Code(KeyCode::Enter),
            K::Text("A"),
        ],
    );
    let parents: Vec<String> = state.head().map(str::to_owned).into_iter().collect();
    let other = praxis_core::declare(
        &mut store,
        &parents,
        &[Machine::Hash(praxis_core::hash(b"somebody else"))],
    )
    .unwrap()
    .id;
    let first = state.environment().map(str::to_owned);
    let state = perform(&mut store, &shell, state, Input::Tick { now: 0 }).unwrap();
    assert_eq!(state.graph().accepted.len(), 1);
    let switched = press(&mut store, &shell, state, &[K::Text("e")]);
    assert_eq!(
        (switched.environment(), switched.graph().accepted.len()),
        (Some(other.as_str()), 0)
    );
    let back = press(&mut store, &shell, switched, &[K::Text("e")]);
    assert_eq!(back.environment().map(str::to_owned), first);
}
