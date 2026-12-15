//! The bar's workspace labels (`[bar.workspaces]`, NIRUBAR 0.45): the
//! names an `icons` entry may use and the glyph each one draws, the same
//! rules as NIRUBAR's `wsview::icon_name` and `icon_char`, and the curated
//! icons the workspace icon editor offers.
//!
//! An entry is a role name (web, ai, terminal, ...), any Nirufont icon
//! name, or one literal glyph. An empty entry shows the workspace number.
//! No brand logos: Teams is a video call, Outlook the calendar.

/// How many workspaces the editors always show (NIRUX's ten).
pub const WORKSPACES: usize = 10;

/// `icons` when the file has none, workspace 1 to 10 (NIRUBAR's default).
pub const DEFAULT_ICONS: [&str; WORKSPACES] = [
    "web",
    "ai",
    "ai",
    "ai",
    "terminal",
    "teams",
    "outlook",
    "mail",
    "chat",
    "filemanager",
];

/// `words` when the file has none (NIRUBAR's default).
pub const DEFAULT_WORDS: [&str; WORKSPACES] = [
    "w", "ai1", "ai2", "ai3", "term", "twrk", "mwrk", "mail", "chat", "fm",
];

/// The role names and what they stand for, in the order the editor offers
/// them. Each maps to a Nirufont icon in [`icon_name`].
pub const ROLES: &[(&str, &str)] = &[
    ("web", "browser"),
    ("ai", "AI agent"),
    ("terminal", "terminal"),
    ("teams", "meetings"),
    ("outlook", "calendar"),
    ("mail", "mail"),
    ("chat", "chat"),
    ("filemanager", "files"),
    ("code", "editor"),
    ("music", "music"),
];

/// More Nirufont icons the editor offers after the roles (every name must
/// resolve and none may be a role or a role's other name, such as `mail`
/// or `folder`: a test checks it). No brand logos.
pub const PICKS: &[&str] = &[
    "globe",
    "ws-web",
    "ws-code",
    "ws-terminal",
    "video-call",
    "calendar",
    "inbox",
    "ws-mail",
    "ws-chat",
    "chat-group",
    "ws-folder",
    "music-notes",
    "headphones",
    "mixer",
    "piano-keys",
    "gamepad",
    "book",
    "note",
    "file-text",
    "slides-grid",
    "camera",
    "settings",
    "home",
    "star",
    "heart",
    "cloud",
    "server",
    "database",
    "git-branch",
];

/// The Nirufont icon name for an `icons` entry: a role name's icon, else
/// the entry itself. Keep identical to NIRUBAR's `wsview::icon_name`.
pub fn icon_name(entry: &str) -> &str {
    match entry.trim() {
        "web" | "browser" => "ws-web",
        "ai" | "agent" | "robot" => "agent",
        "terminal" | "term" | "shell" => "ws-terminal",
        "teams" | "meeting" | "video" => "video-call",
        "outlook" | "calendar" => "calendar",
        "mail" | "email" => "ws-mail",
        "chat" => "ws-chat",
        "filemanager" | "files" | "fm" | "folder" => "ws-folder",
        "code" | "editor" => "ws-code",
        "music" => "music-notes",
        other => other,
    }
}

/// The glyph an `icons` entry draws: one non-ASCII character as it is,
/// else the Nirufont icon of its (role) name. None: the bar shows the
/// workspace number.
pub fn icon_char(entry: &str) -> Option<char> {
    let entry = entry.trim();
    let mut chars = entry.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if !c.is_ascii() {
            return Some(c);
        }
    }
    nirukit::icons::by_name(icon_name(entry))
}

/// True for an entry the bar can draw, or an empty one (the number).
pub fn valid_icon(entry: &str) -> bool {
    entry.trim().is_empty() || icon_char(entry).is_some()
}

/// Every name the icon editor cycles through: the roles, then [`PICKS`].
pub fn choices() -> Vec<&'static str> {
    ROLES
        .iter()
        .map(|(r, _)| *r)
        .chain(PICKS.iter().copied())
        .collect()
}

/// What an entry is, for the editor's help column.
pub fn describe(entry: &str) -> String {
    let e = entry.trim();
    if e.is_empty() {
        return "the number".into();
    }
    if let Some((_, what)) = ROLES.iter().find(|(r, _)| *r == e) {
        return format!("{what} ({})", icon_name(e));
    }
    if icon_name(e) != e {
        return format!("same as {}", icon_name(e));
    }
    if nirukit::icons::by_name(e).is_some() {
        return "Nirufont icon".into();
    }
    if icon_char(e).is_some() {
        return "a glyph".into();
    }
    "unknown: the bar shows the number".into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offered_name_resolves() {
        for name in choices() {
            assert!(icon_char(name).is_some(), "{name} has no Nirufont icon");
        }
        for name in DEFAULT_ICONS {
            assert!(icon_char(name).is_some(), "default {name}");
        }
        for (role, _) in ROLES {
            assert_ne!(icon_name(role), *role, "{role} is not a role");
        }
        // A pick that is a role's other name would draw the role's icon.
        for name in PICKS {
            assert_eq!(icon_name(name), *name, "{name} is a role name");
        }
        let all = choices();
        for (i, name) in all.iter().enumerate() {
            assert!(!all[..i].contains(name), "{name} is offered twice");
        }
    }

    #[test]
    fn roles_names_and_glyphs() {
        use nirukit::icons as nf;
        assert_eq!(icon_name("browser"), "ws-web");
        assert_eq!(icon_name("robot"), "agent");
        assert_eq!(icon_name("shell"), "ws-terminal");
        assert_eq!(icon_name("video"), "video-call");
        assert_eq!(icon_name("calendar"), "calendar");
        assert_eq!(icon_name("email"), "ws-mail");
        assert_eq!(icon_name("fm"), "ws-folder");
        assert_eq!(icon_name("editor"), "ws-code");
        assert_eq!(icon_name("music"), "music-notes");
        assert_eq!(icon_name("gamepad"), "gamepad");
        assert_eq!(icon_char("web"), nf::by_name("ws-web"));
        assert_eq!(icon_char("star"), nf::by_name("star"));
        assert_eq!(icon_char("\u{2605}"), Some('\u{2605}'));
        // One ASCII letter is a (missing) name, not a glyph.
        assert_eq!(icon_char("x"), None);
        assert_eq!(icon_char("no-such-icon"), None);
        assert!(valid_icon(""));
        assert!(valid_icon(" teams "));
        assert!(!valid_icon("no-such-icon"));
        assert_eq!(DEFAULT_WORDS.len(), WORKSPACES);
        assert_eq!(describe(""), "the number");
        assert_eq!(describe("teams"), "meetings (video-call)");
        assert_eq!(describe("browser"), "same as ws-web");
        assert_eq!(describe("globe"), "Nirufont icon");
    }
}
