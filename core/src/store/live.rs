use super::{Store, log};
use crate::{Error, Result};
use rusqlite::params;
use std::collections::BTreeSet;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Lease {
    pub file: File,
    pub token: i64,
}

fn locked(dir: &Path, claim: &str, machine: &str) -> PathBuf {
    dir.join("lease").join(format!("{claim}-{machine}"))
}

pub fn lease(store: &mut Store, claim: &str, machine: &str) -> Result<Lease> {
    let claim = store.read(|conn| log::resolve(&log::read(conn)?, claim))?;
    let path = locked(&store.dir, &claim, machine);
    std::fs::create_dir_all(store.dir.join("lease"))?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.lock()?;
    store
        .write(|conn| {
            conn.0
                .query_row(
                    "INSERT INTO lease (claim, machine, token) VALUES (?1, ?2, 1)
                     ON CONFLICT (claim, machine) DO UPDATE SET token = lease.token + 1
                     RETURNING token",
                    params![claim, machine],
                    |r| r.get(0),
                )
                .map_err(Error::from)
        })
        .map(|token| Lease { file, token })
}

pub fn leases(store: &Store) -> Result<BTreeSet<(String, String)>> {
    store
        .read(|conn| {
            conn.0
                .prepare("SELECT claim, machine FROM lease")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(String, String)>>>()
                .map_err(Error::from)
        })?
        .into_iter()
        .filter_map(|(claim, machine)| {
            match File::open(locked(&store.dir, &claim, &machine))
                .map_err(TryLockError::Error)
                .and_then(|file| file.try_lock_shared())
            {
                Ok(()) => None,
                Err(TryLockError::WouldBlock) => Some(Ok((claim, machine))),
                Err(TryLockError::Error(e)) if e.kind() == std::io::ErrorKind::NotFound => None,
                Err(TryLockError::Error(e)) => Some(Err(Error::from(e))),
            }
        })
        .collect()
}
