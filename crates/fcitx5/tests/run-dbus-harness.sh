#!/bin/sh
# Runs dbus_harness.py against a private fcitx5 (own D-Bus session, own
# config and data directories, no Wayland or X11 frontends) with the built
# fluentim addon. The desktop's fcitx5 and its settings are not touched: the
# harness writes config.txt only under the temporary XDG_CONFIG_HOME
# ($tmp/config/fluentim/config.txt), which starts without one.
# The input log goes under the temporary XDG_STATE_HOME
# ($tmp/state/fluentim/log) and HOME is a temporary directory too, so the
# author's log directory is never resolved.
# A config.txt with non-default values is placed in the folder of the former
# product name under the temporary XDG_CONFIG_HOME; the harness checks that the
# addon ignores it and leaves it unchanged.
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

[ -f "$pkg/lib/fcitx5/fluentim.so" ] || { echo "run-dbus-harness: $pkg/lib/fcitx5/fluentim.so not found" >&2; exit 1; }

mkdir -p "$tmp/config/fcitx5" "$tmp/data"
former="sek""kai" # former product name
mkdir -p "$tmp/config/$former"
printf 'hold = 1\nstable_k = 5\nthreshold_nats = 9.0\nlog = off\n' > "$tmp/config/$former/config.txt"
touch -d @1000000000 "$tmp/config/$former/config.txt"
cat > "$tmp/config/fcitx5/profile" <<PROFILE
[Groups/0]
Name=Default
Default Layout=us
DefaultIM=fluentim

[Groups/0/Items/0]
Name=keyboard-us
Layout=

[Groups/0/Items/1]
Name=fluentim
Layout=

[GroupOrder]
0=Default
PROFILE

# The models, the dictionary and the Mitsume bundle must come from the addon's
# output, not from the environment or the user's data directory.
unset FLUENTIM_DICT FLUENTIM_ZENZ FLUENTIM_MITSUME WAYLAND_DISPLAY DISPLAY
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" XDG_CACHE_HOME="$tmp/cache"
mkdir -p "$tmp/home"
export XDG_STATE_HOME="$tmp/state" HOME="$tmp/home" FLUENTIM_HARNESS_TMP="$tmp"
case "$XDG_STATE_HOME/fluentim/log" in
    "$tmp"/*) ;;
    *) echo "run-dbus-harness: the log directory is not under $tmp" >&2; exit 1 ;;
esac
# An install of the former product on this machine (e.g. in ~/.nix-profile)
# must not leak into the private fcitx5: inherited data and addon directories
# that hold its conf files or library are left out, so the input method list
# shows only what the package under test and fcitx5 itself provide.
without_former() { # <colon list> <file under each dir>...
    list=$1
    shift
    kept=
    old_ifs=$IFS
    IFS=:
    for d in $list; do
        skip=
        for f in "$@"; do
            [ -e "$d/$f" ] && skip=1
        done
        if [ -n "$skip" ]; then
            echo "run-dbus-harness: leaving out $d (former product name)" >&2
        elif [ -n "$d" ]; then
            kept="${kept:+$kept:}$d"
        fi
    done
    IFS=$old_ifs
    printf '%s' "$kept"
}
addon_dirs=$(without_former "${FCITX_ADDON_DIRS:-}" "$former.so")
data_dirs=$(without_former "${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" \
    "fcitx5/inputmethod/$former.conf" "fcitx5/addon/$former.conf")
export FCITX_ADDON_DIRS="$pkg/lib/fcitx5${addon_dirs:+:$addon_dirs}"
export XDG_DATA_DIRS="$pkg/share${data_dirs:+:$data_dirs}"

set --
if [ -n "${FLUENTIM_TEST_DBUS_CONFIG:-}" ]; then
    set -- "--config-file=$FLUENTIM_TEST_DBUS_CONFIG"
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
