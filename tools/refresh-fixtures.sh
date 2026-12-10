#!/bin/sh
# Refresh the example copies in tests/fixtures from the components' own files
# (what tools/fetch-upstream.sh downloaded into DIR). The copies are only
# the fallback for a run that can see neither DIR nor checkouts; CI always
# tests against the real files.
#
#   tools/fetch-upstream.sh /tmp/up && tools/refresh-fixtures.sh /tmp/up
set -eu
DIR=${1:?usage: tools/refresh-fixtures.sh DIR}
F=$(cd "$(dirname "$0")/.." && pwd)/tests/fixtures
while read -r fixture repo path; do
  cp "$DIR/$repo/$path" "$F/$fixture"
done <<'LIST'
niruwm-config.example.toml niruwm config.example.toml
nirux-config.example.toml nirux config.example.toml
nirulock-config.example.toml nirulock config.example.toml
niruscreensaver-config.example.toml niruscreensaver config.example.toml
nirux-sounds.example.toml nirux sounds.example.toml
nirux-login.example.toml nirux login.example.toml
nirux-appearance.example.toml nirux appearance.example.toml
nirux-keyboard.example.toml nirux keyboard.example.toml
nirux-displays.example.toml nirux displays.example.toml
nirunotify-config.example.toml nirunotify config.example.toml
nirulauncher-config.example.toml nirulauncher config.example.toml
LIST
echo "fixtures refreshed from $DIR:"
cat "$DIR/VERSIONS"
