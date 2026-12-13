//! What NIRUSETTINGS asks the system: installed themes, program versions,
//! the key bindings in effect, the extras. Every command runs off the
//! window's thread (in the worker) with a time limit.
use crate::paths;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The themes built into NIRUWM.
pub const BUILTIN_THEMES: &[&str] = &[
    "niru-noir",
    "niru-nord",
    "niru-satie",
    "niru-carl-larsson",
    "niru-forest-vigil",
    "niru-blood-of-urdr",
    "niru-root-and-stone",
    "niru-blue-horizon",
    "niru-the-norns",
    "niru-winter-nights",
];

/// Every theme NIRUWM can load: the built-in ones, then the files in
/// `~/.config/niruwm/themes`.
pub fn themes() -> Vec<String> {
    let mut out: Vec<String> = BUILTIN_THEMES.iter().map(|s| s.to_string()).collect();
    let dir = paths::config_home().join("niruwm/themes");
    let mut extra: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let stem = n.strip_suffix(".toml")?.to_string();
            crate::validate::pattern("theme", &stem).ok()?;
            Some(stem)
        })
        .filter(|n| !out.contains(n))
        .collect();
    extra.sort();
    out.extend(extra);
    out
}

/// The output of a finished command.
pub struct Output {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Run `argv` with a time limit; `None` when it cannot start or runs over.
pub fn run(argv: &[String], env: &[(&str, &std::ffi::OsStr)], limit: Duration) -> Option<Output> {
    let (prog, args) = argv.split_first()?;
    let mut cmd = Command::new(prog);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let mut err = child.stderr.take()?;
    let t_out = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = out.read_to_end(&mut s);
        s
    });
    let t_err = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = err.read_to_end(&mut s);
        s
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    };
    let so = t_out.join().unwrap_or_default();
    let se = t_err.join().unwrap_or_default();
    Some(Output {
        ok: status.success(),
        stdout: String::from_utf8_lossy(&so).into_owned(),
        stderr: String::from_utf8_lossy(&se).into_owned(),
    })
}

fn argv(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

/// The version a program prints for `--version` ("NIRUWM 0.37.15").
pub fn version(binary: &str) -> Option<String> {
    paths::which(binary)?;
    let o = run(&argv(&[binary, "--version"]), &[], Duration::from_secs(3))?;
    let text = if o.stdout.trim().is_empty() {
        o.stderr
    } else {
        o.stdout
    };
    parse_version(&text)
}

/// The first word that looks like a version number.
pub fn parse_version(text: &str) -> Option<String> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .map(|w| w.trim_start_matches('v'))
        .find(|w| {
            w.contains('.')
                && w.chars().next().is_some_and(|c| c.is_ascii_digit())
                && w.chars().all(|c| c.is_ascii_digit() || c == '.')
        })
        .map(str::to_string)
}

/// `a` is older than `b` ("0.29.0" < "0.30").
pub fn older(a: &str, b: &str) -> bool {
    let p = |s: &str| -> Vec<u64> { s.split('.').map(|x| x.parse().unwrap_or(0)).collect() };
    let (x, y) = (p(a), p(b));
    for i in 0..x.len().max(y.len()) {
        let (u, v) = (
            x.get(i).copied().unwrap_or(0),
            y.get(i).copied().unwrap_or(0),
        );
        if u != v {
            return u < v;
        }
    }
    false
}

/// One key binding as the cheat sheet shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub keys: String,
    pub label: String,
    pub description: String,
    pub group: String,
    pub source: String,
    /// The NIRUWM action (`layout tile`); none for a key a program owns.
    pub action: Option<String>,
}

/// The bindings in effect: `niructl keys --json`, or the `[[keys]]` of the
/// NIRUWM file when niructl is not there.
pub fn keys(config: &toml::Value) -> (Vec<Key>, String) {
    if paths::which("niructl").is_some() {
        if let Some(o) = run(
            &argv(&["niructl", "keys", "--json"]),
            &[],
            Duration::from_secs(5),
        ) {
            if o.ok {
                if let Some(k) = parse_keys_json(&o.stdout) {
                    return (k, "niructl keys --json".into());
                }
            }
        }
    }
    let mut out = Vec::new();
    if let Some(list) = config.get("keys").and_then(|k| k.as_array()) {
        for k in list {
            let keys = k.get("keys").and_then(|v| v.as_str()).unwrap_or("");
            let action = k.get("action").and_then(|v| v.as_str()).unwrap_or("");
            if keys.is_empty() || action == "unbind" {
                continue;
            }
            let desc = k
                .get("description")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| crate::keys::describe(action));
            out.push(Key {
                keys: keys.to_string(),
                label: key_label(keys),
                description: desc,
                group: group_of(action).to_string(),
                source: "config".into(),
                action: Some(action.to_string()),
            });
        }
    }
    (out, "[[keys]] in niruwm/config.toml".into())
}

pub fn parse_keys_json(text: &str) -> Option<Vec<Key>> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let entries = v.get("entries")?.as_array()?;
    let s = |e: &serde_json::Value, k: &str| {
        e.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    Some(
        entries
            .iter()
            .map(|e| {
                let keys = s(e, "keys");
                let label = match s(e, "label") {
                    l if l.is_empty() => key_label(&keys),
                    l => l,
                };
                Key {
                    label,
                    keys,
                    description: s(e, "description"),
                    group: s(e, "group"),
                    source: s(e, "source"),
                    action: e.get("action").and_then(|a| a.as_str()).map(str::to_string),
                }
            })
            .collect(),
    )
}

/// NIRUWM's built-in bindings: what `niruwm --dump-config` prints for a
/// configuration folder without a file. None when niruwm is not installed.
pub fn default_keys() -> Option<Vec<crate::keys::Binding>> {
    paths::which("niruwm")?;
    let empty = paths::cache_dir().join(format!("defaults-{}", std::process::id()));
    let _ = std::fs::create_dir_all(empty.join("niruwm"));
    let o = run(
        &argv(&["niruwm", "--dump-config"]),
        &[("XDG_CONFIG_HOME", empty.as_os_str())],
        Duration::from_secs(5),
    );
    let _ = std::fs::remove_dir_all(&empty);
    let o = o.filter(|o| o.ok)?;
    let v: toml::Value = o.stdout.parse().ok()?;
    let mut list: Vec<crate::keys::Binding> = v
        .get("keys")?
        .as_array()?
        .iter()
        .filter_map(|t| t.as_table().and_then(crate::keys::Binding::from_table))
        .collect();
    // The dump leaves out which mode a key is in.
    crate::keys::assign_builtin_modes(&mut list);
    (!list.is_empty()).then_some(list)
}

/// `super+shift+Return` -> `Super+Shift+Return`.
pub fn key_label(spec: &str) -> String {
    spec.split('+')
        .map(|p| match p {
            "super" => "Super".to_string(),
            "shift" => "Shift".to_string(),
            "ctrl" => "Ctrl".to_string(),
            "alt" => "Alt".to_string(),
            p if p.len() == 1 => p.to_ascii_uppercase(),
            p => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub fn group_of(action: &str) -> &'static str {
    let w = action.split_whitespace().next().unwrap_or("");
    match w {
        "tag" | "movetotag" | "toggletag" | "togglemovetotag" | "tag_next" | "tag_prev" => {
            "Workspaces"
        }
        "layout" | "layout_next" | "layout_prev" | "inc_master" | "dec_master"
        | "inc_master_ratio" | "dec_master_ratio" | "scroll_columns" => "Layouts",
        "focus_next" | "focus_prev" | "move_next" | "move_prev" | "focus_urgent" | "close"
        | "toggle_float" | "toggle_fullscreen" | "toggle_gaps" | "move_float" | "resize_float"
        | "swap_next" | "swap_prev" => "Windows",
        "start" | "shell" | "terminal" | "terminal_alt" | "browser" => "Programs",
        w if w.starts_with("launcher") || w == "overview" || w == "window_switcher" => "Launcher",
        _ => "Session",
    }
}

/// One extra as `nirux extras list` reports it.
#[derive(Clone, Debug, PartialEq)]
pub struct Extra {
    pub name: String,
    pub pinned: String,
    pub installed: Option<String>,
    pub selected: bool,
    pub description: String,
    pub status: String,
}

/// The extras: the catalogue merged with `nirux extras list`. The second
/// value says where the state comes from (or why it is missing).
pub fn extras() -> (Vec<Extra>, String) {
    let cat = crate::schema::extras();
    let mut out: Vec<Extra> = cat
        .iter()
        .map(|c| Extra {
            name: c.name.clone(),
            pinned: String::new(),
            installed: None,
            selected: false,
            description: c.description.clone(),
            status: c.status.clone(),
        })
        .collect();
    if paths::which("nirux").is_none() {
        return (out, "nirux is not installed: install state unknown".into());
    }
    let Some(o) = run(
        &argv(&["nirux", "extras", "list"]),
        &[],
        Duration::from_secs(20),
    ) else {
        return (out, "nirux extras list did not answer".into());
    };
    if !o.ok {
        return (out, "nirux extras list failed".into());
    }
    merge_extras(&mut out, &o.stdout);
    (out, "nirux extras list".into())
}

/// Lay `nirux extras list` (NAME PINNED INSTALLED SELECTED) over the list.
pub fn merge_extras(out: &mut Vec<Extra>, text: &str) {
    for line in text.lines().skip(1) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 4 {
            continue;
        }
        let installed = (w[2] != "-").then(|| w[2].to_string());
        let selected = w[3] == "yes";
        match out.iter_mut().find(|e| e.name == w[0]) {
            Some(e) => {
                e.pinned = w[1].to_string();
                e.installed = installed;
                e.selected = selected;
            }
            None => out.push(Extra {
                name: w[0].to_string(),
                pinned: w[1].to_string(),
                installed,
                selected,
                description: String::new(),
                status: String::new(),
            }),
        }
    }
}

/// What a switch's `status` command said: on, off, or unknown (the
/// program is missing or did not answer), and its first line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwitchState {
    pub on: Option<bool>,
    pub line: String,
}

/// Ask one switch (`nirux autoupdate status`, ...), at most 15 seconds.
pub fn switch_state(sw: &crate::schema::Switch) -> SwitchState {
    let Some(prog) = sw.status.first() else {
        return SwitchState::default();
    };
    if paths::which(prog).is_none() {
        return SwitchState {
            on: None,
            line: format!("{prog} is not installed"),
        };
    }
    match run(&sw.status, &[], Duration::from_secs(15)) {
        None => SwitchState {
            on: None,
            line: format!("{} did not answer", sw.status.join(" ")),
        },
        Some(o) => {
            let text = if o.stdout.trim().is_empty() {
                o.stderr
            } else {
                o.stdout
            };
            let line = text.lines().next().unwrap_or("").trim().to_string();
            if !o.ok && line.is_empty() {
                return SwitchState {
                    on: None,
                    line: format!("{} failed", sw.status.join(" ")),
                };
            }
            SwitchState {
                on: Some(sw.is_on(&text)),
                line,
            }
        }
    }
}

/// Every switch at once, each on a thread of its own (a `nirux` status
/// takes a few hundred milliseconds).
pub fn switch_states(list: &[crate::schema::Switch]) -> Vec<SwitchState> {
    std::thread::scope(|s| {
        let jobs: Vec<_> = list.iter().map(|sw| s.spawn(|| switch_state(sw))).collect();
        jobs.into_iter()
            .map(|j| j.join().unwrap_or_default())
            .collect()
    })
}

/// The installed NIRUX release and the newest one the bar has seen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nirux {
    pub installed: Option<String>,
    pub latest: Option<String>,
    pub components: Vec<(String, Option<String>)>,
}

pub fn nirux() -> Nirux {
    let comps = [
        "niruwm",
        "nirubar",
        "nirulauncher",
        "nirulock",
        "niruscreensaver",
        "nirunotify",
        "nirusettings",
    ];
    Nirux {
        installed: version("nirux"),
        latest: latest_seen(),
        components: comps.iter().map(|c| (c.to_string(), version(c))).collect(),
    }
}

/// NIRUBAR's daily check keeps the newest release in its cache.
fn latest_seen() -> Option<String> {
    let dir = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| paths::home().join(".cache"))
        .join("nirubar");
    for name in ["nirux-latest", "niruxupdate", "nirux-update"] {
        if let Ok(t) = std::fs::read_to_string(dir.join(name)) {
            if let Some(v) = parse_version(&t) {
                return Some(v);
            }
        }
    }
    None
}

/// One check of reaper-suite's realtime status (`items` in its JSON).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RtItem {
    pub key: String,
    pub label: String,
    pub ok: bool,
    pub detail: String,
    pub fixable: bool,
    pub hint: String,
    /// "", "relogin" or "reboot": what the fix waits for.
    pub needs: String,
}

/// `reaper-suite --tune-status --json`: whether REAPER and PipeWire can get
/// realtime scheduling now, and what the tuning still misses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tuning {
    pub version: String,
    pub tuning_version: Option<i64>,
    pub distro: String,
    pub laptop: bool,
    pub usable: bool,
    /// "limits", "rtkit" or "none".
    pub via: String,
    pub rtprio: Option<i64>,
    /// -1 is unlimited.
    pub memlock_kib: Option<i64>,
    pub rtkit: Option<bool>,
    pub pipewire_rt: Option<bool>,
    pub groups: Vec<String>,
    pub items: Vec<RtItem>,
    pub missing: Vec<String>,
    pub needs_relogin: bool,
    pub needs_reboot: bool,
    pub applied_version: Option<i64>,
    pub applied_at: Option<String>,
    /// The tuning command after the program (`--tune`).
    pub tune_args: Vec<String>,
}

/// What reaper-suite says, or why it says nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum Realtime {
    /// reaper-suite is not installed.
    Missing,
    /// Installed, but older than the status (`--tune-status`): its version.
    TooOld(String),
    /// It ran and failed, or printed something else.
    Failed(String),
    Ok {
        /// The program that answered (for the tune command).
        program: String,
        tuning: Box<Tuning>,
    },
}

/// The reaper-suite program: `$NIRUSETTINGS_REAPER_SUITE` (tests), else the
/// one on `$PATH`, else `~/.local/bin/reaper-suite` (its installer puts it
/// there, which a desktop session's PATH may not have).
pub fn reaper_suite_program() -> Option<String> {
    if let Some(p) = std::env::var_os("NIRUSETTINGS_REAPER_SUITE").filter(|v| !v.is_empty()) {
        let p = p.to_string_lossy().into_owned();
        return paths::which(&p).map(|_| p);
    }
    if paths::which("reaper-suite").is_some() {
        return Some("reaper-suite".into());
    }
    let local = paths::home().join(".local/bin/reaper-suite");
    paths::which(&local.to_string_lossy()).map(|p| p.to_string_lossy().into_owned())
}

/// Ask reaper-suite for the realtime status (off the window's thread).
pub fn realtime() -> Realtime {
    let Some(program) = reaper_suite_program() else {
        return Realtime::Missing;
    };
    let Some(o) = run(
        &[program.clone(), "--tune-status".into(), "--json".into()],
        &[],
        Duration::from_secs(20),
    ) else {
        return Realtime::Failed("reaper-suite --tune-status did not answer".into());
    };
    if !o.ok {
        // reaper-suite 1.0 has no --tune-status: argparse refuses it.
        if o.stderr.contains("unrecognized arguments") || o.stderr.contains("usage:") {
            let v = run(&[program, "--version".into()], &[], Duration::from_secs(5))
                .and_then(|o| parse_version(&format!("{} {}", o.stdout, o.stderr)))
                .unwrap_or_else(|| "?".into());
            return Realtime::TooOld(v);
        }
        let why = o.stderr.lines().last().unwrap_or("").trim().to_string();
        return Realtime::Failed(format!("reaper-suite --tune-status failed: {why}"));
    }
    match parse_tuning(&o.stdout) {
        Some(t) => Realtime::Ok {
            program,
            tuning: Box::new(t),
        },
        None => Realtime::Failed("reaper-suite printed no status it can read".into()),
    }
}

/// Read the JSON of `reaper-suite --tune-status --json`. Missing fields
/// keep their defaults; unknown ones are ignored.
pub fn parse_tuning(text: &str) -> Option<Tuning> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let o = v.as_object()?;
    let st = |v: Option<&serde_json::Value>| v.and_then(|x| x.as_str()).unwrap_or("").to_string();
    let strs = |v: Option<&serde_json::Value>| -> Vec<String> {
        v.and_then(|x| x.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let rt = o.get("realtime").and_then(|x| x.as_object());
    let rget = |k: &str| rt.and_then(|r| r.get(k));
    let items = o
        .get("items")
        .and_then(|x| x.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|i| {
                    let i = i.as_object()?;
                    Some(RtItem {
                        key: st(i.get("key")),
                        label: st(i.get("label")),
                        ok: i.get("ok").and_then(|x| x.as_bool()).unwrap_or(false),
                        detail: st(i.get("detail")),
                        fixable: i.get("fixable").and_then(|x| x.as_bool()).unwrap_or(false),
                        hint: st(i.get("hint")),
                        needs: st(i.get("needs")),
                    })
                })
                .filter(|i| !i.label.is_empty() || !i.key.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let applied = o.get("applied").and_then(|x| x.as_object());
    let tune = strs(o.get("tune_command"));
    Some(Tuning {
        version: st(o.get("version")),
        tuning_version: o.get("tuning_version").and_then(|x| x.as_i64()),
        distro: st(o.get("distro")),
        laptop: o.get("laptop").and_then(|x| x.as_bool()).unwrap_or(false),
        usable: rget("usable").and_then(|x| x.as_bool()).unwrap_or(false),
        via: rget("via")
            .and_then(|x| x.as_str())
            .unwrap_or("none")
            .to_string(),
        rtprio: rget("rtprio").and_then(|x| x.as_i64()),
        memlock_kib: rget("memlock_kib").and_then(|x| x.as_i64()),
        rtkit: rget("rtkit").and_then(|x| x.as_bool()),
        pipewire_rt: rget("pipewire_rt").and_then(|x| x.as_bool()),
        groups: strs(rget("groups")),
        items,
        missing: strs(o.get("missing")),
        needs_relogin: o
            .get("needs_relogin")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        needs_reboot: o
            .get("needs_reboot")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        applied_version: applied
            .and_then(|a| a.get("tuning_version"))
            .and_then(|x| x.as_i64()),
        applied_at: applied
            .and_then(|a| a.get("at"))
            .and_then(|x| x.as_str())
            .map(str::to_string),
        tune_args: if tune.len() > 1 {
            tune[1..].to_vec()
        } else {
            vec!["--tune".into()]
        },
    })
}

/// A word for `sh -c`: quoted unless it is plainly safe.
pub fn shell_word(w: &str) -> String {
    if !w.is_empty()
        && w.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_./=+:,@".contains(c))
    {
        w.to_string()
    } else {
        format!("'{}'", w.replace('\'', "'\\''"))
    }
}

/// A terminal command line that runs `script` and waits for Enter, the
/// way NIRUBAR opens `nirux clean` (kitty takes the program as its trailing
/// arguments, the others want -e).
pub fn terminal_command(terminal: &[String], script: &str) -> Option<Vec<String>> {
    let (program, rest) = terminal.split_first()?;
    let mut out = vec![program.clone()];
    out.extend(rest.iter().cloned());
    let name = std::path::Path::new(program)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(program);
    let has_exec = rest.iter().any(|a| a == "-e" || a == "--");
    if name != "kitty" && !has_exec {
        out.push("-e".into());
    }
    out.extend([
        "sh".into(),
        "-c".into(),
        format!("{script}; printf '\\nPress Enter to close. '; read _"),
    ]);
    Some(out)
}

/// This computer's default for the work modes (NIRUWM 0.47's baseline,
/// `niructl mode baseline show --json`).
#[derive(Clone, Debug, PartialEq)]
pub enum Baseline {
    /// The installed NIRUWM has no baselines (older than 0.47).
    Unsupported,
    /// None saved yet: it is taken the first time a mode is chosen.
    NotSaved,
    /// What it holds, as (label, value) lines.
    Saved(Vec<(String, String)>),
    Failed(String),
}

/// Ask niructl for the baseline (off the window's thread).
pub fn baseline() -> Baseline {
    let argv: Vec<String> = ["niructl", "mode", "baseline", "show", "--json"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let Some(o) = run(&argv, &[], Duration::from_secs(5)) else {
        return Baseline::Failed("niructl did not answer".into());
    };
    if !o.ok {
        let why = o.stderr.lines().next().unwrap_or("").trim().to_string();
        // An older niructl knows no `mode baseline`.
        if why.is_empty()
            || why.contains("unknown")
            || why.contains("Usage")
            || why.contains("usage")
        {
            return Baseline::Unsupported;
        }
        return Baseline::Failed(why.trim_start_matches("niructl: ").to_string());
    }
    parse_baseline(&o.stdout).unwrap_or(Baseline::Unsupported)
}

/// `niructl mode baseline save`: the current state becomes the default.
pub fn baseline_save() -> Result<(), String> {
    let argv: Vec<String> = ["niructl", "mode", "baseline", "save"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    match run(&argv, &[], Duration::from_secs(20)) {
        Some(o) if o.ok => Ok(()),
        Some(o) => Err(o
            .stderr
            .lines()
            .next()
            .unwrap_or("niructl mode baseline save failed")
            .trim()
            .trim_start_matches("niructl: ")
            .to_string()),
        None => Err("niructl did not answer".into()),
    }
}

/// Read `niructl mode baseline show --json`. Only what this computer has is
/// listed: a key that is absent or null gives no line.
pub fn parse_baseline(text: &str) -> Option<Baseline> {
    let v: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    let o = v.as_object()?;
    if o.get("saved").and_then(|s| s.as_bool()) == Some(false) {
        return Some(Baseline::NotSaved);
    }
    let mut lines = Vec::new();
    if let Some(b) = o.get("brightness").and_then(|b| b.as_object()) {
        let parts: Vec<String> = b
            .iter()
            .filter_map(|(name, p)| p.as_u64().map(|p| format!("{name} {p} %")))
            .collect();
        if !parts.is_empty() {
            lines.push(("Brightness".to_string(), parts.join(", ")));
        }
    }
    if let Some(n) = o.get("night_light").and_then(|n| n.as_object()) {
        let on = n.get("on").and_then(|x| x.as_bool()).unwrap_or(false);
        let kelvin = n.get("kelvin").and_then(|k| k.as_u64());
        let text = match (on, kelvin) {
            (true, Some(k)) => format!("on, {k} K"),
            (true, None) => "on".into(),
            (false, _) => "off".into(),
        };
        lines.push(("Night light".to_string(), text));
    }
    let percent = |key: &str| {
        o.get(key)
            .and_then(|x| x.as_u64())
            .map(|p| format!("{p} %"))
    };
    if let Some(p) = percent("volume") {
        lines.push(("Volume".into(), p));
    }
    let mut mic = Vec::new();
    if let Some(p) = percent("mic_level") {
        mic.push(p);
    }
    if let Some(m) = o.get("mic_muted").and_then(|x| x.as_bool()) {
        mic.push(if m { "muted".into() } else { "on".into() });
    }
    if !mic.is_empty() {
        lines.push(("Microphone".into(), mic.join(", ")));
    }
    if let Some(p) = o.get("power_profile").and_then(|x| x.as_str()) {
        lines.push(("Power profile".into(), p.to_string()));
    }
    if let Some(d) = o.get("dnd").and_then(|x| x.as_str()) {
        lines.push(("Do not disturb".into(), d.to_string()));
    }
    Some(Baseline::Saved(lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baseline_reads_what_the_computer_has() {
        assert_eq!(
            parse_baseline(r#"{"saved":false,"path":"/x"}"#),
            Some(Baseline::NotSaved)
        );
        let b = parse_baseline(
            r#"{"saved":true,"path":"/x","brightness":{"eDP-1":60,"DP-1":80},"night_light":{"on":true,"kelvin":3400,"schedule":null},"volume":45,"mic_level":70,"mic_muted":false,"power_profile":"balanced","dnd":"off"}"#,
        )
        .unwrap();
        let Baseline::Saved(lines) = b else {
            panic!("not saved");
        };
        let get = |k: &str| lines.iter().find(|(l, _)| l == k).map(|(_, v)| v.as_str());
        assert_eq!(get("Brightness"), Some("DP-1 80 %, eDP-1 60 %"));
        assert_eq!(get("Night light"), Some("on, 3400 K"));
        assert_eq!(get("Volume"), Some("45 %"));
        assert_eq!(get("Microphone"), Some("70 %, on"));
        assert_eq!(get("Power profile"), Some("balanced"));
        assert_eq!(get("Do not disturb"), Some("off"));
        // A desktop without a backlight, microphone or power profiles.
        let Some(Baseline::Saved(lines)) = parse_baseline(
            r#"{"saved":true,"brightness":{},"night_light":null,"volume":30,"mic_level":null,"mic_muted":null,"power_profile":null,"dnd":null}"#,
        ) else {
            panic!("not saved");
        };
        assert_eq!(lines, vec![("Volume".to_string(), "30 %".to_string())]);
        assert_eq!(parse_baseline("usage"), None);
    }

    #[test]
    fn versions_compare() {
        assert_eq!(
            parse_version("NIRUWM 0.37.15\n").as_deref(),
            Some("0.37.15")
        );
        assert_eq!(parse_version("nirulock v0.29.0").as_deref(), Some("0.29.0"));
        assert_eq!(parse_version("no version"), None);
        assert!(older("0.29.0", "0.30"));
        assert!(!older("0.30.0", "0.30"));
        assert!(!older("1.0", "0.30"));
    }

    #[test]
    fn extras_list_merges() {
        let mut out = vec![Extra {
            name: "nirusys".into(),
            pinned: String::new(),
            installed: None,
            selected: false,
            description: "monitor".into(),
            status: "alpha".into(),
        }];
        merge_extras(
            &mut out,
            "NAME         PINNED    INSTALLED    SELECTED\nnirusys      0.1.0     0.1.0        yes\nnplay        2.0.1     -            no\n",
        );
        assert_eq!(out[0].installed.as_deref(), Some("0.1.0"));
        assert!(out[0].selected);
        assert_eq!(out[1].name, "nplay");
        assert_eq!(out[1].installed, None);
    }

    #[test]
    fn tuning_status_reads_and_tolerates() {
        let t = parse_tuning(r#"{"format":1,"version":"1.1.0","tuning_version":1,"distro":"void","laptop":true,
          "realtime":{"usable":false,"via":"none","rtprio":0,"memlock_kib":8192,"rtkit":true,"pipewire_rt":false,"groups":["audio"]},
          "items":[{"key":"limits","label":"rtprio/memlock limits","ok":false,"detail":"rtprio=no","fixable":true,"hint":"run the tuning","needs":"relogin"},
                   {"key":"future","label":"Something new","ok":true,"extra":42}],
          "missing":["rtprio/memlock limits"],"needs_relogin":true,"needs_reboot":false,
          "applied":{"tuning_version":null,"at":null},"tune_command":["reaper-suite","--tune"],"unknown":{}}"#).unwrap();
        assert_eq!(t.version, "1.1.0");
        assert!(!t.usable && t.laptop && t.needs_relogin);
        assert_eq!(t.via, "none");
        assert_eq!(t.memlock_kib, Some(8192));
        assert_eq!(t.items.len(), 2);
        assert_eq!(t.items[0].needs, "relogin");
        assert!(t.items[1].ok && t.items[1].detail.is_empty());
        assert_eq!(t.applied_version, None);
        assert_eq!(t.tune_args, vec!["--tune".to_string()]);
        let bare = parse_tuning("{}").unwrap();
        assert_eq!(bare.via, "none");
        assert_eq!(bare.tune_args, vec!["--tune".to_string()]);
        assert!(parse_tuning("usage: reaper-suite").is_none());
        assert_eq!(shell_word("reaper-suite"), "reaper-suite");
        assert_eq!(shell_word("/a b/it's"), "'/a b/it'\\''s'");
    }

    #[test]
    fn keys_from_json_and_terminals() {
        let k = parse_keys_json(r#"{"entries":[{"keys":"super+t","label":"Super+T","description":"Tile","group":"Layouts","source":"default"}]}"#).unwrap();
        assert_eq!(k[0].label, "Super+T");
        assert_eq!(key_label("super+shift+Return"), "Super+Shift+Return");
        let t = terminal_command(&["kitty".into()], "nirux update").unwrap();
        assert_eq!(t[1], "sh");
        let t = terminal_command(&["alacritty".into()], "x").unwrap();
        assert_eq!(t[1], "-e");
    }
}
