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
    Disk, FIRST_VIEW, Person, Trusted, VOCABULARY, abbrev, by, first_line, joined, label, labels,
    lines, listed, machines, named, named_views, parted, plural, read, signer, told, trust,
    trusted, without,
};
pub(crate) use choices::{assigned, entered, key_of, keys_of, logged, trusting};
