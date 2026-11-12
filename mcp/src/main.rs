//! The MCP's boundary. It reads `HOME` once and opens the store under
//! `~/.praxis/` (PD25), then answers each line of stdin on stdout, one
//! JSON-RPC message per line, until stdin ends, carrying the session from
//! line to line. An error that ends the program reaches `main`, which
//! prints it.

use praxis_core::store;
use praxis_mcp::{Session, respond};
use std::error::Error;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

fn main() -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        let dir = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?).join(".praxis");
        fs::create_dir_all(&dir)?;
        let mut conn = store::open(&dir.join("praxis.db"))?;
        // The server's abbrev (PD47), from its executable, read once.
        let abbrev = store::abbrev(&fs::read(env::current_exe()?)?);
        io::stdin()
            .lock()
            .lines()
            .try_fold(Session::new(abbrev), |session, line| {
                let (session, reply) = respond(&mut conn, session, &line?);
                reply
                    .map_or(Ok(()), |reply| writeln!(io::stdout(), "{reply}"))
                    .map(|()| session)
                    .map_err(Box::<dyn Error>::from)
            })
            .map(drop)
    })();
    match ran {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("praxis-mcp: {e}");
            ExitCode::FAILURE
        }
    }
}
