pub mod cli;
pub mod mcp;
pub mod tui;
pub mod work;

use sha2::{Digest, Sha256};

pub fn abbrev(executable: &[u8]) -> String {
    Sha256::digest(executable)
        .iter()
        .take(3)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
