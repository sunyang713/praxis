//! The one composition of `cas` and `graph`: runs machines, holds the claim
//! mutex across a run, calls graph primitives, executes delegates
//! (`praxis-complete-spec.md:754`; a machine is one command since PD40).
//! Holds what every interface shares: the query (PD19), the store (PD25), and
//! the read and write a wire protocol carries (PD27).

pub mod api;
pub mod context;
pub mod delegate;
pub mod query;
pub mod run;
pub mod store;
