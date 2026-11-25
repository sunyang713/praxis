use crate::Result;
use crate::cas::Hash;
use rusqlite::Connection;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Store {
    pub(crate) conn: Connection,
    pub dir: PathBuf,
}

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
    conn.execute_batch(include_str!("schema.sql"))?;
    Ok(Store { conn, dir })
}

pub(crate) fn machines(store: &Store) -> Result<BTreeMap<String, PathBuf>> {
    let folder = store.dir.join("machines");
    folder
        .is_dir()
        .then(|| {
            std::fs::read_dir(&folder)?
                .map(|file| {
                    let path = file?.path();
                    Ok((Hash::of(&std::fs::read(&path)?).to_string(), path))
                })
                .collect::<Result<BTreeMap<String, PathBuf>>>()
        })
        .transpose()
        .map(Option::unwrap_or_default)
}
