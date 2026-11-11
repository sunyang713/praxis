//! The one composition of `cas`, `graph`, and `machine`: runs tactics, holds
//! the claim mutex across a run, calls graph primitives, executes delegates
//! (`praxis-automata-spec.md:693-703`, `praxis-complete-spec.md:754`). Holds
//! what every interface shares: the query (PD19), the store (PD25), and the
//! read and write a wire protocol carries (PD27).

pub mod api;
pub mod binding;
pub mod context;
pub mod delegate;
pub mod query;
pub mod run;
pub mod store;
