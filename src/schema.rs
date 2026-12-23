//! The schema files that describe every setting NIRUSETTINGS shows.
//!
//! One TOML file per component (`schema/niruwm.toml`, `schema/nirulock.toml`,
//! ...) names the configuration file, how a change is checked and applied,
//! and lists the settings with their key, type, default, allowed values and
//! a line of help. The window is generated from these files: a new setting
//! is a schema edit. The format is described in `docs/SCHEMA.md`, so other
//! programs (NIRULAUNCHER) can read the same files.
//!
//! The schemas are built into the binary. A file of the same name in
//! `$XDG_DATA_HOME/nirusettings/schema/` (or `$NIRUSETTINGS_SCHEMA_DIR`)
//! replaces the built-in one, so a schema can be updated without a rebuild.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The version of the schema format this program reads.
pub const FORMAT: i64 = 1;

/// The sections of the window, in order. Settings name one of the first
/// `SETTING_SECTIONS`; the last two are views of their own. The keys 1 to
/// 8 open the first eight, 9 Key bindings and 0 Extras, as before Terminal
/// & login (0.22) came after System; it has no key of its own. System holds NIRUX's own settings
/// and switches, the installed versions and the update actions (until
/// 0.6.0 those were a view called Updates).
pub const SECTIONS: &[&str] = &[
    "Appearance",
    "Window manager",
    "Bar",
    "Lock screen",
    "Screensaver",
    "Sound",
    "Studio",
    "System",
    "Terminal & login",
    "Key bindings",
    "Extras",
];

/// How many of `SECTIONS` hold settings (the rest are views).
pub const SETTING_SECTIONS: usize = 9;

/// The built-in schema files, in the order their settings are listed.
pub const BUILTIN: &[(&str, &str)] = &[
    ("niruwm.toml", include_str!("../schema/niruwm.toml")),
    (
        "nirux-appearance.toml",
        include_str!("../schema/nirux-appearance.toml"),
    ),
    ("nirubar.toml", include_str!("../schema/nirubar.toml")),
    (
        "nirubar-own.toml",
        include_str!("../schema/nirubar-own.toml"),
    ),
    ("nirulock.toml", include_str!("../schema/nirulock.toml")),
    ("niruidle.toml", include_str!("../schema/niruidle.toml")),
    (
        "niruscreensaver.toml",
        include_str!("../schema/niruscreensaver.toml"),
    ),
    (
        "nirux-sounds.toml",
        include_str!("../schema/nirux-sounds.toml"),
    ),
    ("nirulogin.toml", include_str!("../schema/nirulogin.toml")),
    (
        "nirux-keyboard.toml",
        include_str!("../schema/nirux-keyboard.toml"),
    ),
    (
        "niruwm-displays.toml",
        include_str!("../schema/niruwm-displays.toml"),
    ),
    ("nirunotify.toml", include_str!("../schema/nirunotify.toml")),
    (
        "niruterm-retromode.toml",
        include_str!("../schema/niruterm-retromode.toml"),
    ),
    (
        "nirux-greet.toml",
        include_str!("../schema/nirux-greet.toml"),
    ),
    (
        "niruterm-greeting.toml",
        include_str!("../schema/niruterm-greeting.toml"),
    ),
    (
        "nirushare-localsend.toml",
        include_str!("../schema/nirushare-localsend.toml"),
    ),
    (
        "nirulauncher.toml",
        include_str!("../schema/nirulauncher.toml"),
    ),
    (
        "nirux-backup.toml",
        include_str!("../schema/nirux-backup.toml"),
    ),
    (
        "nirux-snapshots.toml",
        include_str!("../schema/nirux-snapshots.toml"),
    ),
    (
        "nirux-fleet.toml",
        include_str!("../schema/nirux-fleet.toml"),
    ),
    ("nirux-sync.toml", include_str!("../schema/nirux-sync.toml")),
    ("nirux-tips.toml", include_str!("../schema/nirux-tips.toml")),
    (
        "nirux-update.toml",
        include_str!("../schema/nirux-update.toml"),
    ),
    (
        "nirux-report.toml",
        include_str!("../schema/nirux-report.toml"),
    ),
    (
        "nirux-browser.toml",
        include_str!("../schema/nirux-browser.toml"),
    ),
    (
        "nirux-audio.toml",
        include_str!("../schema/nirux-audio.toml"),
    ),
];

/// The switches: settings that are a `nirux` command rather than a key in
/// a file (the nightly update, the backup, the boot look, ...).
pub const SWITCHES: &str = include_str!("../schema/switches.toml");

/// The extras catalogue (descriptions for the Extras view).
pub const EXTRAS: &str = include_str!("../schema/extras.toml");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bool,
    Int,
    Float,
    Enum,
    String,
    Path,
    #[serde(alias = "color")]
    Colour,
    List,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Bool => "bool",
            Kind::Int => "int",
            Kind::Float => "float",
            Kind::Enum => "enum",
            Kind::String => "string",
            Kind::Path => "path",
            Kind::Colour => "colour",
            Kind::List => "list",
        }
    }
}

/// One allowed value of an enum (or of the items of a list).
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub value: toml::Value,
    pub label: String,
    pub help: String,
    /// The component version that first accepts this value.
    pub since: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawChoice {
    Full {
        value: toml::Value,
        #[serde(default)]
        label: String,
        #[serde(default)]
        help: String,
        #[serde(default)]
        since: Option<String>,
    },
    Plain(toml::Value),
}

fn choices<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Choice>, D::Error> {
    let raw: Vec<RawChoice> = Vec::deserialize(d)?;
    Ok(raw
        .into_iter()
        .map(|c| match c {
            RawChoice::Plain(v) => Choice {
                label: plain(&v),
                value: v,
                help: String::new(),
                since: None,
            },
            RawChoice::Full {
                value,
                label,
                help,
                since,
            } => Choice {
                label: if label.is_empty() {
                    plain(&value)
                } else {
                    label
                },
                value,
                help,
                since,
            },
        })
        .collect())
}

/// A value as a person reads it: strings without quotes.
pub fn plain(v: &toml::Value) -> String {
    match v {
        toml::Value::String(s) => s.clone(),
        toml::Value::Float(f) => fmt_float(*f),
        toml::Value::Array(a) => a.iter().map(plain).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}

/// A float with at most three decimals and at least one.
pub fn fmt_float(f: f64) -> String {
    let mut s = format!("{f:.3}");
    while s.ends_with('0') && !s.ends_with(".0") {
        s.pop();
    }
    s
}

/// How a list is typed in its text field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Split {
    /// Comma separated: `clock, photos, dark`.
    #[default]
    Comma,
    /// A command line: words, with "double quotes" around a word that holds
    /// spaces. The list is an argument list, never run by a shell.
    Words,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setting {
    /// The key path in the file, dotted: `bar.position`.
    pub key: String,
    /// Other names the component accepts for the same key (the file may use
    /// one of them; a change is written to the name the file already has).
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(rename = "type")]
    pub kind: Kind,
    pub label: String,
    #[serde(default)]
    pub help: String,
    pub section: String,
    #[serde(default)]
    pub group: String,
    /// The value the component uses when the key is absent. Absent here
    /// means "unset" is a value of its own (`optional` must be true).
    #[serde(default)]
    pub default: Option<toml::Value>,
    /// The key may be absent; clearing the value removes it from the file.
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(default)]
    pub unit: String,
    #[serde(default, deserialize_with = "choices")]
    pub choices: Vec<Choice>,
    /// Choices read from the system at run time (`themes`).
    #[serde(default)]
    pub choices_from: Option<String>,
    /// Lists: the type of each item (`string` or `enum`).
    #[serde(default)]
    pub item: Option<Kind>,
    /// Lists: every item at most once.
    #[serde(default)]
    pub unique: bool,
    /// Lists: the order matters (it is shown and can be changed).
    #[serde(default)]
    pub ordered: bool,
    #[serde(default)]
    pub min_items: Option<usize>,
    #[serde(default)]
    pub max_items: Option<usize>,
    #[serde(default)]
    pub split: Split,
    /// A named check of strings: `hhmm`, `hex`, `btaddr`, `strftime`,
    /// `theme`, `nonempty`, `word`.
    #[serde(default)]
    pub pattern: Option<String>,
    /// The apply mode for this setting (default: the file's `apply`).
    #[serde(default)]
    pub apply: Option<String>,
    /// The component version that first reads this key ("0.30").
    #[serde(default)]
    pub since: Option<String>,
    /// Other keys written together with this one, every time it changes.
    #[serde(default)]
    pub also_set: BTreeMap<String, toml::Value>,
    /// Shown, never changed here (with the reason in `help`).
    #[serde(default)]
    pub read_only: bool,
    /// No reset to the default (NIRUX writes a better value than the
    /// component's built-in default, such as its own terminal).
    #[serde(default)]
    pub no_reset: bool,
    /// A command that shows a value without choosing it (`p` in the
    /// window): an argument list in which `{value}` is the value, such as
    /// `["niruscreensaver", "--preview", "{value}"]`.
    #[serde(default)]
    pub preview: Vec<String>,
    /// A dedicated editor for a list: `workspaces-icons` (one bar icon per
    /// workspace, picked from the Nirufont icons with a preview) or
    /// `workspaces-words` (one short word per workspace).
    #[serde(default)]
    pub editor: Option<String>,
    /// The words of the Preview row ("Preview: show the layout now (p)"
    /// when not given).
    #[serde(default)]
    pub preview_label: Option<String>,
    /// The program version that first has the preview command; an older
    /// one gets a message instead of the command.
    #[serde(default)]
    pub preview_since: Option<String>,
    /// Shown only when one of these holds (none: always shown). A setting
    /// of one layout or scene is hidden while another one is chosen.
    #[serde(default, deserialize_with = "conditions")]
    pub visible_when: Vec<Cond>,
}

/// A condition of `visible_when`: the value of setting `key` (of
/// `component`, default this schema's) is one of `in`; for a list, one of
/// its items is. With `and`, that condition must hold as well.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cond {
    #[serde(default)]
    pub component: Option<String>,
    pub key: String,
    #[serde(rename = "in")]
    pub values: Vec<toml::Value>,
    #[serde(default)]
    pub and: Option<Box<Cond>>,
}

impl Cond {
    /// Whether the condition holds, with `value_of(component, key)` giving
    /// a setting's value in effect (the default when the file has none).
    pub fn holds(&self, own: &str, value_of: &dyn Fn(&str, &str) -> Option<toml::Value>) -> bool {
        let component = self.component.as_deref().unwrap_or(own);
        let ok = match value_of(component, &self.key) {
            Some(toml::Value::Array(items)) => items.iter().any(|i| self.values.contains(i)),
            Some(v) => self.values.contains(&v),
            None => false,
        };
        ok && self.and.as_ref().is_none_or(|c| c.holds(own, value_of))
    }
}

/// Whether a setting is shown: no conditions, or one of them holds.
pub fn visible(
    conds: &[Cond],
    own: &str,
    value_of: &dyn Fn(&str, &str) -> Option<toml::Value>,
) -> bool {
    conds.is_empty() || conds.iter().any(|c| c.holds(own, value_of))
}

#[derive(Deserialize)]
#[serde(untagged)]
enum RawWhen {
    One(Cond),
    Any(Vec<Cond>),
}

fn conditions<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<Cond>, D::Error> {
    Ok(match RawWhen::deserialize(d)? {
        RawWhen::One(c) => vec![c],
        RawWhen::Any(v) => v,
    })
}

/// Check the `visible_when` conditions of every schema against the others:
/// each names a setting that exists, and values that setting can take.
pub fn check_conditions(schemas: &[Schema]) -> Vec<String> {
    let mut out = Vec::new();
    for s in schemas {
        for st in &s.settings {
            let mut todo: Vec<&Cond> = st.visible_when.iter().collect();
            while let Some(c) = todo.pop() {
                if let Some(a) = &c.and {
                    todo.push(a);
                }
                let comp = c.component.as_deref().unwrap_or(&s.component);
                let at = |m: &str| {
                    format!(
                        "{}: setting {}: visible_when {comp}.{}: {m}",
                        s.component, st.key, c.key
                    )
                };
                if c.values.is_empty() {
                    out.push(at("`in` is empty"));
                    continue;
                }
                let Some(target) = schemas
                    .iter()
                    .filter(|x| x.component == comp)
                    .flat_map(|x| x.settings.iter())
                    .find(|t| t.key == c.key)
                else {
                    out.push(at("no such setting"));
                    continue;
                };
                if target.choices.is_empty() {
                    if !matches!(target.kind, Kind::Bool) {
                        out.push(at("names a setting without choices"));
                    }
                    continue;
                }
                for v in &c.values {
                    if !target.choices.iter().any(|ch| &ch.value == v) {
                        out.push(at(&format!("{} is not one of its choices", plain(v))));
                    }
                }
            }
        }
    }
    out
}

/// The list editors a setting may name (`editor`).
pub const SETTING_EDITORS: &[&str] = &["workspaces-icons", "workspaces-words"];

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Apply {
    /// A command run after the file is written (argument list, no shell).
    #[serde(default)]
    pub run: Vec<String>,
    /// What the status line says once it is applied.
    pub says: String,
    /// True when the change is visible at once; false means it waits for a
    /// restart, the next lock, the next login...
    #[serde(default)]
    pub live: bool,
    /// `run` belongs to a program that may not be installed (an extra):
    /// then it is skipped quietly instead of reported as not applied.
    #[serde(default)]
    pub optional: bool,
}

impl Apply {
    /// The command to run after a write: `run`, or none when it is
    /// optional and its program is not installed.
    pub fn command(&self) -> Vec<String> {
        match self.run.first() {
            Some(p) if self.optional && crate::paths::which(p).is_none() => Vec::new(),
            _ => self.run.clone(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schema {
    pub format: i64,
    /// A short id: `niruwm`.
    pub component: String,
    /// The name shown: `NIRUWM`.
    pub name: String,
    /// The configuration file, relative to `$XDG_CONFIG_HOME`.
    pub file: String,
    /// Written first when the file does not exist yet.
    #[serde(default)]
    pub new_file: String,
    /// The program that reads the file (for its version).
    #[serde(default)]
    pub binary: String,
    /// Commands that check a candidate file. They run with
    /// `XDG_CONFIG_HOME` pointing at a temporary tree that holds the
    /// candidate; exit status 0 means the component accepts it.
    #[serde(default)]
    pub check: Vec<Vec<String>>,
    /// Paths (relative to `$XDG_CONFIG_HOME`) linked into that tree, for
    /// checkers that read more than the one file.
    #[serde(default)]
    pub check_links: Vec<String>,
    /// The default apply mode.
    pub apply: String,
    #[serde(default)]
    pub modes: BTreeMap<String, Apply>,
    #[serde(default, rename = "setting")]
    pub settings: Vec<Setting>,
    /// Lists of tables (`[[scratchpad.slot]]`, `[[rules]]`, `[[keys]]`).
    #[serde(default, rename = "table")]
    pub tables: Vec<Table>,
}

/// A list of tables in the file (`[[autostart.apps]]`): every item has the
/// same fields. The window edits one item at a time in a form; the whole
/// list is checked, by the schema and by the component, before it is
/// written, and items nobody touched keep their comments and place.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// The dotted key of the array of tables: `scratchpad.slot`.
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub help: String,
    /// A settings section, or `Key bindings` (the bindings view edits it).
    pub section: String,
    #[serde(default)]
    pub group: String,
    /// What one item is called: `slot`, `program`, `rule`, `binding`.
    #[serde(default = "default_noun")]
    pub item: String,
    /// The order of the items matters (shown, and Shift+Up/Down moves one).
    #[serde(default)]
    pub ordered: bool,
    #[serde(default)]
    pub max_items: Option<usize>,
    /// The field that names an item; no two items may share its value.
    #[serde(default)]
    pub id_field: Option<String>,
    /// Fixed slots: `[1, 9]` shows every value of the id field from 1 to 9,
    /// configured or not.
    #[serde(default)]
    pub slots: Option<[i64; 2]>,
    /// A dedicated editor with more than the fields: `scratchpad` (a
    /// program picker that fills in the window class), `autostart` and
    /// `rules` (a program picker), `keys` (the key bindings view).
    #[serde(default)]
    pub editor: Option<String>,
    #[serde(default)]
    pub apply: Option<String>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(rename = "field")]
    pub fields: Vec<Field>,
}

fn default_noun() -> String {
    "item".into()
}

/// One field of the items of a [`Table`].
#[derive(Clone, Debug)]
pub struct Field {
    /// The field as a setting (in the numbers a person reads, see `offset`).
    pub setting: Setting,
    /// Every item must have it.
    pub required: bool,
    /// Added to the stored number when it is shown or typed: NIRUWM's rule
    /// workspaces count from 0 in the file, from 1 on the screen.
    pub offset: i64,
    /// Filled in by the program picker: `command` or `class`.
    pub program: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawField {
    key: String,
    #[serde(rename = "type")]
    kind: Kind,
    label: String,
    #[serde(default)]
    help: String,
    #[serde(default)]
    default: Option<toml::Value>,
    #[serde(default)]
    required: bool,
    #[serde(default)]
    min: Option<f64>,
    #[serde(default)]
    max: Option<f64>,
    #[serde(default)]
    step: Option<f64>,
    #[serde(default)]
    unit: String,
    #[serde(default, deserialize_with = "choices")]
    choices: Vec<Choice>,
    #[serde(default)]
    item: Option<Kind>,
    #[serde(default)]
    unique: bool,
    #[serde(default)]
    min_items: Option<usize>,
    #[serde(default)]
    max_items: Option<usize>,
    #[serde(default)]
    split: Split,
    #[serde(default)]
    pattern: Option<String>,
    #[serde(default)]
    offset: i64,
    #[serde(default)]
    program: Option<String>,
    #[serde(default)]
    read_only: bool,
}

impl<'de> Deserialize<'de> for Field {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Field, D::Error> {
        let r = RawField::deserialize(d)?;
        let shift = |v: Option<f64>| v.map(|x| x + r.offset as f64);
        let default = match (&r.default, r.offset) {
            (Some(toml::Value::Integer(i)), o) if o != 0 => Some(toml::Value::Integer(i + o)),
            (d, _) => d.clone(),
        };
        Ok(Field {
            setting: Setting {
                key: r.key,
                aliases: Vec::new(),
                kind: r.kind,
                label: r.label,
                help: r.help,
                section: String::new(),
                group: String::new(),
                optional: default.is_none(),
                default,
                min: shift(r.min),
                max: shift(r.max),
                step: r.step,
                unit: r.unit,
                choices: r.choices,
                choices_from: None,
                item: r.item,
                unique: r.unique,
                ordered: false,
                min_items: r.min_items,
                max_items: r.max_items,
                split: r.split,
                pattern: r.pattern,
                apply: None,
                since: None,
                also_set: BTreeMap::new(),
                read_only: r.read_only,
                no_reset: false,
                preview: Vec::new(),
                editor: None,
                preview_label: None,
                preview_since: None,
                visible_when: Vec::new(),
            },
            required: r.required,
            offset: r.offset,
            program: r.program,
        })
    }
}

impl Field {
    /// A stored value as it is shown (rule workspace 0 is workspace 1).
    pub fn shown(&self, v: &toml::Value) -> toml::Value {
        match v {
            toml::Value::Integer(i) if self.offset != 0 => toml::Value::Integer(i + self.offset),
            v => v.clone(),
        }
    }

    /// A shown value as it is stored.
    pub fn stored(&self, v: &toml::Value) -> toml::Value {
        match v {
            toml::Value::Integer(i) if self.offset != 0 => toml::Value::Integer(i - self.offset),
            v => v.clone(),
        }
    }
}

impl Table {
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.setting.key == key)
    }

    /// The id field's value of an item, as text.
    pub fn id_of(&self, item: &toml::Table) -> Option<String> {
        let k = self.id_field.as_deref()?;
        item.get(k).map(plain)
    }
}

impl Setting {
    /// The item kind of a list (string when not given).
    pub fn item_kind(&self) -> Kind {
        self.item.unwrap_or(Kind::String)
    }

    /// The fixed choices as plain strings (for messages).
    pub fn choice_names(&self) -> String {
        self.choices
            .iter()
            .map(|c| plain(&c.value))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Why `v` cannot be written while version `installed` of the
    /// component runs: a choice newer than it (it would refuse the file).
    pub fn too_new(&self, v: &toml::Value, installed: Option<&str>) -> Option<String> {
        let c = self.choices.iter().find(|c| &c.value == v)?;
        let since = c.since.as_deref()?;
        let have = installed?;
        crate::sources::older(have, since).then(|| {
            format!(
                "{} needs version {since} or newer ({have} is installed, and would refuse the file)",
                c.label
            )
        })
    }

    /// The leaf names this setting may be written as in the file: the key,
    /// then its aliases (same table).
    pub fn names(&self) -> Vec<String> {
        let mut out = vec![self.key.clone()];
        let (table, _) = split_key(&self.key);
        for a in &self.aliases {
            out.push(if table.is_empty() {
                a.clone()
            } else {
                format!("{table}.{a}")
            });
        }
        out
    }
}

/// `bar.position` -> ("bar", "position").
pub fn split_key(key: &str) -> (&str, &str) {
    match key.rfind('.') {
        Some(i) => (&key[..i], &key[i + 1..]),
        None => ("", key),
    }
}

/// Where replacement schema files are looked for.
pub fn override_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("NIRUSETTINGS_SCHEMA_DIR") {
        return PathBuf::from(d);
    }
    crate::paths::data_home().join("nirusettings/schema")
}

/// Parse one schema file and check that it is consistent in itself.
pub fn parse(name: &str, text: &str) -> Result<Schema, String> {
    let s: Schema = toml::from_str(text).map_err(|e| format!("{name}: {e}"))?;
    check_schema(&s).map_err(|e| format!("{name}: {e}"))?;
    Ok(s)
}

fn check_schema(s: &Schema) -> Result<(), String> {
    if s.format != FORMAT {
        return Err(format!("format {} (this program reads {FORMAT})", s.format));
    }
    if !s.modes.contains_key(&s.apply) {
        return Err(format!(
            "apply mode {:?} is not defined in [modes]",
            s.apply
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for st in &s.settings {
        let at = |m: &str| format!("setting {}: {m}", st.key);
        if !seen.insert(st.key.clone()) {
            return Err(at("listed twice"));
        }
        if !SECTIONS[..SETTING_SECTIONS].contains(&st.section.as_str()) {
            return Err(at(&format!("unknown section {:?}", st.section)));
        }
        if let Some(m) = &st.apply {
            if !s.modes.contains_key(m) {
                return Err(at(&format!("apply mode {m:?} is not defined")));
            }
        }
        if st.default.is_none() && !st.optional {
            return Err(at("needs a default (or optional = true)"));
        }
        if st.kind == Kind::Enum && st.choices.is_empty() && st.choices_from.is_none() {
            return Err(at("an enum needs choices"));
        }
        if st.kind == Kind::List && st.item_kind() == Kind::Enum && st.choices.is_empty() {
            return Err(at("a list of enum items needs choices"));
        }
        if let Some(d) = &st.default {
            // The default must pass its own checks (dynamic choices aside).
            if st.choices_from.is_none() {
                crate::validate::value(st, d, &[]).map_err(|e| at(&format!("default: {e}")))?;
            }
        }
        if let Some(ed) = &st.editor {
            if !SETTING_EDITORS.contains(&ed.as_str()) || st.kind != Kind::List {
                return Err(at(&format!(
                    "unknown editor {ed:?} for a {}",
                    st.kind.name()
                )));
            }
        }
        if !st.choices.is_empty() && !matches!(st.kind, Kind::Enum | Kind::List) {
            return Err(at(&format!("choices on a {} setting", st.kind.name())));
        }
    }
    Ok(())
}

/// Every schema: the built-in ones, each replaced by a file of the same
/// name in the override directory when that file parses. Problems with an
/// override are returned as warnings and the built-in schema is kept.
pub fn load_all() -> (Vec<Schema>, Vec<String>) {
    load_with(Some(&override_dir()))
}

/// The built-in schemas only, whatever the override directory holds (the
/// tests use this, so a user's replacement schemas never change them).
pub fn builtin() -> (Vec<Schema>, Vec<String>) {
    load_with(None)
}

/// The built-in schemas, each replaced by a parsing file of the same name
/// in `dir` when one is given.
pub fn load_with(dir: Option<&Path>) -> (Vec<Schema>, Vec<String>) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    for (name, text) in BUILTIN {
        let over = dir.and_then(|d| std::fs::read_to_string(d.join(name)).ok());
        if let Some(t) = over {
            match parse(name, &t) {
                Ok(s) => {
                    out.push(s);
                    continue;
                }
                Err(e) => warnings.push(format!("{} (built-in schema used)", e)),
            }
        }
        match parse(name, text) {
            Ok(s) => out.push(s),
            Err(e) => warnings.push(e),
        }
    }
    warnings.extend(check_conditions(&out));
    (out, warnings)
}

/// A setting that is a command, not a key in a file: `status` tells whether
/// it is on (its first line contains one of `on_when`), `on` and `off`
/// switch it. The commands are argument lists, never run by a shell. The
/// window runs `on` and `off` in a terminal, since they may ask for a
/// password; `nirusettings --set ID on|off` runs them in the one it was
/// started from.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    /// `component:name`, as setting ids are (`nirux:autoupdate`).
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub help: String,
    pub section: String,
    #[serde(default)]
    pub group: String,
    pub status: Vec<String>,
    pub on_when: Vec<String>,
    pub on: Vec<String>,
    pub off: Vec<String>,
}

impl Switch {
    /// Whether the first line of `status` output says it is on.
    pub fn is_on(&self, output: &str) -> bool {
        let first = output.lines().next().unwrap_or("").to_lowercase();
        self.on_when
            .iter()
            .any(|w| first.contains(&w.to_lowercase()))
    }

    /// The command that switches it on (`true`) or off.
    pub fn command(&self, on: bool) -> &[String] {
        if on {
            &self.on
        } else {
            &self.off
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SwitchFile {
    format: i64,
    #[serde(rename = "switch", default)]
    switches: Vec<Switch>,
}

/// Parse a switches file and check it in itself.
pub fn parse_switches(text: &str) -> Result<Vec<Switch>, String> {
    let f: SwitchFile = toml::from_str(text).map_err(|e| format!("switches.toml: {e}"))?;
    if f.format != FORMAT {
        return Err(format!("switches.toml: format {}", f.format));
    }
    let mut seen = std::collections::HashSet::new();
    for s in &f.switches {
        let at = |m: &str| format!("switches.toml: switch {}: {m}", s.id);
        if !seen.insert(s.id.clone()) || !s.id.contains(':') {
            return Err(at("needs a unique component:name id"));
        }
        if !SECTIONS[..SETTING_SECTIONS].contains(&s.section.as_str()) {
            return Err(at(&format!("unknown section {:?}", s.section)));
        }
        if s.status.is_empty() || s.on.is_empty() || s.off.is_empty() || s.on_when.is_empty() {
            return Err(at("needs status, on_when, on and off"));
        }
    }
    Ok(f.switches)
}

/// The switches: `switches.toml` in the override folder when it parses,
/// else the built-in one.
pub fn switches() -> Vec<Switch> {
    switches_with(Some(&override_dir()))
}

pub fn switches_with(dir: Option<&Path>) -> Vec<Switch> {
    dir.and_then(|d| std::fs::read_to_string(d.join("switches.toml")).ok())
        .and_then(|t| parse_switches(&t).ok())
        .or_else(|| parse_switches(SWITCHES).ok())
        .unwrap_or_default()
}

#[derive(Clone, Debug, Deserialize)]
pub struct Extra {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Deserialize)]
struct ExtrasFile {
    #[serde(rename = "extra")]
    extras: Vec<Extra>,
}

/// The extras catalogue: `extras.toml` in the override folder, else the
/// built-in one.
pub fn extras() -> Vec<Extra> {
    extras_with(Some(&override_dir()))
}

/// The extras catalogue from `dir/extras.toml` when given and readable,
/// else the built-in one.
pub fn extras_with(dir: Option<&Path>) -> Vec<Extra> {
    let parse = |t: &str| toml::from_str::<ExtrasFile>(t).ok().map(|f| f.extras);
    dir.and_then(|d| std::fs::read_to_string(d.join("extras.toml")).ok())
        .and_then(|t| parse(&t))
        .or_else(|| parse(EXTRAS))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_schema_parses() {
        for (name, text) in BUILTIN {
            let s = parse(name, text).unwrap_or_else(|e| panic!("{e}"));
            assert!(!s.settings.is_empty(), "{name} has no settings");
        }
        assert!(extras_with(None).len() >= 10);
        let sw = parse_switches(SWITCHES).unwrap_or_else(|e| panic!("{e}"));
        assert!(sw.iter().any(|s| s.id == "nirux:autoupdate"));
    }

    #[test]
    fn the_builtin_conditions_name_real_settings_and_values() {
        let (schemas, warnings) = builtin();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(check_conditions(&schemas).is_empty());
        let lock = schemas.iter().find(|s| s.component == "nirulock").unwrap();
        let ready = lock.settings.iter().find(|s| s.key == "ready.crt").unwrap();
        assert_eq!(ready.visible_when.len(), 1);
        let layout = lock.settings.iter().find(|s| s.key == "layout").unwrap();
        assert!(layout.preview.iter().any(|a| a == "{file}"));
        assert_eq!(layout.preview_since.as_deref(), Some("0.49"));
    }

    const WHEN: &str = r#"
format = 1
component = "demo"
name = "DEMO"
file = "demo.toml"
apply = "next"
[modes.next]
says = "later"

[[setting]]
key = "scene"
type = "enum"
choices = ["a", "b", "shuffle"]
default = "a"
section = "Screensaver"
label = "Scene"

[[setting]]
key = "shuffle"
type = "list"
item = "enum"
choices = ["a", "b"]
default = ["a"]
section = "Screensaver"
label = "Shuffle"
visible_when = { key = "scene", in = ["shuffle"] }

[[setting]]
key = "b.style"
type = "bool"
default = true
section = "Screensaver"
label = "Style of b"
visible_when = [
  { key = "scene", in = ["b"] },
  { key = "shuffle", in = ["b"], and = { key = "scene", in = ["shuffle"] } },
]

[[setting]]
key = "plain"
type = "bool"
default = true
section = "Screensaver"
label = "Always"
"#;

    fn shown(s: &Schema, key: &str, values: &[(&str, toml::Value)]) -> bool {
        let st = s.settings.iter().find(|x| x.key == key).unwrap();
        let value_of = |c: &str, k: &str| {
            assert_eq!(c, "demo");
            values
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| v.clone())
                .or_else(|| s.settings.iter().find(|x| x.key == k)?.default.clone())
        };
        visible(&st.visible_when, "demo", &value_of)
    }

    #[test]
    fn visible_when_one_condition_a_list_and_and() {
        let s = parse("demo.toml", WHEN).unwrap();
        assert!(check_conditions(std::slice::from_ref(&s)).is_empty());
        let str_ = |x: &str| toml::Value::String(x.into());
        let list = |x: &[&str]| toml::Value::Array(x.iter().map(|v| str_(v)).collect());
        // No conditions: always shown.
        assert!(shown(&s, "plain", &[]));
        // The default scene a: neither the shuffle list nor b's style.
        assert!(!shown(&s, "shuffle", &[]));
        assert!(!shown(&s, "b.style", &[]));
        assert!(shown(&s, "b.style", &[("scene", str_("b"))]));
        // Shuffle: the list, and b's style only while b is in it.
        let sh = ("scene", str_("shuffle"));
        assert!(shown(&s, "shuffle", std::slice::from_ref(&sh)));
        assert!(!shown(
            &s,
            "b.style",
            &[sh.clone(), ("shuffle", list(&["a"]))]
        ));
        assert!(shown(&s, "b.style", &[sh, ("shuffle", list(&["a", "b"]))]));
        // b in the list without shuffle chosen: hidden (the `and`).
        assert!(!shown(&s, "b.style", &[("shuffle", list(&["b"]))]));
    }

    #[test]
    fn visible_when_is_checked() {
        let bad_key = WHEN.replace(
            r#"visible_when = { key = "scene", in = ["shuffle"] }"#,
            r#"visible_when = { key = "nope", in = ["x"] }"#,
        );
        let s = parse("demo.toml", &bad_key).unwrap();
        let w = check_conditions(std::slice::from_ref(&s));
        assert!(w.iter().any(|w| w.contains("no such setting")), "{w:?}");
        let bad_value = WHEN.replace(
            r#"in = ["shuffle"] }
"#,
            r#"in = ["zzz"] }
"#,
        );
        let s = parse("demo.toml", &bad_value).unwrap();
        let w = check_conditions(std::slice::from_ref(&s));
        assert!(
            w.iter()
                .any(|w| w.contains("zzz is not one of its choices")),
            "{w:?}"
        );
        // Unknown keys in a condition are refused by the parser.
        let unknown = WHEN.replace(
            r#"{ key = "scene", in = ["b"] }"#,
            r#"{ key = "scene", in = ["b"], or = 1 }"#,
        );
        assert!(parse("demo.toml", &unknown).is_err());
        // A schema without visible_when parses as before.
        let old = WHEN
            .lines()
            .filter(|l| !l.contains("visible_when") && !l.starts_with("  {") && *l != "]")
            .collect::<Vec<_>>()
            .join("\n");
        let s = parse("demo.toml", &old).unwrap();
        assert!(s.settings.iter().all(|x| x.visible_when.is_empty()));
    }

    #[test]
    fn a_switch_reads_its_status_line() {
        let sw = parse_switches(SWITCHES).unwrap();
        let get = |id: &str| sw.iter().find(|s| s.id == id).unwrap();
        // The first lines `nirux ... status` prints (NIRUX 0.13).
        let cases = [
            ("nirux:autoupdate", "Nightly update: yes (settings: /etc/nirux/autoupdate.conf)\nUser: niru", true),
            ("nirux:autoupdate", "Nightly update: no (settings: /etc/nirux/autoupdate.conf)", false),
            ("nirux:checkup", "Checkup: yes (settings: /etc/nirux/checkup.conf)", true),
            ("nirux:checkup", "Checkup: no (settings: /etc/nirux/checkup.conf)", false),
            ("nirux:backup", "backup: on for othala, weekly, keeping 2, settings", true),
            ("nirux:backup", "backup: off for othala (nirux backup setup switches it on)", false),
            ("nirux:hibernate", "nirusleep: off (sleep is plain suspend)", false),
            ("nirux:hibernate", "nirusleep 0.3.0: on\n  swap file  /swapfile", true),
            ("nirux:boot", "NIRUX boot look: yes", true),
            ("nirux:boot", "NIRUX boot look: off (nirux boot on turns it on)", false),
            ("nirux:widevine", "widevine: 4.10.3050.0 on, Netflix and other protected video play in Helium", true),
            ("nirux:widevine", "widevine: off (nirux widevine on turns it on)", false),
            ("nirux:widevine", "widevine: not installed, so Netflix and other protected video do not play in Helium", false),
            ("nirux:browser-m365", "microsoft 365 sign-in: on\npolicy: x", true),
            ("nirux:browser-m365", "microsoft 365 sign-in: off", false),
            // Only the first line counts.
            ("nirux:checkup", "Checkup: no\nyes", false),
        ];
        for (id, out, on) in cases {
            assert_eq!(get(id).is_on(out), on, "{id}: {out}");
        }
        assert_eq!(
            get("nirux:autoupdate").command(true),
            ["nirux", "autoupdate", "enable"]
        );
        assert!(parse_switches("format = 1\n[[switch]]\nid = \"x\"\nlabel = \"X\"\nsection = \"System\"\nstatus = [\"a\"]\non_when = [\"on\"]\non = [\"a\"]\noff = [\"b\"]\n").is_err());
    }

    #[test]
    fn split_and_aliases() {
        assert_eq!(split_key("bar.position"), ("bar", "position"));
        assert_eq!(split_key("gap"), ("", "gap"));
        let (all, w) = builtin();
        assert!(w.is_empty(), "{w:?}");
        let title = all
            .iter()
            .flat_map(|s| &s.settings)
            .find(|s| s.key == "bar.show_title")
            .unwrap();
        assert_eq!(title.names(), vec!["bar.show_title", "bar.title"]);
        assert_eq!(fmt_float(0.55), "0.55");
        assert_eq!(fmt_float(15.0), "15.0");
    }

    #[test]
    fn overrides_replace_a_schema_and_bad_ones_warn() {
        let dir = std::env::temp_dir().join(format!("nirusettings-ovr-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (name, text) = BUILTIN[0];
        let base = parse(name, text).unwrap();
        let changed = text.replacen("\nlabel = \"", "\nlabel = \"OVR ", 1);
        std::fs::write(dir.join(name), &changed).unwrap();
        let (all, w) = load_with(Some(&dir));
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(all.len(), BUILTIN.len());
        let first = &all[0];
        assert_eq!(first.component, base.component);
        assert_ne!(changed, text);
        assert!(first.settings.iter().any(|s| s.label.starts_with("OVR ")));
        std::fs::write(dir.join(name), "format = 999\n").unwrap();
        let (all, w) = load_with(Some(&dir));
        assert_eq!(all.len(), BUILTIN.len());
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].contains("built-in schema used"), "{w:?}");
        std::fs::write(
            dir.join("extras.toml"),
            "[[extra]]\nname = \"x\"\ndescription = \"y\"\n",
        )
        .unwrap();
        assert_eq!(extras_with(Some(&dir)).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
