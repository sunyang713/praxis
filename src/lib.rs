pub mod cli;
pub mod manual;
pub mod mcp;
pub mod strategy;
pub mod tui;
pub mod work;
pub mod wui;

mod choices;

pub use choices::{
    Disk, Ended, FIRST_VIEW, LIMIT, Owed, Person, Trusted, VOCABULARY, abbrev, by, first_line,
    joined, label, labels, left, lines, listed, machines, named, named_views, parted, plural, read,
    said, signer, told, trust, trusted, without,
};
pub(crate) use choices::{Assigned, assigned, entered, ran, trusting, worked};
