pub mod cli;
pub mod manual;
pub mod mcp;
pub mod strategy;
pub mod tui;
pub mod work;
pub mod wui;

mod choices;
mod run;

pub use choices::{
    VOCABULARY, abbrev, first_line, listed, machines, named, named_views, plural, told, without,
};
pub(crate) use choices::{
    Disk, FIRST_VIEW, Person, Trusted, assigned, by, entered, joined, key_of, keys_of, label, lines,
    logged, parted, read, signer, trust, trusted, trusting,
};
