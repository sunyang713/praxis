pub(crate) mod cas;
pub(crate) mod log;
pub(crate) mod run;

use crate::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::path::{Path, PathBuf};

pub struct Store {
    conn: Connection,
    pub dir: PathBuf,
}

#[derive(Clone, Copy)]
pub(crate) struct Conn<'a>(&'a Connection);

#[derive(Clone, Copy, Debug)]
pub enum Place<'a> {
    Nearest { start: &'a Path, home: &'a Path },
    At(&'a Path),
}

pub fn open(place: Place<'_>) -> Result<Store> {
    let dir = match place {
        Place::Nearest { start, home } => start
            .ancestors()
            .find(|dir| dir.join(".praxis").join("praxis.db").is_file())
            .unwrap_or(home),
        Place::At(dir) => dir,
    }
    .join(".praxis");
    std::fs::create_dir_all(&dir)?;
    let conn = Connection::open(dir.join("praxis.db"))?;
    let tables: Vec<String> = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    match (tables.is_empty(), tables.iter().any(|name| name == "event")) {
        (false, false) => Err(Error::OtherSchema(dir)),
        (true, _) | (false, true) => conn
            .execute_batch(include_str!("schema.sql"))
            .map(|()| Store { conn, dir })
            .map_err(Error::from),
    }
}

impl Store {
    pub(crate) fn conn(&self) -> Conn<'_> {
        Conn(&self.conn)
    }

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
