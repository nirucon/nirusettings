#!/bin/sh
# Download the components' own configuration examples and config sources
# (tests/upstream.txt) into DIR/REPO/PATH, so tests/schemas.rs compares the
# schemas with the real programs instead of copies:
#
#   tools/fetch-upstream.sh DIR [pinned|main] [NIRUX_REF]
#
#   pinned (default)  each component at the version the NIRUX manifest pins
#                     (nirux itself at NIRUX_REF, default main): what NIRUX
#                     ships or is about to ship
#   main              every component at its main branch: drift that is not
#                     released yet
#
# Then: NIRUSETTINGS_UPSTREAM=DIR NIRUSETTINGS_REQUIRE_UPSTREAM=1 cargo test
# DIR/VERSIONS lists what was fetched. Public repositories only; no token.
set -eu
DIR=${1:?usage: tools/fetch-upstream.sh DIR [pinned|main] [NIRUX_REF]}
MODE=${2:-pinned}
NIRUX_REF=${3:-main}
HERE=$(cd "$(dirname "$0")/.." && pwd)
BASE=${NIRUSETTINGS_RAW_BASE:-https://raw.githubusercontent.com/nirucon}
case $MODE in pinned | main) ;; *) echo "fetch-upstream: mode must be pinned or main" >&2; exit 2 ;; esac
mkdir -p "$DIR"
get() { # URL OUT
  mkdir -p "$(dirname "$2")"
  curl -fsSL --retry 3 --retry-delay 2 -o "$2.part" "$1" && mv -f "$2.part" "$2"
}
MANIFEST=$DIR/.nirux-manifest
get "$BASE/nirux/$NIRUX_REF/manifest" "$MANIFEST" || {
  echo "fetch-upstream: cannot read the nirux manifest at $NIRUX_REF" >&2; exit 1
}
ref_of() { # REPO -> git ref
  if [ "$1" = nirux ]; then echo "$NIRUX_REF"; return; fi
  if [ "$MODE" = main ]; then echo main; return; fi
  v=$(awk -v r="$1" '$1 == r { print $2; exit }' "$MANIFEST")
  [ -n "$v" ] || { echo "fetch-upstream: $1 is not pinned in the nirux manifest" >&2; exit 1; }
  echo "v$v"
}
: >"$DIR/VERSIONS"
fails=0
for repo in $(grep -v '^#' "$HERE/tests/upstream.txt" | awk 'NF { print $1 }' | sort -u); do
  ref=$(ref_of "$repo")
  echo "$repo $ref" >>"$DIR/VERSIONS"
  for path in $(awk -v r="$repo" '$1 == r { print $2 }' "$HERE/tests/upstream.txt"); do
    if ! get "$BASE/$repo/$ref/$path" "$DIR/$repo/$path"; then
      echo "fetch-upstream: missing $repo $ref $path" >&2
      fails=$((fails + 1))
    fi
  done
done
cat "$DIR/VERSIONS"
[ "$fails" -eq 0 ]
