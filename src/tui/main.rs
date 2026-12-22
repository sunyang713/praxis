use super::shell::{Shell, perform, read};
use super::{Input, Job, Run, State, Time};
use praxis_core::{Name, open};
use ratatui::crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use ratatui::crossterm::execute;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, Read, Write};
use std::ops::ControlFlow;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_secs(1);

const QUICK: Duration = Duration::from_millis(100);

const KEYBOARD: KeyboardEnhancementFlags =
    KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES
        .union(KeyboardEnhancementFlags::REPORT_EVENT_TYPES)
        .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

fn work(
    shell: &Shell,
    named_view: &str,
    job: &Job,
    trace: mpsc::Sender<Input>,
) -> io::Result<File> {
    let (mut master, mut slave) = (0, 0);
    let made = unsafe {
        libc::openpty(
            &raw mut master,
            &raw mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    };
    let (master, slave) = if made == 0 {
        Ok(unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) })
    } else {
        Err(io::Error::last_os_error())
    }?;
    (unsafe { libc::fcntl(master.as_raw_fd(), libc::F_SETFD, libc::FD_CLOEXEC) } != -1)
        .then_some(())
        .ok_or_else(io::Error::last_os_error)?;
    let (verb, named, machines) = match job {
        Job::Work(claims) => (
            "work",
            claims
                .iter()
                .map(|claim| format!("\"{claim}\""))
                .reduce(|union, claim| format!("(union {union} {claim})"))
                .unwrap_or_default(),
            Vec::new(),
        ),
        Job::Prove(claim) => ("sign", claim.clone(), vec!["0"]),
    };
    let mut child = unsafe {
        Command::new(&shell.praxis)
            .arg(verb)
            .args(["--store", &shell.root.display().to_string()])
            .args(match job {
                Job::Prove(_) => vec!["--key".to_owned(), shell.key.clone()],
                Job::Work(_) => Vec::new(),
            })
            .args(["--view", named_view, &named])
            .args(&machines)
            .current_dir(&shell.start)
            .env("HOME", &shell.home)
            .stdin(slave.try_clone()?)
            .stdout(slave.try_clone()?)
            .stderr(slave)
            .pre_exec(|| {
                (libc::setsid() != -1 && libc::ioctl(0, libc::TIOCSCTTY.into(), 0) != -1)
                    .then_some(())
                    .ok_or_else(io::Error::last_os_error)
            })
            .spawn()
    }?;
    let mut reads = master.try_clone()?;
    std::thread::spawn(move || {
        let mut buffer = [0_u8; 4096];
        let read = std::iter::repeat(()).try_for_each(|()| match reads.read(&mut buffer) {
            Ok(0) => ControlFlow::Break(Ok(())),
            Err(e) if e.raw_os_error() == Some(libc::EIO) => ControlFlow::Break(Ok(())),
            Err(e) => ControlFlow::Break(Err(e.to_string())),
            Ok(length) => match trace.send(Input::Trace(
                String::from_utf8_lossy(buffer.get(..length).unwrap_or_default()).into_owned(),
            )) {
                Ok(()) => ControlFlow::Continue(()),
                Err(e) => ControlFlow::Break(Err(e.to_string())),
            },
        });
        let ended = match (read, child.wait()) {
            (ControlFlow::Break(Err(e)), _) => Err(format!("the trace: {e}")),
            (_, Err(e)) => Err(format!("praxis {verb}: {e}")),
            (_, Ok(status)) if status.success() => Ok(format!("praxis {verb} ended")),
            (_, Ok(status)) => Err(format!("praxis {verb}: {status}")),
        };
        trace.send(Input::Worked(ended))
    });
    Ok(master)
}

pub fn main(args: &[String], disk: crate::Disk<'_>) -> ExitCode {
    let ended = (|| -> Result<(), Box<dyn Error>> {
        signal_hook::flag::register(
            signal_hook::consts::SIGINT,
            Arc::new(AtomicBool::new(false)),
        )?;
        let home = PathBuf::from(env::var_os("HOME").ok_or("HOME is not set")?);
        let start = env::current_dir()?;
        let (dir, key) = crate::started("tui", args, &home, &start)?;
        let mut store = open(&dir)?;
        let root = store
            .dir
            .parent()
            .ok_or("the store's folder has no parent")?
            .to_owned();
        let (work_to, works) = mpsc::channel();
        let (answer, answers) = mpsc::channel::<String>();
        let (trace, traces) = mpsc::channel();
        let shell = Shell {
            praxis: env::current_exe()?.canonicalize()?,
            root,
            home: home.clone(),
            start: start.clone(),
            person: crate::entered(&dir, &key, disk, Ok, Err),
            key,
            work: work_to,
            answer,
        };
        let first = State::new(
            read(&store, &shell, crate::FIRST_VIEW, &Time::Live)?,
            "focus".parse::<Name>()?,
            store.dir.strip_prefix(&home).ok().map_or_else(
                || store.dir.display().to_string(),
                |rest| format!("~/{}", rest.display()),
            ),
            crate::FIRST_VIEW.to_owned(),
        );
        let mut terminal = ratatui::init();
        let pushed = execute!(io::stdout(), PushKeyboardEnhancementFlags(KEYBOARD));
        let looped = match std::iter::repeat(()).try_fold(
            (first, Instant::now() + TICK, None::<File>),
            |(state, deadline, held), ()| {
                let wait = deadline.saturating_duration_since(Instant::now());
                let polled = terminal
                    .draw(|frame| frame.render_widget(&state, frame.area()))
                    .and_then(|_| {
                        event::poll(match state.run() {
                            Run::Idle => wait,
                            Run::Working | Run::Asking => wait.min(QUICK),
                        })
                    })
                    .and_then(|ready| match (ready, Instant::now() >= deadline) {
                        (true, _) => event::read().map(|event| match event {
                            Event::Key(key) => (Some(Input::Key(key)), deadline),
                            Event::FocusGained
                            | Event::FocusLost
                            | Event::Mouse(_)
                            | Event::Paste(_)
                            | Event::Resize(..) => (None, deadline),
                        }),
                        (false, true) => Ok((Some(Input::Tick), deadline + TICK)),
                        (false, false) => Ok((None, deadline)),
                    });
                match polled {
                    Err(e) => ControlFlow::Break(Err(Box::<dyn Error>::from(e))),
                    Ok((input, deadline)) => input
                        .into_iter()
                        .chain(traces.try_iter())
                        .collect::<Vec<Input>>()
                        .into_iter()
                        .try_fold(state, |state, input| {
                            perform(&mut store, &shell, state, input)
                        })
                        .and_then(|state| {
                            let wrote = answers.try_iter().try_for_each(|text| {
                                held.as_ref().map_or(Ok(()), |mut terminal: &File| {
                                    terminal.write_all(format!("{text}\n").as_bytes())
                                })
                            });
                            match wrote {
                                Ok(()) => Some(state),
                                Err(e) => perform(
                                    &mut store,
                                    &shell,
                                    state,
                                    Input::Failed(format!("the answer: {e}")),
                                ),
                            }
                        })
                        .and_then(|state| {
                            let held = held.filter(|_| state.run() != Run::Idle);
                            works.try_iter().try_fold(
                                (state, held),
                                |(state, held), job: Job| {
                                    let (input, held) = match (state.run(), held) {
                                        (Run::Idle, _) => {
                                            match work(
                                                &shell,
                                                state.named_view(),
                                                &job,
                                                trace.clone(),
                                            ) {
                                                Ok(terminal) => {
                                                    (Input::Started(job), Some(terminal))
                                                }
                                                Err(e) => (
                                                    Input::Failed(format!("praxis: {e}")),
                                                    None,
                                                ),
                                            }
                                        }
                                        (Run::Working | Run::Asking, held) => (
                                            Input::Failed("a run is working already".to_owned()),
                                            held,
                                        ),
                                    };
                                    perform(&mut store, &shell, state, input)
                                        .map(|state| (state, held))
                                },
                            )
                        })
                        .map_or_else(
                            || ControlFlow::Break(Ok(())),
                            |(state, held)| ControlFlow::Continue((state, deadline, held)),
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
