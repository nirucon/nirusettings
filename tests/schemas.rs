//! Every schema key against the components' own example configurations:
//! the key must exist there (set, or named in a comment), a value set there
//! must pass the schema's checks, and the schema's default must be the
//! value the example sets, except where the example deliberately differs.
//! The fixtures are copies; checkouts of the component repositories next to
//! this one (`../niruwm`, ...) are read too when they exist.
use nirusettings::schema::{self, Schema};
use nirusettings::store::{lookup, same};
use std::path::Path;

/// Example files for a schema's config file: (fixture, sibling checkout).
fn examples(file: &str) -> Vec<(&'static str, &'static str)> {
    match file {
        "niruwm/config.toml" => vec![
            (
                "niruwm-config.example.toml",
                "../niruwm/config.example.toml",
            ),
            ("nirux-config.example.toml", "../nirux/config.example.toml"),
        ],
        "niruui/lock.toml" => vec![(
            "nirulock-config.example.toml",
            "../nirulock/config.example.toml",
        )],
        "niruui/screensaver.toml" => vec![(
            "niruscreensaver-config.example.toml",
            "../niruscreensaver/config.example.toml",
        )],
        "nirux/sounds.toml" => vec![("nirux-sounds.example.toml", "../nirux/sounds.example.toml")],
        "nirux/login.toml" => vec![("nirux-login.example.toml", "../nirux/login.example.toml")],
        "niruwm/appearance.toml" => vec![(
            "nirux-appearance.example.toml",
            "../nirux/appearance.example.toml",
        )],
        "nirux/keyboard.toml" => vec![(
            "nirux-keyboard.example.toml",
            "../nirux/keyboard.example.toml",
        )],
        "niruwm/displays.toml" => vec![(
            "nirux-displays.example.toml",
            "../nirux/displays.example.toml",
        )],
        "nirunotify/config.toml" => vec![(
            "nirunotify-config.example.toml",
            "../nirunotify/config.example.toml",
        )],
        "nirulauncher/config.toml" => vec![(
            "nirulauncher-config.example.toml",
            "../nirulauncher/config.example.toml",
        )],
        _ => vec![],
    }
}

/// Sources that define keys the examples only mention in prose.
fn sources(component: &str) -> &'static [&'static str] {
    match component {
        "niruwm" | "niruidle" => &["../niruwm/src/config.rs"],
        "nirubar" => &["../nirubar/src/config.rs"],
        "nirulock" => &["../nirulock/src/config.rs"],
        "niruscreensaver" => &["../niruscreensaver/src/config.rs"],
        "nirunotify" => &["../nirunotify/src/config.rs"],
        "nirulauncher" => &["../nirulauncher/src/config.rs"],
        "nirux-keyboard" => &["../nirux/core/src/keyboard/looks.rs"],
        "niruwm-displays" => &["../niruwm/src/bin/niructl.rs"],
        _ => &[],
    }
}

/// Keys whose schema default is the component's built-in default while the
/// example sets another value on purpose.
const EXAMPLE_DIFFERS: &[&str] = &[
    // NIRUBAR 0.47 made the power hog calmer; NIRUWM's example still shows
    // the NIRUBAR 0.46 numbers (and sustain_seconds, read as the window).
    "bar.powerhog.cpu_percent",
    "bar.powerhog.wakeups",
    "bar.powerhog.window_seconds",
    // The code default is off; NIRUX's file turns the wallpaper on.
    "wallpaper.enabled",
    // The example uses Stockholm; the code default is "no location".
    "nightlight.latitude",
    "nightlight.longitude",
    // nirux keeps the shipped example's own list; the bar's built-in list
    // is older. The schema uses the NIRUX list.
    "bar.presenting_hide",
    // NIRUX installs its own programs; NIRUWM's built-in defaults are
    // kitty and brave. These settings cannot be reset (no_reset).
    "terminal",
    "terminal_alt",
    "browser",
    "scratchpad.command",
    // NIRUWM opens [[autostart.apps]] by default; NIRUX's file turns it off.
    "autostart.enabled",
];

/// Keys only the component's source names (no example mentions them); in
/// a run without checkouts they cannot be looked up.
const SOURCE_ONLY: &[&str] = &["bar.battery", "bar.network"];

/// Keys added by a concurrent release, not yet in any example (since).
fn is_new(st: &schema::Setting) -> bool {
    st.since.is_some()
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A file of this repository, or a component's own file (`../REPO/PATH`).
/// Component files come from, in this order:
/// - `NIRUSETTINGS_UPSTREAM=DIR`: `DIR/REPO/PATH`, as tools/fetch-upstream.sh
///   downloads them (CI: the versions the NIRUX manifest pins, and main);
/// - checkouts next to this one (`../niruwm`, ...);
/// - nothing (`NIRUSETTINGS_FIXTURES_ONLY=1`, or no checkout): the tests then
///   fall back to the copies in tests/fixtures.
///
/// With `NIRUSETTINGS_REQUIRE_UPSTREAM=1` a missing component file fails
/// the test: a run that cannot see the real programs must not pass.
fn read(p: &Path) -> Option<String> {
    let Some(rel) = sibling_rel(p) else {
        return std::fs::read_to_string(p).ok();
    };
    let text = if let Some(dir) = std::env::var_os("NIRUSETTINGS_UPSTREAM") {
        std::fs::read_to_string(Path::new(&dir).join(&rel)).ok()
    } else if std::env::var_os("NIRUSETTINGS_FIXTURES_ONLY").is_some() {
        None
    } else {
        std::fs::read_to_string(p).ok()
    };
    if text.is_none() && std::env::var_os("NIRUSETTINGS_REQUIRE_UPSTREAM").is_some() {
        panic!("component file {rel} is missing (NIRUSETTINGS_REQUIRE_UPSTREAM)");
    }
    text
}

/// `REPO/PATH` of a component file given as `ROOT/../REPO/PATH`.
fn sibling_rel(p: &Path) -> Option<String> {
    let mut parts = p.components().skip_while(|c| c.as_os_str() != "..");
    parts.next()?;
    let rel: std::path::PathBuf = parts.collect();
    Some(rel.to_string_lossy().into_owned())
}

/// Mentioned as a key: `name =` at the start of a (possibly commented)
/// line, or quoted as `` `name = ...` `` in a comment.
fn mentioned(text: &str, leaf: &str) -> bool {
    if text.contains(&format!("`{leaf} =")) {
        return true;
    }
    text.lines().any(|l| {
        let t = l.trim_start().trim_start_matches('#').trim_start();
        t.strip_prefix(leaf)
            .is_some_and(|r| r.trim_start().starts_with('='))
    })
}

fn check_schema(s: &Schema, problems: &mut Vec<String>) {
    let ex = examples(&s.file);
    let mut texts: Vec<(String, String)> = Vec::new();
    for (fixture, sibling) in &ex {
        let f = root().join("tests/fixtures").join(fixture);
        texts.push((fixture.to_string(), read(&f).expect("fixture")));
        if let Some(t) = read(&root().join(sibling)) {
            texts.push((sibling.to_string(), t));
        }
    }
    let src: String = sources(&s.component)
        .iter()
        .filter_map(|p| read(&root().join(p)))
        .collect();
    for st in &s.settings {
        let leaf = schema::split_key(&st.key).1;
        let names = st.names();
        let mut seen = false;
        for (name, text) in &texts {
            if mentioned(text, leaf) || st.aliases.iter().any(|a| mentioned(text, a)) {
                seen = true;
            }
            let value: toml::Value = match text.parse() {
                Ok(v) => v,
                Err(e) => {
                    // A sibling checkout may be mid-edit; the fixture must parse.
                    if name.starts_with("../") {
                        eprintln!("warning: {name} does not parse: {}", e.message());
                        continue;
                    }
                    panic!("{name}: {e}");
                }
            };
            let Some(v) = names.iter().find_map(|n| lookup(&value, n)) else {
                continue;
            };
            if let Err(e) = nirusettings::validate::value(st, v, &[]) {
                problems.push(format!("{}: {} = {v} in {name}: {e}", s.component, st.key));
            }
            if let Some(d) = &st.default {
                if !same(v, d) && !EXAMPLE_DIFFERS.contains(&st.key.as_str()) {
                    problems.push(format!(
                        "{}: {} default {d} but {name} sets {v}",
                        s.component, st.key
                    ));
                }
            }
        }
        if !seen && !src.is_empty() && src.contains(leaf) {
            seen = true;
        }
        if !seen && src.is_empty() && SOURCE_ONLY.contains(&st.key.as_str()) {
            seen = true;
        }
        if !seen && !is_new(st) && !texts.is_empty() {
            problems.push(format!(
                "{}: {} is not in any example{}",
                s.component,
                st.key,
                if src.is_empty() {
                    " (and no source checkout)"
                } else {
                    " or source"
                }
            ));
        }
    }
}

#[test]
fn every_schema_key_matches_the_examples() {
    let (schemas, warnings) = schema::builtin();
    assert!(warnings.is_empty(), "{warnings:?}");
    let mut problems = Vec::new();
    for s in &schemas {
        check_schema(s, &mut problems);
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Keys the components' examples set or show that NIRU Settings does not
/// offer on purpose: (file, dotted key or table prefix, why). Everything
/// else an example names must be a setting, so a new key in a component
/// turns this test red until the schema has it (or it is listed here).
const NOT_SETTINGS: &[(&str, &str, &str)] = &[
    (
        "niruwm/config.toml",
        "idle.display_wake_check",
        "NIRUWM 0.54: true/false or on/off/mst in one key (a bool or a word); a screen fix for a dock, kept in the file",
    ),
    (
        "niruui/screensaver.toml",
        "idle_minutes",
        "legacy timers; NIRUIDLE's [idle] in niruwm/config.toml owns them (Idle page)",
    ),
    (
        "niruui/screensaver.toml",
        "lock_after_minutes",
        "legacy timer, as above",
    ),
    (
        "niruui/screensaver.toml",
        "dpms_off_minutes",
        "legacy timer, as above",
    ),
    (
        "niruwm/config.toml",
        "monitors.profiles",
        "per-monitor profiles; written by hand or by NIRUDISPLAY",
    ),
    (
        "niruwm/config.toml",
        "monitors.master_ratios",
        "per-workspace values NIRUWM saves itself (Super+H/L)",
    ),
    (
        "niruwm/config.toml",
        "monitors.nmasters",
        "per-workspace values NIRUWM saves itself (Super+I/D)",
    ),
    (
        "niruwm/config.toml",
        "recipes",
        "program sets started together; edited in the file",
    ),
    (
        "niruwm/config.toml",
        "wallpaper.files",
        "the shuffled order NIRUWM keeps itself",
    ),
    (
        "nirux/sounds.toml",
        "sounds.apps",
        "a free map of window class to sound; edited in the file",
    ),
    (
        "niruwm/appearance.toml",
        "schema",
        "the contract's format number, not a setting",
    ),
    (
        "niruwm/displays.toml",
        "profile",
        "display profiles; NIRUDISPLAY and the Displays page manage them",
    ),
    (
        "nirulauncher/config.toml",
        "search",
        "the web search engines list; edited in the file",
    ),
    (
        "nirulauncher/config.toml",
        "files.exclude",
        "a path list; edited in the file",
    ),
    (
        "nirulauncher/config.toml",
        "files.locate_db",
        "an expert path for the locate backend",
    ),
    (
        "nirulauncher/config.toml",
        "terminal",
        "NIRUWM's terminal setting is used; this is an override for other WMs",
    ),
    (
        "nirulauncher/config.toml",
        "browser",
        "NIRUWM's browser setting is used; this is an override for other WMs",
    ),
    (
        "nirulauncher/config.toml",
        "font_path",
        "NIRUWM's font is used; this is an override for other WMs",
    ),
];

/// Every dotted key an example names: the keys it sets (parsed; arrays of
/// tables give `table.field`) and the keys it shows commented out, as
/// `# key = VALUE` at the start of a line where VALUE parses as TOML, under
/// the last real or commented `[table]` / `[[table]]` header.
fn example_keys(text: &str) -> Vec<String> {
    fn flatten(prefix: &str, v: &toml::Value, out: &mut Vec<String>) {
        let join = |k: &str| {
            if prefix.is_empty() {
                k.to_string()
            } else {
                format!("{prefix}.{k}")
            }
        };
        match v {
            toml::Value::Table(t) => {
                for (k, v) in t {
                    match v {
                        toml::Value::Table(_) => flatten(&join(k), v, out),
                        toml::Value::Array(a)
                            if !a.is_empty() && a.iter().all(toml::Value::is_table) =>
                        {
                            for item in a {
                                flatten(&join(k), item, out);
                            }
                        }
                        _ => out.push(join(k)),
                    }
                }
            }
            _ => out.push(prefix.to_string()),
        }
    }
    let mut out = Vec::new();
    if let Ok(v) = text.parse::<toml::Value>() {
        flatten("", &v, &mut out);
    }
    let header = |t: &str| -> Option<String> {
        let t = t.trim_end();
        let inner = t
            .strip_prefix("[[")
            .and_then(|r| r.split("]]").next())
            .or_else(|| t.strip_prefix('[').and_then(|r| r.split(']').next()))?;
        let ok = !inner.is_empty()
            && inner
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
        ok.then(|| inner.to_string())
    };
    let mut commented = String::new();
    for line in text.lines() {
        if let Some(h) = header(line.split(" #").next().unwrap_or(line)) {
            commented = h;
            continue;
        }
        // A commented line: exactly "# " then the key (prose is indented more).
        let Some(rest) = line.strip_prefix("# ") else {
            continue;
        };
        if rest.starts_with(' ') {
            continue;
        }
        if let Some(h) = header(rest.split(" #").next().unwrap_or(rest)) {
            commented = h;
            continue;
        }
        let Some((key, _)) = rest.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let plain = !key.is_empty()
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if !plain || rest.parse::<toml::Table>().is_err() {
            continue;
        }
        out.push(if commented.is_empty() {
            key.to_string()
        } else {
            format!("{commented}.{key}")
        });
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn example_keys_reads_set_and_commented_keys() {
    let text = "a = 1\n# b = \"x\"\n# c = a sentence, not a value\n#   d = 2\n[t]\ne = true\n# [[u]]\n# f = [1, 2]\n[[v]]\ng = 1\n# description = \"...\" is what the sheet shows\n";
    assert_eq!(example_keys(text), ["a", "b", "t.e", "u.f", "v.g"]);
}

/// The reverse of `every_schema_key_matches_the_examples`: every key the
/// components' examples name is a setting (or an alias, a list-of-tables
/// field, or below a setting such as `keys`), or listed in NOT_SETTINGS.
#[test]
fn every_example_key_is_a_setting() {
    let (schemas, _) = schema::builtin();
    let mut files: Vec<&str> = schemas.iter().map(|s| s.file.as_str()).collect();
    files.sort();
    files.dedup();
    let mut problems = Vec::new();
    for file in files {
        let mut known: Vec<String> = Vec::new();
        for s in schemas.iter().filter(|s| s.file == file) {
            for st in &s.settings {
                known.extend(st.names());
            }
            // The binding modes form names no keys of its own.
            for t in s
                .tables
                .iter()
                .filter(|t| t.editor.as_deref() != Some("modes"))
            {
                known.push(t.key.clone());
                known.extend(
                    t.fields
                        .iter()
                        .map(|f| format!("{}.{}", t.key, f.setting.key)),
                );
            }
        }
        let covered = |k: &str| {
            // A commented top-level key placed after a table header reads
            // as `table.key`; the bare key counts too.
            if let Some((_, leaf)) = k.rsplit_once('.') {
                if known.iter().any(|n| n == leaf) {
                    return true;
                }
            }
            let mut p = k;
            loop {
                if known.iter().any(|n| n == p)
                    || NOT_SETTINGS.iter().any(|(f, n, _)| *f == file && *n == p)
                {
                    return true;
                }
                match p.rfind('.') {
                    Some(i) => p = &p[..i],
                    None => return false,
                }
            }
        };
        for (fixture, sibling) in examples(file) {
            // The component's own file when it can be seen, else the copy.
            let (name, text) = match read(&root().join(sibling)) {
                Some(t) => (sibling.to_string(), t),
                None => (
                    fixture.to_string(),
                    read(&root().join("tests/fixtures").join(fixture)).expect("fixture"),
                ),
            };
            for k in example_keys(&text) {
                if !covered(&k) {
                    problems.push(format!("{file}: {k} (in {name}) is not a setting"));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "add these to the schema (or to NOT_SETTINGS with a reason):\n{}",
        problems.join("\n")
    );
}

/// NIRUWM's layouts: the start layouts and the `layout` action offer exactly
/// the ones NIRUWM knows (`VALID_LAYOUTS`).
#[test]
fn layouts_match_niruwm() {
    let Some(src) = read(&root().join("../niruwm/src/config.rs")) else {
        return;
    };
    let start = src.find("pub const VALID_LAYOUTS").unwrap();
    let end = start + src[start..].find("];").unwrap();
    let theirs: Vec<String> = src[start..end]
        .split('=')
        .nth(1)
        .unwrap()
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect();
    let (schemas, _) = schema::builtin();
    let st = schemas
        .iter()
        .flat_map(|s| &s.settings)
        .find(|s| s.key == "monitors.layouts")
        .unwrap();
    let ours: Vec<String> = st.choices.iter().map(|c| schema::plain(&c.value)).collect();
    assert_eq!(ours, theirs, "monitors.layouts");
    let (_, arg, _) = nirusettings::keys::ACTIONS
        .iter()
        .find(|(v, _, _)| *v == "layout")
        .unwrap();
    let mut a: Vec<&str> = arg.split('|').collect();
    let mut t: Vec<&str> = theirs.iter().map(String::as_str).collect();
    a.sort();
    t.sort();
    assert_eq!(a, t, "the layout action");
    // NIRUBAR checks the same file and must know the same names (0.41.4+).
    if let Some(bar) = read(&root().join("../nirubar/src/config.rs")) {
        if let Some(start) = bar.find("pub const KNOWN_LAYOUTS") {
            let end = start + bar[start..].find("];").unwrap();
            let mut b: Vec<&str> = bar[start..end]
                .split('=')
                .nth(1)
                .unwrap()
                .split('"')
                .skip(1)
                .step_by(2)
                .collect();
            b.sort();
            assert_eq!(b, t, "NIRUBAR's KNOWN_LAYOUTS");
        }
    }
}

/// Enum settings whose program parses the value in a `match` (a function
/// with an arm `"DEFAULT" =>`): the schema's choices are exactly the arms
/// (aliases of an arm with `|` count as the arm's first name).
#[test]
fn enum_choices_match_the_programs() {
    let (schemas, _) = schema::builtin();
    let mut problems = Vec::new();
    for s in &schemas {
        let src: String = sources(&s.component)
            .iter()
            .filter_map(|p| read(&root().join(p)))
            .collect();
        if src.is_empty() {
            continue;
        }
        for st in s.settings.iter().filter(|st| st.kind == schema::Kind::Enum) {
            let Some(d) = st.default.as_ref().and_then(|d| d.as_str()) else {
                continue;
            };
            let arms = match_arms(&src, d);
            if arms.len() < 2 {
                continue;
            }
            let ours: Vec<String> = st.choices.iter().map(|c| schema::plain(&c.value)).collect();
            let mut missing: Vec<&String> = arms.iter().filter(|a| !ours.contains(a)).collect();
            missing.sort();
            // A choice marked `since` may be newer than the program read
            // (the version NIRUX pins until it pins the new release).
            let newer: Vec<String> = st
                .choices
                .iter()
                .filter(|c| c.since.is_some())
                .map(|c| schema::plain(&c.value))
                .collect();
            let mut extra: Vec<&String> = ours
                .iter()
                .filter(|o| !arms.contains(o) && !newer.contains(o))
                .collect();
            extra.sort();
            if !missing.is_empty() || !extra.is_empty() {
                problems.push(format!(
                    "{}: {} choices: missing {missing:?}, not in the program {extra:?}",
                    s.component, st.key
                ));
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The string arms (`"a" | "b" => ...`, first name of each) of the one
/// `fn parse` in `src` that has an arm for `value`, or nothing.
fn match_arms(src: &str, value: &str) -> Vec<String> {
    let needle = format!("\"{value}\"");
    let mut found: Vec<Vec<String>> = Vec::new();
    for (i, _) in src.match_indices("fn parse(") {
        let body = &src[i..];
        let end = body.find("\n    }\n").unwrap_or(body.len());
        let body = &body[..end];
        let mut arms = Vec::new();
        for line in body.lines() {
            let t = line.trim();
            let Some((pat, _)) = t.split_once("=>") else {
                continue;
            };
            let first = pat.split('|').next().unwrap_or("").trim();
            if let Some(name) = first.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
                arms.push(name.to_string());
            }
        }
        if body.lines().any(|l| {
            l.split_once("=>")
                .is_some_and(|(p, _)| p.split('|').any(|x| x.trim() == needle))
        }) {
            found.push(arms);
        }
    }
    if found.len() == 1 {
        found.pop().unwrap()
    } else {
        Vec::new()
    }
}

/// Every component file the tests read is fetched by tools/fetch-upstream.sh.
#[test]
fn upstream_list_names_every_component_file() {
    let list = std::fs::read_to_string(root().join("tests/upstream.txt")).unwrap();
    let listed: Vec<String> = list
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join("/"))
        .collect();
    let (schemas, _) = schema::builtin();
    let mut used: Vec<String> = Vec::new();
    for s in &schemas {
        used.extend(examples(&s.file).iter().map(|(_, p)| p.to_string()));
        used.extend(sources(&s.component).iter().map(|p| p.to_string()));
    }
    for f in [
        "editor.rs",
        "popup_timeout.rs",
        "weather.rs",
        "timer.rs",
        "calendar.rs",
    ] {
        used.push(format!("../nirubar/src/{f}"));
    }
    used.push("../niruwm/src/bindings.rs".into());
    for p in used {
        let rel = p.trim_start_matches("../");
        assert!(
            listed.iter().any(|l| l == rel),
            "{rel} is not in tests/upstream.txt"
        );
    }
}

#[test]
fn bar_modules_match_the_bar_catalogue() {
    // NIRUBAR's own list of modules, when its source is next to this one.
    let Some(src) = read(&root().join("../nirubar/src/editor.rs")) else {
        return;
    };
    let (schemas, _) = schema::builtin();
    let st = schemas
        .iter()
        .flat_map(|s| &s.settings)
        .find(|s| s.key == "bar.modules")
        .unwrap();
    let start = src.find("pub const CATALOG").unwrap();
    let end = start + src[start..].find("];").unwrap();
    let cat = &src[start..end];
    let mut names = Vec::new();
    for part in cat.split('(').skip(1) {
        let t = part.trim_start();
        if let Some(rest) = t.strip_prefix('"') {
            names.push(rest.split('"').next().unwrap().to_string());
        }
    }
    let ours: Vec<String> = st.choices.iter().map(|c| schema::plain(&c.value)).collect();
    assert_eq!(ours, names);
}

/// The default module list (the one `reset` and `nirux update` restore) is
/// NIRUX's own: the `modules` its example configuration sets.
#[test]
fn bar_modules_default_is_the_nirux_list() {
    let (schemas, _) = schema::builtin();
    let st = schemas
        .iter()
        .flat_map(|s| &s.settings)
        .find(|s| s.key == "bar.modules")
        .unwrap();
    let text = read(&root().join("../nirux/config.example.toml")).unwrap_or_else(|| {
        read(&root().join("tests/fixtures/nirux-config.example.toml")).expect("fixture")
    });
    let v: toml::Value = text.parse().expect("the NIRUX example parses");
    let theirs = lookup(&v, "bar.modules").expect("the NIRUX example sets bar.modules");
    let default = st.default.as_ref().unwrap();
    assert!(
        same(default, theirs),
        "schema default {default}\nNIRUX example {theirs}"
    );
}

/// `[bar.workspaces]` (NIRUBAR 0.45): the list defaults are the ones the
/// editors put back (`src/wsicons.rs`, a copy of NIRUBAR's `wsview.rs`),
/// the default of show and style is the first choice, and an icon the bar
/// cannot draw is refused.
#[test]
fn bar_workspaces_defaults_match_the_bar() {
    let (schemas, _) = schema::builtin();
    let get = |k: &str| {
        schemas
            .iter()
            .flat_map(|s| &s.settings)
            .find(|s| s.key == k)
            .unwrap_or_else(|| panic!("{k}"))
            .clone()
    };
    let icons = get("bar.workspaces.icons");
    let words = get("bar.workspaces.words");
    let strings = |st: &schema::Setting| -> Vec<String> {
        st.default
            .as_ref()
            .and_then(|d| d.as_array())
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(strings(&icons), nirusettings::wsicons::DEFAULT_ICONS);
    assert_eq!(strings(&words), nirusettings::wsicons::DEFAULT_WORDS);
    for st in ["bar.workspaces.show", "bar.workspaces.style"] {
        let st = get(st);
        assert_eq!(st.choices.first().map(|c| &c.value), st.default.as_ref());
    }
    assert!(
        nirusettings::validate::value(&icons, &toml::Value::Array(vec!["nope".into()]), &[])
            .is_err()
    );
}

/// NIRUBAR's own file has no example: every key must be read by the
/// NIRUBAR source that owns its table, and the panel names of
/// `[popup_timeout]` must be the bar's own list.
#[test]
fn nirubar_own_file_matches_the_bar() {
    let (schemas, _) = schema::builtin();
    let own = schemas
        .iter()
        .find(|s| s.file == "nirubar/config.toml")
        .expect("the nirubar/config.toml schema");
    let src = |f: &str| read(&root().join("../nirubar/src").join(f));
    let Some(timeout) = src("popup_timeout.rs") else {
        return;
    };
    let mut problems = Vec::new();
    for st in &own.settings {
        let (table, leaf) = schema::split_key(&st.key);
        let file = match table {
            "weather" => "weather.rs",
            "timer" => "timer.rs",
            "calendar" => "calendar.rs",
            "popup_timeout" => "popup_timeout.rs",
            other => {
                problems.push(format!("unknown table {other}"));
                continue;
            }
        };
        let text = src(file).unwrap_or_default();
        if table != "popup_timeout" && !text.contains(&format!("\"{leaf}\"")) {
            problems.push(format!("{}: {file} does not read {leaf}", st.key));
        }
    }
    // MODULES and EXTRA_NAMES, in the order the schema lists them.
    let names = |konst: &str| -> Vec<String> {
        let start = timeout.find(konst).unwrap();
        let end = start + timeout[start..].find("];").unwrap();
        timeout[start..end]
            .split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_string)
            .collect()
    };
    let mut bar = names("const MODULES");
    bar.extend(names("const EXTRA_NAMES"));
    let ours: Vec<String> = own
        .settings
        .iter()
        .filter_map(|s| s.key.strip_prefix("popup_timeout.").map(str::to_string))
        .collect();
    assert_eq!(ours, bar);
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// The fields of every list of tables against NIRUWM's structs: each field
/// is a field of the struct, and every struct field is in the schema.
#[test]
fn table_fields_match_niruwm() {
    let Some(src) = read(&root().join("../niruwm/src/config.rs")) else {
        return;
    };
    let fields_of = |strukt: &str| -> Vec<String> {
        let start = src.find(&format!("pub struct {strukt} {{")).unwrap();
        let end = start + src[start..].find("\n}").unwrap();
        src[start..end]
            .lines()
            .filter_map(|l| {
                let t = l.trim().strip_prefix("pub ")?;
                (!t.starts_with("struct"))
                    .then(|| t.split(':').next().unwrap_or("").trim().to_string())
            })
            .collect()
    };
    let (schemas, _) = schema::builtin();
    let wm = schemas.iter().find(|s| s.component == "niruwm").unwrap();
    for (key, strukt) in [
        ("scratchpad.slot", "ScratchpadSlot"),
        ("autostart.apps", "AutostartApp"),
        ("rules", "Rule"),
    ] {
        let t = wm.tables.iter().find(|t| t.key == key).unwrap();
        let mut ours: Vec<String> = t.fields.iter().map(|f| f.setting.key.clone()).collect();
        let mut theirs = fields_of(strukt);
        ours.sort();
        theirs.sort();
        assert_eq!(ours, theirs, "{key}");
    }
    let bindings = read(&root().join("../niruwm/src/bindings.rs")).unwrap_or_default();
    let start = bindings.find("pub struct RawBinding").unwrap();
    let end = start + bindings[start..].find("\n}").unwrap();
    // [[keys]]: exactly NIRUWM's fields (keys, action, description, mode).
    let mut theirs: Vec<String> = bindings[start..end]
        .lines()
        .filter_map(|l| {
            let t = l.trim().strip_prefix("pub ")?;
            (!t.starts_with("struct")).then(|| t.split(':').next().unwrap_or("").trim().to_string())
        })
        .collect();
    let keys_table = wm
        .tables
        .iter()
        .find(|t| t.editor.as_deref() == Some("keys"))
        .unwrap();
    let mut ours: Vec<String> = keys_table
        .fields
        .iter()
        .map(|f| f.setting.key.clone())
        .collect();
    ours.sort();
    theirs.sort();
    assert_eq!(ours, theirs, "[[keys]] fields");
    // Every action NIRUWM parses is one the window offers.
    let start = bindings.find("pub fn parse_action").unwrap();
    let end = start + bindings[start..].find("other => return Err").unwrap();
    for part in bindings[start..end].split("\n        \"").skip(1) {
        let verb = part.split('"').next().unwrap();
        let known = nirusettings::keys::ACTIONS
            .iter()
            .any(|(v, _, _)| *v == verb)
            || [
                "move_next",
                "move_prev",
                "rotatestack_next",
                "rotatestack_prev",
            ]
            .contains(&verb);
        assert!(known, "NIRUWM action {verb} is missing from keys::ACTIONS");
    }
}

/// Owner decision 2026-12-08: the full screensaver and lock screen run on
/// battery unless the battery saver is switched on.
#[test]
fn battery_saver_switches_are_off_by_default() {
    let (schemas, _) = schema::builtin();
    for (component, section, label, since) in [
        (
            "niruscreensaver",
            "Screensaver",
            "Battery saver: dark scene on battery",
            "0.22.1",
        ),
        (
            "nirulock",
            "Lock screen",
            "Battery saver: simple look on battery",
            "0.39.1",
        ),
    ] {
        let s = schemas.iter().find(|s| s.component == component).unwrap();
        let st = s
            .settings
            .iter()
            .find(|st| st.key == "battery_saver")
            .unwrap_or_else(|| panic!("{component}: no battery_saver"));
        assert_eq!(st.section, section);
        assert_eq!(st.label, label);
        assert_eq!(st.default, Some(toml::Value::Boolean(false)));
        assert_eq!(st.since.as_deref(), Some(since));
    }
}

/// Owner decision 2026-12-10: frugal mode may keep the compositor
/// (`[battery] frugal_compositor`, NIRUWM 0.44); stopping it stays the default.
#[test]
fn frugal_compositor_is_a_window_manager_switch() {
    let (schemas, _) = schema::builtin();
    let s = schemas.iter().find(|s| s.component == "niruwm").unwrap();
    let st = s
        .settings
        .iter()
        .find(|st| st.key == "battery.frugal_compositor")
        .expect("niruwm: no battery.frugal_compositor");
    assert_eq!(st.section, "Window manager");
    assert_eq!(st.group, "Battery and power");
    assert_eq!(st.default, Some(toml::Value::Boolean(true)));
    assert_eq!(st.since.as_deref(), Some("0.44"));
}

/// Every label fits beside its value in a window 1100 px wide: at the
/// default 14 px monospace font the label column is about 362 px, 42
/// characters (owner report 2026-12-08: the lock page's battery saver label
/// was cut off at 1100 px).
#[test]
fn labels_fit_a_window_1100_px_wide() {
    const MAX: usize = 42;
    let (schemas, _) = schema::builtin();
    let mut long = Vec::new();
    for s in &schemas {
        for st in &s.settings {
            if st.label.chars().count() > MAX {
                long.push(format!("{}:{} {:?}", s.component, st.key, st.label));
            }
        }
        for t in &s.tables {
            if t.label.chars().count() > MAX {
                long.push(format!("{}:{} {:?}", s.component, t.key, t.label));
            }
            for f in &t.fields {
                if f.setting.label.chars().count() > MAX {
                    long.push(format!(
                        "{}:{}.{} {:?}",
                        s.component, t.key, f.setting.key, f.setting.label
                    ));
                }
            }
        }
    }
    assert!(
        long.is_empty(),
        "labels over {MAX} characters:\n{}",
        long.join("\n")
    );
}

/// Binding modes as NIRUWM parses and runs them (`bindings.rs`, `config.rs`,
/// `wm/keys.rs`): the mode name rule, `mode default`, one key (no chord)
/// in a mode, Escape and Return as the keys that leave a mode, and the
/// built-in modes' keys (`--dump-config` prints them without their mode).
#[test]
fn binding_modes_match_niruwm() {
    use nirusettings::keys::{self, BUILTIN_MODE_KEYS};
    let Some(bindings) = read(&root().join("../niruwm/src/bindings.rs")) else {
        return;
    };
    let body = |src: &str, from: &str| -> String {
        let start = src
            .find(from)
            .unwrap_or_else(|| panic!("NIRUWM has no {from}"));
        let end = start + src[start..].find("\n}").unwrap();
        src[start..end].to_string()
    };
    // The name rule.
    let rule = body(&bindings, "pub fn valid_mode_name");
    for part in [
        "!name.is_empty()",
        "name.len() <= 32",
        "c.is_ascii_lowercase()",
        "c.is_ascii_digit()",
        "c == '-'",
        "c == '_'",
    ] {
        assert!(rule.contains(part), "valid_mode_name changed: {part}");
    }
    for (name, ok) in [
        ("resize", true),
        ("my-mode_2", true),
        ("Resize", false),
        ("a b", false),
        ("", false),
        (&"x".repeat(32), true),
        (&"x".repeat(33), false),
    ] {
        assert_eq!(keys::valid_mode_name(name), ok, "{name:?}");
    }
    // `mode NAME` and `mode default`.
    let start = bindings
        .find("\n        \"mode\" => {")
        .expect("parse_action mode");
    let arm = &bindings[start..start + bindings[start..].find("\n        }").unwrap()];
    assert!(
        arm.contains("name != \"default\" && !valid_mode_name(name)"),
        "{arm}"
    );
    assert!(keys::check_action("mode windows").is_ok());
    assert!(keys::check_action("mode default").is_ok());
    // RawBinding::mode_name: no field and `default` are the normal keys.
    let mode_name = body(&bindings, "    pub fn mode_name");
    assert!(
        mode_name.contains("None | Some(\"default\") => \"\""),
        "{mode_name}"
    );
    assert_eq!(keys::mode_of(Some("default")), None);
    assert_eq!(keys::mode_of(None), None);
    // The built-in modes: the key into each and its keys.
    let defaults = body(&bindings, "    pub fn defaults");
    let mut theirs: Vec<(String, String, String)> = Vec::new();
    let mut entries: Vec<(String, String)> = Vec::new();
    for l in defaults.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("add(\"") {
            let parts: Vec<&str> = rest.split('"').collect();
            if parts.len() >= 3 && parts[2].starts_with("mode ") {
                entries.push((parts[0].to_string(), parts[2].to_string()));
            }
        }
        if let Some(rest) = t.strip_prefix("mode(\"") {
            let parts: Vec<&str> = rest.split('"').collect();
            theirs.push(("resize".into(), parts[0].to_string(), parts[2].to_string()));
        }
        // ("Left", "h", "left"): the arrow and the letter resize that way.
        if t.starts_with("(\"") && t.ends_with("),") && t.matches('"').count() == 6 {
            let p: Vec<&str> = t.split('"').collect();
            for k in [p[1], p[3]] {
                theirs.push(("resize".into(), k.to_string(), format!("resize {}", p[5])));
            }
        }
    }
    assert!(
        defaults.contains("mode: Some(\"resize\".into())"),
        "the built-in mode is no longer resize alone"
    );
    assert!(defaults.contains("mode(arrow, &format!(\"resize {dir}\"));"));
    assert!(defaults.contains("mode(letter, &format!(\"resize {dir}\"));"));
    assert_eq!(
        entries,
        vec![("super+alt+r".to_string(), "mode resize".to_string())]
    );
    let mut ours: Vec<(String, String, String)> = BUILTIN_MODE_KEYS
        .iter()
        .map(|(m, k, a)| (m.to_string(), k.to_string(), a.to_string()))
        .collect();
    ours.sort();
    theirs.sort();
    assert_eq!(ours, theirs, "the built-in modes' keys");
    // One key in a mode, never a chord (Config::validate).
    if let Some(config) = read(&root().join("../niruwm/src/config.rs")) {
        assert!(config.contains("a key in a mode is one key, not a chord"));
        assert!(config.contains("must be lower-case letters, digits, - and _"));
    }
    // Escape and Return leave a mode that does not bind them.
    if let Some(wm) = read(&root().join("../niruwm/src/wm/keys.rs")) {
        assert!(
            wm.contains("self.mode_exit_codes = [0xff1b_u32, 0xff0d]"),
            "the keys that leave a mode changed"
        );
        assert!(wm.contains("Escape or Return leave a mode that does not bind them."));
    }
}
