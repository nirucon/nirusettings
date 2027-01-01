# Changelog

## 0.27.0 (2027-01-01)

### Added

- Studio, Real-time shield (NIRUWM 0.60): **Shield the audio programs**
  (`[studio] shield`, on), **CPUs kept free** (`shield_cpus`: auto, off
  or a list such as 0,6; checked as NIRUWM reads it) and **Also leave
  alone** (`shield_exempt`, program names).
- Studio, While it is on (NIRUWM 0.60): **CPU at full speed**
  (`[studio] cpu_performance`, on): the energy preference performance, or
  the performance governor, while studio mode is on, put back afterwards.
- Bar: NIRUBAR 0.50's **buffer** module (studio mode's forced buffer and
  who decides it) in the module lists, the default bar after `xruns`, and
  its panel timeout.
- Studio: ML Studio (`ml-studio`) is in the default DAW classes
  (NIRUWM 0.60).

## 0.26.1 (2027-01-01)

### Fixed

- Keys: NIRUWM 0.59's `studio_buffer` action (switch studio mode's buffer
  between the record size and the play size) is in the action list.

## 0.26.0 (2027-01-01)

### Added

- Studio, While it is on (NIRUWM 0.59): **Play buffer**
  (`[studio] pipewire_quantum_play`, same as the record buffer by default)
  for listening and mixing, and **NIRUDAW chooses the buffer**
  (`[studio] daw_buffer`, on): NIRUDAW's PLAY and RECORD buffers apply
  while studio mode is on.

### Changed

- Studio: "PipeWire buffer" is now **Record buffer**: the size studio mode
  starts with and records at.

## 0.25.0 (2026-12-30)

### Added

- Studio, Xrun watch (NIRUWM 0.58): **Not counted for the first**
  (`[studio] xrun_grace_seconds`, 10, 0 to 120 s): xruns right after the
  watch starts or a driver changes its buffer are left out.

### Changed

- Studio, Automatic: **DAW programs** has `nirudaw` in its default list,
  as NIRUWM 0.58 does, so NIRUDAW turns studio mode on.

## 0.24.0 (2026-12-30)

### Added

- Studio (NIRUWM 0.57): **Ask for the charger on battery**
  (`[studio] battery_notice`, default on), and a new group **Xrun watch**:
  **Watch for audio dropouts** (`xrun_watch`, on), **Warn after more than**
  (`xrun_limit`, 3, 0 to 1000) and **Within** (`xrun_window_seconds`, 30,
  5 to 600 s). The warning shows in the bar's new `xruns` module.
- Bar modules (NIRUBAR 0.49): `awake` (who keeps the screen awake) and
  `xruns` (studio mode's audio dropouts) are known modules, in the NIRUX
  default list after `dnd`, with their panel timeouts.
- Appearance, Keyboard lighting (NIRUX 0.15.90): **Dark after no input**
  (`idle_off_minutes` in `~/.config/nirux/keyboard.toml`, 5 minutes, 0 to
  1440, 0 = never); the login screen uses the same value.

## 0.23.0 (2026-12-29)

### Added

- Window manager, Autostart (NIRUWM 0.56): how long autostart waits after
  a terminal (default 1000 ms), a browser or web app (2000 ms), Discord
  (3000 ms) and any other program (0 ms) before the next one starts
  (`[autostart] wait_terminal_ms`, `wait_browser_ms`, `wait_chat_ms`,
  `wait_other_ms`, 0 to 30000 ms; recipes use them too), and Wait after it
  for one program at login (`wait_after_ms` in `[[autostart.apps]]`).

## 0.22.0 (2026-12-23)

### Added

- A new section, **Terminal & login** (NIRUTERM 0.7, NIRUX 0.15.66):
  NIRUGREET, the login banner and the terminal greeting. The name style
  (RETRO, RUNES or TEXT) with a preview of each in a NIRUTERM window (`p`),
  the RETRO colours, the machine type (Auto, Workstation, Laptop, Server),
  a tagline, the login banner on or off and Show warnings, written for this
  machine through `nirux banner sync --no-password` (never synced); and
  the greeting of a new terminal window (Compact, Full, Off) in
  `~/.config/niruterm/config.toml`. It comes after System and has no number
  key, so 9 and 0 still open Key bindings and Extras.

### Fixed

- Bar modules: `vault` (NIRUVAULT, NIRUBAR 0.48) is a known module, in the
  default list as in NIRUX's example, and has its panel timeout.

## 0.21.0 (2026-12-20)

### Added

- System, LocalSend (NIRU Share 0.5 or newer): receive with LocalSend on or
  off, the name others see, which transfers are accepted (known devices
  directly, ask every time, known devices only), a PIN, the folder for
  received files, the largest transfer and HTTPS. They are written to
  `~/.config/nirushare/localsend.toml` and applied live
  (`nirushare localsend reload`); the settings under the switch show only
  while it is on. The schema is part of the release files (nirux-app).

## 0.20.1 (2026-12-20)

- The RETROMODE schema is part of the release files NIRUX installs (0.20.0
  was tagged but not released: its bundle check stopped on the new file).

## 0.20.0 (2026-12-20, not released)

### Added

- Appearance, RETROMODE (NIRUTERM 0.6 or newer): the profile Super+Ctrl+R
  opens (the last one, or C64), the scale (0 picks it from the screen
  height), the CRT look, music when it opens (off by default) and the SID
  folder. They are written to `~/.config/niruterm/retromode.toml`.

## 0.19.0 (2026-12-19)

### Added

- Window manager, Battery and power: *Power saver below*
  (`[battery] power_saver_below_percent`, 0 to 100 %, default 30, shown
  when the profile on battery is power-saver). On battery the laptop stays
  on balanced until the charge drops below it (NIRUWM 0.53).

### Changed

- Login screen style: `haxxrain-calm` (NIRULOGIN 0.8 or newer), the lock
  screen's rain, logo and clock, is the new default and first choice, as
  in NIRUX 0.15.46.
- Lock screen and screensaver: the `haxxrain-calm` help names the time
  away under the clock (NIRULOCK 0.51.0, NIRUSCREENSAVER 0.34.0).

## 0.18.2 (2026-12-19)

### Changed

- Lock screen *Layout* and Screensaver *Scene* show `haxxrain-calm` as the
  default, as NIRULOCK 0.50 and NIRUSCREENSAVER 0.33 have it (NIRUX
  0.15.45). The test fixtures follow the new example files.

## 0.18.1 (2026-12-18)

0.18.0 was tagged, but its release stopped: `nirux-app` did not name the
new schema. 0.18.1 is the same with that line.

### Added

- System, Updates: *Reload after an update* (`auto_reload` in
  `~/.config/nirux/update.toml`: unlock, idle or off) and *Idle minutes*
  (`auto_reload_idle_minutes`, 1 to 240, shown with idle). The desktop
  loads a NIRUX update installed over SSH or at night by itself, keeping
  every window (NIRUWM 0.52). Schema `nirux-update.toml`.

## 0.17.0 (2026-12-18)

### Added

- Studio, NIRUX AUDIO plugins, *Wood cheeks* also rebuilds the REAPER
  theme NIRUX Studio Wood in the new wood (walnut, ebony or none): after
  the file is written it runs `nirux-reapertheme sync-wood --quiet`
  (nirux-reapertheme 0.5), which writes only the NIRUX Studio Wood theme
  files and never touches REAPER; a running REAPER shows the new wood the
  next time the theme is loaded, and nirux-reapertheme says so in a
  notification. Open plugin windows follow at once, as before.
- The schema format's `optional` in an apply mode: its `run` program may
  not be installed (an extra), and is then skipped quietly instead of
  reported as "not applied yet".

## 0.16.0 (2026-12-16)

### Added

- Settings that belong to one lock layout or screensaver scene show only
  while it is chosen: the groups of ready, afkclock, board, noir, hacker,
  bbs, jussi, satie and the ascii layouts; in the Screensaver section the
  shuffle list, the photo settings, the clock scene's settings and each
  scene's group (also when the scene is in the shuffle list). A note at the
  end of the section counts the hidden ones; search still finds them.
- The schema format's `visible_when` (one condition or a list, `and`,
  conditions on another component's settings), checked against the other
  schemas; `preview_label`, `preview_since`, the `{file}` placeholder in
  `preview`, and `max` as the most characters of a string.
- Lock screen > Layout: *Preview* (`p`, also on a layout in the picker)
  runs `nirulock --preview --config-file FILE` with the settings as they
  stand: the lock screen in a normal window, never a real lock. An older
  NIRULOCK gets a message instead.
- Lock screen: the `ready` layout (NIRULOCK 0.49) and its *ready layout*
  group: *Colours* (`ready.palette`: theme, classic, amber, green, mono),
  *Border* (wide, narrow, off), *CRT look* (subtle, strong, off), *NIRUX
  logo*, *Show the time away*, *Banner* and *Real figures*.
- Lock screen: *Show the time away* (`show_afk`) for the layouts with a
  prompt block, and the existing variants made settable: *Scanlines* for
  ascii and ascii-cava and for hacker, hacker's *Boot sequence*, bbs's
  *Dial in* and *Call again every 5 minutes*, jussi's *Tune in again* and
  satie's *Load again* (NIRULOCK 0.49).
- Screensaver: the `ready` scene and shuffle choice (NIRUSCREENSAVER 0.32)
  with a *ready scene* group, and *Screensaver follows the lock's look*
  (`follow_lock`, off by default).

## 0.15.0 (2026-12-16)

### Added

- Bar > Power hogs: *Window*, *Clear below* and *Shown at least* settings
  for NIRUBAR 0.47's calmer `powerhog` icon (`window_seconds`, read from the
  old `sustain_seconds` too, `clear_percent`, `min_shown_seconds`), new
  defaults (80 % of one core, 2000 wake-ups a second, 120 s window).
- System > Weekly report: `~/.config/nirux/report.toml` (`enabled`,
  `notify`, `discord`) for `nirux report week` (NIRUX 0.15.34).
- Studio > NIRUX AUDIO plugins: *Wood cheeks* (`cheeks`: walnut, ebony or
  off) in `~/.config/nirux-audio/config.toml` (NIRUX AUDIO 0.25).
- Lock screen: the `afkclock` layout (NIRULOCK 0.48) and an *afkclock
  layout* group with *Clock style* (`afkclock.style`: vfd, amber, flip or
  accent) and *Show the time away* (`afkclock.afk`).
- Screensaver: the `afkclock` scene and shuffle choice (NIRUSCREENSAVER
  0.31) and an *afkclock scene* group with the same two settings.

## 0.14.1 (2026-12-15)

### Fixed

- The release bundle names the new System > Tips schema
  (`schema-nirux-tips.toml`) in nirux-app; the 0.14.0 release stopped at
  that check and was never published. Everything listed under 0.14.0 ships
  with 0.14.1.

## 0.14.0 (2026-12-15)

### Added

- Bar > Power hogs: enable, CPU and wake-up thresholds, sustain, interval
  and ignore list for NIRUBAR 0.46's `powerhog` module; `powerhog` is in the
  module lists and in the default list.
- Window manager > Meeting mode: "Meeting mode during calls" (on or off),
  the start and end waits, call apps, and apps that never count (NIRUWM
  0.51).
- System > Tips: NIRUX tips on or off, and how often (daily, weekly, after
  updates).
- The fixtures follow the merged NIRUWM and NIRUX example configs.

## 0.13.0 (2026-12-15)

### Added

- **NIRUX haxxrain calm** as a choice: the lock screen layout
  `haxxrain-calm` (NIRULOCK 0.46) and the screensaver scene
  `haxxrain-calm` (NIRUSCREENSAVER 0.29, also in the shuffle list): the
  haxxrain rain and chrome logo without the text gliding by, with the
  clock. Refused while an older program is installed.

## 0.12.0 (2026-12-15)

### Added

- **Workspaces in the bar** (NIRUBAR 0.45, `[bar.workspaces]`, group
  *Workspaces* on the Bar page): *Workspaces shown* (`show`: all,
  occupied, active or none), *Workspace labels* (`style`: numbers, retro,
  icons, words or roman) and *Animate the retro digits* (`animate`).
- **An icon per workspace** (`icons`): an editor with workspace 1 to 10
  that shows the glyph the bar draws for each entry. Left and Right go
  through the roles (web, ai, terminal, teams, outlook, mail, chat,
  filemanager, code, music) and a curated set of Nirufont icons, Return
  opens them as a list with a preview of each glyph, `e` types any
  Nirufont icon name or one glyph, Delete shows the number, `r` puts the
  default back. Names the bar cannot draw are refused (the role names map
  to the same icons as in NIRUBAR). No brand logos.
- **A word per workspace** (`words`): the same editor with one short word
  per workspace; an empty one shows the number.
- *Reopen closed windows* (`reopen.enabled`, NIRUWM 0.49) on the Window
  manager page, and the `reopen_closed` action (Super+Shift+T) in the key
  bindings.
- The schema key `editor` for a list setting (`workspaces-icons`,
  `workspaces-words`) and the pattern `wsicon`.

### Fixed

- The default bar modules (what reset and `nirux update` restore) include
  `dnd` after `mode`, as in NIRUX's and NIRUWM's example configuration. A
  test now checks the default against NIRUX's list.

### Changed

- Test fixtures refreshed from NIRUWM 0.49.2 and NIRUX 0.15.30.

## 0.11.0 (2026-12-14)

### Added

- **Idle and lock timing on battery** (NIRUWM 0.48): *Screensaver after*,
  *Lock after* and *Display off after* for a laptop on battery
  (`idle.screensaver_timeout_battery`, `idle.lock_after_screensaver_battery`,
  `idle.dpms_off_after_lock_battery`, defaults 15, 2 and 2), refused while
  an older NIRUWM is installed.

### Changed

- The AC defaults shown for *Lock after* and *Display off after* are 5
  minutes (NIRUWM 0.48), and the help says that display-off also follows a
  lock by hand and the last input at the lock screen.
- The *Show hostname* help of the lock and the screensaver says that the
  haxxrain look never shows the name.
- Test fixtures refreshed from NIRUWM 0.48 and NIRUX 0.15.28.

## 0.10.1 (2026-12-13)

### Added

- **NIRUX haxxrain**: the lock screen layout `haxxrain` (NIRULOCK 0.44) and
  the screensaver scene `haxxrain` (NIRUSCREENSAVER 0.27, also in the
  shuffle list), refused while an older program is installed.

## 0.10.0 (2026-12-13)

### Added

- **Work modes** in the Window manager section (NIRUWM 0.47): the *Work
  modes* group shows this computer's default (`niructl mode baseline show
  --json`: brightness, night light, volume, microphone, power profile, do
  not disturb, only what the computer has) with *Save current as this
  computer's default* (`niructl mode baseline save`, after a question),
  then each mode's default timer. Every built-in mode (Meeting, Focus,
  Strict focus, Studio, Evening, Present, Game) has a group with its own
  changes (`[modes.NAME]`: do not disturb, power profile, brightness or a
  brightness change, night light, volume or a volume change, microphone
  and its level, bar, studio mode, keep awake); unset keeps the built-in
  choice. *Your own modes* edits `[[modes.custom]]` (name, label, Nirufont
  icon, description and the same keys). An older NIRUWM is told to update.
- **Bar**: *Hidden in quiet modes* (`[bar] quiet_hide`), *Contextual
  modules* (`[bar.contextual]` headset, drives, recording, dictation,
  media) and *History graphs* (`[bar.history]` enabled, keep_hours), for
  NIRUBAR 0.44.
- **Notifications**: *Apps that pop up in a meeting* (NIRUNOTIFY 0.15
  `dnd_allow`), applied when NIRUNOTIFY starts again.
- Schema checks `workmode` and `nirufont` (docs/SCHEMA.md).

# NIRUSETTINGS 0.9.1 (2026-12-12)

- The "Hávamál stanza in runes" setting of the screensaver is offered from
  NIRUSCREENSAVER 0.26.0, the release that brought it (0.9.0 said 0.27).

# NIRUSETTINGS 0.9.0 (2026-12-12)

- **Nirufont.** The text font comes from NIRUKIT 0.11.0 (was 0.7.0): Nirufont
  Mono, then JetBrainsMono Nerd Font, JetBrains Mono and DejaVu Sans Mono, so
  the old fonts remain the fallback; the appearance `font.path` still wins.
  The pixel-font headings are unchanged.
- **Section icons**: every section in the list has its Nirufont icon
  (settings-appearance, settings-wm, settings-bar, settings-lock,
  settings-screensaver, settings-sound, settings-studio, settings-system,
  settings-keys, settings-extras; Solid for the selected one). Without
  Nirufont the list looks as before.
- The font settings say what an empty value means now (Nirufont Mono, then
  the old fonts); the bar's icon switch is labelled "Icons" (Nirufont or
  Nerd Font glyphs). There is no font chooser; the keys are unchanged.
- The README screenshots are taken again with Nirufont.
- Lock screen and Screensaver: **Hávamál stanza in runes** (`quote_runes`,
  NIRULOCK 0.43 and NIRUSCREENSAVER 0.27, on by default).

# NIRUSETTINGS 0.8.0 (2026-12-10)

- Key bindings: **binding modes**. The page lists every mode (NIRUWM's own
  resize mode and your own) with the key that enters it, its keys and the
  keys that leave it. **Add a binding mode** asks for its name, the key that
  enters it and the key that leaves it, and writes exactly what NIRUWM reads:
  `[[keys]] action = "mode NAME"` on the normal keys and `[[keys]] mode =
  "NAME"` with `action = "mode default"`. Return changes a mode (renaming an
  own one moves its keys along), **Add a key to this mode** adds one, Delete
  removes a mode with its keys (NIRUWM's own is switched off by releasing
  Super+Alt+R) and `r` brings NIRUWM's own back. A binding has a **Mode**
  field; a key in a mode is compared, replaced, released and restored only
  inside that mode, so `h` in the resize mode is no longer mistaken for a
  normal `h`.
- Fixed: NIRUWM's built-in resize keys (arrows, H/J/K/L, Escape, Return)
  were listed and edited as normal keys, because `niruwm --dump-config`
  leaves out their mode; changing one wrote a key without `mode` that NIRUWM
  then grabbed everywhere.
- Fixed: Home on a page that starts with a note (Key bindings) hung the
  window.
- Window manager > Brightness: **Dim below the backlight's floor**
  (`[brightness] dim_below_floor`, NIRUWM 0.45, on by default).
- Tests: the drift test checks the `[[keys]]` fields against NIRUWM's
  `RawBinding` exactly, the mode name rule, `mode default`, one key (no
  chord) in a mode, Escape and Return as the keys that leave a mode, and the
  built-in resize mode's keys (tests/upstream.txt also fetches
  `src/wm/keys.rs`). tests/xvfb.sh creates a mode, adds a key to it,
  switches the resize mode off and back and removes the mode.

# NIRUSETTINGS 0.7.0 (2026-12-10)

Every user-facing setting of NIRUX 0.15 is in NIRU Settings, and the tests
now compare the schemas with the real programs, so a new key turns CI red at
once.

- Bar: the **tabs** (NIRUBAR 0.40) and **remote** (0.41) modules, in the
  NIRUX default list as NIRUX ships it; **Mode module** (`mode_visibility`
  always|active), **Layout module icon** (`layout_icon` classic|per-layout,
  0.41.2); the **Remote panel** timeout in NIRUBAR's own file.
- Window manager: every NIRUWM 0.43 layout in **Start layouts** (bstack,
  bstack-horizontal, deck, grid, gaplessgrid) and in the `layout` action;
  **Scroll: glide time** and **Scroll: centre the column** (`[scroll]`).
- Key bindings: the actions NIRUWM 0.41 to 0.44 added, each checked the
  way NIRUWM parses it: `cfact`, `nmaster`, `master_ratio`, `resize`,
  `focus_dir`, `swap_dir`, `focus_window`, `close_window`, `tag_back`,
  `mark_set`, `mark_goto`, `mark_swap`, `mark_clear`, `mode`,
  `desktop_mode`, `scroll_center`, `scroll_consume`, `scroll_expel`,
  `scroll_width`.
- Lock screen: the **hifi**, **board** and **noir** layouts (NIRULOCK
  0.42), with **Board layout: Show meeting and track titles**
  (`[board] show_details`, off: private by default), **Flap sound**
  (`[board] flap_sound`) and **Noir layout: Rain sound** (`[noir]
  rain_sound`), all off by default. Screensaver: the **hifi**, **board** and
  **noir** scenes (NIRUSCREENSAVER 0.25), also in the shuffle list.
- Lock screen and Screensaver: **Spectrum source** (`spectrum_source`
  auto|niruauvi|cava) and **Spectrum motion** (`spectrum_smoothing`
  calm|balanced|direct).
- Tests: `tools/fetch-upstream.sh` downloads the components' example
  configurations and config sources (at the versions the NIRUX manifest pins,
  and at main); CI runs the schema tests against both, on every push and
  daily. New checks: every key an example sets or shows commented out is a
  setting (or listed with a reason), NIRUWM's layouts and NIRUBAR's must
  match the schema, and every enum the programs parse in a `match` has
  exactly those choices. The fixtures are only the offline fallback
  (`tools/refresh-fixtures.sh`).

# NIRUSETTINGS 0.6.2 (2026-12-10)

- Window manager, Battery and power: **Frugal mode stops the compositor**
  (`niruwm:battery.frugal_compositor`, NIRUWM 0.44). Off keeps transparency
  and shadows on battery while frugal mode still stops the bar's title
  scroll. On, the default, is the behaviour so far.

# NIRUSETTINGS 0.6.1 (2026-12-08)

0.6.0 was tagged but never published: its release check found the new
setting schemas missing from `nirux-app`, so NIRUX would not have staged
them. 0.6.1 names every schema.

- The search field (`/`) ranks with the suite's one search engine
  (`nirukit::search`, NIRUKIT 0.7.0), the one NIRULAUNCHER and NIRUPANEL
  use: words in any order, without regard to case or accents, exact and
  prefix matches first, a typo still found from three letters, the best
  match selected and its section first. It also finds the System switches.
  NIRUPANEL and the launcher list NIRUSETTINGS' settings with the same
  fields, so the same words give the same best setting everywhere.
- NIRUPANEL's search groups (`nirulauncher:panel.search`) include windows,
  commands, clipboard and notifications (NIRULAUNCHER 0.27.0; an older one
  ignores them).

- NIRUSETTINGS is the one place for every setting (phase 8a). A new
  **System** section (key 8) holds what used to be the Updates view (the
  installed release, the newest one, the component versions and the
  update actions) and NIRUX's own settings that needed a file edit or a
  `nirux` command until now:
  - NIRUNOTIFY (`nirunotify/config.toml`): corner, screen, width, margin,
    how many at once, the three times on screen, urgent ones during do not
    disturb, the While you were away card and its time, font size and file.
  - NIRULAUNCHER and NIRUPANEL (`nirulauncher/config.toml`): rank by use,
    width, rows, row height, padding, font size, window jump labels, the
    quick note file, the file search (on, folders, tool, most results,
    hidden files) and NIRUPANEL's modules, rows of apps, what its search
    finds and the computers module (rows, shown, left out).
  - Backup (`nirux/backup.toml`): how often, copies kept, what a copy holds,
    the largest file, the folder, and paths to keep or leave out.
  - Configuration snapshots (`nirux/snapshots.toml`), the fleet
    (`nirux/fleet.toml`), what `nirux sync` copies (`nirux/sync.toml`) and
    hardware video decoding in Helium (`nirux/browser.toml`).
  - Display profiles (`niruwm/displays.toml`): switch automatically and the
    profile at login.
  - `notices.auto_changes` (NIRUWM 0.42 or newer): whether NIRUX says on
    screen when it changes something by itself.
- **Switches** (`schema/switches.toml`, described in docs/SCHEMA.md) for
  what is a command rather than a key: the nightly update, the weekly
  checkup, the backup of this computer, hibernation (NIRUSLEEP), the NIRUX
  boot look, protected video and Microsoft 365 sign-in in Helium. Each
  shows its state from its status command; Return runs the other command
  in a terminal. `--get`, `--set ID on|off` and `--list` know them too.
- Appearance gets NIRUX keyboard lighting (`nirux/keyboard.toml`, all 41
  keys: on, follow the modes, games, the status lights and every look) and
  "Only these pictures" (`wallpaper.files`); Window manager gets frugal
  mode on battery (`battery.frugal`) and the workspace key going back and
  forth (`monitors.back_and_forth`).
- `nirusettings --show ID` opens the window, or raises the running one, at
  one setting, list or switch, selected. NIRUPANEL and the launcher use it
  for the settings their search finds.
- The section keys: 8 is System, 9 Key bindings and 0 Extras;
  `nirusettings updates` opens System.
- Lock screen > Look: the battery saver switch is called "Battery saver:
  simple look on battery"; the old label was cut off in a window 1100 px
  wide. A test keeps every label within 42 characters.

# NIRUSETTINGS 0.5.2 (2026-12-08)

- New switches (owner decision 2026-12-08): Screensaver > Behaviour has
  "Battery saver: dark scene on battery" (`battery_saver`, NIRUSCREENSAVER
  0.22.1 or newer) and Lock screen > Look has "Battery saver: simpler lock
  screen on battery" (`battery_saver`, NIRULOCK 0.39.1 or newer). Both are
  off by default, so the full screensaver scenes and lock screen look run
  on battery; on, they bring back the battery-saving look of frugal mode.
  The example fixtures carry the new key.

- The tests are hermetic: they read the built-in schemas only
  (`schema::builtin()`), so replacement schemas in
  `~/.local/share/nirusettings/schema` can no longer make them pass or
  fail. A new unit test covers the override folder itself (a parsing
  replacement is used, a broken one warns and the built-in one is kept).
  Nothing changes for users.

# NIRUSETTINGS 0.5.1 (2026-12-07)

- The bar's modules list offers `rootname` (NIRUBAR 0.38.0): the root
  window's name from a status script (`xsetroot -name`), with its panel
  timeout under Panel timeouts.

# NIRUSETTINGS 0.5.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open a help overlay with every key of the app, drawn from
  the same key table the keys are dispatched from (so the help and the
  keys cannot drift apart). `?` used to put a one-line summary in the
  status line; the overlay has all of it. `Esc`, `?`, `F1` or a click
  outside closes it; Up and Down scroll it in a small window.
- All earlier keys keep working: `/` and `Ctrl+F` search, `Ctrl+Q` and
  `Ctrl+W` quit, `q` quits from the section list, `u` and `Ctrl+Z` undo,
  `1` to `9` and `0` open a section, `i` and `x` install and remove an
  extra. As before, Ctrl and Alt do not change a key (Ctrl+Down moves
  like Down, Ctrl+R resets like r) and Shift does not change a named key
  that has no Shift meaning of its own. Esc closes the top layer as before (an editor, a picker, a form,
  the search), then goes to the section list.
- HiDPI: text, rows, the header, the search field and the sidebar follow
  the suite's scale (`NIRU_UI_SCALE`, `ui_scale` in
  `~/.config/niruwm/appearance.toml`, else `Xft.dpi`); at scale 1 nothing
  changes.
- An empty list says what to press: "No rules yet: press a to add one".
- A value that is refused reads "Could not change Gaps: REASON. Nothing
  was changed."

# NIRUSETTINGS 0.4.3

- Built on NIRUKIT 0.5.0 (was 0.1.0), the shared toolkit of the NIRUX GUI apps.
- Releases also publish the program, its desktop entry, icon and schema files as separate assets
  with `SHA256SUMS` over every asset and a `nirux-app` descriptor, so
  NIRUX can stage the app into a program generation and update it with
  zstd deltas. The prebuilt bundle and its `.sha256` are still published
  for older NIRUX installers; `tools/bundle.sh` builds and checks both and
  packs the bundle with normalised file modes.

# NIRUSETTINGS 0.4.2

- The window toolkit (canvas, text, pixel font, theme, window and event
  loop) now comes from NIRUKIT 0.1.0, the crate shared by the NIRUX GUI
  apps, instead of a copy of its own. A fix there reaches every app at
  once. The window looks the same pixel for pixel (checked with golden
  images in three themes).

# NIRUSETTINGS 0.4.1

- **Lock screen, Layout**: `jussi`, a 1950s radio broadcast with Jussi
  Björling and O helga natt (NIRULOCK 0.35.0). It is refused while an
  older NIRULOCK is installed.

# NIRUSETTINGS 0.4.0

Login screen.

- **Appearance, Login screen**: the NIRU Login style (ascii, classic,
  chrome, deck or studio; default ascii) and the login wallpaper, kept in
  NIRUX's `~/.config/nirux/login.toml`. The chrome, deck and studio looks
  need NIRULOGIN 0.4.0; with an older one installed they are refused,
  because it would show ascii for them.
- `p` on the style (or on a choice in its picker) shows NIRU Login in a
  window with `nirulogin --preview --style NAME`: no greetd, no sign-in, no
  power actions, no change to the session's keyboard.
- Apply runs `nirux login sync --no-password` (NIRUX 0.12.418), which
  writes `/etc/nirulogin/theme.toml` through the one exact sudo grant NIRUX
  installs for it. Without the grant (an older NIRUX) the next
  `nirux update` applies it. The look changes the next time the login
  screen starts.
- Tests: `tests/login.rs` (schema, validation, the NIRULOGIN 0.4 gate and
  Apply with stand-ins) and the login style in `tests/xvfb.sh`.

# NIRUSETTINGS 0.3.1

Prebuilt.

- Every release now carries a prebuilt x86_64 Linux bundle,
  `nirusettings-VERSION-x86_64-linux.tar.gz` with its `.sha256`. It is built on
  Debian 12 and needs glibc 2.36 or newer (Debian 12 and 13, Arch, Void
  glibc). NIRUX installs it in seconds instead of building with cargo.
- `./install.sh --prebuilt DIR` installs an unpacked bundle after checking
  every file against its MANIFEST, with the same files and steps as before.
  Plain `./install.sh` still builds from source.
- `tools/bundle.sh` makes the bundle; the release workflow runs it for
  every tag.

# NIRUSETTINGS 0.3.0

- **Studio** is a section of its own (7): NIRUWM's studio mode for
  recording with a DAW. Automatic: Turn on with a DAW (on by default from
  NIRUWM 0.38) and the DAW programs (the default list is NIRUWM's eight:
  REAPER, Bitwig Studio, Ardour, Carla, Qtractor, Renoise, LMMS, Zrythm;
  it said only REAPER before). While it is on: screensaver and lock, Do
  Not Disturb, the compositor, the power profile on mains, and new for
  NIRUWM 0.38 the power profile on battery (keep), the PipeWire buffer
  (256 samples, or keep) and sample rate (keep), and opaque DAW windows.
  The studio settings left Window manager.
- **Realtime status** in Studio, read in the background from
  `reaper-suite --tune-status --json` (reaper-suite 1.1): realtime now
  and how, the session's limits and groups, every check with what it waits
  for (log in again, restart), what is missing, when it was tuned, and
  `reaper-suite --tune` in a terminal (Return on the Tune row or on a
  missing item); the status is read again afterwards. Without reaper-suite
  the section offers `nirux extras install reaper-suite`, and an older one
  is told to update. `NIRUSETTINGS_REAPER_SUITE` names another program
  (tests).
- Sections: Key bindings is now 8, Extras 9 and Updates 10; `0` opens the
  tenth section (keys and `nirusettings 0`), and `nirusettings studio`
  (also `daw`, `realtime`) opens Studio.
- Extras lists reaper-suite.

# NIRUSETTINGS 0.2.1

- Bar defaults follow NIRUWM 0.37.18 and NIRUBAR 0.35: the window title is
  on, quick panels close after 6 seconds, and the default module list has
  `weather` before the clock instead of `agent`, `dnd` and `quicksettings`.

# NIRUSETTINGS 0.2.0

- Lock screen, Layout has `hacker` (the NIRUX intrusion console, NIRULOCK 0.34).
- **Scratchpads 1 to 9**: Window manager, Scratchpads shows the default
  scratchpad and all nine slots with their keys (Super+Alt+N shows or hides
  one, Super+Alt+Shift+N sends a window there), what each holds, its
  program, window class and size. A program is picked from the installed
  ones (the XDG desktop files, with icons) or typed, and the class NIRUWM
  needs is filled in: the program's own class option when it has one
  (a terminal program runs in the terminal as
  `niruterm --class scratch-btop -e btop`), else
  `sh -c "exec PROGRAM" --class CLASS` with the real class from the desktop
  file's StartupWMClass or the list of NIRUX programs; a guessed class is
  marked, and the class can be typed. Delete clears a slot.
- **Programs at login** (`[[autostart.apps]]`): workspace, program and the
  class autostart waits for; add from the installed programs, edit, remove,
  reorder (Shift+Up/Down).
- **Window rules** (`[[rules]]`): class, workspace, floating, centred, on
  every workspace and opacity, per program, in order (the first match wins).
  Workspaces are shown and typed from 1 and written from 0, as NIRUWM reads
  them; NIRUWM's warning about a rule one workspace off is shown.
- **Key bindings can be changed**: change the keys (type them, or press the
  combination) or the action (picked from every NIRUWM action), add one,
  remove one (a built-in binding is released with `unbind`), or put
  NIRUWM's own back with `r`. Saving on a key that is already bound asks
  first; a binding that is the same physical key as another on the current
  keyboard layout (Super+/ and Super+7 on a Swedish keyboard) is marked and
  explained, as NIRUWM warns. NIRUWM's built-in table comes from
  `niruwm --dump-config`, and `niruwm --check-config` checks every change.
- **Screensaver preview**: `p` on the scene, in the scene picker or in the
  shuffle list runs `niruscreensaver --preview SCENE`, and a Preview row
  follows the scene.
- **NIRUBAR's own file** (`~/.config/nirubar/config.toml`): the weather
  place and refresh, the focus timer (length, sound, Do Not Disturb), the
  calendar (refresh, days ahead, next event in the bar) and how long each
  of the 39 panels stays open: 49 settings, 273 in all.
- The schema format has lists of tables (`[[table]]` with
  `[[table.field]]`, documented in docs/SCHEMA.md) and a `preview` command
  for a setting. A list is edited one entry at a time in a form and checked
  as a whole before it is written; entries nobody touched keep their
  comments and place, and a save the component refuses brings the form back.
- The command line takes lists too: `--get` (one inline table per line),
  `--set ID '[{...}]'`, `--add ID FIELD=VALUE...`, `--remove ID WHICH` and
  `--reset ID`; `--list` shows them.
- What a checker accepts but warns about is shown after the save.
- The scratchpad settings have a group of their own.

# NIRUSETTINGS 0.1.1

- The new lock screens and screensaver scenes can be picked: Lock screen,
  Layout has `attract` (NIRUX RAID, NIRULOCK 0.31), `satie` (Erik Satie
  loading from tape, 0.32) and `bbs` (NIRUX BBS, 0.33); Screensaver, Scene
  and the shuffle list have `c64` and `c64-sid` (NIRUSCREENSAVER 0.19). A
  choice newer than the installed program is refused, as before.
- Every schema checked against the current programs: 224 settings (was
  168). New: the lock screen and screensaver `[palette]` colours and the
  screensaver rune font; appearance colours (surface, selected, success,
  disabled), font size and path, spacing and focus width; the meeting,
  volume limit and dictation sounds and the notification sound exclusions;
  bar tags, battery, network, wifi and weather position; window manager
  brightness device, swallowing lists, autostart, scratchpad command,
  studio mode and battery and power settings; NIRUSETTINGS in Extras.
- An empty power profile (`""`, the same as keep) is no longer shown as
  invalid.
- A new file's header comment stays above the first setting written to it
  (it ended up below).

# NIRUSETTINGS 0.1.0

The first release: the settings of the NIRUX desktop in one retro window,
as an extra.

- 168 settings in six sections, generated from schema files written from
  the components' own parsers: Appearance (theme with swatches, fonts,
  wallpaper, reduced motion, colour overrides), Window manager (gaps,
  borders, master share, workspaces and start layouts, swallowing,
  scratchpad, picture in picture, programs, night light), Bar (modules and
  their order, edge, height, transparency, presenting, labels, title,
  clock), Lock screen (NIRULOCK 0.30: the demo layout, pause music on and
  shuffled), Screensaver (the NIRUIDLE timers and NIRUSCREENSAVER) and Sound
  (the NIRUX event sounds).
- Key bindings (read only, searchable), Extras (install, update and remove
  in a terminal) and Updates (versions, `nirux update` in a terminal).
- Search across everything, a modified marker, the source of every value
  (file or default), reset, undo, hover help, keyboard and mouse.
- Safe writes: schema checks, `toml_edit` edits that keep comments and
  order, the real `niruwm --check-config` and `nirubar --check-config` on a
  candidate before anything is written, a backup once per session, atomic
  replacement, and changes by others kept and shown.
- Applied live with `niructl reload` (NIRUWM, NIRUBAR, the appearance);
  NIRUIDLE and the sounds reread their files; the lock screen and the
  screensaver read theirs at the next start, and the window says so.
- The command line: `--list [--json]`, `--get`, `--set`, `--reset`,
  `--schemas`; one window (a second start raises it and opens a section).
- The schema format is documented in docs/SCHEMA.md and the files are
  installed for NIRULAUNCHER to read.
- First frame 12 to 30 ms, about 6 MB resident, no CPU while idle.
