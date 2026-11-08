//! Blobs by hash. Knows no claim and no machine: "The CAS serves all three
//! scopes" (`praxis-automata-spec.md:769`).
//!
//! One table, one type (complete-spec `:84`): a blob is bytes named by
//! `sha256(content)`.

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::fmt;
use std::str::FromStr;

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Missing(Hash),
    NotAHash(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(e) => write!(f, "{e}"),
            Self::Missing(hash) => write!(f, "no blob {hash}"),
            Self::NotAHash(text) => write!(f, "not a sha256 hex digest: {text:?}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::Missing(_) | Self::NotAHash(_) => None,
        }
    }
}

/// A sha256 digest. Displayed and stored as 64 lowercase hex digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hash([u8; 32]);

impl Hash {
    pub fn of(content: &[u8]) -> Self {
        Self(Sha256::digest(content).into())
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl FromStr for Hash {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        let not_a_hash = || Error::NotAHash(text.to_owned());
        (text.len() == 64 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .then_some(())
            .ok_or_else(not_a_hash)?;
        text.as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                std::str::from_utf8(pair)
                    .ok()
                    .and_then(|digits| u8::from_str_radix(digits, 16).ok())
                    .ok_or_else(not_a_hash)
            })
            .collect::<Result<Vec<u8>>>()
            .and_then(|bytes| {
                <[u8; 32]>::try_from(bytes.as_slice())
                    .map_err(|e| Error::NotAHash(format!("{text} ({e})")))
            })
            .map(Self)
    }
}

pub fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS blobs (hash TEXT PRIMARY KEY, content BLOB NOT NULL);
         CREATE TRIGGER IF NOT EXISTS blobs_no_update BEFORE UPDATE ON blobs
         BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;
         CREATE TRIGGER IF NOT EXISTS blobs_no_delete BEFORE DELETE ON blobs
         BEGIN SELECT RAISE(ABORT, 'blobs are immutable'); END;",
    )
    .map_err(Error::from)
}

/// Stores `content` under its hash. Storing the same bytes again is a no-op.
pub fn put(conn: &Connection, content: &[u8]) -> Result<Hash> {
    let hash = Hash::of(content);
    conn.execute(
        "INSERT INTO blobs (hash, content) VALUES (?1, ?2) ON CONFLICT (hash) DO NOTHING",
        params![hash.to_string(), content],
    )
    .map(|_| hash)
    .map_err(Error::from)
}

pub fn get(conn: &Connection, hash: &Hash) -> Result<Vec<u8>> {
    conn.query_row(
        "SELECT content FROM blobs WHERE hash = ?1",
        [hash.to_string()],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(Error::Missing(*hash))
}
