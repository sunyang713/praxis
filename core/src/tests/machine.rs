use super::{LIMIT, by, claim, execute, free, gives, id, now, script, stated, store};
use crate::{End, Executed, Exit, Leased, Parts, Refusal};
use std::collections::BTreeSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SHORT: Duration = Duration::from_secs(1);

fn early() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_000)
}

fn late() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(2_000)
}

#[test]
fn a_machine_reads_the_context_and_the_answer_and_its_exit_is_recorded() {
    let mut store = store("machine-context", std::process::id());
    let echo = script("cat >&2");
    let peak = claim(&mut store, &stated("Peak load is 60,000"));
    let less = claim(&mut store, &stated("Capacity is 10,000"));
    let serves = claim(&mut store, &stated("The fleet serves peak load"));
    let margin = claim(&mut store, &gives(&[&less, &peak], Some(&serves)));
    let Executed::Execution { action, exit } = execute(&mut store, &margin, &echo, b"a proof")
    else {
        panic!("the machine gave no answer")
    };
    assert_eq!(exit, Exit::Accept);
    let [low, high] = if less < peak {
        ["Capacity is 10,000", "Peak load is 60,000"]
    } else {
        ["Peak load is 60,000", "Capacity is 10,000"]
    };
    let (trace, traced) = std::sync::mpsc::channel();
    crate::trace(&store, &action, Sent(trace)).unwrap();
    assert_eq!(
        String::from_utf8(traced.iter().collect::<Vec<_>>().concat()).unwrap(),
        format!(
            "statement 0\n\npremise {}\n{low}\npremise {}\n{high}\n\
             conclusion 26\nThe fleet serves peak load\nanswer 7\na proof\n",
            low.len(),
            high.len()
        )
    );
    let read = now(&store, &[&echo], SystemTime::now);
    assert_eq!(read.accept, BTreeSet::from([(margin, id(&echo))]));
    assert_eq!(
        read.actions.last().map(|action| action.answer.clone()),
        Some(crate::hash(b"a proof"))
    );
}

#[test]
fn an_actions_machine_reads_the_actions_lines_and_accepts_it_or_not() {
    let mut store = store("machine-action", std::process::id());
    let assigns = script("grep -q '^type assign$'");
    let a = claim(&mut store, &stated("a"));
    assert_eq!(
        crate::claim(&mut store, &stated("b"), &by(&assigns))
            .map(|wrote| wrote.id)
            .map_err(|e| e.to_string()),
        Err(Refusal::NotAccepted {
            machine: id(&assigns),
            end: End::Exit(1)
        }
        .to_string())
    );
    crate::assign(&mut store, &a, &free(), &by(&assigns)).unwrap();
    assert_eq!(
        now(&store, &[&assigns], SystemTime::now).assignment.len(),
        0,
        "the reader does not hold the assigned machine"
    );
    assert_eq!(
        now(&store, &[&assigns, &free()], SystemTime::now).assignment,
        BTreeSet::from([(a, id(&free()))])
    );
}

#[test]
fn any_end_but_zero_or_one_is_no_answer_and_records_nothing() {
    let mut store = store("machine-ends", std::process::id());
    let statement: Vec<u8> = (0..1 << 20).map(|i: u32| i.to_le_bytes()[0] | 1).collect();
    let large = claim(
        &mut store,
        &Parts {
            statement,
            ..Parts::default()
        },
    );
    let ended = |store: &mut crate::Store, body: &str, limit: Duration| match crate::execute(
        store,
        &large,
        &script(body),
        b"",
        limit,
        Some(&by(&free())),
    )
    .unwrap()
    {
        Executed::Execution { exit, .. } => Ok(exit),
        Executed::NoAnswer(end) => Err(end),
    };
    assert_eq!(ended(&mut store, "exit 3", LIMIT), Err(End::Exit(3)));
    assert_eq!(ended(&mut store, "kill -9 $$", LIMIT), Err(End::Signal(9)));
    assert_eq!(
        ended(&mut store, "sleep 2147483647", SHORT),
        Err(End::Timeout)
    );
    assert_eq!(
        now(&store, &[], SystemTime::now)
            .actions
            .iter()
            .map(|action| action.act.word())
            .collect::<Vec<_>>(),
        ["claim"]
    );
    assert_eq!(ended(&mut store, "exit 3", LIMIT), Err(End::Exit(3)));
    assert_eq!(ended(&mut store, "exit 1", LIMIT), Ok(Exit::Reject));
    assert_eq!(
        ended(&mut store, "sleep 2147483647 &", LIMIT),
        Ok(Exit::Accept),
        "returned once the leftover, which holds stderr and never ends by itself, was killed"
    );
    assert_eq!(
        ended(&mut store, "test \"$(wc -c)\" -gt 1048576", LIMIT),
        Ok(Exit::Accept),
        "a context larger than a pipe passes through whole"
    );
}

#[test]
fn a_machine_prints_on_a_run_that_gives_no_answer_the_answer_it_accepts() {
    let mut store = store("machine-work", std::process::id());
    let asks = script("tail -n 1 | grep -q '^the word$' && exit 0\nprintf 'the word'\nexit 2");
    let a = claim(&mut store, &stated("a"));
    let ran = crate::work(&store, &a, &id(&asks), LIMIT);
    assert_eq!(
        ran.as_ref().map_err(ToString::to_string),
        Err(Refusal::NoBytes(id(&asks)).to_string()),
        "the store holds no machine that no action names"
    );
    crate::assign(&mut store, &a, &asks, &by(&free())).unwrap();
    let ran = crate::work(&store, &a, &id(&asks), LIMIT).unwrap();
    assert_eq!(
        (ran.end, ran.printed.as_slice()),
        (End::Exit(2), b"the word".as_slice())
    );
    assert_eq!(
        now(&store, &[&asks], SystemTime::now).accept.len(),
        0,
        "the run that gives no answer records nothing"
    );
    let offered = crate::execute(&mut store, &a, &asks, &ran.printed, LIMIT, None).unwrap();
    assert!(
        matches!(
            offered,
            Executed::Execution {
                exit: Exit::Accept,
                ..
            }
        ),
        "{offered:?}"
    );
}

#[test]
fn a_lease_has_one_holder_until_it_lapses_and_its_token_only_grows() {
    let mut store = store("machine-lease", std::process::id());
    let judge = script("exit 0");
    let a = claim(&mut store, &stated("a"));
    let minute = Duration::from_secs(60);
    let pair = BTreeSet::from([(a.clone(), id(&judge))]);
    let leased = |store: &mut crate::Store, worker: &str, clock: crate::Clock| {
        crate::lease(store, "px-1", &id(&judge), worker, minute, clock).unwrap()
    };
    assert_eq!(leased(&mut store, "first", early), Leased::Token(1));
    assert_eq!(leased(&mut store, "first", early), Leased::Token(1));
    assert_eq!(
        leased(&mut store, "second", early),
        Leased::Held("first".to_owned())
    );
    assert_eq!(now(&store, &[], early).lease, pair);
    assert_eq!(now(&store, &[], late).lease, BTreeSet::new());
    assert_eq!(leased(&mut store, "second", late), Leased::Token(2));
    assert_eq!(
        leased(&mut store, "first", late),
        Leased::Held("second".to_owned())
    );
    assert_eq!(now(&store, &[], late).lease, pair);
    execute(&mut store, &a, &judge, b"");
    assert_eq!(
        now(&store, &[], late).lease,
        BTreeSet::new(),
        "an execution ends the lease, since the assignment is unexecuted no longer"
    );
}

struct Sent(std::sync::mpsc::Sender<Vec<u8>>);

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
