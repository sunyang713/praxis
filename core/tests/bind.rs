//! PD13's rule where M meets β: a prompt-bound state has no `fail` edge, and
//! β has one binding per non-final state.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::binding::{self, Binding, Refusal};
use praxis_machine::{Machine, State};
use std::collections::BTreeSet;
use std::path::PathBuf;

// implement → verify, with verify's `fail` back to implement.
fn implement_verify() -> Machine {
    Machine::new(
        0,
        vec![
            State::Step {
                done: Some(1),
                fail: None,
                see: BTreeSet::from([1]),
            },
            State::Step {
                done: Some(2),
                fail: Some(0),
                see: BTreeSet::from([0]),
            },
            State::Final,
        ],
    )
    .unwrap()
}

fn prompt() -> Binding {
    Binding::Prompt(b"implement the request".to_vec())
}

fn check() -> Binding {
    Binding::Check(PathBuf::from("/usr/bin/true"))
}

#[test]
fn a_prompt_may_bind_a_state_with_no_fail_edge() {
    let bound = binding::bind(implement_verify(), vec![prompt(), check()]).unwrap();
    assert_eq!(bound.machine(), &implement_verify());
    assert_eq!(bound.bindings(), [prompt(), check()].as_slice());
}

#[test]
fn a_prompt_may_not_bind_a_state_with_a_fail_edge() {
    assert_eq!(
        binding::bind(implement_verify(), vec![check(), prompt()]),
        Err(Refusal::PromptCanFail { state: 1 })
    );
}

#[test]
fn beta_has_one_binding_per_non_final_state() {
    [vec![check()], vec![check(), check(), check()]]
        .into_iter()
        .for_each(|bindings| {
            let count = bindings.len();
            assert_eq!(
                binding::bind(implement_verify(), bindings),
                Err(Refusal::Arity {
                    steps: 2,
                    bindings: count
                })
            );
        });
}
