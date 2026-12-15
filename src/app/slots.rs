//! The workspace editors: a list setting with one entry per workspace
//! (`editor = "workspaces-icons"` or `"workspaces-words"` in the schema,
//! NIRUBAR's `[bar.workspaces] icons` and `words`).
//!
//! An overlay lists workspace 1 to 10 (more when the file has more), each
//! with its entry and, for icons, the glyph the bar draws. Every change is
//! written at once like any other setting: the whole list, with the
//! entries before it filled in with empty ones (an empty entry shows the
//! workspace number).
//!
//! Icons: Left/Right cycle through the roles and the curated Nirufont
//! icons, Return opens a picker of the same with a preview of each glyph,
//! `e` types a name or a glyph. Words: Return (or `e`) types the word.
//! Delete empties an entry, `r` puts NIRUBAR's default back, Esc closes.
use super::*;
use nirusettings::wsicons;

pub struct SlotEd {
    pub entry: usize,
    pub sel: usize,
    pub top: usize,
}

impl SettingsApp {
    /// True when entry `e` is edited per workspace with glyphs.
    pub fn slot_icons(&self, e: usize) -> bool {
        self.store.entries[e].setting.editor.as_deref() == Some("workspaces-icons")
    }

    /// The entries of list `e`, at least one per workspace (missing ones
    /// empty).
    pub fn slot_values(&self, e: usize) -> Vec<String> {
        let mut v = as_string_list(self.current(e).value.as_ref());
        while v.len() < wsicons::WORKSPACES {
            v.push(String::new());
        }
        v
    }

    pub(crate) fn open_slots(&mut self, e: usize) {
        self.slots = Some(SlotEd {
            entry: e,
            sel: 0,
            top: 0,
        });
        trace(&format!("slots|{}", cli::id(&self.store, e)));
    }

    /// Workspace `i` of list `e` becomes `value`, written at once.
    pub(crate) fn slot_set(&mut self, e: usize, i: usize, value: &str) -> bool {
        let mut list = as_string_list(self.current(e).value.as_ref());
        while list.len() <= i {
            list.push(String::new());
        }
        list[i] = value.trim().to_string();
        let v = Value::Array(list.into_iter().map(Value::String).collect());
        let done = self.commit(e, Some(v), true);
        if !done && self.status.1 != Tone::Err {
            self.status("Not changed.", Tone::Info);
        }
        done
    }

    /// The setting of one workspace's entry, for the editor and picker.
    pub(crate) fn slot_setting(&self, e: usize, i: usize) -> schema::Setting {
        let mut st = self.store.entries[e].setting.clone();
        st.kind = Kind::String;
        st.label = if self.slot_icons(e) {
            format!("workspace {} icon", i + 1)
        } else {
            format!("workspace {} word", i + 1)
        };
        st.default = None;
        st.optional = true;
        st.editor = None;
        st.preview = Vec::new();
        st.min_items = None;
        st.max_items = None;
        st
    }

    /// Return in a workspace's text editor.
    pub(crate) fn slot_text(&mut self, e: usize, i: usize, text: &str) {
        let st = self.slot_setting(e, i);
        let t = text.trim();
        let ok = if t.contains('\n') || t.contains('\0') {
            Err("must be one line".to_string())
        } else if let Some(p) = &st.pattern {
            validate::pattern(p, t)
        } else {
            Ok(())
        };
        match ok {
            Ok(()) => {
                self.editor = None;
                self.slot_set(e, i, t);
            }
            Err(err) => {
                trace(&format!("invalid|{}|{err}", cli::id(&self.store, e)));
                if let Some(ed) = &mut self.editor {
                    ed.error = Some(err);
                }
            }
        }
    }

    fn slot_edit_text(&mut self, e: usize, i: usize) {
        let text = self.slot_values(e).get(i).cloned().unwrap_or_default();
        self.editor = Some(Editor {
            target: Target::Slot(e, i),
            cur: text.chars().count(),
            text,
            error: None,
        });
        self.blink = true;
        self.blink_at = Some(Instant::now() + BLINK);
        trace(&format!("editor|{}|{}", cli::id(&self.store, e), i + 1));
    }

    /// The icon picker for workspace `i`: the number, the roles and the
    /// curated icons (and the entry itself when it is none of them).
    fn slot_picker(&mut self, e: usize, i: usize) {
        let cur = self.slot_values(e).get(i).cloned().unwrap_or_default();
        let mut items: Vec<(Value, String, String)> = vec![(
            Value::String(String::new()),
            "number".into(),
            "no icon: the workspace number".into(),
        )];
        if !cur.is_empty() && !wsicons::choices().contains(&cur.as_str()) {
            items.push((
                Value::String(cur.clone()),
                cur.clone(),
                wsicons::describe(&cur),
            ));
        }
        for name in wsicons::choices() {
            items.push((
                Value::String(name.into()),
                name.into(),
                wsicons::describe(name),
            ));
        }
        let sel = items
            .iter()
            .position(|(v, _, _)| v.as_str() == Some(cur.as_str()))
            .unwrap_or(0);
        self.picker = Some(Picker {
            target: Target::Slot(e, i),
            items,
            sel,
            top: 0,
        });
        trace(&format!("picker|{}|{}", cli::id(&self.store, e), i + 1));
    }

    /// Left/Right on an icon: the previous or next of the offered names.
    fn slot_cycle(&mut self, e: usize, i: usize, d: i32) {
        let names = wsicons::choices();
        let cur = self.slot_values(e).get(i).cloned().unwrap_or_default();
        let n = names.len() as i32;
        let next = match names.iter().position(|x| *x == cur) {
            Some(at) => (at as i32 + d).rem_euclid(n),
            None if d > 0 => 0,
            None => n - 1,
        };
        self.slot_set(e, i, names[next as usize]);
    }

    /// Return (or a click) on workspace `i`.
    fn slot_open(&mut self, e: usize, i: usize) {
        if self.slot_icons(e) {
            self.slot_picker(e, i);
        } else {
            self.slot_edit_text(e, i);
        }
    }

    /// NIRUBAR's default for workspace `i` (empty past the default list).
    fn slot_default(&self, e: usize, i: usize) -> String {
        self.store.entries[e]
            .setting
            .default
            .as_ref()
            .and_then(|d| d.as_array())
            .and_then(|a| a.get(i))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub(crate) fn slots_key(&mut self, k: &KeyEv) {
        let Some(ed) = &self.slots else { return };
        let (e, i) = (ed.entry, ed.sel);
        let n = self.slot_values(e).len();
        let icons = self.slot_icons(e);
        let sel = |app: &mut Self, s: usize| {
            if let Some(ed) = &mut app.slots {
                ed.sel = s.min(n.saturating_sub(1));
            }
        };
        match k.sym {
            0xff1b | 0xff09 => self.slots = None,
            0xff51 if !icons => self.slots = None,
            0xff51 | 0xff53 if icons => self.slot_cycle(e, i, if k.sym == 0xff51 { -1 } else { 1 }),
            0xff53 => self.slot_edit_text(e, i),
            0xff52 => sel(self, i.saturating_sub(1)),
            0xff54 => sel(self, i + 1),
            0xff55 => sel(self, i.saturating_sub(5)),
            0xff56 => sel(self, i + 5),
            0xff50 => sel(self, 0),
            0xff57 => sel(self, n),
            0xff0d | 0xff8d | 0x20 => self.slot_open(e, i),
            0xffff | 0xff08 => {
                self.slot_set(e, i, "");
            }
            _ if k.ctrl => {}
            _ => match k.ch {
                Some('e') => self.slot_edit_text(e, i),
                Some('r') => {
                    let d = self.slot_default(e, i);
                    self.slot_set(e, i, &d);
                }
                // A digit jumps to its workspace (0 is the tenth).
                Some(c @ '0'..='9') => sel(self, section_of_digit(c)),
                _ => {}
            },
        }
    }

    /// A click on the workspace editor: a row opens its entry, the wheel
    /// scrolls, a click outside closes it.
    pub(crate) fn mouse_slots(&mut self, x: i32, y: i32, button: u8) {
        let Some(ed) = &self.slots else { return };
        let (e, top) = (ed.entry, ed.top);
        // A click ends a text edit without a change.
        self.editor = None;
        let n = self.slot_values(e).len();
        let r = self.overlay_rect(n);
        if !r.contains(x, y) {
            if button == 1 {
                self.slots = None;
            }
            return;
        }
        let vis = self.overlay_visible(n);
        match button {
            4 | 5 => {
                let d: i32 = if button == 4 { -1 } else { 1 };
                let t = (top as i32 + d * 3).clamp(0, n.saturating_sub(vis) as i32) as usize;
                if let Some(ed) = &mut self.slots {
                    ed.top = t;
                }
            }
            1 | 3 => {
                let ry = y - (r.y + 30);
                if ry < 0 {
                    return;
                }
                let i = top + (ry / self.l.row_h) as usize;
                if i >= n || i >= top + vis {
                    return;
                }
                if let Some(ed) = &mut self.slots {
                    ed.sel = i;
                }
                if button == 3 {
                    self.slot_set(e, i, "");
                } else {
                    self.slot_open(e, i);
                }
            }
            _ => {}
        }
    }
}
