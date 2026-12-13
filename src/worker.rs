//! The worker thread: everything that may take longer than a frame (a
//! checker, a write and its apply command, asking niructl and nirux) runs
//! here, and the window is woken when an answer is ready.
use crate::gui::shell::Waker;
use nirusettings::desktop::{self, App};
use nirusettings::keys::Binding;
use nirusettings::schema::Switch;
use nirusettings::sources::{self, Baseline, Extra, Key, Nirux, Realtime, SwitchState};
use nirusettings::writer::{Done, Job, Writer};
use std::sync::mpsc::{channel, Receiver, Sender};

/// What to refresh when a terminal command has finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum After {
    Extras,
    Nirux,
    /// The realtime status (Studio).
    Realtime,
    /// The switches (System).
    Switches,
}

pub enum Req {
    Write(Job),
    Keys(toml::Value),
    Extras,
    Nirux,
    /// reaper-suite's realtime status.
    Realtime,
    Versions(Vec<String>),
    /// Ask every switch for its state.
    Switches(Vec<Switch>),
    /// This computer's default for the work modes (`niructl mode baseline
    /// show --json`).
    Baseline,
    /// `niructl mode baseline save`, then show it again.
    BaselineSave,
    Terminal {
        argv: Vec<String>,
        after: After,
    },
    /// The installed desktop programs.
    Apps,
    /// Start a program and let it run (a screensaver preview).
    Spawn(Vec<String>),
}

pub enum Resp {
    Written(Done),
    /// The bindings in effect, where they come from, and NIRUWM's own.
    Keys(Vec<Key>, String, Option<Vec<Binding>>),
    Apps(Vec<App>),
    Spawned {
        argv: Vec<String>,
        error: Option<String>,
    },
    Extras(Vec<Extra>, String),
    Nirux(Nirux),
    Realtime(Realtime),
    Versions(Vec<(String, Option<String>)>),
    Switches(Vec<SwitchState>),
    /// The baseline, and the result of a save when there was one.
    Baseline(Baseline, Option<Result<(), String>>),
    TerminalDone {
        after: After,
        error: Option<String>,
    },
}

pub struct Worker {
    pub tx: Sender<Req>,
    pub rx: Receiver<Resp>,
}

pub fn start(waker: Waker) -> Worker {
    let (tx, jobs) = channel::<Req>();
    let (out, rx) = channel::<Resp>();
    std::thread::spawn(move || {
        let mut writer = Writer::default();
        for req in jobs {
            let resp = match req {
                Req::Write(job) => Resp::Written(writer.run(&job)),
                Req::Keys(cfg) => {
                    let (k, from) = sources::keys(&cfg);
                    Resp::Keys(k, from, sources::default_keys())
                }
                Req::Apps => Resp::Apps(desktop::installed()),
                Req::Spawn(argv) => {
                    let error = match std::process::Command::new(&argv[0])
                        .args(&argv[1..])
                        .stdin(std::process::Stdio::null())
                        .spawn()
                    {
                        Ok(mut child) => {
                            // Reaped in a thread of its own; it runs as
                            // long as the person watches it.
                            std::thread::spawn(move || {
                                let _ = child.wait();
                            });
                            None
                        }
                        Err(e) => Some(format!("cannot start {}: {e}", argv[0])),
                    };
                    Resp::Spawned { argv, error }
                }
                Req::Extras => {
                    let (e, from) = sources::extras();
                    Resp::Extras(e, from)
                }
                Req::Nirux => Resp::Nirux(sources::nirux()),
                Req::Realtime => Resp::Realtime(sources::realtime()),
                Req::Switches(list) => Resp::Switches(sources::switch_states(&list)),
                Req::Baseline => Resp::Baseline(sources::baseline(), None),
                Req::BaselineSave => {
                    let saved = sources::baseline_save();
                    Resp::Baseline(sources::baseline(), Some(saved))
                }
                Req::Versions(bins) => Resp::Versions(
                    bins.into_iter()
                        .map(|b| {
                            let v = sources::version(&b);
                            (b, v)
                        })
                        .collect(),
                ),
                Req::Terminal { argv, after } => {
                    // Waited for in a thread of its own: the terminal stays
                    // open as long as the person reads it.
                    let out = out.clone();
                    std::thread::spawn(move || {
                        let error = match std::process::Command::new(&argv[0])
                            .args(&argv[1..])
                            .stdin(std::process::Stdio::null())
                            .status()
                        {
                            Ok(_) => None,
                            Err(e) => Some(format!("cannot start {}: {e}", argv[0])),
                        };
                        let _ = out.send(Resp::TerminalDone { after, error });
                        waker.wake();
                    });
                    continue;
                }
            };
            if out.send(resp).is_err() {
                break;
            }
            waker.wake();
        }
    });
    Worker { tx, rx }
}
