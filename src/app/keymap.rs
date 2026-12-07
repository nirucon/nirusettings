//! NIRUSETTINGS's own keys (not NIRUWM's key bindings, which the Key
//! bindings section edits): one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. The suite's standard
//! keys come first; the keys NIRUSETTINGS had before stay as aliases.
use nirukit::keys::{Keymap, Standard};
use nirukit::shell::KeyEv;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    Close,
    Quit,
    Find,
    Undo,
    Section,
    QuitFromList,
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Less,
    More,
    More1,
    Less1,
    Toggle,
    Open,
    Reset,
    Remove,
    Edit,
    Preview,
    Add,
    Sidebar,
    MoveUp,
    MoveDown,
    Save,
    ExtraRemove,
    ExtraInstall,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: None,
            find: Some(K::Find),
        })
        .bind("q", K::QuitFromList, "Quit, in the section list")
        .bind("Ctrl+Z, u", K::Undo, "Undo the last change")
        .bind(
            "1, ~2, ~3, ~4, ~5, ~6, ~7, ~8, ~9, ~0",
            K::Section,
            "Open a section: 1 to 9, 0 is the tenth",
        )
        .bind(
            "Tab, Shift+Tab",
            K::Sidebar,
            "Between the sections and the settings",
        )
        .section("Settings")
        .bind("Up", K::Up, "Move up")
        .bind("Down", K::Down, "Move down")
        .bind("PgUp", K::PageUp, "Up a page")
        .bind("PgDn", K::PageDown, "Down a page")
        .bind("Home", K::Home, "To the first")
        .bind("End", K::End, "To the last")
        .bind(
            "Left, Shift+Left",
            K::Less,
            "Change a number, choice or switch down (Shift: ten steps)",
        )
        .bind(
            "Right, Shift+Right",
            K::More,
            "Change it up (Shift: ten steps); open a list",
        )
        .bind("+, =", K::More1, "One step up")
        .bind("-, _", K::Less1, "One step down")
        .bind("Space", K::Toggle, "Switch on or off; open a list")
        .bind(
            "Enter, ~KP_Enter",
            K::Open,
            "Edit: a text field, the choice picker or the list editor",
        )
        .bind(
            "r",
            K::Reset,
            "Reset to the default; a key binding: NIRUWM's own back",
        )
        .bind(
            "Delete",
            K::Remove,
            "Reset to the default; remove a list entry",
        )
        .bind("e", K::Edit, "Edit the value as text")
        .bind(
            "p",
            K::Preview,
            "Preview a screensaver scene; in a form, choose a program",
        )
        .section("Lists and forms")
        .bind("a", K::Add, "Add an entry to a list, or a key binding")
        .bind("Shift+Up", K::MoveUp, "Move the entry up")
        .bind("Shift+Down", K::MoveDown, "Move the entry down")
        .bind("Ctrl+S", K::Save, "Save the form")
        // An extra: i installs or updates, x removes (as Enter and Delete).
        .bind("~i", K::ExtraInstall, "")
        .bind("~x", K::ExtraRemove, "")
}

/// What a key does, as NIRUSETTINGS has always read it: the table first;
/// then, as before the table, Ctrl and Alt do not change a key (Ctrl+Down
/// moves like Down, Ctrl+R resets like r), except that Ctrl+digit does not
/// open a section and Ctrl+U does not undo; then a named key with Shift is the key without it
/// (Shift+Home, Shift+Enter).
pub fn lookup(map: &Keymap<K>, k: &KeyEv) -> Option<K> {
    if let Some(a) = map.lookup(k) {
        return Some(a);
    }
    if k.logo {
        return None;
    }
    let mut bare = k.clone();
    bare.ctrl = false;
    bare.alt = false;
    if let Some(a) = map.lookup(&bare) {
        return (!(k.ctrl && matches!(a, K::Section | K::Undo))).then_some(a);
    }
    if k.ch.is_none() && bare.shift {
        bare.shift = false;
        if bare.sym == 0xfe20 {
            bare.sym = 0xff09;
        }
        return map.lookup(&bare).filter(|&a| !(a == K::Section && k.ctrl));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.key_for(K::Add).as_deref(), Some("a"));
    }

    fn ev(sym: u32, ctrl: bool, alt: bool, shift: bool) -> KeyEv {
        KeyEv {
            sym,
            ctrl,
            shift,
            alt,
            logo: false,
            base: sym,
            ch: nirukit::shell::keysym_char(sym),
        }
    }

    #[test]
    fn modifiers_do_not_change_a_key_as_before() {
        let t = table();
        // Ctrl or Alt with an arrow moves like the plain arrow.
        assert_eq!(lookup(&t, &ev(0xff54, true, false, false)), Some(K::Down));
        assert_eq!(lookup(&t, &ev(0xff52, false, true, false)), Some(K::Up));
        assert_eq!(lookup(&t, &ev(0xff51, true, false, false)), Some(K::Less));
        assert_eq!(lookup(&t, &ev(0xff53, false, true, false)), Some(K::More));
        // Shift+arrows keep their own meaning, also with Ctrl.
        assert_eq!(lookup(&t, &ev(0xff52, true, false, true)), Some(K::MoveUp));
        assert_eq!(lookup(&t, &ev(0xff53, false, false, true)), Some(K::More));
        // Named keys with modifiers: Shift+Home, Ctrl+Enter, Ctrl+Tab, Alt+Esc.
        assert_eq!(lookup(&t, &ev(0xff50, false, false, true)), Some(K::Home));
        assert_eq!(lookup(&t, &ev(0xff0d, true, false, false)), Some(K::Open));
        assert_eq!(
            lookup(&t, &ev(0xff09, true, false, false)),
            Some(K::Sidebar)
        );
        assert_eq!(lookup(&t, &ev(0xff1b, false, true, false)), Some(K::Close));
        // Letters with Ctrl or Alt act as the letter (Ctrl+R resets).
        assert_eq!(
            lookup(&t, &ev('r' as u32, true, false, false)),
            Some(K::Reset)
        );
        assert_eq!(
            lookup(&t, &ev('e' as u32, false, true, false)),
            Some(K::Edit)
        );
        // Ctrl+digit never opened a section; Alt+digit did.
        assert_eq!(lookup(&t, &ev('3' as u32, true, false, false)), None);
        assert_eq!(
            lookup(&t, &ev('3' as u32, false, true, false)),
            Some(K::Section)
        );
        assert_eq!(lookup(&t, &ev('u' as u32, true, false, false)), None);
        // The standard keys still win.
        assert_eq!(
            lookup(&t, &ev('q' as u32, true, false, false)),
            Some(K::Quit)
        );
        assert_eq!(
            lookup(&t, &ev('f' as u32, true, false, false)),
            Some(K::Find)
        );
    }
}
