use super::shell::{Shell, perform, read};
use super::{Input, State, Time};
use praxis_core::{Name, Place, open, trace};
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::env;
use std::error::Error;
use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant, SystemTime};

const TICK: Duration = Duration::from_secs(1);

const KEYBOARD: KeyboardEnhancementFlags =
    KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
        .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

pub fn main(args: &[String]) -> ExitCode {
    let ended = (|| -> Result<(), Box<dyn Error>> {
        signal_hook::flag::register(
            signal_hook::consts::SIGINT,
            Arc::new(AtomicBool::new(false)),
        )?;
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let mut store = open(match args {
            [] => Ok(Place::Nearest {
                start: &start,
                home: &home,
            }),
            [flag, dir] if flag == "--store" => Ok(Place::At(Path::new(dir))),
            _ => Err("usage: praxis tui [--store DIR]"),
        }?)?;
        let root = store
            .dir
            .parent()
            .ok_or("the store's folder has no parent")?
            .to_owned();
        let (page, pages) = mpsc::channel();
        let shell = Shell {
            praxis: env::current_exe()?.canonicalize()?,
            root,
            home: home.clone(),
            start: start.clone(),
            person: crate::person(&home),
            clock: SystemTime::now,
            page,
        };
        let first = State::new(
            read(&store, &shell, crate::TAG, &Time::Live)?,
            "focus".parse::<Name>()?,
            store.dir.strip_prefix(&home).ok().map_or_else(
                || store.dir.display().to_string(),
                |rest| format!("~/{}", rest.display()),
            ),
            crate::TAG.to_owned(),
        );
        let mut terminal = ratatui::init();
        let pushed = execute!(io::stdout(), PushKeyboardEnhancementFlags(KEYBOARD));
        let looped = match std::iter::repeat(()).try_fold(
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
                            Ok((Some(Input::Tick), deadline + TICK))
                        }
                    });
                match polled {
                    Err(e) => ControlFlow::Break(Err(Box::<dyn Error>::from(e))),
                    Ok((input, deadline)) => input
                        .into_iter()
                        .try_fold(state, |state, input| {
                            perform(&mut store, &shell, state, input)
                        })
                        .and_then(|state| {
                            pages
                                .try_iter()
                                .try_fold(state, |state, execution: String| {
                                    let paged = disable_raw_mode()
                                        .and_then(|()| {
                                            execute!(
                                                io::stdout(),
                                                PopKeyboardEnhancementFlags,
                                                LeaveAlternateScreen
                                            )
                                        })
                                        .and_then(|()| {
                                            Command::new("less")
                                                .arg("-R")
                                                .stdin(Stdio::piped())
                                                .spawn()
                                        })
                                        .and_then(|mut less| {
                                            let written = less
                                                .stdin
                                                .take()
                                                .map(|stdin| trace(&store, &execution, stdin));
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
                                            &mut store,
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
        looped.and_then(|()| pushed.and(popped).map_err(Box::<dyn Error>::from))
    })();
    let (code, line) = ended.map_or_else(
        |e| (ExitCode::FAILURE, format!("praxis tui: {e}\n")),
        |()| (ExitCode::SUCCESS, String::new()),
    );
    eprint!("{line}");
    code
}
