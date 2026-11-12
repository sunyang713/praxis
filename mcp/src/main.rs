//! The MCP's boundary. It reads `HOME` once and opens the store nearest
//! the directory Claude Code starts it in, or `~/.praxis/` (PD53), then answers each line of stdin on stdout, one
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
        let dir = store::find(
            &env::current_dir()?,
            &PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?),
        )
        .join(".praxis");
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
    // The handler returns the exit and its line, and the line is written
    // after it (D55).
    let (code, line) = ran.map_or_else(
        |e| (ExitCode::FAILURE, format!("praxis-mcp: {e}\n")),
        |()| (ExitCode::SUCCESS, String::new()),
    );
    eprint!("{line}");
    code
}
