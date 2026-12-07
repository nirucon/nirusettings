//! NIRUSETTINGS's own keys (not NIRUWM's key bindings, which the Key
//! bindings section edits): one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. The suite's standard
//! keys come first; the keys NIRUSETTINGS had before stay as aliases.
use nirukit::keys::{Keymap, Standard};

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
}
