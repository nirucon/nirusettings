//! Key bindings: NIRUWM's `[[keys]]` entries, how they combine with its
//! built-in table, and what changing one means.
//!
//! NIRUWM starts from its built-in bindings; every `[[keys]]` entry replaces
//! the built-in binding on the same keys (or adds one), and `action =
//! "unbind"` releases a key. So moving a built-in action to another key is
//! two entries: the action on the new key, `unbind` on the old one. The
//! rules here mirror niruwm `Config::effective_keys`, `bindings::parse_keys`
//! and `bindings::shadowed`; `niruwm --check-config` has the last word on
//! every write.
//!
//! Binding modes (NIRUWM 0.41): an entry with `mode = "NAME"` is a key of
//! that mode only, entered with the action `mode NAME` and left with
//! `mode default`. A key belongs to one mode, so `h` in the resize mode and
//! `h` in the normal keys are two bindings. Escape and Return leave any
//! mode that does not bind them itself. A key in a mode is one key, never
//! a chord. Mode names are lower-case letters, digits, `-` and `_`, at most
//! 32 characters; `default` is the normal keys.
use std::collections::HashMap;

/// One binding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub keys: String,
    pub action: String,
    pub description: Option<String>,
    /// The binding mode it belongs to; None: the normal keys.
    pub mode: Option<String>,
}

/// A mode as NIRUWM reads it: no field, an empty one and `default` are the
/// normal keys.
pub fn mode_of(m: Option<&str>) -> Option<String> {
    match m.map(str::trim) {
        None | Some("") | Some("default") => None,
        Some(m) => Some(m.to_string()),
    }
}

/// The mode of a `[[keys]]` entry, empty for the normal keys.
pub fn table_mode(t: &toml::Table) -> String {
    mode_of(t.get("mode").and_then(|m| m.as_str())).unwrap_or_default()
}

fn table_keys(t: &toml::Table) -> String {
    t.get("keys")
        .and_then(|k| k.as_str())
        .unwrap_or("")
        .to_string()
}

fn table_action(t: &toml::Table) -> String {
    t.get("action")
        .and_then(|k| k.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

impl Binding {
    pub fn new(keys: &str, action: &str, mode: Option<&str>) -> Binding {
        Binding {
            keys: keys.to_string(),
            action: action.to_string(),
            description: None,
            mode: mode_of(mode),
        }
    }

    pub fn from_table(t: &toml::Table) -> Option<Binding> {
        Some(Binding {
            keys: t.get("keys")?.as_str()?.to_string(),
            action: t.get("action")?.as_str()?.to_string(),
            description: t
                .get("description")
                .and_then(|d| d.as_str())
                .map(str::to_string),
            mode: mode_of(t.get("mode").and_then(|m| m.as_str())),
        })
    }

    pub fn to_table(&self) -> toml::Table {
        let mut t = toml::Table::new();
        t.insert("keys".into(), toml::Value::String(self.keys.clone()));
        t.insert("action".into(), toml::Value::String(self.action.clone()));
        if let Some(d) = self.description.as_ref().filter(|d| !d.trim().is_empty()) {
            t.insert("description".into(), toml::Value::String(d.clone()));
        }
        if let Some(m) = &self.mode {
            t.insert("mode".into(), toml::Value::String(m.clone()));
        }
        t
    }

    pub fn unbinds(&self) -> bool {
        self.action.trim() == "unbind"
    }

    /// The mode name, empty for the normal keys.
    pub fn mode_name(&self) -> &str {
        self.mode.as_deref().unwrap_or("")
    }

    /// The same key in the same mode.
    pub fn same_slot(&self, keys: &str, mode: &str) -> bool {
        self.mode_name() == mode && same_keys(&self.keys, keys)
    }

    /// The mode this binding enters (`mode resize`), not `default`.
    pub fn enters(&self) -> Option<&str> {
        let rest = self.action.trim().strip_prefix("mode")?;
        if !rest.starts_with(char::is_whitespace) {
            return None;
        }
        Some(rest.trim()).filter(|m| *m != "default")
    }

    /// The binding leaves its mode (`mode default`).
    pub fn leaves(&self) -> bool {
        self.mode.is_some() && self.action.split_whitespace().eq(["mode", "default"])
    }
}

/// A binding mode name NIRUWM accepts (niruwm `bindings::valid_mode_name`):
/// lower-case letters, digits, `-` and `_`, 1 to 32 characters.
pub fn valid_mode_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// The `mode` field of a binding: empty or `default` (the normal keys), or
/// a mode name.
pub fn check_mode(m: &str) -> Result<(), String> {
    let m = m.trim();
    if m.is_empty() || m == "default" || valid_mode_name(m) {
        Ok(())
    } else {
        Err("a mode name is lower-case letters, digits, - and _ (at most 32)".into())
    }
}

/// The keys of NIRUWM's built-in modes: (mode, keys, action), from niruwm
/// `Action::defaults` (the resize mode, NIRUWM 0.41). `niruwm --dump-config`
/// leaves the mode out, so these tell a mode key from a normal one;
/// tests/schemas.rs checks them against NIRUWM's source.
pub const BUILTIN_MODE_KEYS: &[(&str, &str, &str)] = &[
    ("resize", "Left", "resize left"),
    ("resize", "h", "resize left"),
    ("resize", "Down", "resize down"),
    ("resize", "j", "resize down"),
    ("resize", "Up", "resize up"),
    ("resize", "k", "resize up"),
    ("resize", "Right", "resize right"),
    ("resize", "l", "resize right"),
    ("resize", "Escape", "mode default"),
    ("resize", "Return", "mode default"),
];

/// Give the built-in bindings NIRUWM printed without their mode the mode
/// they are in (a binding that already names one keeps it).
pub fn assign_builtin_modes(list: &mut [Binding]) {
    for b in list.iter_mut().filter(|b| b.mode.is_none()) {
        if let Some((m, _, _)) = BUILTIN_MODE_KEYS
            .iter()
            .find(|(_, k, a)| *k == b.keys && *a == b.action.trim())
        {
            b.mode = Some(m.to_string());
        }
    }
}

const SUPER: u32 = 1 << 6;
const SHIFT: u32 = 1;
const CTRL: u32 = 1 << 2;
const ALT: u32 = 1 << 3;

/// `super+shift+2` -> (modifier mask, X keysym name), as NIRUWM reads it.
pub fn parse_keys(spec: &str) -> Result<(u32, String), String> {
    let spec = spec.trim();
    let (mods, key) = match spec.rfind('+') {
        // `super++` is not a key NIRUWM knows; `plus` is not either.
        Some(i) => (&spec[..i], &spec[i + 1..]),
        None => ("", spec),
    };
    let mut mask = 0;
    for part in mods.split('+') {
        let t = part.trim();
        if t.is_empty() {
            continue;
        }
        mask |= match t.to_ascii_lowercase().as_str() {
            "super" | "mod4" => SUPER,
            "shift" => SHIFT,
            "ctrl" | "control" => CTRL,
            "alt" | "mod1" => ALT,
            "mod3" => 1 << 5,
            other => return Err(format!("unknown modifier {other}")),
        };
    }
    Ok((mask, expand_key(key)?))
}

fn expand_key(key: &str) -> Result<String, String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("no key after the modifiers".into());
    }
    let named = match k.to_ascii_lowercase().as_str() {
        "enter" | "return" => "Return",
        "space" => "space",
        "tab" => "Tab",
        "escape" | "esc" => "Escape",
        "backtick" | "grave" => "grave",
        "print" | "printscreen" => "Print",
        "left" => "Left",
        "right" => "Right",
        "up" => "Up",
        "down" => "Down",
        "comma" => "comma",
        "period" => "period",
        "slash" => "slash",
        "minus" => "minus",
        "equal" => "equal",
        _ => {
            if k.chars().count() == 1 {
                return Ok(k.to_string());
            }
            if k.starts_with('F') && k[1..].chars().all(|c| c.is_ascii_digit()) {
                return Ok(k.to_string());
            }
            if k.starts_with("XF86") {
                return Ok(k.to_string());
            }
            return Err(format!("unknown key {k}"));
        }
    };
    Ok(named.to_string())
}

/// Two key specs name the same combination (`Super+T` and `super+t`).
pub fn same_keys(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
        || matches!((parse_keys(a), parse_keys(b)), (Ok(x), Ok(y)) if x == y)
}

/// A key spec as NIRUWM writes it: `super+shift+t`.
pub fn normal(spec: &str) -> String {
    let Ok((mask, key)) = parse_keys(spec) else {
        return spec.trim().to_string();
    };
    let mut parts: Vec<String> = Vec::new();
    for (bit, name) in [
        (SUPER, "super"),
        (CTRL, "ctrl"),
        (ALT, "alt"),
        (SHIFT, "shift"),
    ] {
        if mask & bit != 0 {
            parts.push(name.into());
        }
    }
    if mask & (1 << 5) != 0 {
        parts.push("mod3".into());
    }
    parts.push(key);
    parts.join("+")
}

/// `super+shift+Return` -> `Super+Shift+Return`.
pub fn label(spec: &str) -> String {
    crate::sources::key_label(spec)
}

/// The X keysym of a key name, as NIRUWM resolves it.
pub fn keysym_named(name: &str) -> Option<u32> {
    let v = match name {
        "Return" => 0xff0d,
        "Tab" => 0xff09,
        "Escape" => 0xff1b,
        "space" => 0x20,
        "grave" => 0x60,
        "minus" => 0x2d,
        "equal" => 0x3d,
        "comma" => 0x2c,
        "period" => 0x2e,
        "slash" => 0x2f,
        "semicolon" => 0x3b,
        "apostrophe" => 0x27,
        "bracketleft" => 0x5b,
        "bracketright" => 0x5d,
        "backslash" => 0x5c,
        "Left" => 0xff51,
        "Up" => 0xff52,
        "Right" => 0xff53,
        "Down" => 0xff54,
        "Print" => 0xff61,
        "BackSpace" => 0xff08,
        "Delete" => 0xffff,
        "XF86AudioMute" => 0x1008ff12,
        "XF86AudioLowerVolume" => 0x1008ff11,
        "XF86AudioRaiseVolume" => 0x1008ff13,
        "XF86AudioPlay" => 0x1008ff14,
        "XF86AudioStop" => 0x1008ff15,
        "XF86AudioPrev" => 0x1008ff16,
        "XF86AudioNext" => 0x1008ff17,
        "XF86AudioPause" => 0x1008ff31,
        "XF86AudioMicMute" => 0x1008ffb2,
        "XF86MonBrightnessUp" => 0x1008ff02,
        "XF86MonBrightnessDown" => 0x1008ff03,
        "XF86Display" => 0x1008ff59,
        _ => {
            if name.chars().count() == 1 {
                u32::from(name.chars().next()?)
            } else {
                let n: u32 = name.strip_prefix('F')?.parse().ok()?;
                if !(1..=35).contains(&n) {
                    return None;
                }
                0xffbe + (n - 1)
            }
        }
    };
    Some(v)
}

/// The key name for a keysym the window was given (the reverse of
/// [`keysym_named`], for a key combination pressed in the editor).
pub fn keysym_name(sym: u32) -> Option<String> {
    let named = [
        (0xff0d, "Return"),
        (0xff09, "Tab"),
        (0xff1b, "Escape"),
        (0x20, "space"),
        (0x60, "grave"),
        (0x2d, "minus"),
        (0x3d, "equal"),
        (0x2c, "comma"),
        (0x2e, "period"),
        (0x2f, "slash"),
        (0x3b, "semicolon"),
        (0x27, "apostrophe"),
        (0x5b, "bracketleft"),
        (0x5d, "bracketright"),
        (0x5c, "backslash"),
        (0xff51, "Left"),
        (0xff52, "Up"),
        (0xff53, "Right"),
        (0xff54, "Down"),
        (0xff61, "Print"),
        (0xff08, "BackSpace"),
        (0xffff, "Delete"),
    ];
    if let Some((_, n)) = named.iter().find(|(s, _)| *s == sym) {
        return Some(n.to_string());
    }
    if (0xffbe..0xffbe + 35).contains(&sym) {
        return Some(format!("F{}", sym - 0xffbe + 1));
    }
    let c = char::from_u32(sym).filter(|c| c.is_ascii_graphic())?;
    Some(c.to_ascii_lowercase().to_string())
}

/// NIRUWM's table: the built-in bindings, each user entry replacing the
/// built-in one on the same keys in the same mode. `unbind` entries stay in
/// the list (the caller skips them); they release a key.
pub fn effective(defaults: &[Binding], user: &[Binding]) -> Vec<Binding> {
    let mut table: Vec<Binding> = defaults.to_vec();
    for u in user {
        table.retain(|b| !b.same_slot(&u.keys, u.mode_name()));
        table.push(u.clone());
    }
    table
}

/// The current keyboard layout: for each keysym, the key that types it
/// and at which shift level (0 without Shift or AltGr).
#[derive(Clone, Debug, Default)]
pub struct Layout {
    by_sym: HashMap<u32, (u8, usize)>,
}

impl Layout {
    /// From the X keyboard mapping: `per` keysyms per keycode, from
    /// `min_keycode`.
    pub fn new(min_keycode: u8, per: usize, syms: &[u32]) -> Layout {
        let mut by_sym: HashMap<u32, (u8, usize)> = HashMap::new();
        for (i, row) in syms.chunks(per.max(1)).enumerate() {
            let code = (min_keycode as usize + i).min(255) as u8;
            for (level, s) in row.iter().enumerate() {
                if *s == 0 {
                    continue;
                }
                match by_sym.get(s) {
                    Some(&(_, l)) if l <= level => {}
                    _ => {
                        by_sym.insert(*s, (code, level));
                    }
                }
            }
        }
        Layout { by_sym }
    }

    pub fn is_empty(&self) -> bool {
        self.by_sym.is_empty()
    }

    /// The physical key and level of a key spec, when the layout has it.
    pub fn key_of(&self, spec: &str) -> Option<(u8, u32, usize)> {
        let (mods, key) = parse_keys(spec).ok()?;
        let sym = keysym_named(&key)?;
        let (code, level) = self.by_sym.get(&sym).copied()?;
        Some((code, mods, level))
    }
}

/// Bindings that are the same physical key on this layout (`super+slash`
/// and `super+7` on a Swedish keyboard): NIRUWM grabs keys, so it keeps the
/// one whose keysym the key types unshifted (on a tie the earlier one).
/// Returns (dropped, kept) indexes into `table`.
pub fn shadowed(table: &[Binding], layout: &Layout) -> Vec<(usize, usize)> {
    // Only keys grabbed at the same time clash: the same mode.
    let mut keep: Vec<(usize, (u8, u32, usize))> = Vec::new();
    let mut dropped = Vec::new();
    for (i, b) in table.iter().enumerate() {
        if b.unbinds() {
            continue;
        }
        let Some(k) = layout.key_of(&b.keys) else {
            continue;
        };
        match keep
            .iter()
            .position(|(j, o)| o.0 == k.0 && o.1 == k.1 && table[*j].mode_name() == b.mode_name())
        {
            None => keep.push((i, k)),
            Some(pos) => {
                let (other, ok) = keep[pos];
                if k.2 < ok.2 {
                    dropped.push((other, i));
                    keep[pos] = (i, k);
                } else {
                    dropped.push((i, other));
                }
            }
        }
    }
    dropped
}

/// The `[[keys]]` entries after binding `new`, in place of the binding on
/// `old` (keys, mode) when one is edited. Another entry on the new keys in
/// the same mode is replaced; a built-in binding left on the old keys is
/// released.
pub fn set_binding(
    user: &[toml::Table],
    defaults: &[Binding],
    old: Option<(&str, &str)>,
    new: &Binding,
) -> Vec<toml::Table> {
    let slot = |t: &toml::Table, keys: &str, mode: &str| {
        table_mode(t) == mode && same_keys(&table_keys(t), keys)
    };
    let edited = old.and_then(|(k, m)| user.iter().position(|t| slot(t, k, m)));
    let mut out: Vec<toml::Table> = Vec::new();
    for (i, t) in user.iter().enumerate() {
        if Some(i) == edited {
            // Keep keys the schema does not know; replace the rest.
            let mut n = t.clone();
            n.remove("description");
            n.remove("mode");
            for (k, v) in new.to_table() {
                n.insert(k, v);
            }
            out.push(n);
        } else if !slot(t, &new.keys, new.mode_name()) {
            out.push(t.clone());
        }
    }
    if edited.is_none() {
        out.push(new.to_table());
    }
    if let Some((o, m)) = old {
        let moved = !(same_keys(o, &new.keys) && m == new.mode_name());
        let builtin = defaults.iter().any(|d| d.same_slot(o, m));
        let held = out.iter().any(|t| slot(t, o, m));
        if moved && builtin && !held {
            out.push(Binding::new(o, "unbind", Some(m)).to_table());
        }
    }
    out
}

/// The entries after removing the binding on `keys` in `mode`: a built-in
/// one is released with `unbind`, an own one is deleted.
pub fn remove_binding(
    user: &[toml::Table],
    defaults: &[Binding],
    keys: &str,
    mode: &str,
) -> Vec<toml::Table> {
    let builtin = defaults.iter().any(|d| d.same_slot(keys, mode));
    if !builtin {
        return user
            .iter()
            .filter(|t| !(table_mode(t) == mode && same_keys(&table_keys(t), keys)))
            .cloned()
            .collect();
    }
    let unbind = Binding::new(keys, "unbind", Some(mode));
    set_binding(user, defaults, Some((keys, mode)), &unbind)
}

/// The entries without any on `keys` in `mode`: the built-in binding (if
/// any) is back.
pub fn restore_default(user: &[toml::Table], keys: &str, mode: &str) -> Vec<toml::Table> {
    user.iter()
        .filter(|t| !(table_mode(t) == mode && same_keys(&table_keys(t), keys)))
        .cloned()
        .collect()
}

/// One binding mode as the Key bindings view shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mode {
    pub name: String,
    /// The normal keys that enter it (`mode NAME`).
    pub entry: Vec<String>,
    /// Its keys that leave it (`mode default`); Escape and Return leave it
    /// too unless it binds them to something else.
    pub exits: Vec<String>,
    /// Its other keys.
    pub keys: usize,
    /// One of NIRUWM's built-in modes.
    pub builtin: bool,
}

impl Mode {
    /// What leaves the mode, in words: `Escape, Return` or `q, Escape`.
    pub fn exit_words(&self, eff: &[Binding]) -> String {
        let mut out: Vec<String> = self.exits.iter().map(|k| label(k)).collect();
        for k in ["Escape", "Return"] {
            let bound = eff
                .iter()
                .any(|b| !b.unbinds() && b.same_slot(k, &self.name));
            if !bound && !out.iter().any(|o| o == k) {
                out.push(k.to_string());
            }
        }
        out.join(", ")
    }
}

/// The binding modes of a table in effect ([`effective`]), in order of
/// first appearance: every mode a binding belongs to or an action enters.
pub fn modes(eff: &[Binding], defaults: &[Binding]) -> Vec<Mode> {
    let mut out: Vec<Mode> = Vec::new();
    let get = |name: &str, out: &mut Vec<Mode>| -> usize {
        match out.iter().position(|m| m.name == name) {
            Some(i) => i,
            None => {
                out.push(Mode {
                    name: name.to_string(),
                    entry: Vec::new(),
                    exits: Vec::new(),
                    keys: 0,
                    builtin: defaults.iter().any(|d| d.mode_name() == name),
                });
                out.len() - 1
            }
        }
    };
    for b in eff.iter().filter(|b| !b.unbinds()) {
        if let Some(m) = b.mode.as_deref() {
            let i = get(m, &mut out);
            if b.leaves() {
                out[i].exits.push(b.keys.clone());
            } else {
                out[i].keys += 1;
            }
        } else if let Some(m) = b.enters() {
            if valid_mode_name(m) {
                let i = get(m, &mut out);
                out[i].entry.push(b.keys.clone());
            }
        }
    }
    out
}

/// A mode as the mode form writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeSpec {
    pub name: String,
    /// The normal key that enters it.
    pub entry: String,
    /// A key that leaves it (Escape and Return leave it anyway).
    pub exit: String,
}

/// The `[[keys]]` entries after creating a mode (`old` None) or changing
/// mode `old`: its name (an own mode only), the one normal key that enters
/// it and the key that leaves it. Every key of a renamed mode moves along.
pub fn set_mode(
    user: &[toml::Table],
    defaults: &[Binding],
    old: Option<&str>,
    spec: &ModeSpec,
) -> Result<Vec<toml::Table>, String> {
    let name = spec.name.trim();
    if name == "default" {
        return Err("default is the normal keys, not a mode name".into());
    }
    if !valid_mode_name(name) {
        return Err("a mode name is lower-case letters, digits, - and _ (at most 32)".into());
    }
    let entry = normal(&spec.entry);
    parse_keys(&entry).map_err(|e| format!("the key that enters it: {e}"))?;
    let exit = normal(&spec.exit);
    parse_keys(&exit).map_err(|e| format!("the key that leaves it: {e}"))?;
    let user_b: Vec<Binding> = user.iter().filter_map(Binding::from_table).collect();
    let eff = effective(defaults, &user_b);
    let exists = modes(&eff, defaults).iter().any(|m| m.name == name);
    let old = old.map(str::trim);
    if old != Some(name) && exists {
        return Err(format!("there is a {name} mode already"));
    }
    if let Some(o) = old.filter(|o| *o != name) {
        if defaults.iter().any(|d| d.mode_name() == o) {
            return Err(format!("{o} is NIRUWM's own mode; its name stays"));
        }
    }
    let enters = |t: &toml::Table, m: &str| {
        table_mode(t).is_empty() && table_action(t).split_whitespace().eq(["mode", m])
    };
    let mut out: Vec<toml::Table> = Vec::new();
    for t in user {
        let mut t = t.clone();
        // A renamed mode takes its keys along.
        if let Some(o) = old {
            if table_mode(&t) == o && o != name {
                t.insert("mode".into(), toml::Value::String(name.to_string()));
            }
            if enters(&t, o) {
                continue;
            }
        }
        if enters(&t, name) {
            continue;
        }
        // The entry key is a normal key: whatever was there gives way.
        if table_mode(&t).is_empty() && same_keys(&table_keys(&t), &entry) {
            continue;
        }
        // The old exits of the mode go; so does whatever was on the new exit.
        if table_mode(&t) == name
            && (table_action(&t).split_whitespace().eq(["mode", "default"])
                || same_keys(&table_keys(&t), &exit))
        {
            continue;
        }
        out.push(t);
    }
    let held = |out: &[toml::Table], k: &str, m: &str| {
        out.iter()
            .any(|t| table_mode(t) == m && same_keys(&table_keys(t), k))
    };
    // NIRUWM's own key into the mode: kept when it is the entry, else
    // released.
    let builtin_entries: Vec<&Binding> = defaults
        .iter()
        .filter(|d| d.mode.is_none() && d.enters() == Some(name))
        .collect();
    for d in &builtin_entries {
        if !same_keys(&d.keys, &entry) && !held(&out, &d.keys, "") {
            out.push(Binding::new(&d.keys, "unbind", None).to_table());
        }
    }
    if !builtin_entries.iter().any(|d| same_keys(&d.keys, &entry)) {
        out.push(Binding::new(&entry, &format!("mode {name}"), None).to_table());
    }
    let builtin_exit = defaults
        .iter()
        .any(|d| d.same_slot(&exit, name) && d.leaves());
    if !builtin_exit {
        out.push(Binding::new(&exit, "mode default", Some(name)).to_table());
    }
    Ok(out)
}

/// The entries after removing mode `name`: its own keys and every own key
/// into it go; NIRUWM's own key into a built-in mode is released (r on the
/// mode brings it back).
pub fn remove_mode(user: &[toml::Table], defaults: &[Binding], name: &str) -> Vec<toml::Table> {
    let mut out: Vec<toml::Table> = user
        .iter()
        .filter(|t| {
            table_mode(t) != name
                && !(table_mode(t).is_empty()
                    && table_action(t).split_whitespace().eq(["mode", name]))
        })
        .cloned()
        .collect();
    for d in defaults
        .iter()
        .filter(|d| d.mode.is_none() && d.enters() == Some(name))
    {
        let held = out
            .iter()
            .any(|t| table_mode(t).is_empty() && same_keys(&table_keys(t), &d.keys));
        if !held {
            out.push(Binding::new(&d.keys, "unbind", None).to_table());
        }
    }
    out
}

/// The entries with NIRUWM's own mode `name` as it is built in: every own
/// key in it, and every own key on its built-in entry keys, goes.
pub fn restore_mode(user: &[toml::Table], defaults: &[Binding], name: &str) -> Vec<toml::Table> {
    let entries: Vec<&Binding> = defaults
        .iter()
        .filter(|d| d.mode.is_none() && d.enters() == Some(name))
        .collect();
    user.iter()
        .filter(|t| {
            let m = table_mode(t);
            m != name
                && !(m.is_empty()
                    && (entries.iter().any(|d| same_keys(&d.keys, &table_keys(t)))
                        || table_action(t).split_whitespace().eq(["mode", name])))
        })
        .cloned()
        .collect()
}

/// The actions a binding can run: (name, argument, what it does). From
/// niruwm `bindings::parse_action` and `DO_ACTIONS`.
pub const ACTIONS: &[(&str, &str, &str)] = &[
    ("terminal", "", "Open a terminal"),
    ("terminal_alt", "", "Open the alternative terminal"),
    ("browser", "", "Open the web browser"),
    ("start", "PROGRAM", "Start a program (no shell)"),
    ("shell", "COMMAND", "Run a shell command"),
    ("launcher", "", "Application launcher"),
    ("launcher_unified", "", "Unified launcher"),
    ("launcher_actions", "", "NIRU Actions"),
    ("launcher_search", "", "Web search"),
    ("launcher_clipboard", "", "Clipboard history"),
    ("launcher_keys", "", "Keybinding cheat sheet"),
    ("launcher_emoji", "", "Emoji and symbol picker"),
    ("launcher_files", "", "File search"),
    ("launcher_panel", "", "NIRUPANEL"),
    ("launcher_manual", "", "The NIRUX manual"),
    ("window_hints", "", "Jump to a visible window by its label"),
    ("window_switcher", "", "Window switcher"),
    ("overview", "", "Overview of every workspace"),
    ("quick_note", "", "Quick note to the inbox"),
    ("lock", "", "Lock the screen"),
    ("suspend", "", "Lock, then suspend the computer"),
    ("reload", "", "Reload the configuration"),
    ("quit", "", "End the session"),
    ("save_session", "", "Save the open windows as the session"),
    ("clear_session", "", "Forget the saved session"),
    ("theme", "NAME", "Switch to a theme"),
    ("tag", "N", "Go to workspace N"),
    ("toggletag", "N", "Show workspace N too"),
    ("movetotag", "N", "Move the window to workspace N"),
    (
        "togglemovetotag",
        "N",
        "Move the window to workspace N and follow it",
    ),
    ("tag_next", "", "Next workspace"),
    ("tag_prev", "", "Previous workspace"),
    ("focusmon", "1|-1", "Focus the next or previous screen"),
    (
        "tagmon",
        "1|-1",
        "Move the window to the next or previous screen",
    ),
    ("focus_next", "", "Focus the next window"),
    ("focus_prev", "", "Focus the previous window"),
    (
        "focus_urgent",
        "",
        "Go to the window that asked for attention",
    ),
    (
        "reopen_closed",
        "",
        "Reopen the last closed window on its workspace",
    ),
    ("swap_next", "", "Move the window down the stack"),
    ("swap_prev", "", "Move the window up the stack"),
    ("rotate_next", "", "Rotate the stack down"),
    ("rotate_prev", "", "Rotate the stack up"),
    ("close", "", "Close the window"),
    ("toggle_fullscreen", "", "Fullscreen on or off"),
    ("toggle_float", "", "Floating on or off"),
    ("toggle_sticky", "", "Sticky on or off"),
    ("pip_toggle", "", "Picture in picture on or off"),
    ("pip_corner", "", "Picture in picture to the next corner"),
    (
        "layout",
        "tile|left|bstack|bstack-horizontal|monocle|deck|centered|centeredfloat|grid|gaplessgrid|floating|fibonacci|scroll",
        "Set the layout",
    ),
    ("layout_next", "", "Next layout"),
    ("layout_prev", "", "Previous layout"),
    ("scroll_columns", "1|2|toggle", "Scroll layout columns"),
    ("inc_master", "", "One more window in the master area"),
    ("dec_master", "", "One window fewer in the master area"),
    ("inc_master_ratio", "", "Wider master area"),
    ("dec_master_ratio", "", "Narrower master area"),
    ("nmaster", "N|+1|-1", "Set or change the number of masters"),
    (
        "master_ratio",
        "R|+D|-D",
        "Set or change the master ratio (0.1 to 0.9)",
    ),
    (
        "resize",
        "left|right|up|down",
        "Narrower, wider, shorter or taller (a floating window, or the master area)",
    ),
    (
        "focus_dir",
        "left|right|up|down",
        "Focus the window in a direction, across screens",
    ),
    (
        "swap_dir",
        "left|right|up|down",
        "Swap the window with the one in a direction, or move it to the next screen",
    ),
    ("focus_window", "ID", "Focus a window by id, on any screen"),
    ("close_window", "ID", "Close a window by id"),
    ("tag_back", "", "Back to the workspace used before this one"),
    (
        "mark_set",
        "[X]",
        "Mark the focused window with a letter or digit (none: the next key)",
    ),
    ("mark_goto", "[X]", "Go to the window marked X (none: the next key)"),
    ("mark_swap", "[X]", "Swap the focused window with the one marked X"),
    ("mark_clear", "[X]", "Remove mark X, or the focused window's mark"),
    ("mode", "default|NAME", "Leave the binding mode, or enter mode NAME"),
    (
        "desktop_mode",
        "normal|focus|meeting|present|studio|game [MINUTES]",
        "Choose the desktop mode, optionally for a time",
    ),
    ("scroll_center", "", "Scroll: the focused column to the middle"),
    (
        "scroll_consume",
        "",
        "Scroll: take the next column's first window into this column",
    ),
    (
        "scroll_expel",
        "",
        "Scroll: the window leaves its column for one of its own",
    ),
    (
        "scroll_width",
        "1/3|1/2|2/3|full|next|prev",
        "Scroll: width of the focused column",
    ),
    (
        "cfact",
        "+D|-D|F|reset",
        "The window's size weight in the stack (0.25 to 4)",
    ),
    ("toggle_gaps", "", "Gaps on or off"),
    ("bar_top", "", "Bar at the top"),
    ("bar_bottom", "", "Bar at the bottom"),
    ("bar_hide", "", "Hide the bar"),
    ("bar_show", "", "Show the bar"),
    ("bar_toggle", "", "Show or hide the bar"),
    ("bar_cycle", "", "Bar: top, bottom, hidden"),
    (
        "scratchpad",
        "[N]",
        "Show or hide the default scratchpad, or slot N",
    ),
    (
        "scratchpad_send",
        "N",
        "Send the window to scratchpad N, or back",
    ),
    ("unscratch", "", "Make the scratchpad a normal window"),
    (
        "move_float",
        "left|right|up|down|DX DY",
        "Move a floating window",
    ),
    ("resize_float", "DX DY", "Resize a floating window"),
    ("media_key", "KEYSYM", "A media key, such as XF86AudioMute"),
    (
        "brightness_step",
        "N",
        "Screen brightness up or down by N %",
    ),
    ("nightlight_toggle", "", "Night light on or off"),
    ("dnd_toggle", "", "Do Not Disturb on or off"),
    ("idle_toggle", "", "Keep the screen awake on or off"),
    ("swallow_toggle", "", "Window swallowing on or off"),
    ("studio_toggle", "", "Studio mode on or off"),
    (
        "studio_buffer",
        "",
        "Studio mode's buffer: the record size or the play size",
    ),
    ("unbind", "", "Release the key: nothing happens"),
];

/// Aliases NIRUWM accepts for some actions.
const ALIASES: &[(&str, &str)] = &[
    ("move_next", "swap_next"),
    ("move_prev", "swap_prev"),
    ("rotatestack_next", "rotate_next"),
    ("rotatestack_prev", "rotate_prev"),
];

/// Check an action the way NIRUWM parses it.
pub fn check_action(spec: &str) -> Result<(), String> {
    let spec = spec.trim();
    let (verb, rest) = match spec.split_once(char::is_whitespace) {
        Some((v, r)) => (v, r.trim()),
        None => (spec, ""),
    };
    let verb = ALIASES
        .iter()
        .find(|(a, _)| *a == verb)
        .map(|(_, v)| *v)
        .unwrap_or(verb);
    let Some((_, arg, _)) = ACTIONS.iter().find(|(v, _, _)| *v == verb) else {
        return Err(if verb.is_empty() {
            "an action is needed".into()
        } else {
            format!("{verb} is not an action NIRUWM knows")
        });
    };
    let need = |ok: bool, what: &str| {
        if ok {
            Ok(())
        } else {
            Err(format!("{verb} needs {what}"))
        }
    };
    match *arg {
        "" if verb != "scratchpad" => need(rest.is_empty() || verb == "unbind", "no argument"),
        "N" if verb == "brightness_step" => need(rest.parse::<i16>().is_ok(), "a number"),
        "N" if verb == "scratchpad_send" => need(
            matches!(rest.parse::<u8>(), Ok(1..=9)),
            "a slot from 1 to 9",
        ),
        "N" => need(rest.parse::<u32>().is_ok(), "a number"),
        "[N]" => need(
            rest.is_empty() || matches!(rest.parse::<u8>(), Ok(1..=9)),
            "a slot from 1 to 9, or nothing",
        ),
        "N|+1|-1" => need(
            rest.trim_start_matches(['+', '-']).parse::<u8>().is_ok(),
            "a number, +N or -N",
        ),
        "R|+D|-D" => need(
            rest.strip_prefix(['+', '-'])
                .is_some_and(|d| d.parse::<f32>().is_ok_and(f32::is_finite))
                || rest.parse::<f32>().is_ok_and(|v| (0.1..=0.9).contains(&v)),
            "a ratio from 0.1 to 0.9, +D or -D",
        ),
        "[X]" => need(
            rest.is_empty()
                || (rest.chars().count() == 1 && rest.chars().all(char::is_alphanumeric)),
            "a letter or digit, or nothing",
        ),
        "default|NAME" => need(
            !rest.is_empty() && !rest.contains(char::is_whitespace),
            "default or a mode name",
        ),
        "normal|focus|meeting|present|studio|game [MINUTES]" => {
            let mut w = rest.split_whitespace();
            let name = w.next().unwrap_or("");
            let mins = w.next();
            need(
                ["normal", "focus", "meeting", "present", "studio", "game"].contains(&name)
                    && mins.is_none_or(|m| m.parse::<u32>().is_ok())
                    && w.next().is_none(),
                "normal, focus, meeting, present, studio or game, and optionally minutes",
            )
        }
        "+D|-D|F|reset" => need(
            matches!(rest, "reset" | "default")
                || rest
                    .strip_prefix(['+', '-'])
                    .is_some_and(|d| d.parse::<f32>().is_ok_and(f32::is_finite))
                || rest.parse::<f32>().is_ok_and(|v| v.is_finite() && v > 0.0),
            "+N, -N, a weight above 0 or reset",
        ),
        a if a.contains('|') && !a.contains(' ') => need(
            a.split('|').any(|x| x == rest),
            &format!("one of {}", a.replace('|', ", ")),
        ),
        "DX DY" => {
            let n: Vec<_> = rest.split_whitespace().map(|x| x.parse::<i16>()).collect();
            need(n.len() == 2 && n.iter().all(|x| x.is_ok()), "two numbers")
        }
        "left|right|up|down|DX DY" => {
            let n: Vec<_> = rest.split_whitespace().map(|x| x.parse::<i16>()).collect();
            need(
                ["left", "right", "up", "down"].contains(&rest)
                    || (n.len() == 2 && n.iter().all(|x| x.is_ok())),
                "left, right, up, down or two numbers",
            )
        }
        _ => need(!rest.is_empty(), "an argument"),
    }
}

/// What an action does, in words: `layout tile` -> `Set the layout: tile`.
pub fn describe(action: &str) -> String {
    let a = action.trim();
    let (verb, rest) = match a.split_once(char::is_whitespace) {
        Some((v, r)) => (v, r.trim()),
        None => (a, ""),
    };
    match ACTIONS.iter().find(|(v, _, _)| *v == verb) {
        Some((_, _, d)) if rest.is_empty() => d.to_string(),
        Some((_, _, d)) => {
            let words: Vec<&str> = d.split(' ').collect();
            if words.contains(&"N") {
                words
                    .iter()
                    .map(|w| if *w == "N" { rest } else { w })
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                format!("{d}: {rest}")
            }
        }
        None => a.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b(k: &str, a: &str) -> Binding {
        Binding::new(k, a, None)
    }

    fn m(k: &str, a: &str, mode: &str) -> Binding {
        Binding::new(k, a, Some(mode))
    }

    /// NIRUWM's built-in table as `--dump-config` prints it (no modes).
    fn dumped() -> Vec<Binding> {
        let mut d = vec![b("super+alt+r", "mode resize"), b("super+t", "layout tile")];
        d.extend(BUILTIN_MODE_KEYS.iter().map(|(_, k, a)| b(k, a)));
        assign_builtin_modes(&mut d);
        d
    }

    #[test]
    fn modes_are_read_like_niruwm() {
        let d = dumped();
        assert_eq!(d[2], m("Left", "resize left", "resize"));
        assert_eq!(d[11], m("Return", "mode default", "resize"));
        assert_eq!(mode_of(Some("default")), None);
        assert_eq!(mode_of(Some(" ")), None);
        assert!(valid_mode_name("my-mode_2"));
        for bad in ["", "Resize", "a b", "å", &"x".repeat(33)] {
            assert!(!valid_mode_name(bad), "{bad}");
        }
        assert!(check_mode("default").is_ok() && check_mode("").is_ok());
        assert!(check_mode("Windows").is_err());
        // `h` in the resize mode is not `h`: a normal h replaces nothing.
        let eff = effective(&d, &[b("h", "close")]);
        assert!(eff.contains(&m("h", "resize left", "resize")));
        assert!(eff.contains(&b("h", "close")));
        let ms = modes(&eff, &d);
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].name, "resize");
        assert_eq!(ms[0].entry, vec!["super+alt+r".to_string()]);
        assert_eq!(
            ms[0].exits,
            vec!["Escape".to_string(), "Return".to_string()]
        );
        assert_eq!(ms[0].keys, 8);
        assert!(ms[0].builtin);
        assert_eq!(ms[0].exit_words(&eff), "Escape, Return");
        // A mode key written to the file keeps its mode.
        let t = m("n", "tag_next", "windows").to_table();
        assert_eq!(t["mode"].as_str(), Some("windows"));
        assert_eq!(
            Binding::from_table(&t).unwrap().mode.as_deref(),
            Some("windows")
        );
        assert!(b("x", "unbind").to_table().get("mode").is_none());
    }

    #[test]
    fn a_mode_is_created_changed_and_removed() {
        let d = dumped();
        let spec = |n: &str, e: &str, x: &str| ModeSpec {
            name: n.into(),
            entry: e.into(),
            exit: x.into(),
        };
        // Created: the key into it and its exit key, both as NIRUWM reads them.
        let out = set_mode(&[], &d, None, &spec("windows", "Super+Alt+w", "q")).unwrap();
        assert_eq!(
            out,
            vec![
                b("super+alt+w", "mode windows").to_table(),
                m("q", "mode default", "windows").to_table()
            ]
        );
        assert!(set_mode(&out, &d, None, &spec("windows", "super+x", "q")).is_err());
        assert!(set_mode(&[], &d, None, &spec("default", "super+x", "q")).is_err());
        assert!(set_mode(&[], &d, None, &spec("Big", "super+x", "q")).is_err());
        assert!(set_mode(&[], &d, None, &spec("x", "hyper+x", "q")).is_err());
        assert!(set_mode(&[], &d, None, &spec("resize", "super+x", "q")).is_err());
        // A key in it, then a rename: the keys move along.
        let mut with_key = out.clone();
        with_key.push(m("n", "tag_next", "windows").to_table());
        let renamed = set_mode(
            &with_key,
            &d,
            Some("windows"),
            &spec("win", "super+alt+w", "Escape"),
        )
        .unwrap();
        assert_eq!(
            renamed,
            vec![
                m("n", "tag_next", "win").to_table(),
                b("super+alt+w", "mode win").to_table(),
                m("Escape", "mode default", "win").to_table()
            ]
        );
        let user: Vec<Binding> = renamed.iter().filter_map(Binding::from_table).collect();
        let ms = modes(&effective(&d, &user), &d);
        let w = ms.iter().find(|x| x.name == "win").unwrap();
        assert_eq!((w.keys, w.exits.len(), w.builtin), (1, 1, false));
        assert_eq!(w.exit_words(&effective(&d, &user)), "Escape, Return");
        // The built-in resize mode: its name stays; another entry key
        // releases NIRUWM's own, an extra exit key is added.
        assert!(set_mode(&[], &d, Some("resize"), &spec("rs", "super+alt+r", "q")).is_err());
        let rs = set_mode(&[], &d, Some("resize"), &spec("resize", "super+r", "q")).unwrap();
        assert_eq!(
            rs,
            vec![
                b("super+alt+r", "unbind").to_table(),
                b("super+r", "mode resize").to_table(),
                m("q", "mode default", "resize").to_table()
            ]
        );
        // Back to its own keys: nothing in the file.
        assert!(set_mode(
            &rs,
            &d,
            Some("resize"),
            &spec("resize", "super+alt+r", "Escape")
        )
        .unwrap()
        .is_empty());
        // Removed: an own mode goes with its keys; a built-in one is
        // released and comes back with restore_mode.
        assert!(remove_mode(&with_key, &d, "windows").is_empty());
        let gone = remove_mode(&rs, &d, "resize");
        assert_eq!(gone, vec![b("super+alt+r", "unbind").to_table()]);
        assert!(restore_mode(&gone, &d, "resize").is_empty());
        // A key of a mode is edited, removed and restored in its mode only.
        let h = set_binding(
            &[],
            &d,
            Some(("h", "resize")),
            &m("a", "resize left", "resize"),
        );
        assert_eq!(
            h,
            vec![
                m("a", "resize left", "resize").to_table(),
                m("h", "unbind", "resize").to_table()
            ]
        );
        assert_eq!(
            remove_binding(&[b("h", "close").to_table()], &d, "h", "resize"),
            vec![
                b("h", "close").to_table(),
                m("h", "unbind", "resize").to_table()
            ]
        );
        assert_eq!(
            restore_default(&h, "h", "resize"),
            vec![m("a", "resize left", "resize").to_table()]
        );
    }

    #[test]
    fn keys_compare_and_merge_like_niruwm() {
        assert!(same_keys("Super+T", "super+t"));
        assert!(same_keys("super+shift+Return", "shift+super+enter"));
        assert!(!same_keys("super+t", "super+shift+t"));
        assert!(parse_keys("hyper+t").is_err());
        assert!(parse_keys("super+").is_err());
        assert_eq!(normal("Shift+Super+Enter"), "super+shift+Return");
        let d = vec![b("super+t", "layout tile"), b("super+p", "launcher")];
        let eff = effective(&d, &[b("super+t", "layout monocle")]);
        assert_eq!(
            eff,
            vec![b("super+p", "launcher"), b("super+t", "layout monocle")]
        );
    }

    #[test]
    fn new_actions_are_checked_like_niruwm() {
        for ok in [
            "cfact +0.25",
            "cfact -0.5",
            "cfact 1.5",
            "cfact reset",
            "cfact default",
        ] {
            assert!(check_action(ok).is_ok(), "{ok}");
        }
        for bad in ["cfact", "cfact 0", "cfact -x", "cfact big"] {
            assert!(check_action(bad).is_err(), "{bad}");
        }
        for l in [
            "bstack",
            "bstack-horizontal",
            "deck",
            "grid",
            "gaplessgrid",
            "scroll",
        ] {
            assert!(check_action(&format!("layout {l}")).is_ok(), "{l}");
        }
        assert!(check_action("layout spiral").is_err());
        for ok in [
            "nmaster 2",
            "nmaster +1",
            "master_ratio 0.6",
            "master_ratio -0.05",
            "mark_set",
            "mark_set a",
            "mode resize",
            "mode default",
            "desktop_mode focus 25",
            "desktop_mode studio",
            "scroll_width 2/3",
            "focus_dir left",
            "tag_back",
        ] {
            assert!(check_action(ok).is_ok(), "{ok}");
        }
        for bad in [
            "master_ratio 2",
            "mark_set ab",
            "mode",
            "desktop_mode party",
            "desktop_mode focus x",
            "scroll_width 3/4",
            "focus_dir north",
            "tag_back 1",
        ] {
            assert!(check_action(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_same_physical_key_is_found() {
        // Swedish: keycode 16 types 7 and, with Shift, slash.
        let l = Layout::new(16, 2, &[0x37, 0x2f, 0x2d, 0x5f]);
        let t = vec![
            b("super+slash", "launcher_keys"),
            b("super+7", "tag 7"),
            b("super+minus", "x"),
        ];
        // super+7 is the key unshifted, so it wins over super+slash.
        assert_eq!(shadowed(&t, &l), vec![(0, 1)]);
        let us = Layout::new(16, 2, &[0x37, 0x26, 0x2f, 0x3f]);
        assert!(shadowed(&t, &us).is_empty());
    }

    #[test]
    fn editing_writes_the_fewest_entries() {
        let d = vec![b("super+p", "launcher"), b("super+t", "layout tile")];
        // Moving a built-in action releases the old key.
        let out = set_binding(&[], &d, Some(("super+p", "")), &b("super+x", "launcher"));
        assert_eq!(
            out,
            vec![
                b("super+x", "launcher").to_table(),
                b("super+p", "unbind").to_table()
            ]
        );
        // Changing an own entry edits it in place, keeping unknown keys.
        let mut own = b("super+z", "start nirufm").to_table();
        own.insert("note".into(), toml::Value::String("mine".into()));
        let out = set_binding(
            &[own.clone()],
            &d,
            Some(("super+z", "")),
            &b("super+y", "start nirufm"),
        );
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["keys"].as_str(), Some("super+y"));
        assert_eq!(out[0]["note"].as_str(), Some("mine"));
        // A new binding on a taken key replaces the entry there.
        let out = set_binding(&[own.clone()], &d, None, &b("Super+Z", "close"));
        assert_eq!(out, vec![b("Super+Z", "close").to_table()]);
        // Removing: a built-in key is released, an own entry goes.
        assert_eq!(
            remove_binding(&[], &d, "super+t", ""),
            vec![b("super+t", "unbind").to_table()]
        );
        assert!(remove_binding(&[own.clone()], &d, "super+z", "").is_empty());
        assert!(restore_default(&[b("super+t", "unbind").to_table()], "super+t", "").is_empty());
    }

    #[test]
    fn actions_are_checked() {
        assert!(check_action("layout tile").is_ok());
        assert!(check_action("layout tiles").is_err());
        assert!(check_action("start nirufm").is_ok());
        assert!(check_action("start").is_err());
        assert!(check_action("tag 3").is_ok());
        assert!(check_action("scratchpad").is_ok());
        assert!(check_action("scratchpad 10").is_err());
        assert!(check_action("move_float 10 -5").is_ok());
        assert!(check_action("fly").is_err());
        assert!(check_action("close now").is_err());
        assert_eq!(describe("tag 3"), "Go to workspace 3");
        assert_eq!(
            describe("start nirufm"),
            "Start a program (no shell): nirufm"
        );
        assert_eq!(keysym_name(0x2f).as_deref(), Some("slash"));
        assert_eq!(keysym_name(0x54).as_deref(), Some("t"));
    }
}
