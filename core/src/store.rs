pub(crate) mod log;

use crate::error::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub struct Store {
    pub conn: Connection,
    pub dir: PathBuf,
    pub given: Vec<praxis_log::Claim>,
}

#[derive(Clone, Copy)]
pub(crate) struct Conn<'a>(&'a Connection);

pub fn discover<R>(
    start: &Path,
    named: &[PathBuf],
    found: impl FnOnce(&Path) -> R,
    none: impl FnOnce(String) -> R,
) -> R {
    let (places, said): (Vec<&Path>, String) = match named {
        [] => (
            start.ancestors().collect(),
            format!(
                "no store in {} or above it. Make a store with `praxis init`",
                start.display()
            ),
        ),
        [.., dir] => (
            vec![dir.as_path()],
            format!(
                "no store in {0}. Make a store there with `praxis init --store {0}`",
                dir.display()
            ),
        ),
    };
    match places
        .into_iter()
        .find(|dir| dir.join(".praxis").join("praxis.db").is_file())
    {
        Some(dir) => found(dir),
        None => none(said),
    }
}

const SCHEMA: &str = include_str!("schema.sql");

fn schema(conn: &Connection) -> Result<BTreeSet<(String, String, Option<String>)>> {
    Ok(conn
        .prepare("SELECT type, name, sql FROM sqlite_master")?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?)
}

pub fn open(dir: &Path) -> Result<Store> {
    let dir = dir.join(".praxis");
    std::fs::create_dir_all(&dir)?;
    let mut conn = Connection::open(dir.join("praxis.db"))?;
    let made = Connection::open_in_memory()?;
    made.execute_batch(SCHEMA)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    match schema(&tx)? {
        found if found.is_empty() => tx.execute_batch(SCHEMA).map_err(Error::from),
        found if found == schema(&made)? => Ok(()),
        _ => Err(Error::OtherSchema(dir.clone())),
    }?;
    tx.commit()?;
    Ok(Store {
        conn,
        dir,
        given: Vec::new(),
    })
}

pub fn last(store: &Store) -> Result<BTreeSet<String>> {
    store.read(log::read).map(|log| log::last(&log.actions))
}

pub fn action(store: &Store, prefix: &str) -> Result<String> {
    store.read(log::read).and_then(|log| {
        log::unique(log.actions.iter().map(|action| &action.id), prefix)
            .ok_or_else(|| Error::NoAction(prefix.to_owned()))
    })
}

pub fn entries(store: &Store) -> Result<praxis_log::Log> {
    store.read(log::read)
}

pub fn view(
    store: &Store,
    at: &BTreeSet<String>,
    keys: &BTreeSet<String>,
    limits: &BTreeSet<(String, String)>,
    aside: &BTreeSet<String>,
) -> Result<praxis_log::View> {
    match store.read(log::read) {
        Ok(log) => match praxis_log::view(&log, at, keys, limits, aside) {
            Ok(view) => Ok(view),
            Err(e) => Err(Error::from(e)),
        },
        Err(e) => Err(e),
    }
}

impl Store {
    pub(crate) fn read<T>(&self, f: impl FnOnce(Conn<'_>) -> Result<T>) -> Result<T> {
        let tx = self.conn.unchecked_transaction()?;
        let read = f(Conn(&tx))?;
        tx.commit()?;
        Ok(read)
    }

    pub(crate) fn write<T>(&mut self, f: impl FnOnce(Conn<'_>) -> Result<T>) -> Result<T> {
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let wrote = f(Conn(&tx))?;
        tx.commit()?;
        Ok(wrote)
    }
}
