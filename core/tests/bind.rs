//! PD13's rule where M meets β: a prompt-bound step has no `fail` edge, and
//! β has one binding per step.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use praxis_core::binding::{self, Binding, Refusal};
use praxis_machine::{Accept, Arity, Machine, Step, Target};
use std::collections::BTreeSet;
use std::path::PathBuf;

// implement → verify, with verify's `fail` back to implement.
fn implement_verify() -> Machine<()> {
    Machine::new(
        Step {
            done: Some(Target::Step(1)),
            fail: None,
            see: BTreeSet::from([1]),
            bind: (),
        },
        vec![Step {
            done: Some(Target::Final(0)),
            fail: Some(Target::Step(0)),
            see: BTreeSet::from([0]),
            bind: (),
        }],
        vec![Accept::Auto],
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
fn a_prompt_may_bind_a_step_with_no_fail_edge() {
    let bound = binding::bind(implement_verify(), vec![prompt(), check()]).unwrap();
    assert_eq!(
        bound
            .machine()
            .steps()
            .map(|step| step.bind.clone())
            .collect::<Vec<_>>(),
        [prompt(), check()]
    );
}

#[test]
fn a_prompt_may_not_bind_a_step_with_a_fail_edge() {
    assert_eq!(
        binding::bind(implement_verify(), vec![check(), prompt()]),
        Err(Refusal::PromptCanFail { step: 1 })
    );
}

#[test]
fn beta_has_one_binding_per_step() {
    [vec![check()], vec![check(), check(), check()]]
        .into_iter()
        .for_each(|bindings| {
            let count = bindings.len();
            assert_eq!(
                binding::bind(implement_verify(), bindings),
                Err(Refusal::Arity(Arity {
                    steps: 2,
                    bindings: count
                }))
            );
        });
}
