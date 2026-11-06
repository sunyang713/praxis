//! Blobs by hash and Merkle trees. Knows no claim and no machine: "The CAS
//! serves all three scopes" (`praxis-automata-spec.md:769`).
//!
//! One table, one type (complete-spec `:84-89`): a blob is bytes named by
//! `sha256(content)`, and a manifest is a blob too, in an encoding nothing
//! outside this crate reads.

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug)]
pub enum Error {
    Sql(rusqlite::Error),
    Missing(Hash),
    NotAHash(String),
    PathTooLong(usize, std::num::TryFromIntError),
    Truncated(&'static str),
    PathNotUtf8(std::string::FromUtf8Error),
    NotCanonical,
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
            Self::PathTooLong(len, _) => write!(f, "manifest path of {len} bytes exceeds u32"),
            Self::Truncated(field) => write!(f, "manifest truncated in {field}"),
            Self::PathNotUtf8(e) => write!(f, "manifest path is not UTF-8: {e}"),
            Self::NotCanonical => write!(f, "manifest entries are not sorted and unique"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sql(e) => Some(e),
            Self::PathNotUtf8(e) => Some(e),
            Self::PathTooLong(_, e) => Some(e),
            Self::Missing(_) | Self::NotAHash(_) | Self::Truncated(_) | Self::NotCanonical => None,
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

/// A directory listing: path to blob. The map's order is the encoding's.
pub type Manifest = BTreeMap<String, Hash>;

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

/// Each entry is `path_len:u32le || path_bytes || hash_raw:32bytes`, in path
/// order (complete-spec `:89`).
pub fn encode(manifest: &Manifest) -> Result<Vec<u8>> {
    manifest
        .iter()
        .map(|(path, hash)| {
            u32::try_from(path.len())
                .map_err(|e| Error::PathTooLong(path.len(), e))
                .map(|len| [&len.to_le_bytes()[..], path.as_bytes(), &hash.0].concat())
        })
        .collect::<Result<Vec<_>>>()
        .map(|entries| entries.concat())
}

/// The inverse of `encode`, defined only on what `encode` produces: bytes
/// that decode but re-encode differently are `NotCanonical`.
pub fn decode(bytes: &[u8]) -> Result<Manifest> {
    let manifest = std::iter::successors((!bytes.is_empty()).then(|| entry(bytes)), |prev| {
        prev.as_ref()
            .ok()
            .filter(|(.., rest)| !rest.is_empty())
            .map(|(.., rest)| entry(rest))
    })
    .map(|step| step.map(|(path, hash, _)| (path, hash)))
    .collect::<Result<Manifest>>()?;
    (encode(&manifest)? == bytes)
        .then_some(manifest)
        .ok_or(Error::NotCanonical)
}

fn entry(bytes: &[u8]) -> Result<(String, Hash, &[u8])> {
    let (len, rest) = bytes
        .split_first_chunk::<4>()
        .ok_or(Error::Truncated("path length"))?;
    let (path, rest) = usize::try_from(u32::from_le_bytes(*len))
        .ok()
        .and_then(|len| rest.split_at_checked(len))
        .ok_or(Error::Truncated("path"))?;
    let (hash, rest) = rest
        .split_first_chunk::<32>()
        .ok_or(Error::Truncated("hash"))?;
    String::from_utf8(path.to_vec())
        .map(|path| (path, Hash(*hash), rest))
        .map_err(Error::PathNotUtf8)
}
