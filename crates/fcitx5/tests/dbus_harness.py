#!/usr/bin/env python3
"""End-to-end check of the sekkai fcitx5 addon through fcitx5's D-Bus frontend.

Run it with `crates/fcitx5/tests/run-dbus-harness.sh <out>`, which starts a
private fcitx5 on its own D-Bus session with only sekkai enabled, so the
desktop's input method is not touched.

    dbus_harness.py <package dir> <fcitx5 log>

Judgments are asynchronous, so after every keystroke the harness waits until
the preedit stops changing before it looks. Only behaviour that does not
depend on the model's output is a pass/fail check (sekkai M001 SC3, SC4, SC5,
E4, E7, E8); how often a long sentence flushes on its own is printed as a
finding.

The config.txt scenes (sekkai M005 SC4, E6, E7, E8) write
`$XDG_CONFIG_HOME/sekkai/config.txt` of the private fcitx5 (a temporary
directory set by run-dbus-harness.sh) and move its mtime forward explicitly
after every write, so the mtime resolution never hides a change. They compare
runs of the same keystrokes, each started from a fresh focus (an empty commit
log), so the only difference between two runs is the setting.
"""

import os
import re
import statistics
import sys
import time

import dbus
import dbus.mainloop.glib
from gi.repository import GLib

PKG = sys.argv[1].rstrip("/")
LOG = sys.argv[2]

PREEDIT = 1 << 1
FORMATTED_PREEDIT = 1 << 4
CLIENT_SIDE_INPUT_PANEL = 1 << 39

UNDERLINE = 1 << 3
HIGHLIGHT = 1 << 4

SHIFT = 1 << 0

KEYSYMS = {
    " ": 0x20,
    "space": 0x20,
    "Return": 0xFF0D,
    "BackSpace": 0xFF08,
}

# Marks a preedit must never contain (the state is shown by the characters).
MARKS = set("▽▼▲△■□◆◇●○*|[]【】《》〔〕_^")

# A settled preedit is quiet for this long.
QUIET = 0.6
SETTLE_MAX = 15.0

dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()

for _ in range(100):
    if bus.name_has_owner("org.fcitx.Fcitx5"):
        break
    time.sleep(0.1)
else:
    sys.exit("fcitx5 did not start")

im = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", "/org/freedesktop/portal/inputmethod"),
                    "org.fcitx.Fcitx.InputMethod1")
path, _uuid = im.CreateInputContext([("program", "sekkai-harness")])
ic = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", path), "org.fcitx.Fcitx.InputContext1")
controller = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", "/controller"), "org.fcitx.Fcitx.Controller1")

state = {"commit": "", "commits": [], "preedit": "", "formats": [], "updated": time.time()}


def on_commit(text):
    state["commit"] += str(text)
    state["commits"].append(str(text))


def on_preedit(spans, _cursor):
    state["preedit"] = "".join(str(s) for s, _ in spans)
    state["formats"] = [int(f) for s, f in spans if str(s)]
    state["updated"] = time.time()


ic.connect_to_signal("CommitString", on_commit)
ic.connect_to_signal("UpdateFormattedPreedit", on_preedit)


def pump(seconds=0.02):
    end = time.time() + seconds
    ctx = GLib.MainContext.default()
    while time.time() < end:
        while ctx.pending():
            ctx.iteration(False)
        time.sleep(0.003)


settle_times = []


def settle():
    """Waits until no preedit update arrived for QUIET seconds."""
    start = time.time()
    last_seen = state["updated"]
    while time.time() - start < SETTLE_MAX:
        pump(0.02)
        if state["updated"] != last_seen:
            last_seen = state["updated"]
        if time.time() - max(last_seen, start) >= QUIET:
            break
    settle_times.append(max(0.0, last_seen - start))


def key(name, mods=0, wait=True):
    sym = KEYSYMS.get(name, ord(name[0]) if len(name) == 1 else None)
    eaten = ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(mods), False, dbus.UInt32(0))
    ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(mods), True, dbus.UInt32(0))
    pump()
    if wait:
        settle()
    return bool(eaten)


def clear():
    state.update(commit="", commits=[], preedit="", formats=[])


failures = 0


def check(name, got, want):
    global failures
    ok = got == want
    failures += not ok
    print(f"{'ok  ' if ok else 'FAIL'} {name}: {got!r}" + ("" if ok else f" (want {want!r})"))


def preedit_is_clean(p):
    """No marks, and ASCII letters only as unresolved romaji at the end."""
    return not (MARKS & set(p)) and re.fullmatch(r"[^A-Za-z]*[a-z]*", p) is not None


ic.SetCapability(dbus.UInt64(PREEDIT | FORMATTED_PREEDIT | CLIENT_SIDE_INPUT_PANEL))
ic.FocusIn()
controller.SetCurrentIM("sekkai")
pump(0.5)
check("current input method", str(controller.CurrentInputMethod()), "sekkai")

# Warm up: the addon loads the model on first use.
key("a")
key("Return", wait=False)
pump(0.3)
clear()

def log_lines():
    """The addon's lines in the fcitx5 log so far."""
    with open(LOG, encoding="utf-8", errors="replace") as f:
        return [line for line in f.read().splitlines() if line.startswith("sekkai:")]


# (1) sekkai M001 SC3: the model is read from the installed addon's output.
want_line = f"sekkai: zenz model loaded from {PKG}/share/sekkai/zenz-v3.1-xsmall"
with open(LOG, encoding="utf-8", errors="replace") as f:
    log = f.read()
loaded = [line for line in log.splitlines() if want_line in line]
check("model loaded from the addon output", bool(loaded) and all(
    (line.split(want_line, 1)[1][:1] in ("", " ")) for line in loaded), True)
for line in log.splitlines():
    if line.startswith("sekkai:"):
        print(f"     log: {line}")

# (1b) sekkai M005 E7: with no config.txt the first key reads the measured
# defaults and logs them on one line.
DEFAULT_LINE = ("sekkai: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, homophones = true, "
                "reselected = true, disagreement = true, unknown_word = true, punct = attach, stable_k = 1, "
                "zenz_model = xsmall")
check("no config.txt: one line of the defaults", [l for l in log_lines() if l.startswith("sekkai: config")],
      [DEFAULT_LINE])

# (2) sekkai M001 E7: with no preedit, Space, Return and BackSpace go to the app.
for name in ("space", "Return", "BackSpace"):
    check(f"empty preedit: {name} not eaten", key(name), False)
check("empty preedit: nothing committed", state["commit"], "")

# (3) sekkai M001 E4: a short sentence flushes nothing, has no marks, and
# letters only as the unresolved romaji at the end.
clear()
clean = True
for ch in "kyouhaame":
    check_eaten = key(ch)
    clean = clean and check_eaten and preedit_is_clean(state["preedit"])
    clean = clean and all(f & UNDERLINE and not f & HIGHLIGHT for f in state["formats"])
check("short sentence: every key eaten, preedit clean and underlined", clean, True)
check("short sentence: nothing flushed", state["commit"], "")
short = state["preedit"]
check("short sentence: preedit has no letters", re.search(r"[A-Za-z]", short) is None and short != "", True)
print(f"     short preedit: {short!r}")

# (4) A period decides; the next keystroke flushes up to and including it.
key(".")
check("period: nothing flushed yet", state["commit"], "")
key("t")
key("o")
check("after period: commit ends with 。", state["commit"].endswith("。"), True)
check("after period: new preedit remains", state["preedit"] != "", True)
print(f"     committed: {state['commit']!r}, preedit: {state['preedit']!r}")

# (5) Return with a preedit flushes it, then the app gets the Return.
clear()
eaten = key("Return")
check("Return with preedit: commit arrives", state["commit"] != "", True)
check("Return with preedit: not eaten", eaten, False)
check("Return with preedit: preedit cleared", state["preedit"], "")

# (6) sekkai M001 E8: focus out flushes unresolved romaji by the last rule.
for typed, want in (("n", "ん"), ("k", "k")):
    clear()
    key(typed)
    ic.FocusOut()
    pump(0.3)
    check(f"focus out after {typed!r}: commit", state["commit"], want)
    check(f"focus out after {typed!r}: preedit empty", state["preedit"], "")
    ic.FocusIn()
    pump(0.2)

# Finding (not pass/fail): how often a long sentence flushes on its own.
clear()
LONG = "watashihaashitanoasaharokujiniokiteekimadearuitejugyounimaniaumonodaroukatoomoimasu"
for ch in LONG:
    key(ch)
natural = list(state["commits"])
key("Return", wait=False)
pump(0.3)
print(f"     finding: long sentence flushed {len(natural)} time(s) before Enter: {natural!r}")
print(f"     finding: committed in total {state['commit']!r}")

# --- config.txt (sekkai M005 SC4) ---------------------------------------------

CONFIG = os.path.join(os.environ["XDG_CONFIG_HOME"], "sekkai", "config.txt")
os.makedirs(os.path.dirname(CONFIG), exist_ok=True)
stamp = [time.time() - 100000]


def write_config(text):
    """Writes config.txt and moves its mtime forward by 10 s from the last write."""
    with open(CONFIG, "w", encoding="utf-8") as f:
        f.write(text)
    stamp[0] += 10
    os.utime(CONFIG, (stamp[0], stamp[0]))


def new_lines(mark):
    return log_lines()[mark:]


def config_lines(lines):
    return [l for l in lines if l.startswith("sekkai: config:")]


def fresh_focus():
    ic.FocusOut()
    pump(0.3)
    ic.FocusIn()
    pump(0.2)
    clear()


def run_long():
    """Types LONG from a fresh focus: the index of the key at which the first
    commit arrived (None if none before Enter), whether every key was eaten,
    and the text committed in total."""
    fresh_focus()
    first = None
    eaten = True
    for i, ch in enumerate(LONG):
        eaten = key(ch) and eaten
        if first is None and state["commits"]:
            first = i
    key("Return", wait=False)
    pump(0.3)
    return first, eaten, state["commit"]


def later(a, b):
    """a is later than b (None: never)."""
    return b is not None and (a is None or a > b)


# (7) sekkai M005 SC4: the same keystrokes flush earlier with `hold = 1`, and
# later again with a large `stable_k`.
first_default, eaten, total = run_long()
print(f"     finding: defaults: first flush at key {first_default}, committed {total!r}")
write_config("hold = 1\n")
mark = len(log_lines())
first_hold1, eaten, total = run_long()
print(f"     finding: hold = 1: first flush at key {first_hold1}, committed {total!r}")
check("hold = 1: read again on the next key", [("hold = 1," in l) for l in config_lines(new_lines(mark))], [True])
check("hold = 1: flushes earlier than the defaults", later(first_default, first_hold1), True)
check("hold = 1: every key eaten, text committed", eaten and total != "", True)

write_config("hold = 1\nstable_k = 50\n")
mark = len(log_lines())
first_k, eaten, total = run_long()
print(f"     finding: hold = 1, stable_k = 50: first flush at key {first_k}, committed {total!r}")
check("stable_k = 50: read again on the next key",
      [("stable_k = 50," in l) for l in config_lines(new_lines(mark))], [True])
check("stable_k = 50: flushes later than with stable_k = 1", later(first_k, first_hold1), True)
check("stable_k = 50: every key eaten, text committed", eaten and total != "", True)

# (8) sekkai M005 E6: an unknown key and an invalid value log one line each,
# the invalid key falls back to its default, and the IME keeps working.
fresh_focus()
write_config("# E6\nfoo = 1\nhold = 9\nstable_k = 2\n")
mark = len(log_lines())
eaten = key("a") and key("i")
lines = new_lines(mark)
for line in lines:
    print(f"     log: {line}")
check("unknown key: one line", len([l for l in lines if "config.txt:2:" in l and "foo" in l]), 1)
check("hold = 9: one line", len([l for l in lines if "config.txt:3:" in l and "hold" in l]), 1)
check("E6: no other warning", len([l for l in lines if "config.txt:" in l]), 2)
check("E6: hold back to 3, stable_k kept",
      [("hold = 3," in l and "stable_k = 2," in l) for l in config_lines(lines)], [True])
check("E6: keys eaten and the preedit shown", eaten and state["preedit"] != "", True)
key("Return", wait=False)
pump(0.3)
check("E6: Return commits what was typed", state["commit"] != "", True)

# (9) sekkai M005 E8: rewriting config.txt while the preedit is not empty
# neither flushes nor clears it; the next key reads the file and goes on.
fresh_focus()
write_config("hold = 3\nstable_k = 50\n")
for ch in "watashiha":
    key(ch)
before_preedit, before_commit = state["preedit"], state["commit"]
write_config("hold = 1\n")
pump(1.0)
check("E8: nothing changes before the next key",
      (state["preedit"], state["commit"]) == (before_preedit, before_commit), True)
mark = len(log_lines())
sym = KEYSYMS.get("k", ord("k"))
ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0))
ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
ctx = GLib.MainContext.default()
while ctx.pending():
    ctx.iteration(False)
check("E8: the key read the new values", [("hold = 1," in l) for l in config_lines(new_lines(mark))], [True])
check("E8: the reload flushed nothing", state["commit"], before_commit)
check("E8: the preedit kept, the key added", state["preedit"], before_preedit + "k")
settle()
print(f"     finding: after the next judgment: committed {state['commit']!r}, preedit {state['preedit']!r}")
key("Return", wait=False)
pump(0.3)
check("E8: everything typed is committed", state["commit"].startswith(before_commit) and state["commit"] != "", True)

# (10) sekkai M005 SC4: `zenz_model = small` loads small from the addon's
# output off the main loop; keys typed meanwhile are not lost.
fresh_focus()
write_config("zenz_model = small\n")
mark = len(log_lines())
small_line = f"sekkai: zenz model small loaded from {PKG}/share/sekkai/zenz-v3.1-small"
eaten = True
# Typed without waiting, so the keys arrive while small is loading.
for ch in "kyouhaame":
    eaten = key(ch, wait=False) and eaten
typed_before = any(l.startswith(small_line) for l in new_lines(mark))
deadline = time.time() + 120
while time.time() < deadline and not any(l.startswith(small_line) for l in new_lines(mark)):
    pump(0.2)
for ch in "desu":
    eaten = key(ch) and eaten
key("Return", wait=False)
pump(0.3)
lines = new_lines(mark)
for line in lines:
    print(f"     log: {line}")
loaded = [l for l in lines if l.startswith(small_line)]
check("small: loaded from the addon output", len(loaded) == 1 and loaded[0][len(small_line):][:1] in ("", " "), True)
check("small: the settings line names small", [("zenz_model = small" in l) for l in config_lines(lines)], [True])
check("small: every key eaten while loading and after", eaten, True)
check("small: everything typed is committed, no romaji left",
      state["commit"] != "" and re.search(r"[A-Za-z]", state["commit"]) is None, True)
print(f"     finding: small loaded {'before' if typed_before else 'after'} the 9 quick keys; "
      f"committed {state['commit']!r}")

if settle_times:
    s = sorted(settle_times)
    p95 = s[min(len(s) - 1, int(len(s) * 0.95))]
    print(f"     finding: keystroke -> last preedit update over {len(s)} keys: "
          f"median {statistics.median(s) * 1000:.0f} ms, p95 {p95 * 1000:.0f} ms (includes D-Bus)")

print("ALL PASSED" if failures == 0 else f"{failures} FAILED")
sys.exit(1 if failures else 0)
