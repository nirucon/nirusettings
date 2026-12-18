# The NIRUSETTINGS schema format

Every setting NIRUSETTINGS shows is described in a schema file: one TOML
file per component, in [`schema/`](../schema). The window, the search, the
checks and `nirusettings --list` are all generated from these files, so a
new setting is a schema edit and nothing else. Other programs (NIRULAUNCHER)
can read the same files: `install.sh` puts them in
`~/.local/share/nirusettings/schema/`.

This is format 1.

## Where the files are read from

1. `$NIRUSETTINGS_SCHEMA_DIR/NAME.toml`, when that variable is set, else
   `$XDG_DATA_HOME/nirusettings/schema/NAME.toml`
   (`~/.local/share/nirusettings/schema/`). `install.sh` writes the files of
   the installed version there, and replaces them at every install.
2. The copy built into the binary, when the file above is missing or has a
   problem. `nirusettings --schemas` lists the files in use and the problems.

The built-in files are `niruwm.toml`, `nirux-appearance.toml`,
`nirubar.toml`, `nirubar-own.toml` (NIRUBAR's own
`~/.config/nirubar/config.toml`), `nirulock.toml`, `niruidle.toml`,
`niruscreensaver.toml`, `nirux-sounds.toml`, `nirulogin.toml`,
`nirux-keyboard.toml`, `niruwm-displays.toml`, `nirunotify.toml`,
`nirulauncher.toml`, `nirux-backup.toml`, `nirux-snapshots.toml`,
`nirux-fleet.toml`, `nirux-sync.toml`, `nirux-tips.toml`, `nirux-update.toml`, `nirux-report.toml`, `nirux-browser.toml` and `nirux-audio.toml`, in the
order their settings are listed.
`extras.toml` describes the extras for the Extras view, and
`switches.toml` the switches (see below).

## A schema file

```toml
format = 1                         # this format
component = "nirulock"             # a short id, used in setting ids
name = "NIRULOCK"                  # shown in the window
file = "niruui/lock.toml"          # relative to $XDG_CONFIG_HOME (~/.config)
new_file = "# NIRULOCK settings\n" # the start of the file when it is created
binary = "nirulock"                # the program (for its --version)
check = [["niruwm", "--check-config"]]  # optional checkers, see below
check_links = ["nirubar"]          # more paths the checkers read
apply = "next"                     # the default apply mode of the settings

[modes.next]                       # one table per apply mode
says = "takes effect the next time the screen locks"
live = false                       # true: the change is visible at once
# run = ["niructl", "reload"]      # optional: run after every write
# optional = true                  # run's program may be missing (an extra):
#                                  # then it is skipped quietly

[[setting]]
key = "pause_music.track_seconds"  # dotted path in the file
type = "int"
min = 5
max = 3600
step = 10                          # what + and - add
unit = "s"
default = 180                      # what the component uses when the key is absent
section = "Lock screen"
group = "Pause music"
label = "Seconds per SID tune"
help = "Unless the HVSC Songlengths.md5 knows the length."
```

Several schema files may describe the same configuration file (NIRUWM,
NIRUBAR and NIRUIDLE all live in `niruwm/config.toml`). Their checkers are
all run for every change to that file.

## Setting keys

| Key | Meaning |
|---|---|
| `key` | The dotted key path: `gap`, `bar.position`, `sounds.system.lock`. A setting's id is `component:key`. |
| `aliases` | Other names the component accepts for the same key in the same table (`["title"]` for `bar.show_title`). A change is written to the name the file already uses, never as a second key. |
| `type` | `bool`, `int`, `float`, `enum`, `string`, `path`, `colour` (6 hex digits) or `list`. |
| `label`, `help` | The name in the list and one line of help (shown under the list and on hover). |
| `section` | One of `Appearance`, `Window manager`, `Bar`, `Lock screen`, `Screensaver`, `Sound`, `Studio`, `System`. |
| `group` | A heading inside the section. |
| `default` | The value the component uses when the key is absent. Required unless `optional`. It is checked against the setting's own rules. |
| `optional` | The key may be absent with no default ("unset"). Clearing the value removes the key. |
| `min`, `max`, `step`, `unit` | Numbers: the allowed range, what + and - change, and a unit shown after the value. For a `string`, `max` is the most characters it may have. |
| `choices` | Enums and lists of enums: a list of values (`["top", "bottom"]`) or of tables `{ value = 1, label = "numbers", help = "..." }`. Values may be strings or numbers. |
| `choices_from` | Choices read at run time instead: `themes` (NIRUWM's built-in themes and `~/.config/niruwm/themes/*.toml`). |
| `item` | Lists: `string` (the default) or `enum` (each item one of `choices`). |
| `unique`, `ordered` | Lists: every item at most once; the order matters. A unique list of enum items gets the list editor (Space switches an item, Shift+Up/Down moves it). |
| `min_items`, `max_items` | Lists: how many items. |
| `split` | Lists typed as text: `comma` (`clock, photos`) or `words` (a command line, with "double quotes" around a word with spaces; never run by a shell). |
| `pattern` | A named check of text: `nonempty`, `hhmm` (07:30), `hex`, `btaddr` (AA:BB:CC:DD:EE:FF or empty), `strftime` (a date format the bar can print), `theme` (a NIRUWM theme name), `word`. |
| `apply` | The apply mode of this setting, when not the file's default. |
| `since` | The version of the component that first reads the key (`"0.30"`). The window marks the setting while an older version is installed; older versions ignore unknown keys. |
| `also_set` | Other keys written with this one, every time: `{ "bar.follow_default_modules" = false }` keeps `nirux update` from replacing a module list you arranged. |
| `no_reset` | No reset to the default (NIRUX writes a better value than the component's built-in default, such as its own terminal). |
| `read_only` | Shown, never changed. |
| `preview` | A command that shows a value without choosing it, an argument list in which `{value}` is the value: `["niruscreensaver", "--preview", "{value}"]`. `{file}` is the setting's file as it stands in the window, with the previewed value, written to a private file of its own (`$XDG_RUNTIME_DIR/nirusettings-preview-USER/COMPONENT.toml`): `["nirulock", "--preview", "--config-file", "{file}"]`. `p` runs it for the setting, the highlighted choice in the picker or the highlighted item of a list, and a Preview row follows the setting. |
| `preview_label` | The words of the Preview row (default "Preview: show the *label* now"). |
| `preview_since` | The version of the program that first has the `preview` command (`"0.49"`). With an older one installed, `p` says so instead of running it. |
| `visible_when` | Show the setting only when a condition holds, so the settings of one layout or scene stay hidden while another one is chosen. A table `{ key = "layout", in = ["ready"] }` or a list of them (any one holding is enough). `key` is a setting of the same schema, or of `component` when given (`{ component = "niruscreensaver", key = "scene", in = ["board"] }`); `in` lists values from its choices (`true`/`false` for a bool). A list setting holds when one of its items is in `in`. `and = { ... }` adds a condition that must hold as well: `{ key = "shuffle", in = ["ready"], and = { key = "scene", in = ["shuffle"] } }`. The value in effect counts (the default when the file has none). Hidden settings are still found by search and kept as they are; a note at the end of the section says how many are hidden. Schemas without it behave as before; a condition that names a missing setting or value is reported as a warning. |
| `editor` | Lists: a dedicated editor with one entry per workspace. `workspaces-icons` shows workspace 1 to 10 with the glyph each entry draws (a role such as `web` or `teams`, a Nirufont icon name or one glyph; Left/Right go through the offered names, Return picks one from a list with previews, `e` types one), `workspaces-words` one word each. An empty entry is the workspace number. |

## Lists of tables

Some settings are a list of tables in the file: `[[scratchpad.slot]]`,
`[[autostart.apps]]`, `[[rules]]`, `[[keys]]`. A schema describes one
with a `[[table]]` and its `[[table.field]]`s:

```toml
[[table]]
key = "rules"                      # the dotted key of the array of tables
label = "Window rules"
help = "What happens to a window when it first opens, by its class."
section = "Window manager"         # or "Key bindings"
group = "Window rules"
item = "rule"                      # what one entry is called
ordered = true                     # the order matters: Shift+Up/Down moves one
editor = "rules"                   # optional: a dedicated editor, see below

[[table.field]]
key = "class"
type = "string"
pattern = "nonempty"
required = true                    # every entry must have it
program = "class"                  # filled in by the program picker
label = "Window class"

[[table.field]]
key = "workspace"
type = "int"
min = 0                            # in the file's numbers
max = 31
offset = 1                         # shown and typed from 1, written from 0
label = "Workspace"
```

| Table key | Meaning |
|---|---|
| `key`, `label`, `help`, `section`, `group` | As for a setting. `section` may also be `Key bindings`. |
| `item` | The word for one entry: `slot`, `program`, `rule`, `binding`. |
| `ordered` | The order of the entries matters (shown and moved). |
| `max_items` | At most this many entries. |
| `id_field` | A field no two entries may share (a slot number). |
| `slots` | `[1, 9]`: every value of the id field is shown, set or not (scratchpad slots). |
| `editor` | `scratchpad` (the program picker fills in a command NIRUWM can recognise, with a window class row), `autostart` and `rules` (the program picker fills in the command and the class), `keys` (the Key bindings view), `modes` (the binding mode form of that view). |
| `apply`, `since` | As for a setting. |

A field takes the setting keys `key`, `type`, `label`, `help`, `default`,
`min`, `max`, `step`, `unit`, `choices`, `item`, `unique`, `min_items`,
`max_items`, `split`, `pattern` and `read_only`, and:

| Field key | Meaning |
|---|---|
| `required` | Every entry must have it. A field that is not required may be unset (Delete in the form). |
| `offset` | Added to a stored number when it is shown or typed: NIRUWM's rule workspaces count from 0 in the file and from 1 everywhere else. `min` and `max` are the file's numbers. |
| `program` | `command` or `class`: what the program picker fills in. |

More patterns check fields of key bindings: `keys` (modifiers and a key as
NIRUWM reads them, `super+shift+t`), `action` (an action NIRUWM knows, with
the argument it needs), `mode` (the binding mode a key belongs to: empty or
`default` for the normal keys, else a mode name) and `modename` (a mode's
own name: lower-case letters, digits, `-` and `_`, at most 32, not
`default`). Work modes (NIRUWM 0.47's `[[modes.custom]]`) use `workmode`
(1 to 24 of a-z, 0-9 and `-`, not a built-in mode such as `focus` or
`default`) and `nirufont` (a Nirufont icon name such as `mode-focus`). The bar's
workspace icons use `wsicon`: empty, a role name (`web`, `ai`, `terminal`,
`teams`, `outlook`, `mail`, `chat`, `filemanager`, `code`, `music` and
their other names), a Nirufont icon name or one non-ASCII glyph.

The editor `modes` is a form over the same `[[keys]]` list, not a list of
its own (the command line leaves it out): its fields `name`, `entry` and
`exit` become the binding that enters the mode (`action = "mode NAME"`)
and a key of the mode that leaves it (`action = "mode default"`).

The window edits a list one entry at a time in a form: nothing is written
until Save, then the whole list is checked against the schema and by the
component before it is written, and an entry nobody touched keeps its
comments and its place in the file. A changed entry is edited key by key,
so its own comments stay too; the comments above the first entry stay above
the list. A save the component refuses brings the form back as it was.

On the command line a list is `component:key` like a setting:
`--get` prints one inline table per line as the file holds it (with the
numbers the window shows in a comment where they differ), `--set ID
'[{ ... }, ...]'` replaces the whole list (in the file's numbers), `--add
ID FIELD=VALUE...` adds an entry (in the window's numbers; an entry with the
same id is replaced), `--remove ID WHICH` removes one by its id, its first
field or its place, and `--reset ID` removes the whole list.

## Switches

Some settings are not a key in a file but a command: the nightly update is
`nirux autoupdate enable` and `disable`, the boot look `nirux boot on` and
`off`. They are described in `switches.toml` (built in, and replaced by a
parsing file of that name in the override folder, like the schemas):

```toml
format = 1

[[switch]]
id = "nirux:autoupdate"              # component:name, as setting ids
section = "System"                   # a settings section
group = "Updates"                    # the heading it shows under
label = "Nightly update"
help = "One line of help."
status = ["nirux", "autoupdate", "status"]   # asked when the section opens
on_when = ["Nightly update: yes"]    # the first line of its output contains one: on
on = ["nirux", "autoupdate", "enable"]
off = ["nirux", "autoupdate", "disable"]
```

Every command is an argument list, never run by a shell. The window asks
all switches at once in the background when the section opens, and shows
each one's state with the first line its status printed. Return, Space or
a click runs the other command in a terminal after a question, since it
may ask for a password, and asks again afterwards.
`nirusettings --get ID` prints on, off or unknown with that line,
`nirusettings --set ID on|off` runs the command in the terminal it was
started from, and `--list` shows the switches with the type `switch`.

## Checking and writing

A change is checked three times before the file is replaced:

1. Against the schema (type, range, choices, pattern, list rules). The
   window and `--set` refuse anything else.
2. The edit itself: the file is parsed with `toml_edit`, only the keys
   involved change (comments, order and every other line stay), and the
   result must parse and hold the new value.
3. By the components, when installed: each `check` command runs with
   `XDG_CONFIG_HOME` pointing at a temporary folder that holds the
   candidate file at its place, the real files next to it (linked) and the
   `check_links`. Exit status 0 means accepted. NIRUWM and NIRUBAR refuse a
   whole file for one unknown key or bad value, so their own
   `--check-config` decides.

Then the old file is kept once per session as `FILE.bak`, the new one is
written to a temporary name, flushed and renamed over the old one (its
permissions are kept), and the apply mode's `run` command is started.

Every write starts again from the file on disk, so a change somebody else
made meanwhile (NIRUWM saves layouts into its file) is kept.

## Tests

`tests/schemas.rs` compares the schemas with the real programs, in both
directions:

- Every schema key exists in the component's example configuration or
  source, a value set there passes the schema's checks, and the default is
  what the example sets (a short list of deliberate differences is named in
  the test).
- Every key a component's example sets or shows commented out
  (`# key = value`) is a setting, or is listed in `NOT_SETTINGS` with the
  reason NIRU Settings leaves it out. A new key in a component therefore turns
  the test red until the schema has it.
- Lists the programs define are compared as lists: the bar modules
  (NIRUBAR's catalogue), the panel timeouts, NIRUWM's layouts and actions,
  the fields of NIRUWM's lists of tables, and every enum setting whose
  program parses the value in a `match` (the arms are the choices).

The component files come from `tools/fetch-upstream.sh DIR [pinned|main]`
(the list is `tests/upstream.txt`): `pinned` downloads each component at the
version the NIRUX manifest pins, `main` at its main branch. CI runs the test
against both, with `NIRUSETTINGS_UPSTREAM=DIR` and
`NIRUSETTINGS_REQUIRE_UPSTREAM=1` (a missing file fails), on every push and
once a day, so drift shows at once. Locally the tests read checkouts next to
this one (`../niruwm`, ...) when they exist, else the copies in
`tests/fixtures/` (refresh them with `tools/refresh-fixtures.sh DIR`).
