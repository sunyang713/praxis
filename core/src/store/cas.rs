use super::Conn;
use crate::Result;
use rusqlite::{OptionalExtension, params};
use sha2::{Digest, Sha256};

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn hash(content: &[u8]) -> String {
    hex(&Sha256::digest(content))
}

pub(crate) fn put(conn: Conn<'_>, content: &[u8]) -> Result<String> {
    let hash = hash(content);
    conn.0
        .execute(
            "INSERT INTO blobs (hash, content) VALUES (?1, ?2) ON CONFLICT (hash) DO NOTHING",
            params![hash, content],
        )
        .map(|_| hash)
        .map_err(crate::Error::from)
}

pub(crate) fn get(conn: Conn<'_>, hash: &str) -> Result<Option<Vec<u8>>> {
    conn.0
        .query_row("SELECT content FROM blobs WHERE hash = ?1", [hash], |r| {
            r.get(0)
        })
        .optional()
        .map_err(crate::Error::from)
}
