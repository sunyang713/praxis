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

const TICK: Duration = Duration::from_secs(1);

const KEYBOARD: KeyboardEnhancementFlags =
    KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
        .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

fn unix(at: SystemTime) -> i64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |since| {
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    })
}

fn main() -> ExitCode {
    let ran = (|| -> Result<(), Box<dyn Error>> {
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
        let view = exe.canonicalize()?.with_file_name("praxis-view");
        let focus = dir.join("focus");
        fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&focus)?;
        let mut conn = store::open(&dir.join("praxis.db"))?;
        let (ran, ends) = mpsc::channel();
        let (page, pages) = mpsc::channel();
        let shell = Shell {
            praxis: exe.canonicalize()?.with_file_name("praxis"),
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
            dir.strip_prefix(&home).ok().map_or_else(
                || dir.display().to_string(),
                |rest| format!("~/{}", rest.display()),
            ),
            unix(SystemTime::now()),
        );
        let mut terminal = ratatui::init();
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
                            Ok((
                                Some(Input::Tick {
                                    now: unix(SystemTime::now()),
                                }),
                                deadline + TICK,
                            ))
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
                        .and_then(|state| {
                            pages.try_iter().try_fold(state, |state, page: Page| {
                                let paged = disable_raw_mode()
                                    .and_then(|()| {
                                        execute!(
                                            io::stdout(),
                                            PopKeyboardEnhancementFlags,
                                            LeaveAlternateScreen
                                        )
                                    })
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
                                    .and_then(|()| ratatui::Terminal::clear(&mut terminal))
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
    let (code, line) = ran.map_or_else(
        |e| (ExitCode::FAILURE, format!("praxis-tui: {e}\n")),
        |()| (ExitCode::SUCCESS, String::new()),
    );
    eprint!("{line}");
    code
}
