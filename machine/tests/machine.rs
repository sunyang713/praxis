//! `M = (S, s₀, F, Σ, δ, V)`, the constraints of automata-spec `:13-20`, δ as
//! a lookup, and β zipped into the steps.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_machine::{Accept, Arity, Invalid, Machine, Next, Step, Symbol, Target};
use std::collections::BTreeSet;

fn step(done: Option<Target>, fail: Option<Target>, see: &[usize]) -> Step<()> {
    Step {
        done,
        fail,
        see: see.iter().copied().collect::<BTreeSet<_>>(),
        bind: (),
    }
}

// implement → verify; verify fails back to implement, which then sees the
// critique (complete-spec `:198-202`).
fn implement_verify() -> Machine<()> {
    Machine::new(
        step(Some(Target::Step(1)), None, &[1]),
        vec![step(Some(Target::Final(0)), Some(Target::Step(0)), &[0])],
        vec![Accept::Auto],
    )
    .unwrap()
}

// Where a transition lands, as the target it names and a final's policy.
fn lands<B>(next: Option<Next<'_, B>>) -> Option<(Target, Option<Accept>)> {
    next.map(|next| match next {
        Next::Step(at) => (Target::Step(at.index), None),
        Next::Final { index, accept } => (Target::Final(index), Some(accept)),
    })
}

#[test]
fn implement_verify_runs_through_delta() {
    let machine = implement_verify();
    let implement = machine.start();
    assert_eq!(implement.index, 0);
    assert_eq!(lands(machine.next(&implement, Symbol::Fail)), None);
    let verify = machine
        .next(&implement, Symbol::Done)
        .and_then(|next| match next {
            Next::Step(at) => Some(at),
            Next::Final { .. } => None,
        })
        .unwrap();
    assert_eq!(verify.index, 1);
    assert_eq!(verify.step.see, BTreeSet::from([0]));
    assert_eq!(
        lands(machine.next(&verify, Symbol::Fail)),
        Some((Target::Step(0), None))
    );
    assert_eq!(
        lands(machine.next(&verify, Symbol::Done)),
        Some((Target::Final(0), Some(Accept::Auto)))
    );
}

#[test]
fn some_state_is_final() {
    assert_eq!(
        Machine::new(
            step(Some(Target::Step(0)), None, &[]),
            Vec::new(),
            Vec::new()
        ),
        Err(Invalid::NoFinal)
    );
}

#[test]
fn every_target_is_a_state() {
    [
        (step(Some(Target::Step(5)), None, &[]), Target::Step(5)),
        (step(Some(Target::Final(5)), None, &[]), Target::Final(5)),
        (
            step(Some(Target::Final(0)), Some(Target::Step(5)), &[]),
            Target::Step(5),
        ),
        (step(Some(Target::Final(0)), None, &[5]), Target::Step(5)),
    ]
    .into_iter()
    .for_each(|(first, target)| {
        assert_eq!(
            Machine::new(first, Vec::new(), vec![Accept::Hold]),
            Err(Invalid::Dangling { step: 0, target })
        );
    });
}

#[test]
fn bind_puts_the_ith_binding_on_step_i() {
    let bound = implement_verify()
        .bind(vec!["implement", "verify"])
        .unwrap();
    assert_eq!(
        bound.steps().map(|step| step.bind).collect::<Vec<_>>(),
        ["implement", "verify"]
    );
    assert_eq!(
        bound
            .steps()
            .map(|step| step.on(Symbol::Fail))
            .collect::<Vec<_>>(),
        [None, Some(Target::Step(0))]
    );
}

#[test]
fn bind_needs_one_binding_per_step() {
    [0, 1, 3].into_iter().for_each(|bindings| {
        assert_eq!(
            implement_verify().bind(vec![(); bindings]),
            Err(Arity { steps: 2, bindings })
        );
    });
}
