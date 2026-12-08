Copies of the components' example configurations (2026-11-26), read by
`tests/schemas.rs`:

- `niruwm-config.example.toml`: niruwm `config.example.toml` (NIRUWM 0.37.15)
- `nirux-config.example.toml`: nirux `config.example.toml`, the file NIRUX installs
- `nirulock-config.example.toml`: nirulock `config.example.toml` (NIRULOCK 0.34.0)
- `niruscreensaver-config.example.toml`: NIRUSCREENSAVER 0.19.0
- `nirux-sounds.example.toml`, `nirux-appearance.example.toml`: nirux 0.12.373
- `nirux-keyboard.example.toml`, `nirux-displays.example.toml`: nirux 0.13.2
  (2026-12-08)
- `nirunotify-config.example.toml`: NIRUNOTIFY 0.12.1 (2026-12-08)
- `nirulauncher-config.example.toml`: NIRULAUNCHER 0.26.1 (2026-12-08)

When the component repositories are checked out next to this one
(`../niruwm`, `../nirubar`, ...), the test also reads their current files.

`reaper-suite-status.json` is what a stand-in `reaper-suite --tune-status
--json` prints in `tests/xvfb.sh` (a laptop without realtime yet, in the
format of reaper-suite 1.1.0), so the GUI test never asks the real one.
