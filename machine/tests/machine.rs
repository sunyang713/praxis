//! `M = (S, s₀, F, Σ, δ, V)` and the constraints of automata-spec `:13-20`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_machine::{Invalid, Machine, State};
use std::collections::BTreeSet;

fn step(done: Option<usize>, fail: Option<usize>, see: &[usize]) -> State {
    State::Step {
        done,
        fail,
        see: see.iter().copied().collect::<BTreeSet<_>>(),
    }
}

// implement → verify; verify fails back to implement, which then sees the
// critique (complete-spec `:198-202`).
#[test]
fn implement_verify_is_a_machine() {
    let states = vec![
        step(Some(1), None, &[1]),
        step(Some(2), Some(0), &[0]),
        State::Final,
    ];
    let machine = Machine::new(0, states.clone()).unwrap();
    assert_eq!(machine.initial(), 0);
    assert_eq!(machine.states(), states.as_slice());
}

#[test]
fn the_initial_state_is_a_state() {
    assert_eq!(Machine::new(0, Vec::new()), Err(Invalid::NoInitial(0)));
    assert_eq!(
        Machine::new(2, vec![step(Some(1), None, &[]), State::Final]),
        Err(Invalid::NoInitial(2))
    );
}

#[test]
fn the_initial_state_is_not_final() {
    assert_eq!(
        Machine::new(0, vec![State::Final]),
        Err(Invalid::InitialIsFinal)
    );
}

#[test]
fn some_state_is_final() {
    assert_eq!(
        Machine::new(0, vec![step(Some(0), Some(0), &[])]),
        Err(Invalid::NoFinal)
    );
}

#[test]
fn every_target_is_a_state() {
    [
        step(Some(5), None, &[]),
        step(Some(1), Some(5), &[]),
        step(Some(1), None, &[5]),
    ]
    .into_iter()
    .for_each(|first| {
        assert_eq!(
            Machine::new(0, vec![first, State::Final]),
            Err(Invalid::Dangling {
                state: 0,
                target: 5
            })
        );
    });
}
