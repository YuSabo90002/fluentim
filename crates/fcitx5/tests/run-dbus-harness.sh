#!/bin/sh
# Runs dbus_harness.py against a private fcitx5 (own D-Bus session, own
# config and data directories, no Wayland or X11 frontends) with the built
# sekkai addon. The desktop's fcitx5 and its settings are not touched: the
# harness writes config.txt only under the temporary XDG_CONFIG_HOME
# ($tmp/config/sekkai/config.txt, sekkai M005 SC4), which starts without one.
# The input log (sekkai M008) goes under the temporary XDG_STATE_HOME
# ($tmp/state/sekkai/log) and HOME is a temporary directory too, so the
# author's log directory is never resolved.
#
#   crates/fcitx5/tests/run-dbus-harness.sh [package dir, default ./result]
#
# Needs fcitx5, dbus-run-session and python3 with dbus-python and PyGObject,
# e.g. inside `nix develop`.
set -eu

pkg=$(readlink -f "${1:-./result}")
here=$(cd "$(dirname "$0")" && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

[ -f "$pkg/lib/fcitx5/sekkai.so" ] || { echo "run-dbus-harness: $pkg/lib/fcitx5/sekkai.so not found" >&2; exit 1; }

mkdir -p "$tmp/config/fcitx5" "$tmp/data"
cat > "$tmp/config/fcitx5/profile" <<PROFILE
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=sekkai

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=sekkai
Layout=

[GroupOrder]
0=Default
PROFILE

# The model and the dictionary must come from the addon's output, not from
# the environment or the user's data directory.
unset SEKKAI_DICT SEKKAI_ZENZ WAYLAND_DISPLAY DISPLAY
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache"
mkdir -p "$tmp/home"
export XDG_STATE_HOME="$tmp/state" HOME="$tmp/home" SEKKAI_HARNESS_TMP="$tmp"
case "$XDG_STATE_HOME/sekkai/log" in
    "$tmp"/*) ;;
    *) echo "run-dbus-harness: the log directory is not under $tmp" >&2; exit 1 ;;
esac
export FCITX_ADDON_DIRS="$pkg/lib/fcitx5${FCITX_ADDON_DIRS:+:$FCITX_ADDON_DIRS}"
export XDG_DATA_DIRS="$pkg/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"

set --
if [ -n "${SWEET_TEST_DBUS_CONFIG:-}" ]; then
    set -- "--config-file=$SWEET_TEST_DBUS_CONFIG"
fi
dbus-run-session "$@" -- sh -c '
    fcitx5 --disable=wayland,waylandim,xim,kimpanel,notificationitem,classicui >"$1/fcitx5.log" 2>&1 &
    pid=$!
    python3 "$2/dbus_harness.py" "$3" "$1/fcitx5.log"
    status=$?
    kill $pid 2>/dev/null
    wait "$pid" 2>/dev/null || :
    [ $status -eq 0 ] || { echo "--- fcitx5 log"; tail -40 "$1/fcitx5.log"; }
    exit $status
' sh "$tmp" "$here" "$pkg"
