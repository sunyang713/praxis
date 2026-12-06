use praxis::tui::shell::{Shell, perform, read};
use praxis::tui::{Input, State, Time};
use praxis_core::{Name, Store, Term, Type, Verdict};
use ratatui::buffer::Buffer;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use ratatui::layout::Rect;
use ratatui::widgets::Widget;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

const AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 200,
    height: 30,
};

fn row(state: &State, start: &str) -> Option<String> {
    screen(state)
        .lines()
        .find(|line| line.starts_with(start))
        .and_then(|line| line.split('│').next())
        .map(|pane| pane.trim_end().to_owned())
}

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
    (praxis_core::open(&dir).unwrap(), dir)
}

fn shell(dir: &Path, work: mpsc::Sender<Vec<String>>) -> Shell {
    Shell {
        praxis: Path::new(env!("CARGO_BIN_EXE_praxis")).to_owned(),
        root: dir.to_owned(),
        home: dir.join("home"),
        start: dir.to_owned(),
        person: praxis::person(&dir.join("home")),
        work,
        answer: mpsc::channel().0,
    }
}

#[test]
fn a_run_writes_its_trace_in_the_activity_pane_and_takes_a_key_as_the_answer() {
    let (mut store, dir) = store("activity");
    let (answer, answers) = mpsc::channel();
    let shell = Shell {
        answer,
        ..shell(&dir, mpsc::channel().0)
    };
    let state = opened(&store, &shell);
    assert!(!screen(&state).contains("activity"), "{}", screen(&state));
    let asked = [
        Input::Started(Vec::new()),
        Input::Trace("judge this claim:\r\n\u{1b}a claim\r\naccept or reject? ".to_owned()),
    ]
    .into_iter()
    .fold(state, |state, input| {
        perform(&mut store, &shell, state, input).unwrap()
    });
    assert!(
        screen(&asked).contains("activity: a accepts, r rejects")
            && screen(&asked).contains("accept or reject?")
            && row(&asked, " px-1").is_none(),
        "{}",
        screen(&asked)
    );
    let answered = press(&mut store, &shell, asked, &[K::Text("r"), K::Text("a")]);
    assert_eq!(
        answers.try_iter().collect::<Vec<_>>(),
        ["reject".to_owned(), "accept".to_owned()]
    );
    let ended = [
        Input::Trace("accept\r\n".to_owned()),
        Input::Worked(Ok("worked".to_owned())),
    ]
    .into_iter()
    .fold(answered, |state, input| {
        perform(&mut store, &shell, state, input).unwrap()
    });
    let after = press(&mut store, &shell, ended, &[K::Text("a")]);
    assert!(
        answers.try_recv().is_err() && screen(&after).contains(" activity ─"),
        "{}",
        screen(&after)
    );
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
    state.reconciliation().sets.get(set).cloned().unwrap()
}

fn judged(store: &mut Store, me: &praxis::Person, claim: &str, verdict: Verdict) {
    praxis::by(me, |by| {
        praxis_core::assign(store, claim, &me.machine, by)
            .and_then(|_| praxis_core::sign(store, claim, &me.machine, verdict, by))
    })
    .unwrap();
}

fn assigns(state: &State) -> usize {
    state
        .reconciliation()
        .actions
        .iter()
        .filter(|action| matches!(action.r#type, Type::Assign { .. }))
        .count()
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
fn a_person_claims_then_a_assigns_the_persons_machine_and_sends_the_claim_to_work() {
    let (mut store, dir) = store("first");
    let (work, worked) = mpsc::channel();
    let shell = shell(&dir, work);
    let me = praxis::person(&dir.join("home")).unwrap();
    let state = opened(&store, &shell);
    assert_eq!(
        state.reconciliation().machines,
        BTreeSet::from([me.id.clone()]),
        "the first tag trusts the person's machine"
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
        ],
    );
    let first = praxis::named(state.reconciliation(), "px-1").unwrap();
    let second = praxis::named(state.reconciliation(), "px-2").unwrap();
    assert_eq!(worked.try_recv(), Ok(vec![first.clone()]));
    assert_eq!(
        (
            state.reconciliation().assignment.clone(),
            state
                .reconciliation()
                .actions
                .iter()
                .filter(|action| matches!(action.r#type, Type::Sign { .. }))
                .count()
        ),
        (BTreeSet::from([(first.clone(), me.id.clone())]), 0),
        "{}",
        screen(&state)
    );
    praxis::by(&me, |by| {
        praxis_core::sign(&mut store, &first, &me.machine, Verdict::Accept, by)
    })
    .unwrap();
    judged(&mut store, &me, &second, Verdict::Reject);
    let state = perform(&mut store, &shell, state, Input::Tick).unwrap();
    assert_eq!(
        (
            state.reconciliation().claims.len(),
            members(&state, "accepted").len(),
            state.reconciliation().reject.len()
        ),
        (2, 1, 1),
        "{}",
        screen(&state)
    );
    assert!(
        row(&state, " px-1 a claim").is_some_and(|row| row.ends_with(" accepted"))
            && row(&state, " px-2 another").is_some_and(|row| row.ends_with("another")),
        "{}",
        screen(&state)
    );
    let before = assigns(&state);
    let again = press(&mut store, &shell, state, &[K::Text("A")]);
    assert_eq!(worked.try_recv(), Ok(vec![second]));
    assert_eq!(assigns(&again), before, "{}", screen(&again));
}

#[test]
fn m_picks_the_machine_for_the_focused_claims_and_w_sends_the_claims_on_screen_to_work() {
    let (mut store, dir) = store("work");
    let script = "#!/bin/sh\ncat >/dev/null\nprintf 'said' >&2\n";
    std::fs::write(dir.join("say"), script).unwrap();
    let (work, worked) = mpsc::channel();
    let shell = shell(&dir, work);
    let me = praxis::person(&dir.join("home")).unwrap();
    let machine = praxis_core::hash(script.as_bytes());
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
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
    assert!(
        screen(&state).contains("Enter assigns px-1 px-2")
            && row(
                &state,
                &format!(" {}  0 claims   0 accepts  0 rejects", &me.id[..8])
            )
            .is_some_and(|row| row.ends_with(" yours trusted")),
        "{}",
        screen(&state)
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[K::Text("Psay"), K::Code(KeyCode::Enter)],
    );
    assert!(
        screen(&state).contains(&format!(
            "assigned px-1 px-2 to {}; the tag default does not trust it",
            &machine[..8]
        )),
        "{}",
        screen(&state)
    );
    assert_eq!(state.reconciliation().assignment, BTreeSet::new());
    let state = press(
        &mut store,
        &shell,
        state,
        &[K::Code(KeyCode::BackTab), K::Text("T")],
    );
    assert!(
        row(
            &state,
            &format!(" {}  2 claims   0 accepts  0 rejects ", &machine[..8])
        )
        .is_some_and(|row| row.ends_with(" bytes trusted"))
            && screen(&state).contains("the tag default trusts 2 machines"),
        "{}",
        screen(&state)
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Code(KeyCode::BackTab),
            K::Text("g "),
            K::Code(KeyCode::Down),
            K::Text(" C"),
            K::Text("say last"),
            K::Code(KeyCode::Enter),
            K::Text("M"),
            K::Code(KeyCode::Enter),
        ],
    );
    assert_eq!(
        (
            state
                .reconciliation()
                .assignment
                .iter()
                .map(|(_, by)| by.clone())
                .collect::<Vec<_>>(),
            members(&state, "unsigned").len()
        ),
        (vec![machine.clone(), machine.clone(), machine.clone()], 3),
        "a machine the store has is assigned with no path typed: {}",
        screen(&state)
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[K::Code(KeyCode::BackTab), K::Text("T")],
    );
    assert_eq!(
        state.reconciliation().machines,
        BTreeSet::from([me.id.clone()]),
        "T on a trusted machine takes it out of the tag: {}",
        screen(&state)
    );
    let state = press(
        &mut store,
        &shell,
        state,
        &[K::Text("T"), K::Code(KeyCode::BackTab)],
    );
    let state = press(&mut store, &shell, state, &[K::Text("W")]);
    assert_eq!(
        worked
            .try_recv()
            .map(|claims| claims.into_iter().collect::<BTreeSet<_>>()),
        Ok(state.reconciliation().claims.keys().cloned().collect()),
        "{}",
        screen(&state)
    );
    let trusted = praxis::trusted(&dir.join("home"), praxis::TAG, &shell.person).unwrap();
    let lines = praxis::worked(
        &mut store,
        &trusted,
        &"*".parse::<Term>().unwrap(),
        &praxis::Worker {
            me: &me,
            terminal: None,
        },
    )
    .unwrap();
    assert!(
        lines.len() == 3 && lines.iter().all(|line| line.contains("accepted\nsaid")),
        "{lines:?}"
    );
    let state = perform(&mut store, &shell, state, Input::Tick).unwrap();
    let signed = state
        .reconciliation()
        .actions
        .iter()
        .filter(|action| {
            action.key == me.key
                && matches!(&action.r#type, Type::Sign { machine: of, .. } if *of == machine)
        })
        .count();
    assert_eq!(
        (members(&state, "accepted").len(), signed),
        (3, 3),
        "{}",
        screen(&state)
    );
}

#[test]
fn brackets_step_back_through_the_actions_and_forward_to_live() {
    let (mut store, dir) = store("time");
    let shell = shell(&dir, mpsc::channel().0);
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
    let head = state.last().map(str::to_owned).unwrap();
    let back = press(&mut store, &shell, state, &[K::Text("[")]);
    assert!(screen(&back).contains("read-only"), "{}", screen(&back));
    assert_eq!(back.reconciliation().claims.len(), 1);
    let refused = press(&mut store, &shell, back, &[K::Text("C")]);
    assert!(
        screen(&refused).contains("time mode is read-only"),
        "{}",
        screen(&refused)
    );
    let live = press(&mut store, &shell, refused, &[K::Text("]")]);
    assert_eq!(
        (live.last(), live.reconciliation().claims.len()),
        (Some(head.as_str()), 2)
    );
    assert!(
        screen(&live).contains(&format!("live {}", &head[..8])),
        "{}",
        screen(&live)
    );
}

#[test]
fn tab_and_shift_tab_switch_sides_and_leave_each_sides_query_as_it_was() {
    let (mut store, dir) = store("across");
    let shell = shell(&dir, mpsc::channel().0);
    let me = praxis::person(&dir.join("home")).unwrap();
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("C"),
            K::Text("judged"),
            K::Code(KeyCode::Enter),
            K::Text("C"),
            K::Text("left alone"),
            K::Code(KeyCode::Enter),
        ],
    );
    let claim = praxis::named(state.reconciliation(), "px-1").unwrap();
    judged(&mut store, &me, &claim, Verdict::Accept);
    let state = perform(&mut store, &shell, state, Input::Tick).unwrap();
    let bar = |state: &State| screen(state).lines().nth(28).unwrap().to_owned();
    let wide = bar(&state);
    let narrowed = press(
        &mut store,
        &shell,
        state,
        &[K::Text("g"), K::Code(KeyCode::Enter)],
    );
    let left = screen(&narrowed);
    assert_ne!(bar(&narrowed), wide, "Enter narrows the query: {left}");
    let there = press(&mut store, &shell, narrowed, &[K::Code(KeyCode::Tab)]);
    let machines = screen(&there);
    assert!(
        machines.contains(&format!(" {} ", &me.id[..8]))
            && machines.contains(" yours trusted")
            && bar(&there) != left.lines().nth(28).unwrap(),
        "Tab shows the machines under their own query: {machines}"
    );
    let back = press(&mut store, &shell, there, &[K::Code(KeyCode::Tab)]);
    assert_eq!(
        screen(&back),
        left,
        "Tab returns to the claims as they were left"
    );
    let shifted = press(&mut store, &shell, back, &[K::Code(KeyCode::BackTab)]);
    assert_eq!(screen(&shifted), machines, "Shift-Tab is the same switch");
    let home = press(&mut store, &shell, shifted, &[K::Code(KeyCode::BackTab)]);
    assert_eq!(screen(&home), left, "and returns the same way");
}

#[test]
fn a_comma_and_a_period_read_in_the_previous_and_the_next_tag() {
    let (mut store, dir) = store("tags");
    let shell = shell(&dir, mpsc::channel().0);
    let me = praxis::person(&dir.join("home")).unwrap();
    let state = opened(&store, &shell);
    let state = press(
        &mut store,
        &shell,
        state,
        &[
            K::Text("C"),
            K::Text("seen by the tester"),
            K::Code(KeyCode::Enter),
        ],
    );
    let claim = praxis::named(state.reconciliation(), "px-1").unwrap();
    judged(&mut store, &me, &claim, Verdict::Accept);
    praxis::trust(
        &dir.join("home"),
        "other",
        &praxis::Trusted {
            machines: BTreeSet::from([praxis_core::hash(b"somebody else")]),
            keys: BTreeSet::new(),
        },
    )
    .unwrap();
    let state = perform(&mut store, &shell, state, Input::Tick).unwrap();
    assert_eq!(members(&state, "accepted").len(), 1);
    let switched = press(&mut store, &shell, state, &[K::Text(".")]);
    assert_eq!(
        (switched.tag(), members(&switched, "accepted").len()),
        ("other", 0)
    );
    let back = press(&mut store, &shell, switched, &[K::Text(",")]);
    assert_eq!(
        (back.tag(), members(&back, "accepted").len()),
        (praxis::TAG, 1)
    );
    let around = press(&mut store, &shell, back, &[K::Text(",")]);
    assert_eq!(around.tag(), "other");
    let onward = press(&mut store, &shell, around, &[K::Text(".")]);
    assert_eq!(onward.tag(), praxis::TAG);
}
