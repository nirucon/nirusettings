Copies of the components' example configurations, read by `tests/schemas.rs`
only when it can see neither the real files nor checkouts. CI never relies on
them: it downloads the components' own files with `tools/fetch-upstream.sh`
(at the versions the NIRUX manifest pins, and at main) and runs the tests with
`NIRUSETTINGS_UPSTREAM` and `NIRUSETTINGS_REQUIRE_UPSTREAM=1`.

Refreshed 2026-12-10 with `tools/refresh-fixtures.sh` from the pinned set:
niruwm 0.44.0, nirubar 0.41.3, nirulock 0.41.0, niruscreensaver 0.24.0,
nirunotify 0.13.0, nirulauncher 0.29.2, nirux main (0.15.10).
`niruwm-config.example.toml` and `nirux-config.example.toml` refreshed
2026-12-15 from NIRUWM 0.50.0 and NIRUX 0.15.31: the bar's default modules
with `dnd` and the commented `[bar.workspaces]` block.

When the component repositories are checked out next to this one
(`../niruwm`, `../nirubar`, ...), the tests read those files instead.

`reaper-suite-status.json` is what a stand-in `reaper-suite --tune-status
--json` prints in `tests/xvfb.sh` (a laptop without realtime yet, in the
format of reaper-suite 1.1.0), so the GUI test never asks the real one.
