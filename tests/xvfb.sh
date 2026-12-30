#!/bin/sh
# X11 end-to-end checks in a private Xvfb with HOME and every XDG directory
# in a temporary folder, so no real configuration is ever read or written.
# NIRUX's own example files are the starting configuration; stand-ins for
# niructl, niruwm, nirubar, nirulock, nirux and the terminal log what they
# are asked (the niruwm stand-in refuses gap = 99, like a real check would
# refuse a bad value). Checked: the command line, first frame, memory, idle
# CPU, keys (step, undo, reset, toggle, search, editor, picker, the module
# list), that only the touched lines change and comments stay, the backup,
# niructl reload, a new file, extras in a terminal, a second start raising
# the first, a change made by someone else, hover, the live theme, quit;
# the lists of tables (scratchpad slots from the program picker, autostart,
# window rules with their 0-based workspaces, a save NIRUWM refuses), key
# bindings (change, add, conflicts, the same physical key on a Swedish
# layout, remove, restore), binding modes (create one with its entry and
# exit key, a key in it, switch NIRUWM's resize mode off and back, remove
# one), the screensaver preview, NIRUBAR's own file
# the Studio section with reaper-suite's realtime status (a stand-in), the
# System section with its switches, the bar's workspace icons and words
# editors, and --show.
#
#   tests/xvfb.sh PATH/TO/nirusettings [DISPLAY_NUMBER]
#
# With NIRUSETTINGS_SHOTS=DIR it also takes the README screenshots.
set -eu
BIN=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
HERE=$(cd "$(dirname "$0")/.." && pwd)
N=${2:-}
if [ -z "$N" ]; then
    N=$((70 + $$ % 20))
    while [ -e "/tmp/.X$N-lock" ]; do N=$((N + 1)); done
fi
D=:$N
SB=$(mktemp -d)
PIDS=""
cleanup() {
    if [ -n "${NIRUSETTINGS_TEST_LOG:-}" ] && [ -f "$SB/err" ]; then cp "$SB/err" "$NIRUSETTINGS_TEST_LOG"; fi
    for p in $PIDS; do kill "$p" 2>/dev/null || true; done
    rm -rf "$SB"
}
trap cleanup EXIT INT TERM
fail() { echo "FAIL: $*" >&2; grep -v 'trace|frame\|trace|fps\|trace|hover' "$SB/err" 2>/dev/null | tail -15 >&2 || true; exit 1; }

export HOME="$SB/home" XDG_CONFIG_HOME="$SB/config" XDG_DATA_HOME="$SB/data" \
    XDG_DATA_DIRS="$SB/sysdata" XDG_CACHE_HOME="$SB/cache" XDG_STATE_HOME="$SB/state" \
    XDG_RUNTIME_DIR="$SB/run"
C="$XDG_CONFIG_HOME"
mkdir -p "$HOME" "$C/niruwm/themes" "$C/niruui" "$C/nirux" "$XDG_DATA_HOME" \
    "$XDG_CACHE_HOME" "$XDG_STATE_HOME" "$XDG_RUNTIME_DIR" "$SB/bin"
chmod 700 "$XDG_RUNTIME_DIR"
unset DBUS_SESSION_BUS_ADDRESS WAYLAND_DISPLAY NIRUSETTINGS_ROOT || true
export PATH="$SB/bin:$PATH"
F="$HERE/tests/fixtures"
cp "$F/nirux-config.example.toml" "$C/niruwm/config.toml"
sed -i 's/^theme = .*/theme = "niru-forest-vigil"/' "$C/niruwm/config.toml"
cp "$F/nirulock-config.example.toml" "$C/niruui/lock.toml"
cp "$F/nirux-sounds.example.toml" "$C/nirux/sounds.toml"
printf 'background = "101820"\nforeground = "e0e6ea"\nmuted = "8a99a6"\nborder = "2a3a48"\nfocus = "f2a65a"\n' > "$C/niruwm/themes/my-own.toml"
# Installed programs for the program picker: a NIRUX program with its class
# in the desktop file, a terminal program, one whose class is a guess.
mkdir -p "$XDG_DATA_HOME/applications" "$SB/sysdata/applications"
printf '[Desktop Entry]\nType=Application\nName=NIRUNOTE\nExec=nirunote %%F\nIcon=nirunote\nStartupWMClass=nirunote\n' > "$XDG_DATA_HOME/applications/nirunote.desktop"
printf '[Desktop Entry]\nType=Application\nName=NIRUFM\nExec=nirufm %%U\nStartupWMClass=nirufm\n' > "$XDG_DATA_HOME/applications/nirufm.desktop"
printf '[Desktop Entry]\nType=Application\nName=btop++\nExec=btop\nTerminal=true\n' > "$SB/sysdata/applications/btop.desktop"
printf '[Desktop Entry]\nType=Application\nName=Thunderbird\nExec=thunderbird %%u\nStartupWMClass=thunderbird\n' > "$SB/sysdata/applications/thunderbird.desktop"
printf '[Desktop Entry]\nType=Application\nName=GIMP\nExec=gimp-2.10 %%U\n' > "$SB/sysdata/applications/gimp.desktop"
printf '[Desktop Entry]\nType=Application\nName=Hidden\nExec=hidden\nNoDisplay=true\n' > "$SB/sysdata/applications/hidden.desktop"

# Stand-ins. Each logs its arguments.
stand() { # NAME BODY
    printf '#!/bin/sh\necho "$0 $*" >> "%s/calls.log"\n%s\n' "$SB" "$2" > "$SB/bin/$1"
    chmod +x "$SB/bin/$1"
}
stand niructl 'case "$1 $2 $3" in
"mode baseline show") if [ -f "'"$SB"'/baseline-saved" ]; then echo "{\"saved\":true,\"path\":\"x\",\"brightness\":{\"eDP-1\":60},\"night_light\":{\"on\":false,\"kelvin\":null,\"schedule\":null},\"volume\":45,\"mic_level\":70,\"mic_muted\":false,\"power_profile\":\"balanced\",\"dnd\":\"off\"}"; else echo "{\"saved\":false,\"path\":\"x\"}"; fi; exit 0 ;;
"mode baseline save") : > "'"$SB"'/baseline-saved"; echo "Saved this computer'"'"'s default"; exit 0 ;;
esac
case "$1" in
keys) echo "{\"entries\":[{\"keys\":\"super+Return\",\"label\":\"Super+Return\",\"description\":\"Open the terminal\",\"group\":\"Programs\",\"source\":\"default\"},{\"keys\":\"super+t\",\"label\":\"Super+T\",\"description\":\"Tile layout\",\"group\":\"Layouts\",\"source\":\"default\"}]}" ;;
esac; exit 0'
stand niruwm 'case "$1" in
--version) echo "NIRUWM 0.37.15" ;;
--dump-config) printf "[[keys]]\nkeys = \"super+Return\"\naction = \"terminal\"\n\n[[keys]]\nkeys = \"super+t\"\naction = \"layout tile\"\n\n[[keys]]\nkeys = \"super+slash\"\naction = \"launcher_keys\"\n\n[[keys]]\nkeys = \"super+7\"\naction = \"tag 7\"\n\n[[keys]]\nkeys = \"super+alt+r\"\naction = \"mode resize\"\n\n[[keys]]\nkeys = \"h\"\naction = \"resize left\"\n\n[[keys]]\nkeys = \"Escape\"\naction = \"mode default\"\n" ;;
--check-config) grep -q "^gap = 99" "$XDG_CONFIG_HOME/niruwm/config.toml" && { echo "Invalid geometry or empty command" >&2; exit 1; }
  grep -q "^class = \"refuseme\"" "$XDG_CONFIG_HOME/niruwm/config.toml" && { echo "rules: refuseme is not welcome" >&2; exit 1; }
  grep -q "^workspace = 2$" "$XDG_CONFIG_HOME/niruwm/config.toml" && echo "niruwm: warning: the rule for \"x\" has workspace = 2" >&2
  test -f "$XDG_CONFIG_HOME/niruwm/themes/my-own.toml" || { echo "themes not linked" >&2; exit 1; }
  echo "Configuration OK" ;;
esac'
stand nirubar 'case "$1" in --version) echo "NIRUBAR 0.34.2" ;; --check-config) echo "Configuration OK" ;; esac'
stand nirulock 'echo "NIRULOCK 0.29.0"'
stand niruterm 'exit 0'
stand niruscreensaver 'case "$1" in --version) echo "NIRUSCREENSAVER 0.19.0" ;; esac; exit 0'
stand nirulogin 'case "$1" in --version) echo "NIRULOGIN 0.4.0" ;; esac; exit 0'
stand nirux 'case "$1 $2" in
"--version ") echo "NIRUX 0.12.373" ;;
"autoupdate status") echo "Nightly update: no (settings: /etc/nirux/autoupdate.conf)" ;;
"backup status") echo "backup: on for test, weekly, keeping 2, settings" ;;
"checkup status"|"hibernate status"|"boot status"|"widevine status"|"browser-m365 status") echo "$1: off" ;;
"extras list") printf "NAME         PINNED    INSTALLED    SELECTED\nnirusys      0.1.0     0.1.0        yes\nnirusid      0.1.1     -            no\nniruamp      0.6.0     0.5.0        yes\n" ;;
esac'
# reaper-suite: the realtime status from a fixture; --tune only ever runs
# in the (stand-in) terminal.
stand reaper-suite 'case "$1" in
--tune-status) cat "'"$F"'/reaper-suite-status.json" ;;
--version) echo "reaper-suite 1.1.0" ;;
*) exit 3 ;;
esac'
calls() { grep -c -- "$1" "$SB/calls.log" 2>/dev/null || true; }

Xvfb "$D" -screen 0 1600x1000x24 -nolisten tcp >/dev/null 2>&1 &
PIDS="$PIDS $!"
export DISPLAY="$D"
sleep 1

wait_for() { # PATTERN [TENTHS]
    n=0
    while ! grep -q -- "$1" "$SB/err" 2>/dev/null; do
        n=$((n + 1)); [ $n -lt "${2:-60}" ] || fail "no '$1'"; sleep 0.1
    done
}
k() { xdotool key --delay 40 "$@"; sleep 0.25; }
typ() { xdotool type --delay 30 "$1"; sleep 0.25; }
ticks() { awk '{print $14+$15}' "/proc/$1/stat"; }
cfg() { cat "$C/niruwm/config.toml"; }

# ── The command line ──────────────────────────────────────────────────
"$BIN" --version | grep -q '^NIRUSETTINGS [0-9]' || fail "--version"
"$BIN" --schemas > "$SB/schemas" || fail "--schemas"
grep -q '^niruwm ' "$SB/schemas" || fail "--schemas lists niruwm"
n=$("$BIN" --list --json | python3 -c 'import json,sys; print(len(json.load(sys.stdin)))')
[ "$n" -gt 150 ] || fail "only $n settings"
[ "$("$BIN" --get gap)" = 8 ] || fail "--get gap"
[ "$("$BIN" --get bar.show_title)" = true ] || fail "--get through an alias"
cp "$C/niruwm/config.toml" "$SB/before.toml"
"$BIN" --set gap 12 > "$SB/out" || fail "--set gap 12"
[ "$("$BIN" --get gap)" = 12 ] || fail "gap not 12"
# Exactly one line differs, and the comment above it is still there.
[ "$(diff "$SB/before.toml" "$C/niruwm/config.toml" | grep -c '^[<>]')" = 2 ] || fail "more than the gap line changed"
grep -q '^# Space between windows, in pixels.' "$C/niruwm/config.toml" || fail "comment lost"
cmp -s "$SB/before.toml" "$C/niruwm/config.toml.bak" || fail "no backup"
[ "$(calls 'niructl reload')" = 1 ] || fail "niructl reload not run"
grep -q 'niruwm --check-config' "$SB/calls.log" || fail "niruwm did not check"
"$BIN" --set gap 101 2>/dev/null && fail "gap 101 accepted"
"$BIN" --set gap 99 2>"$SB/out" && fail "gap 99 accepted (niruwm refuses it)"
grep -q 'niruwm refuses it' "$SB/out" || fail "refusal not reported"
[ "$("$BIN" --get gap)" = 12 ] || fail "a refused value was written"
"$BIN" --set nirulock:layout fancy 2>/dev/null && fail "unknown layout accepted"
# The demo layout is NIRULOCK 0.30's: the 0.29 stand-in would refuse it.
"$BIN" --set nirulock:layout demo 2>"$SB/out" && fail "demo accepted for NIRULOCK 0.29"
grep -q 'needs version 0.30' "$SB/out" || fail "demo refusal not explained"
"$BIN" --set nightlight.on 25:00 2>/dev/null && fail "25:00 accepted"
"$BIN" --set bar.show_title false >/dev/null || fail "--set via alias"
grep -q '^title = false' "$C/niruwm/config.toml" || fail "alias: title not edited in place"
grep -q 'show_title' "$C/niruwm/config.toml" && fail "alias: a second key was added"
"$BIN" --set bar.show_title true >/dev/null
# Lists of tables: the window's numbers (rule workspaces from 1) in, the
# file's (from 0) written.
"$BIN" --add niruwm:rules class=gimp workspace=2 floating=true >/dev/null || fail "--add rules"
grep -A3 '^\[\[rules\]\]' "$C/niruwm/config.toml" | grep -q '^workspace = 1$' || fail "rule workspace 2 not written as 1"
"$BIN" --get rules | grep -q 'workspace 2 on screen' || fail "--get rules"
"$BIN" --list | grep -q 'niruwm:scratchpad.slot' || fail "--list has no lists"
"$BIN" --add scratchpad.slot number=3 command=btop 2>/dev/null && fail "a scratchpad without a class accepted"
"$BIN" --add scratchpad.slot number=10 'command=niruterm --class x' 2>/dev/null && fail "slot 10 accepted"
"$BIN" --remove rules gimp >/dev/null || fail "--remove rules"
grep -q '^\[\[rules\]\]' "$C/niruwm/config.toml" && fail "rule not removed"
"$BIN" --set nirubar:weather.latitude 57.9 >/dev/null || fail "NIRUBAR's own file"
grep -q '^latitude = 57.9' "$C/nirubar/config.toml" || fail "weather.latitude not in nirubar/config.toml"
grep -q "^# NIRUBAR's own settings" "$C/nirubar/config.toml" || fail "no header in nirubar/config.toml"
"$BIN" --set nirubar:popup_timeout.volume 99999 2>/dev/null && fail "popup timeout 99999 accepted"
# Work modes (NIRUWM 0.47) and the bar's quiet, contextual and history keys.
"$BIN" --set niruwm:modes.focus.minutes 50 >/dev/null 2>"$SB/out" || { cat "$SB/out"; fail "--set modes.focus.minutes"; }
grep -A2 '^\[modes.focus\]' "$C/niruwm/config.toml" | grep -q '^minutes = 50$' || fail "[modes.focus] minutes not written"
"$BIN" --set niruwm:modes.evening.night_light 3000 >/dev/null || fail "--set night_light kelvin"
grep -q '^night_light = 3000$' "$C/niruwm/config.toml" || fail "night_light not a number"
"$BIN" --set niruwm:modes.evening.night_light 3001 2>/dev/null && fail "night_light 3001 accepted"
"$BIN" --set niruwm:modes.strict.dnd sideways 2>/dev/null && fail "dnd sideways accepted"
"$BIN" --add niruwm:modes.custom name=writing label=Writing icon=mode-focus dnd=on minutes=45 >/dev/null || fail "--add modes.custom"
grep -A6 '^\[\[modes.custom\]\]' "$C/niruwm/config.toml" | grep -q '^name = "writing"$' || fail "custom mode not written"
"$BIN" --add niruwm:modes.custom name=focus >/dev/null 2>&1 && fail "a custom mode named focus accepted"
"$BIN" --add niruwm:modes.custom name=x icon=no-such-icon >/dev/null 2>&1 && fail "a custom mode with a bad icon accepted"
"$BIN" --remove niruwm:modes.custom writing >/dev/null || fail "--remove modes.custom"
"$BIN" --reset niruwm:modes.evening.night_light >/dev/null || fail "--reset night_light"
"$BIN" --set nirubar:bar.contextual.media false >/dev/null || fail "--set bar.contextual.media"
grep -A2 '^\[bar.contextual\]' "$C/niruwm/config.toml" | grep -q '^media = false$' || fail "[bar.contextual] media not written"
"$BIN" --set nirubar:bar.history.keep_hours 25 2>/dev/null && fail "keep_hours 25 accepted"
"$BIN" --set nirubar:bar.history.keep_hours 6 >/dev/null || fail "--set keep_hours"
"$BIN" --set nirubar:bar.quiet_hide 'weather, media' >/dev/null || fail "--set quiet_hide"
"$BIN" --set nirubar:bar.quiet_hide 'weather, nosuchmodule' 2>/dev/null && fail "an unknown module in quiet_hide accepted"
# The workspaces module (NIRUBAR 0.45): [bar.workspaces], absent at first.
[ "$("$BIN" --get nirubar:bar.workspaces.style)" = numbers ] || fail "bar.workspaces.style default"
"$BIN" --set nirubar:bar.workspaces.style sideways 2>/dev/null && fail "style sideways accepted"
"$BIN" --set nirubar:bar.workspaces.show occupied >/dev/null || fail "--set bar.workspaces.show"
grep -A2 '^\[bar.workspaces\]' "$C/niruwm/config.toml" | grep -q '^show = "occupied"$' || fail "[bar.workspaces] show not written"
"$BIN" --set nirubar:bar.workspaces.icons 'web "" gamepad' >/dev/null || fail "--set bar.workspaces.icons"
grep -q '^icons = \["web", "", "gamepad"\]$' "$C/niruwm/config.toml" || fail "icons not written in place"
"$BIN" --set nirubar:bar.workspaces.icons 'web no-such-icon' 2>/dev/null && fail "an unknown workspace icon accepted"
# A reset key keeps its place with the default value.
"$BIN" --reset nirubar:bar.workspaces.icons >/dev/null || fail "--reset bar.workspaces.icons"
python3 -c 'import sys, tomllib; t = tomllib.load(open(sys.argv[1], "rb")); w = t["bar"]["workspaces"]; assert w["show"] == "occupied" and w["icons"][0] == "web" and len(w["icons"]) == 10 and "position" in t["bar"], w' "$C/niruwm/config.toml" || fail "[bar.workspaces] does not parse as bar.workspaces"
echo "command line ok"

# ── The window ────────────────────────────────────────────────────────
NIRUSETTINGS_TEST_SWEDISH=1 NIRUSETTINGS_TIMING=1 NIRUSETTINGS_TRACE=1 "$BIN" 2>"$SB/err" &
A=$!
PIDS="$PIDS $A"
wait_for 'first frame after' 50
ms=$(sed -n 's/.*first frame after \([0-9.]*\) ms.*/\1/p' "$SB/err" | head -1)
[ "${ms%.*}" -lt 1000 ] || fail "first frame took $ms ms"
wait_for 'trace|version|nirulock|0.29.0'
W=$(xdotool search --pid "$A" | head -1)
[ -n "$W" ] || fail "no window"
xdotool windowmove "$W" 0 0; sleep 0.4
xdotool windowfocus --sync "$W"
echo "first frame ${ms} ms"

sleep 2
a=$(ticks $A); t0=$(date +%s%N); sleep 5; b=$(ticks $A); t1=$(date +%s%N)
rss=$(awk '/VmRSS/ {print $2}' "/proc/$A/status")
anon=$(awk '/RssAnon/ {print $2}' "/proc/$A/status")
hz=$(getconf CLK_TCK)
cpu=$(awk -v d=$((b - a)) -v hz="$hz" -v ns=$((t1 - t0)) 'BEGIN { printf "%.2f", d / hz / (ns / 1e9) * 100 }')
echo "idle: cpu ${cpu} % of one core, rss ${rss} kB (anon ${anon} kB)"
[ "$rss" -lt 40000 ] || fail "memory $rss kB"
awk -v c="$cpu" 'BEGIN { exit !(c < 0.5) }' || fail "idle cpu $cpu %"

# Work modes: this computer's default, and saving it after a question.
k 2
wait_for 'trace|baseline|none|-'
k slash; typ "meeting: default timer"; k Escape Escape; k Right
wait_for 'trace|select|niruwm:modes.meeting.minutes'
k Up; k Return
wait_for 'trace|confirm|niructl mode baseline save'
[ "$(calls 'niructl mode baseline save')" = 0 ] || fail "the baseline was saved before the answer"
k Return
wait_for 'trace|baseline|saved|6|save-ok'
[ "$(calls 'niructl mode baseline save')" = 1 ] || fail "niructl mode baseline save not run"
k 1

# Window manager: the first setting is the gap (12 from the command line).
k 2
wait_for 'trace|section|Window manager'
wait_for 'trace|select|niruwm:gap'
k plus plus
wait_for 'trace|saved|niruwm:gap|14'
grep -q '^gap = 14$' "$C/niruwm/config.toml" || fail "gap 14 not written"
grep -q '^# Space between windows, in pixels.' "$C/niruwm/config.toml" || fail "comment lost (window)"
k u
wait_for 'trace|saved|niruwm:gap|13'
k r
wait_for 'trace|saved|niruwm:gap|8'
k Down space
wait_for 'trace|saved|niruwm:smart_gaps|false'
grep -q '^smart_gaps = false' "$C/niruwm/config.toml" || fail "smart_gaps not written"
echo "step, undo, reset, toggle ok"

# Search across everything; Return on a switch toggles it (another file).
k slash
typ "music while"
wait_for 'trace|search|music while|2'
k Return
wait_for 'trace|saved|nirulock:pause_music.enabled|false'
grep -A3 '^\[pause_music\]' "$C/niruui/lock.toml" | grep -q '^enabled = false' || fail "pause music not off"
k Escape
echo "search ok"

# The editor refuses what the component would refuse.
k slash
typ "not before"
k Return
wait_for 'trace|editor|niruwm:nightlight.not_before'
k ctrl+u
typ "25:00"
k Return
wait_for 'trace|invalid|niruwm:nightlight.not_before'
k Escape
grep -q '^not_before = "19:00"' "$C/niruwm/config.toml" || fail "an invalid time was written"
k Escape
echo "editor ok"

# A file that does not exist yet is created (with its header).
k slash
typ "seconds per photo"
k Return
wait_for 'trace|editor|niruscreensaver:photos_seconds'
k ctrl+u
typ "30"
k Return
wait_for 'trace|saved|niruscreensaver:photos_seconds|30'
grep -q '^photos_seconds = 30$' "$C/niruui/screensaver.toml" || fail "screensaver.toml not created"
grep -q '^# NIRUSCREENSAVER settings' "$C/niruui/screensaver.toml" || fail "no header in the new file"
k Escape
echo "new file ok"

# The theme picker: the user's own theme is a choice; the WM reloads.
reloads=$(calls 'niructl reload')
k 1
wait_for 'trace|select|niruwm:theme'
k Return
wait_for 'trace|picker|niruwm:theme'
k End Return
wait_for 'trace|saved|niruwm:theme|my-own'
grep -q '^theme = "my-own"' "$C/niruwm/config.toml" || fail "theme not written"
[ "$(calls 'niructl reload')" -gt "$reloads" ] || fail "no reload after the theme"
wait_for 'trace|theme|my-own|101820' 40
echo "theme picker and live theme ok"

# The bar's module list: switching one off keeps the order of the rest
# and stops nirux update from replacing the list.
k slash
typ "modules and"
k Return
wait_for 'trace|listed|nirubar:bar.modules'
k space
wait_for 'trace|saved|nirubar:bar.modules|tabs, dictation'
grep -q '^modules = \["tabs", "dictation"' "$C/niruwm/config.toml" || fail "modules not written"
grep -q '^follow_default_modules = false' "$C/niruwm/config.toml" || fail "follow_default_modules not cleared"
k Home shift+Down
wait_for 'trace|saved|nirubar:bar.modules|dictation, tabs'
k Escape Escape
echo "module list ok"

# The workspace icons: Right cycles workspace 1's icon, the picker sets
# workspace 3 to its number, a typed name the bar cannot draw is refused,
# a typed Nirufont name is taken. Then a word for workspace 1.
k slash
typ "icons per workspace"
k Return
wait_for 'trace|slots|nirubar:bar.workspaces.icons'
k Right
wait_for 'trace|saved|nirubar:bar.workspaces.icons|ai, ai, ai, ai, terminal'
k Down Down Return
wait_for 'trace|picker|nirubar:bar.workspaces.icons|3'
k Home Return
wait_for 'trace|saved|nirubar:bar.workspaces.icons|ai, ai, , ai, terminal'
k e
wait_for 'trace|editor|nirubar:bar.workspaces.icons|3'
typ "no-such-icon"
k Return
wait_for 'trace|invalid|nirubar:bar.workspaces.icons'
k ctrl+u
typ "gamepad"
k Return
wait_for 'trace|saved|nirubar:bar.workspaces.icons|ai, ai, gamepad, ai, terminal'
k Escape Escape
grep -q '^icons = \["ai", "ai", "gamepad", "ai", "terminal", "teams", "outlook", "mail", "chat", "filemanager"\]$' "$C/niruwm/config.toml" || fail "workspace icons not written"
k slash
typ "words per workspace"
k Return
wait_for 'trace|slots|nirubar:bar.workspaces.words'
k Return
wait_for 'trace|editor|nirubar:bar.workspaces.words|1'
k ctrl+u
typ "web"
k Return
wait_for 'trace|saved|nirubar:bar.workspaces.words|web, ai1, ai2'
k End Delete
wait_for 'trace|saved|nirubar:bar.workspaces.words|web, ai1, ai2, ai3, term, twrk, mwrk, mail, chat, $'
k Escape Escape
python3 -c 'import sys, tomllib; w = tomllib.load(open(sys.argv[1], "rb"))["bar"]["workspaces"]; assert w["show"] == "occupied" and w["words"][0] == "web" and w["words"][9] == "" and w["icons"][2] == "gamepad", w' "$C/niruwm/config.toml" || fail "[bar.workspaces] after the editors"
echo "workspace icons and words ok"

# Scratchpad slots: a program from the picker gets the class NIRUWM needs.
k 2
k slash
typ "numbered"
k Return
wait_for 'trace|page|niruwm:scratchpad.slot'
k End Up Up Up Up Up Up Up Up Return
wait_for 'trace|form|niruwm:scratchpad.slot'
k Return
wait_for 'trace|apps|5'
typ "note"
k Return
wait_for 'trace|apps|chose|nirunote'
k ctrl+s
wait_for 'trace|saved|niruwm:scratchpad.slot|1'
grep -q '^command = \["sh", "-c", "exec nirunote", "--class", "nirunote"\]' "$C/niruwm/config.toml" || fail "slot 1 command"
grep -q '^# Numbered scratchpads need no settings' "$C/niruwm/config.toml" || fail "slot comments lost"
# A terminal program runs in the terminal, with a class of its own.
k Down Return
k Return
typ "btop"
k Return
k ctrl+s
wait_for 'trace|saved|niruwm:scratchpad.slot|2'
grep -q '^command = \["niruterm", "--class", "scratch-btop", "-e", "btop"\]' "$C/niruwm/config.toml" || fail "slot 2 command"
k Delete
wait_for 'trace|removed|niruwm:scratchpad.slot'
wait_for 'trace|saved|niruwm:scratchpad.slot|1' 
k u
wait_for 'trace|undo|niruwm:scratchpad.slot'
sleep 0.6
grep -q 'scratch-btop' "$C/niruwm/config.toml" || fail "undo did not bring slot 2 back"
k Escape
echo "scratchpads ok"

# Autostart: a program at login on workspace 3.
k slash
typ "programs at login"
k Return
wait_for 'trace|page|niruwm:autostart.apps'
k a
wait_for 'trace|form|niruwm:autostart.apps'
k Return
typ "thunder"
k Return
k Up Up Up Up Right Right
k ctrl+s
wait_for 'trace|saved|niruwm:autostart.apps|1'
grep -A3 '^\[\[autostart.apps\]\]' "$C/niruwm/config.toml" | grep -q '^workspace = 3$' || fail "autostart workspace"
grep -A3 '^\[\[autostart.apps\]\]' "$C/niruwm/config.toml" | grep -q '^class = "thunderbird"$' || fail "autostart class"
k Escape
echo "autostart ok"

# Window rules: workspace 8 on the screen is 7 in the file; a rule NIRUWM
# refuses is not written and its form comes back.
k slash
typ "window rules"
k Return
wait_for 'trace|page|niruwm:rules'
k a
k Return
typ "thunder"
k Return
k Right Right Right Right Right Right Right Right Down space
k ctrl+s
wait_for 'trace|saved|niruwm:rules|1'
grep -A4 '^\[\[rules\]\]' "$C/niruwm/config.toml" | grep -q '^workspace = 7$' || fail "rule workspace 8 not written as 7"
grep -A4 '^\[\[rules\]\]' "$C/niruwm/config.toml" | grep -q '^floating = true$' || fail "rule floating"
k a
k Down Return
typ "refuseme"
k Return ctrl+s
wait_for 'trace|refused|niruwm:rules'
[ "$(grep -c 'trace|form|niruwm:rules' "$SB/err")" -ge 3 ] || fail "the refused form did not come back"
grep -q refuseme "$C/niruwm/config.toml" && fail "a refused rule was written"
k Escape
wait_for 'trace|confirm|discard'
k Return Escape
echo "window rules ok"

# Key bindings: add one on a free key, one on a taken key (asks first) that
# is also the same physical key as super+7 here, release a built-in one
# and put it back.
k 9
wait_for 'trace|keys|2|niructl keys --json|7'
wait_for 'trace|keyboard|.*|true'
k a
wait_for 'trace|form|niruwm:keys'
k Return
typ "super+z"
k Return Down Return
wait_for 'trace|picker|action'
typ "o"
k Return ctrl+s
wait_for 'trace|keysaved|super+z|overview'
wait_for 'trace|saved|niruwm:keys'
grep -B1 -A1 '^keys = "super+z"' "$C/niruwm/config.toml" | grep -q 'action = "overview"' || fail "new binding"
k a
k Return
typ "super+slash"
k Return Down Return
typ "o"
k Return ctrl+s
wait_for 'trace|keyconflict|Super+slash'
k ctrl+s
wait_for 'trace|keyshadow|super+slash is the same key as super+7'
k slash
typ "tile layout"
# With the suite search engine the binding is the fourth hit (after Start
# layouts, gap and smart gaps, before the battery saver).
k Tab Down Down Down Return
wait_for 'trace|form|niruwm:keys'
k End Return
wait_for 'trace|keyremoved|super+t'
sleep 0.8
grep -A1 '^keys = "super+t"' "$C/niruwm/config.toml" | grep -q 'action = "unbind"' || fail "super+t not released"
k End r
wait_for 'trace|keyrestored|super+t'
sleep 0.6
grep -q '^keys = "super+t"' "$C/niruwm/config.toml" && fail "super+t not restored"
echo "key bindings ok"

# Binding modes: a new mode (the key into it and its exit key), a key in it,
# NIRUWM's own resize mode switched off and back, the new mode removed.
k 9 Home Down Down Return
wait_for 'trace|modeform'
k Return
typ "windows"
k Return Down Return
typ "super+alt+w"
k Return Down Return ctrl+u
typ "q"
k Return ctrl+s
wait_for 'trace|modesaved|windows|super+alt+w|q'
wait_for 'trace|saved|niruwm:keys'
sleep 0.6
grep -A1 '^keys = "super+alt+w"' "$C/niruwm/config.toml" | grep -q 'action = "mode windows"' || fail "no key into the mode"
grep -A2 '^keys = "q"' "$C/niruwm/config.toml" | grep -q 'mode = "windows"' || fail "no exit key in the mode"
k 9 Home Down Down Return
wait_for 'trace|form|niruwm:keys' 
k End Up Return
wait_for 'trace|form|niruwm:keys'
k Return
typ "n"
k Return Down Return
wait_for 'trace|picker|action'
typ "o"
k Return ctrl+s
wait_for 'trace|keysaved|n|[a-z_]*|windows'
sleep 0.6
grep -A3 '^keys = "n"' "$C/niruwm/config.toml" | grep -q 'mode = "windows"' || fail "the key is not in the mode"
k 9 Home Down Delete
wait_for 'trace|moderemoved|resize'
sleep 0.6
grep -A1 '^keys = "super+alt+r"' "$C/niruwm/config.toml" | grep -q 'action = "unbind"' || fail "resize mode not switched off"
k 9 Home Down r
wait_for 'trace|moderestored|resize'
sleep 0.6
grep -q '^keys = "super+alt+r"' "$C/niruwm/config.toml" && fail "resize mode not back"
k 9 Home Down Down Delete
wait_for 'trace|moderemoved|windows'
sleep 0.6
grep -Eq '^(action = "mode windows"|mode = "windows")' "$C/niruwm/config.toml" && fail "the windows mode is still in the file"
echo "binding modes ok"

# Studio: its settings, the realtime status from reaper-suite, the tuning
# in a terminal, and 0 for the tenth section.
k 7
wait_for 'trace|section|Studio'
wait_for 'trace|select|niruwm:studio.auto_enable'
wait_for 'trace|realtime|ok|none|12|true'
k space
wait_for 'trace|saved|niruwm:studio.auto_enable|false'
grep -A2 '^\[studio\]' "$C/niruwm/config.toml" | grep -q '^auto_enable = false' || fail "studio.auto_enable not written"
k End Up
k Return
wait_for 'trace|confirm|reaper-suite --tune'
k Return
wait_for 'trace|terminal|niruterm -e sh -c reaper-suite --tune'
sleep 0.3
[ "$(calls 'reaper-suite --tune-status --json')" -ge 2 ] || fail "the status was not asked again after the tuning"
grep -q '^[^ ]*reaper-suite --tune$' "$SB/calls.log" && fail "the real tuning ran outside the terminal"
k 8
wait_for 'trace|section|System'
wait_for 'trace|switches|nirux:autoupdate=off,nirux:checkup=off,nirux:backup=on'
echo "studio ok"

# The screensaver preview, from the scene picker (it opens on the default,
# haxxrain-calm; the next scene is afkclock).
k 5
k slash
typ "scene"
k Return
wait_for 'trace|picker|niruscreensaver:scene'
k Down p
wait_for 'trace|spawned|niruscreensaver --preview afkclock'
k Escape Escape
echo "screensaver preview ok"

# The login screen style (the picker opens on the default, haxxrain-calm;
# deck is four down): the preview spawns nirulogin in a window, Return
# writes nirux/login.toml and Apply asks NIRUX to sync without a password.
k 1
k slash
typ "login screen"
k Return
wait_for 'trace|picker|nirulogin:style'
k Down Down Down Down p
wait_for 'trace|spawned|nirulogin --preview --style deck'
k Return
wait_for 'trace|saved|nirulogin:style|deck'
grep -q '^style = "deck"$' "$C/nirux/login.toml" || fail "login.toml not written"
sleep 0.3
[ "$(calls 'nirux login sync --no-password')" -ge 1 ] || fail "Apply did not run nirux login sync"
k Escape
echo "login style ok"

# Extras: state from nirux; installing runs in the terminal.
k 0
wait_for 'trace|extras|'
k End Up Up Up
k Return
wait_for 'trace|confirm|nirux extras install nirusid'
k Return
wait_for 'trace|terminal|niruterm -e sh -c nirux extras install nirusid'
sleep 0.3
grep -q 'niruterm -e sh -c nirux extras install nirusid' "$SB/calls.log" || fail "terminal not started"
echo "extras ok"

# Hover help.
k 2
xdotool mousemove --window "$W" 300 175; sleep 0.3
xdotool mousemove --window "$W" 302 150; sleep 0.3
wait_for 'trace|hover|'
echo "hover ok"

# A second start raises this one and opens its section.
NIRUSETTINGS_TRACE=1 "$BIN" lock 2>"$SB/err2" || fail "second start failed"
grep -q 'trace|instance|raised' "$SB/err2" || fail "second start opened a window"
wait_for 'trace|request|Lock screen'
wait_for 'trace|section|Lock screen'
echo "single instance ok"

# Only the settings of the chosen layout: the default haxxrain-calm hides
# 20 settings, ascii-cava the groups of board, noir, afkclock, ready,
# hacker, bbs, jussi and satie (18 settings); ready shows its own seven and
# hides show_afk and the ascii scanlines. The preview needs NIRULOCK 0.49:
# with 0.29 it says so and runs nothing.
wait_for 'trace|hidden|Lock screen|20'
sed -i 's/^layout = .*/layout = "ascii-cava"/' "$C/niruui/lock.toml"
wait_for 'trace|hidden|Lock screen|18'
sed -i 's/^layout = .*/layout = "ready"/' "$C/niruui/lock.toml"
wait_for 'trace|hidden|Lock screen|13'
sed -i 's/^layout = .*/layout = "ascii-cava"/' "$C/niruui/lock.toml"
NIRUSETTINGS_TRACE=1 "$BIN" --show nirulock:layout 2>"$SB/err2" || fail "--show layout"
wait_for 'trace|show|nirulock:layout|'
k p
wait_for 'trace|status|Warn|The preview needs NIRULOCK 0.49 or newer (0.29.0 is installed)'
[ "$(calls 'nirulock --preview')" = 0 ] || fail "the preview ran on an old NIRULOCK"
echo "conditional groups and old preview ok"

# --show: a setting, then a switch, in the running window; a switch runs
# its nirux command in the terminal after a question.
NIRUSETTINGS_TRACE=1 "$BIN" --show nirulock:battery_saver 2>"$SB/err2" || fail "--show a setting"
grep -q 'trace|instance|raised' "$SB/err2" || fail "--show opened a second window"
wait_for 'trace|request|show:nirulock:battery_saver'
wait_for 'trace|show|nirulock:battery_saver|'
"$BIN" --show nosuch:key 2>/dev/null && fail "--show of a missing setting"
NIRUSETTINGS_TRACE=1 "$BIN" --show autoupdate 2>"$SB/err2" || fail "--show a switch"
wait_for 'trace|show|autoupdate|'
wait_for 'trace|section|System'
wait_for 'trace|switches|nirux:autoupdate=off'
k Return
wait_for 'trace|confirm|nirux autoupdate enable'
k Return
wait_for 'trace|terminal|niruterm -e sh -c nirux autoupdate enable'
[ "$("$BIN" --get nirux:autoupdate | cut -d' ' -f1)" = off ] || fail "--get of a switch"
"$BIN" --set nirux:backup off >/dev/null || fail "--set of a switch"
grep -q 'nirux backup off' "$SB/calls.log" || fail "--set did not run nirux backup off"
echo "show and switches ok"

# Someone else changes a file: the window follows.
sed -i 's/^gap = .*/gap = 20/' "$C/niruwm/config.toml"
wait_for 'trace|files|changed'
[ "$("$BIN" --get gap)" = 20 ] || fail "external change"
echo "external change ok"

if [ -n "${NIRUSETTINGS_SHOTS:-}" ]; then
    mkdir -p "$NIRUSETTINGS_SHOTS"
    shot() { # FILE
        eval "$(xwininfo -id "$W" | awk '/Absolute upper-left X:/ {print "X=" $4} /Absolute upper-left Y:/ {print "Y=" $4} /Width:/ {print "WW=" $2} /Height:/ {print "HH=" $2}')"
        sleep 0.6
        ffmpeg -loglevel error -y -f x11grab -draw_mouse 0 -video_size "${WW}x${HH}" -i "$D+$X,$Y" -frames:v 1 "$1"
    }
    xdotool windowsize "$W" 1100 720; sleep 0.5
    xdotool mousemove 1590 990
    sed -i 's/^theme = .*/theme = "niru-nord"/' "$C/niruwm/config.toml"; sleep 0.6
    k 2; k Down Down; shot "$NIRUSETTINGS_SHOTS/main.png"
    k 3; k Down Down Down Down Down Return Down Down; shot "$NIRUSETTINGS_SHOTS/modules.png"; k Escape
    sed -i 's/^theme = .*/theme = "niru-carl-larsson"/' "$C/niruwm/config.toml"; sleep 0.6
    k 4; k Down Down Down Down Down Down Down Down; shot "$NIRUSETTINGS_SHOTS/lock.png"
    sed -i 's/^theme = .*/theme = "niru-forest-vigil"/' "$C/niruwm/config.toml"; sleep 0.6
    k 1; k Return Down Down; shot "$NIRUSETTINGS_SHOTS/themes.png"; k Escape
    sed -i 's/^theme = .*/theme = "niru-blood-of-urdr"/' "$C/niruwm/config.toml"; sleep 0.6
    k slash; typ "sound"; k Down Down; shot "$NIRUSETTINGS_SHOTS/search.png"; k Escape Escape
    sed -i 's/^theme = .*/theme = "niru-winter-nights"/' "$C/niruwm/config.toml"; sleep 0.6
    k 0; k Down Down Down; shot "$NIRUSETTINGS_SHOTS/extras.png"
    sed -i 's/^theme = .*/theme = "niru-nord"/' "$C/niruwm/config.toml"; sleep 0.6
    k 2; k slash; typ "numbered"; k Return; k End Up Up Up Up Up Up Up Up; shot "$NIRUSETTINGS_SHOTS/scratchpads.png"
    k Down Down Return Return; shot "$NIRUSETTINGS_SHOTS/programs.png"; k Escape Escape
    wait_for 'trace|confirm|discard'; k Return Escape
    sed -i 's/^theme = .*/theme = "niru-carl-larsson"/' "$C/niruwm/config.toml"; sleep 0.6
    k slash; typ "window rules"; k Return; k Down Return; shot "$NIRUSETTINGS_SHOTS/rule.png"; k Escape Escape
    sed -i 's/^theme = .*/theme = "niru-forest-vigil"/' "$C/niruwm/config.toml"; sleep 0.6
    k 9; k Down Down Down Down; shot "$NIRUSETTINGS_SHOTS/keys.png"
    sed -i 's/^theme = .*/theme = "niru-noir"/' "$C/niruwm/config.toml"; sleep 0.6
    k 7; k End Up Up Up Up Up Up Up Up Up Up Up; shot "$NIRUSETTINGS_SHOTS/studio.png"
    k 8; k End Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up Up; shot "$NIRUSETTINGS_SHOTS/system.png"
    k 2; k slash; typ "meeting: default timer"; k Escape Escape; k Right; k Up; shot "$NIRUSETTINGS_SHOTS/modes.png"
    # The chosen layout's own settings, the others hidden (dark and light).
    show() { NIRUSETTINGS_TRACE=1 "$BIN" --show "$1" 2>"$SB/err2"; sleep 0.6; }
    sed -i 's/^layout = .*/layout = "ready"/' "$C/niruui/lock.toml"
    sed -i 's/^theme = .*/theme = "niru-noir"/' "$C/niruwm/config.toml"; sleep 0.6
    show nirulock:ready.palette; shot "$NIRUSETTINGS_SHOTS/lock-ready-dark.png"
    show nirulock:layout; shot "$NIRUSETTINGS_SHOTS/lock-preview-dark.png"
    sed -i 's/^theme = .*/theme = "niru-carl-larsson"/' "$C/niruwm/config.toml"; sleep 0.6
    show nirulock:ready.palette; shot "$NIRUSETTINGS_SHOTS/lock-ready-light.png"
    sed -i 's/^layout = .*/layout = "afkclock"/' "$C/niruui/lock.toml"; sleep 0.6
    show nirulock:afkclock.style; shot "$NIRUSETTINGS_SHOTS/lock-afkclock-light.png"
    sed -i 's/^theme = .*/theme = "niru-noir"/' "$C/niruwm/config.toml"; sleep 0.6
    show nirulock:afkclock.style; shot "$NIRUSETTINGS_SHOTS/lock-afkclock-dark.png"
    sed -i 's/^layout = .*/layout = "ascii-cava"/' "$C/niruui/lock.toml"
    sed -i '1a scene = "ready"' "$C/niruui/screensaver.toml"; sleep 0.6
    show niruscreensaver:follow_lock; shot "$NIRUSETTINGS_SHOTS/saver-ready-dark.png"
    show niruscreensaver:ready.crt; shot "$NIRUSETTINGS_SHOTS/saver-ready-group-dark.png"
    sed -i 's/^theme = .*/theme = "niru-carl-larsson"/' "$C/niruwm/config.toml"; sleep 0.6
    show niruscreensaver:follow_lock; shot "$NIRUSETTINGS_SHOTS/saver-ready-light.png"
    sed -i '/^scene = "ready"$/d' "$C/niruui/screensaver.toml"
    sed -i 's/^theme = .*/theme = "niru-nord"/' "$C/niruwm/config.toml"; sleep 0.6
    echo "screenshots in $NIRUSETTINGS_SHOTS"
fi

xdotool windowfocus --sync "$W"
k ctrl+q
sleep 0.5
kill -0 "$A" 2>/dev/null && fail "Ctrl+Q did not quit"

# The lock preview with NIRULOCK 0.49: the settings as they stand here, in
# a file of their own; from the picker, with the highlighted layout.
stand nirulock 'case "$1" in
--preview) [ "$2" = --config-file ] || exit 9; cp "$3" "'"$SB"'/preview-$(ls "'"$SB"'" | grep -c "^preview-").toml" ;;
*) echo "NIRULOCK 0.49.0" ;;
esac'
NIRUSETTINGS_TRACE=1 "$BIN" lock 2>"$SB/err" &
A=$!
PIDS="$PIDS $A"
wait_for 'trace|version|nirulock|0.49.0' 80
W=$(xdotool search --pid "$A" | head -1)
xdotool windowfocus --sync "$W"
NIRUSETTINGS_TRACE=1 "$BIN" --show nirulock:layout 2>"$SB/err2" || fail "--show layout"
wait_for 'trace|show|nirulock:layout|'
k p
wait_for 'trace|spawned|nirulock --preview --config-file '
n=0; while [ ! -s "$SB/preview-0.toml" ] && [ $n -lt 30 ]; do sleep 0.1; n=$((n + 1)); done
grep -q '^layout = "ascii-cava"$' "$SB/preview-0.toml" || fail "the preview file lacks the layout"
grep -q '^enabled = false' "$SB/preview-0.toml" || fail "the preview file lacks the other settings"
k Return
wait_for 'trace|picker|nirulock:layout'
k Down p
n=0; while [ ! -s "$SB/preview-1.toml" ] && [ $n -lt 30 ]; do sleep 0.1; n=$((n + 1)); done
grep -q '^layout = "ascii"$' "$SB/preview-1.toml" || fail "the picker preview is not the highlighted layout"
grep -q '^layout = "ascii-cava"$' "$C/niruui/lock.toml" || fail "the preview changed the real file"
k Escape
k ctrl+q
sleep 0.5
echo "lock preview ok"
echo PASS
