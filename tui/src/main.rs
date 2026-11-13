//! The TUI's boundary. It reads `HOME` and its arguments once and resolves
//! the store and its focus file, `--store DIR`'s or the nearest from here up
//! (PD53), and the `praxis` that drains the queue (PD60), then loops:
//! one frame, then the inputs that arrived, a key's press, repeat, or release
//! (PD62) or the tick (PD20), and the end of any drain, through
//! `shell::perform`, then each trace to page, for which it hands the terminal
//! to `less` and takes it back. The kitty keyboard protocol's flags are on
//! while the TUI holds the alternate screen, and off while `less` does.
//! Every error that
//! ends the program reaches `main`, which restores the terminal and prints
//! it.

use praxis_core::query::Name;
use praxis_core::store;
use praxis_tui::shell::{Shell, perform, read};
use praxis_tui::{Input, Page, State, Time};
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::error::Error;
use std::io::{self, Write};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{env, fs};

// PD20: one tick for everything periodic.
const TICK: Duration = Duration::from_secs(1);

// The kitty keyboard protocol's flags, so the help pane can follow Shift
// (P57): all keys as escape codes reports Shift on its own, event types its
// release, and alternate keys a shifted key as the character it types, so
// `A` and `(` arrive as typed. A terminal without the protocol ignores them.
const KEYBOARD: KeyboardEnhancementFlags =
    KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
        .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
        })
}

fn main() -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
        // While `less` holds the terminal, raw mode is off, and ^C sends
        // SIGINT to the TUI's process group, `less` and the TUI alike; by
        // default it ended the TUI (P47). A handler replaces that default.
        // Unlike an ignored signal, a handler does not pass through exec, so
        // `less` keeps ^C as the key that stops it following. No one reads
        // the flag.
        signal_hook::flag::register(
            signal_hook::consts::SIGINT,
            Arc::new(AtomicBool::new(false)),
        )?;
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let root = match env::args().skip(1).collect::<Vec<_>>().as_slice() {
            [] => Ok(store::find(&env::current_dir()?, &home)),
            [flag, dir] if flag == "--store" => Ok(PathBuf::from(dir)),
            _ => Err("usage: praxis-tui [--store DIR]"),
        }?;
        let dir = root.join(".praxis");
        fs::create_dir_all(&dir)?;
        let exe = env::current_exe()?;
        // The view `w` pages a trace through, whatever store is open (PD57).
        let view = home.join(".praxis").join("view");
        let focus = dir.join("focus");
        // The focus file exists from the start, so every read of it reads.
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&focus)?;
        let mut conn = store::open(&dir.join("praxis.db"))?;
        let (ran, ends) = mpsc::channel();
        let (page, pages) = mpsc::channel();
        let shell = Shell {
            // The `praxis` of the TUI's own build: cargo builds both into one
            // folder, and an install keeps them together, so it is the file
            // beside this executable once its links are resolved. Praxis
            // names no install of its own (PD17).
            praxis: exe.canonicalize()?.with_file_name("praxis"),
            // The TUI as its proofs record it: its name and its executable's
            // abbrev (PD47), read once.
            machine: store::interface(
                &format!(
                    "{} {}",
                    env!("CARGO_PKG_NAME"),
                    store::abbrev(&fs::read(&exe)?)
                ),
                None,
            ),
            root,
            home: home.clone(),
            ran,
            page,
            focus,
        };
        let first = State::new(
            read(&conn, &shell.focus, Time::Live)?,
            "focus".parse::<Name>()?,
            // `StripPrefixError` holds nothing but its variant, so `ok()`
            // loses nothing.
            dir.strip_prefix(&home).ok().map_or_else(
                || dir.display().to_string(),
                |rest| format!("~/{}", rest.display()),
            ),
            now(),
        );
        let mut terminal = ratatui::init();
        // On the alternate screen, whose stack of flags is its own (kitty's
        // keyboard protocol: "Terminals must maintain separate stacks for the
        // main and alternate screens"), popped before it is left.
        let pushed = execute!(io::stdout(), PushKeyboardEnhancementFlags(KEYBOARD));
        let ran = match std::iter::repeat(()).try_fold(
            (first, Instant::now() + TICK),
            |(state, deadline), ()| {
                let polled = terminal
                    .draw(|frame| frame.render_widget(&state, frame.area()))
                    .and_then(|_| event::poll(deadline.saturating_duration_since(Instant::now())))
                    .and_then(|ready| {
                        if ready {
                            event::read().map(|event| match event {
                                Event::Key(key) => (Some(Input::Key(key)), deadline),
                                Event::FocusGained
                                | Event::FocusLost
                                | Event::Mouse(_)
                                | Event::Paste(_)
                                | Event::Resize(..) => (None, deadline),
                            })
                        } else {
                            Ok((Some(Input::Tick { now: now() }), deadline + TICK))
                        }
                    });
                match polled {
                    Err(e) => ControlFlow::Break(Err(Box::<dyn Error>::from(e))),
                    Ok((input, deadline)) => input
                        .into_iter()
                        .chain(ends.try_iter())
                        .try_fold(state, |state, input| {
                            perform(&mut conn, &shell, state, input)
                        })
                        // Each trace to page: the terminal goes to `less`,
                        // and comes back to be drawn whole, since `less` drew
                        // over it. Bytes go on its stdin whole. A claim's
                        // live trace goes on as it arrives, each tick (PD20),
                        // from a thread on a connection of its own, and
                        // `less` follows it until the run's end closes the
                        // pipe (P47); a failure there comes back on `ran`.
                        // macOS's `less` 668 does not notice the close, and
                        // ^X or ^C ends its wait.
                        .and_then(|state| {
                            pages.try_iter().try_fold(state, |state, page: Page| {
                                // The flags are the alternate screen's, popped
                                // before it is left, so `less` reads keys as
                                // it always has, and pushed again after.
                                let paged = disable_raw_mode()
                                    .and_then(|()| {
                                        execute!(
                                            io::stdout(),
                                            PopKeyboardEnhancementFlags,
                                            LeaveAlternateScreen
                                        )
                                    })
                                    // The view, when present, stands between
                                    // the trace and `less`, which then passes
                                    // its colors (PD57).
                                    .and_then(|()| {
                                        view.is_file()
                                            .then(|| {
                                                Command::new(&view)
                                                    .stdin(Stdio::piped())
                                                    .stdout(Stdio::piped())
                                                    .stderr(Stdio::piped())
                                                    .spawn()
                                            })
                                            .transpose()
                                    })
                                    .and_then(|mut viewer| {
                                        let shown =
                                            viewer.as_mut().and_then(|viewer| viewer.stdout.take());
                                        Command::new("less")
                                            .args(viewer.iter().map(|_| "-R").chain(match &page {
                                                Page::Bytes(_) => Vec::new(),
                                                Page::Follow(_) => {
                                                    vec!["+F", "--exit-follow-on-close"]
                                                }
                                            }))
                                            .stdin(shown.map_or_else(Stdio::piped, Stdio::from))
                                            .spawn()
                                            .map(|less| (viewer, less))
                                    })
                                    .and_then(|(mut viewer, mut less)| {
                                        let sink = match viewer.as_mut() {
                                            Some(viewer) => viewer.stdin.take(),
                                            None => less.stdin.take(),
                                        };
                                        // The view's end: a thread waits for
                                        // it, and what it wrote on stderr comes
                                        // back on `ran`.
                                        viewer.into_iter().for_each(|viewer| {
                                            let failed = shell.ran.clone();
                                            std::thread::spawn(move || {
                                                viewer
                                                    .wait_with_output()
                                                    .map_or_else(
                                                        |e| Some(format!("{e}")),
                                                        |output| {
                                                            let said = String::from_utf8_lossy(
                                                                &output.stderr,
                                                            )
                                                            .trim()
                                                            .to_owned();
                                                            (!said.is_empty()).then_some(said)
                                                        },
                                                    )
                                                    .map(|said| {
                                                        failed.send(Input::Failed(format!(
                                                            "the view: {said}"
                                                        )))
                                                    })
                                            });
                                        });
                                        let written = sink.and_then(|mut stdin| match page {
                                            Page::Bytes(bytes) => Some(stdin.write_all(&bytes)),
                                            Page::Follow(claim) => {
                                                let (db, failed) =
                                                    (dir.join("praxis.db"), shell.ran.clone());
                                                std::thread::spawn(move || {
                                                    store::open(&db)
                                                        .and_then(|conn| {
                                                            store::follow(
                                                                &conn, &claim, TICK, stdin,
                                                            )
                                                        })
                                                        .err()
                                                        .map(|e| {
                                                            failed.send(Input::Failed(format!(
                                                                "following {claim}: {e}"
                                                            )))
                                                        })
                                                });
                                                None
                                            }
                                        });
                                        less.wait().map(|status| (status, written))
                                    })
                                    .map_err(|e| format!("less: {e}"))
                                    // `less` reads as the person pages and may
                                    // quit before the end, which ends the
                                    // write: its exit, not the write's, says
                                    // whether it paged.
                                    .and_then(|(status, written)| {
                                        status.success().then_some(()).ok_or_else(|| {
                                            format!(
                                                "less: {status}{}",
                                                written
                                                    .and_then(Result::err)
                                                    .map_or_else(String::new, |e| format!(
                                                        "; the trace: {e}"
                                                    ))
                                            )
                                        })
                                    });
                                let back = enable_raw_mode()
                                    .and_then(|()| {
                                        execute!(
                                            io::stdout(),
                                            EnterAlternateScreen,
                                            PushKeyboardEnhancementFlags(KEYBOARD)
                                        )
                                    })
                                    .and_then(|()| terminal.clear())
                                    .map_err(|e| format!("the terminal: {e}"));
                                let failed: Vec<String> =
                                    [paged, back].into_iter().filter_map(Result::err).collect();
                                if failed.is_empty() {
                                    Some(state)
                                } else {
                                    perform(
                                        &mut conn,
                                        &shell,
                                        state,
                                        Input::Failed(failed.join("; ")),
                                    )
                                }
                            })
                        })
                        .map_or_else(
                            || ControlFlow::Break(Ok(())),
                            |state| ControlFlow::Continue((state, deadline)),
                        ),
                }
            },
        ) {
            ControlFlow::Break(ended) => ended,
            ControlFlow::Continue(_) => Ok(()),
        };
        let popped = execute!(io::stdout(), PopKeyboardEnhancementFlags);
        ratatui::restore();
        ran.and_then(|()| pushed.and(popped).map_err(Box::<dyn Error>::from))
    })();
    // The handler returns the exit and its line, and the line is written
    // after it (D55).
    let (code, line) = ran.map_or_else(
        |e| (ExitCode::FAILURE, format!("praxis-tui: {e}\n")),
        |()| (ExitCode::SUCCESS, String::new()),
    );
    eprint!("{line}");
    code
}
