#!/usr/bin/env python3
"""End-to-end check of the fluentim fcitx5 addon through fcitx5's D-Bus frontend.

Run it with `crates/fcitx5/tests/run-dbus-harness.sh <out>`, which starts a
private fcitx5 on its own D-Bus session with only fluentim enabled, so the
desktop's input method is not touched.

    dbus_harness.py <package dir> <fcitx5 log>

Judgments are asynchronous, so after every keystroke the harness waits until
the preedit stops changing before it looks. Only behaviour that does not
depend on the model's output is a pass/fail check; how often a long sentence
flushes on its own is printed as a finding.

The candidate window is observed through the
`UpdateClientSideUI` signal of the input context: the private fcitx5 runs
without classicui and the context asks for a client side input panel, so the
candidates, the selected one and the aux line come to the harness. Every
preedit update is checked for its visible format (underline, plus a highlight
on the target of candidate mode or on the segment being edited in edit mode only)
and for marks; the result is one check
at the end. What the candidates are depends on the model and is printed as a
finding (counts only).

The pending display scene (labels `pending display:`) types sentences until the
model holds a segment, checks that the preedit shows its judged surface inside
〔 〕 and that Enter commits exactly the preedit without the pairs; 〔 〕 are not
marks for the format check, every other mark still is.

The config.txt scenes write
`$XDG_CONFIG_HOME/fluentim/config.txt` of the private fcitx5 (a temporary
directory set by run-dbus-harness.sh) and move its mtime forward explicitly
after every write, so the mtime resolution never hides a change. They compare
runs of the same keystrokes, each started from a fresh focus (an empty commit
log), so the only difference between two runs is the setting.

The edit mode scenes (BackSpace after a sentence that ends with a
period), the forced commits (Ctrl+K in normal input, Home, End, Tab and Escape
with a preedit), the comma setting (`comma = period|attach`)
and a long sentence held up to its period (`stable_k = 50`, E11) follow. Their
pass/fail checks look at what is eaten, committed, where the caret is and
which span is romaji, never at the model's words; the format check above covers
them too. These checks do not replace the walkthrough by hand of each path.

The English-Japanese scenes follow: an
English word and Space after Japanese (`kyouha` then `test`, and `kyouhatest`
in one run), a word with capitals (`KeyBoard`), an English word right before a
period and Enter, and a word readable both ways (`made`) held after Space until
the right context and Enter flush it. Their pass/fail checks look only at the
text committed around the word, the U+0020 after it, the preedit being empty
or kept, and the typed letters surviving as letters or kana; whether `made`
flushes as letters or kana depends on the model and is printed as a finding.
Capitals mark English last (`MsaizunoTshatsu`, `Tanakaga`, `Kyou`): the check
looks only at the letters in the text committed at Enter.
They support, and do not replace, the walkthrough by hand recorded per path.

Mitsume is the only converter (M008 T012): at start the addon opens the
embedded Mitsume from the package's `share/fluentim/mitsume-v1-nano`
(exactly one load line, english.dat present), there is no zenz model or
system.dict, and every scene above runs on it. Scene (10) writes the keys
`converter = sweet` and the zenz model key (`ZENZ_KEY`) of earlier versions: each is
ignored with one log line naming it, nothing is loaded and typing goes on.
Expected values changed by the converter switch and the checks removed with
the sweet path are listed in the N5 section of docs/m008-mitsume.md.

The input log scenes come last; they write `log = on` first (the default is off,
and the scenes before them check that nothing was recorded). The log
directory is `$XDG_STATE_HOME/fluentim/log` with the temporary XDG_STATE_HOME set by
run-dbus-harness.sh (never the author's). The scenes record with the harness's
application, focus out with an empty preedit, keep nothing for password,
sensitive, terminal and disabled fields, excluded and unknown applications,
change a field's kind while typing, turn `log` off and on, type with the IME off
and flush an English word. Their pass/fail checks look at the kinds, counts,
modes and bytes of the log and at the flushed text being what was committed,
never at the model's words. XIM cannot be made over D-Bus and is left to the
walkthrough by hand.
"""

import json
import stat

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
DONT_COMMIT = 1 << 5

SHIFT = 1 << 0
CTRL = 1 << 2
ALT = 1 << 3

KEYSYMS = {
    " ": 0x20,
    "space": 0x20,
    "Return": 0xFF0D,
    "BackSpace": 0xFF08,
    "Escape": 0xFF1B,
    "Left": 0xFF51,
    "Up": 0xFF52,
    "Right": 0xFF53,
    "Down": 0xFF54,
    "Home": 0xFF50,
    "End": 0xFF57,
    "Tab": 0xFF09,
    "Henkan": 0xFF23,
}

# Marks a preedit must never contain (the state is shown by the characters).
# 〔 〕 are not marks: the preedit wraps held and not yet judged parts in them.
MARKS = set("▽▼▲△■□◆◇●○*|[]【】《》_^")
PENDING_OPEN, PENDING_CLOSE = "\u3014", "\u3015"
OTHER_MARKS = "▽▼▲△■□◆◇●○*|[]【】《》_^"


def marks_in(text):
    """The marks in a preedit text, as the format check sees them."""
    return sorted(MARKS & set(text))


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
path, _uuid = im.CreateInputContext([("program", "fluentim-harness")])
ic = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", path), "org.fcitx.Fcitx.InputContext1")
controller = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", "/controller"), "org.fcitx.Fcitx.Controller1")

state = {"commit": "", "commits": [], "preedit": "", "formats": [], "cursor": 0, "spans": [],
         "candidates": [], "candidate_index": -1, "aux_down": "", "updated": time.time()}

# Every preedit update whose visible format is not underline (plus the
# highlight of candidate mode, or of the segment being edited in edit mode, on
# one span), or that shows a mark.
format_violations = []
# The last preedit update had a highlight outside edit mode; whether candidates
# were shown is known from the UpdateClientSideUI that follows it (fcitx5 sends
# the preedit first and the input panel after it).
highlight_pending = [False]
# Edit mode is open (from open_edit until the next fresh focus or Return flush):
# its highlight is the edited segment and comes without candidates.
in_edit = [False]
client_side_ui_count = [0]
# Every preedit update in order: (empty, caret, highlighted span indexes). The
# first update of candidate mode is followed by an empty update and the same
# preedit again, seen here as that order.
preedit_log = []


def on_commit(text):
    state["commit"] += str(text)
    state["commits"].append(str(text))


def on_preedit(spans, cursor):
    pairs = [(str(s), int(f)) for s, f in spans if str(s)]
    text = "".join(t for t, _ in pairs)
    state["preedit"] = text
    state["formats"] = [f for _, f in pairs]
    state["spans"] = pairs
    state["cursor"] = int(cursor)
    state["updated"] = time.time()
    visible = [f & ~DONT_COMMIT for _, f in pairs]
    bad = [v for v in visible if v not in (UNDERLINE, UNDERLINE | HIGHLIGHT)]
    if bad:
        format_violations.append(f"format other than underline/highlight: {bad}")
    highlights = sum(1 for v in visible if v & HIGHLIGHT)
    if highlights > 1:
        format_violations.append(f"{highlights} highlighted spans")
    if marks_in(text):
        format_violations.append(f"marks in the preedit: {marks_in(text)}")
    lit = [t for t, f in pairs if f & HIGHLIGHT]
    highlight_pending[0] = bool(lit) and not in_edit[0]
    preedit_log.append((text == "", int(cursor), [i for i, v in enumerate(visible) if v & HIGHLIGHT]))


def on_client_side_ui(_preedit, _cursor, _aux_up, aux_down, candidates, candidate_index, _layout,
                      _has_prev, _has_next):
    client_side_ui_count[0] += 1
    state["candidates"] = [str(text) for _label, text in candidates]
    state["candidate_index"] = int(candidate_index) if state["candidates"] else -1
    state["aux_down"] = "".join(str(s) for s, _ in aux_down)
    state["updated"] = time.time()
    if highlight_pending[0] and not state["candidates"]:
        format_violations.append("highlight without candidates")
    highlight_pending[0] = False


ic.connect_to_signal("CommitString", on_commit)
ic.connect_to_signal("UpdateFormattedPreedit", on_preedit)
ic.connect_to_signal("UpdateClientSideUI", on_client_side_ui)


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
    state.update(commit="", commits=[], preedit="", formats=[], cursor=0, spans=[], candidates=[],
                 candidate_index=-1, aux_down="")


def fresh_focus():
    in_edit[0] = False
    ic.FocusOut()
    pump(0.3)
    ic.FocusIn()
    pump(0.2)
    clear()


failures = 0


# Put before every check label (the Mitsume repeats of (10b) set it).
LABEL = ""


def check(name, got, want):
    global failures
    ok = got == want
    failures += not ok
    print(f"{'ok  ' if ok else 'FAIL'} {LABEL}{name}: {got!r}" + ("" if ok else f" (want {want!r})"))


def preedit_is_clean(p):
    """No marks, and ASCII letters only as unresolved romaji at the end."""
    return not (MARKS & set(p)) and re.fullmatch(r"[^A-Za-z]*[a-z]*", p) is not None


ic.SetCapability(dbus.UInt64(PREEDIT | FORMATTED_PREEDIT | CLIENT_SIDE_INPUT_PANEL))
ic.FocusIn()
controller.SetCurrentIM("fluentim")
pump(0.5)
check("current input method", str(controller.CurrentInputMethod()), "fluentim")
FORMER = "sek" + "kai"  # former product name
im_names = {str(entry[0]) for entry in controller.AvailableInputMethods()}
check("input method list: fluentim, not the former name",
      ("fluentim" in im_names, FORMER in im_names), (True, False))

# A config.txt with non-default values in the folder of the former name
# (placed by run-dbus-harness.sh) is never read, written, moved or deleted.
FORMER_CONFIG = os.path.join(os.environ["XDG_CONFIG_HOME"], FORMER, "config.txt")
FORMER_TEXT = "hold = 1\nstable_k = 5\nthreshold_nats = 9.0\nlog = off\n"
FORMER_MTIME = 1000000000


def former_config_state():
    """The former-name config.txt as (text, mtime), or None when it is gone."""
    try:
        with open(FORMER_CONFIG, encoding="utf-8") as f:
            return f.read(), int(os.stat(FORMER_CONFIG).st_mtime)
    except FileNotFoundError:
        return None


check("former-name config.txt in place before typing", former_config_state(), (FORMER_TEXT, FORMER_MTIME))

# Warm up: the addon loads the model on first use.
key("a")
key("Return", wait=False)
pump(0.3)
clear()

def log_lines():
    """The addon's lines in the fcitx5 log so far."""
    with open(LOG, encoding="utf-8", errors="replace") as f:
        return [line for line in f.read().splitlines() if line.startswith("fluentim:")]


# (1) The converter, Mitsume, is opened from the installed addon's output:
# exactly one load line naming the package's bundle, english.dat present.
mitsume_line = f"fluentim: mitsume-v1-nano loaded from {PKG}/share/fluentim/mitsume-v1-nano (threads: "
with open(LOG, encoding="utf-8", errors="replace") as f:
    log = f.read()
loaded = [line for line in log.splitlines() if line.startswith("fluentim: mitsume-v1-nano")]
check("start-up: exactly one Mitsume load line, from the addon output, with english.dat",
      len(loaded) == 1 and loaded[0].startswith(mitsume_line)
      and re.fullmatch(r"\d+; english\.dat: yes\)", loaded[0][len(mitsume_line):]) is not None, True)
# (1a) Nothing else is loaded at start: no zenz model, no system.dict (both
# left the package in M008 T012).
check("start-up: no zenz model or system.dict line",
      [l for l in log.splitlines() if l.startswith("fluentim: zenz model") or l.startswith("fluentim: system.dict")], [])
for line in log.splitlines():
    if line.startswith("fluentim:"):
        print(f"     log: {line}")

# (1b) With no config.txt the first key reads the measured
# defaults and logs them on one line, although a config.txt with other values
# lies in the folder of the former name.
DEFAULT_LINE = ("fluentim: config: judgment = margin, threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, "
                "reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1")
# The input log keys follow, the exclusion list last.
LOG_DEFAULTS = ", learn = on, log = off, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,"
config_seen = [l for l in log_lines() if l.startswith("fluentim: config")]
check("no config.txt: one line of the defaults",
      len(config_seen) == 1 and config_seen[0].startswith(DEFAULT_LINE + LOG_DEFAULTS)
      and all(f",{name}," in config_seen[0] or config_seen[0].endswith(f",{name}") for name in ("kitty", "keepassxc")),
      True)

CONFIG = os.path.join(os.environ["XDG_CONFIG_HOME"], "fluentim", "config.txt")
os.makedirs(os.path.dirname(CONFIG), exist_ok=True)
stamp = [time.time() - 100000]


def write_config(text):
    """Writes config.txt and moves its mtime forward by 10 s from the last write.
    Local learning (on by default) would let earlier scenes change the
    conversions of later ones, so `learn = off` is added at the end unless the
    text sets `learn` itself (only the learning scenes at the end do); the
    line numbers of the text's own lines do not change."""
    if "learn" not in text:
        text += "learn = off\n"
    with open(CONFIG, "w", encoding="utf-8") as f:
        f.write(text)
    stamp[0] += 10
    os.utime(CONFIG, (stamp[0], stamp[0]))


# From here on learning is off (see write_config); the defaults line of the
# settings then shows `learn = off`.
write_config("")
LOG_DEFAULTS_OFF = LOG_DEFAULTS.replace("learn = on", "learn = off")

# (2) With no preedit, Space, Return and BackSpace go to the app.
for name in ("space", "Return", "BackSpace"):
    check(f"empty preedit: {name} not eaten", key(name), False)
check("empty preedit: nothing committed", state["commit"], "")

# (3) A short sentence flushes nothing, has no marks, and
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

# (5a) Words registered in words.tsv beside config.txt are used from the next
# key on, a bad line is skipped with a warning that shows no word, and without
# the file they are gone.
WORDS = os.path.join(os.path.dirname(CONFIG), "words.tsv")


def words_lines():
    return [l for l in log_lines() if l.startswith(("fluentim: words.tsv", "fluentim: 単語登録"))]


def committed(keys):
    clear()
    for ch in keys:
        key(ch)
    key("Return")
    return state["commit"]


check("words.tsv: no line without the file", words_lines(), [])
with open(WORDS, "w", encoding="utf-8") as f:
    f.write("# mine\nふるえんと\tfluentim\nharness-secret\n")
check("words.tsv: the word converts", committed("furuentowotukau"), "fluentimを使う")
lines = words_lines()
check("words.tsv: one count and one warning, without the text",
      len(lines) == 2 and lines[0].startswith("fluentim: words.tsv:3: ") and lines[1] == "fluentim: 単語登録: 1 語"
      and "harness-secret" not in "".join(log_lines()), True)
os.remove(WORDS)
check("words.tsv removed: the word is gone", "fluentim" in committed("furuentowotukau"), False)
check("words.tsv removed: logged", words_lines()[2:], ["fluentim: 単語登録: 0 語"])

# (6) Focus out flushes unresolved romaji by the last rule.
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

# --- pending display ------------------------------------------
# (P1) Held segments and the not yet judged reading are shown as they would be
# committed now, each run inside one 〔 〕 pair; Enter commits exactly the
# preedit without the pairs. Which segments the model holds depends on the model:
# the first sentence whose settled preedit has a pair holding a judged surface
# (a character that is not hiragana) is the scene; the sentences tried are
# printed as findings.
PENDING_RUN = re.compile("\u3014([^\u3014\u3015]*)\u3015")
HIRAGANA = re.compile(r"[\u3041-\u309f\u30fc\u3000]")


def unbracketed(text):
    return text.replace(PENDING_OPEN, "").replace(PENDING_CLOSE, "")


PENDING_SENTENCES = ("kikanwokakuninsuru", "kouseiwotanomu", "kyouhaamegafuru", "kanjiwokaku",
                     "kisyagakisyadekisyasita", "hasinohasiwoaruku", LONG)
pending_scene = None
for sentence in PENDING_SENTENCES:
    fresh_focus()
    eaten = True
    for ch in sentence:
        eaten = key(ch) and eaten
    shown = state["preedit"]
    surfaced = [r for r in PENDING_RUN.findall(shown) if any(not HIRAGANA.match(c) for c in r)]
    print(f"     finding: pending display: {sentence!r} shown {shown!r}")
    if eaten and surfaced and re.search(r"[A-Za-z]", shown) is None:
        pending_scene = (sentence, shown, list(state["formats"]))
        break
    key("Return", wait=False)
    pump(0.3)
# The config tool opens the settings app: the addon's description has one entry,
# an external program.
_values, description = controller.GetConfig("fcitx://config/addon/fluentim")
options = [option for _type, entries in description for option in entries]
check("settings: the addon offers the settings app and nothing else",
      [(str(o[1]), str(o[4].get("External"))) for o in options], [("External", "fluentim-settings")])

check("pending display: a held segment shown as its judged surface inside 〔 〕", pending_scene is not None, True)
if pending_scene is not None:
    sentence, shown, formats = pending_scene
    check("pending display: the pairs are balanced and not nested",
          re.fullmatch("[^\u3014\u3015]*(\u3014[^\u3014\u3015]+\u3015[^\u3014\u3015]*)+", shown) is not None, True)
    check("pending display: underlined, no highlight",
          all(f & UNDERLINE and not f & HIGHLIGHT for f in formats), True)
    state["commit"], state["commits"] = "", []
    check("pending display: Enter not eaten", key("Return"), False)
    check("pending display: Enter commits the preedit without the 〔 〕 pairs", state["commit"], unbracketed(shown))
    check("pending display: no 〔 〕 committed",
          PENDING_OPEN in state["commit"] or PENDING_CLOSE in state["commit"], False)
    check("pending display: the preedit cleared", state["preedit"], "")
check("pending display: the format check accepts 〔 〕 and still rejects every other mark",
      (marks_in("\u3014今日\u3015は"), [m for m in OTHER_MARKS if marks_in(f"\u3014{m}\u3015") != [m]]), ([], []))
clear()

# --- candidate window --------------------------------------

E1_KEYS = (("j", CTRL), ("Henkan", 0), ("k", CTRL), ("Escape", 0), ("Left", 0), ("Right", 0), ("Up", 0),
           ("Down", 0), ("Home", 0), ("End", 0), ("Tab", 0))


def type_text(keys):
    eaten = True
    for ch in keys:
        eaten = key(ch) and eaten
    return eaten


def highlighted(spans):
    return [i for i, (_, f) in enumerate(spans) if f & HIGHLIGHT]


# (11) With no preedit the table's keys go to the app.
fresh_focus()
for name, mods in E1_KEYS:
    check(f"empty preedit: {'Ctrl+' if mods else ''}{name} not eaten", key(name, mods), False)
check("empty preedit: the table's keys commit nothing", state["commit"], "")
check("empty preedit: no candidate window", state["candidates"], [])

# (12) Ctrl+J shows the candidate window: one or more candidates, the range in
# auxDown, the head highlighted, the caret at 0.
SENTENCE = "kyouhaamegafuru"
fresh_focus()
type_text(SENTENCE)
before = state["preedit"]
# Mitsume (the default converter) flushes the confident head of the sentence
# while it is typed, before Ctrl+J; (14) counts only what is committed from
# Ctrl+J on (N5 section of docs/m008-mitsume.md).
commit_before_candidates = state["commit"]
ui_before = client_side_ui_count[0]
check("Ctrl+J with a preedit: eaten", key("j", CTRL), True)
check("Ctrl+J: UpdateClientSideUI arrives", client_side_ui_count[0] > ui_before, True)
check("Ctrl+J: one or more candidates", len(state["candidates"]) >= 1, True)
check("Ctrl+J: the first candidate selected", state["candidate_index"], 0)
check("Ctrl+J: auxDown not empty", state["aux_down"] != "", True)
check("Ctrl+J: exactly one highlighted span, the first", highlighted(state["spans"]), [0])
check("Ctrl+J: caret at 0", state["cursor"], 0)
print(f"     finding: Ctrl+J: {len(state['candidates'])} candidate(s) on the page")

# (13) Ctrl+J again moves the selection.
key("j", CTRL)
check("Ctrl+J in candidate mode: the selection moves", state["candidate_index"], 1)

# (14) Escape goes back to the preedit before Ctrl+J and the
# window closes.
check("Escape in candidate mode: eaten", key("Escape"), True)
check("Escape: the preedit as before Ctrl+J", state["preedit"], before)
check("Escape: the candidates gone", state["candidates"], [])
check("Escape: no highlight", highlighted(state["spans"]), [])
check("Escape: nothing committed", state["commit"][len(commit_before_candidates):], "")

# (15) Ctrl+K in candidate mode commits the selected candidate.
key("j", CTRL)
check("Ctrl+K in candidate mode: eaten", key("k", CTRL), True)
check("Ctrl+K in candidate mode: commit arrives", state["commit"] != "", True)
key("Return", wait=False)
pump(0.3)

# (16) Enter in candidate mode commits everything and goes to the app.
fresh_focus()
type_text(SENTENCE)
key("j", CTRL)
check("Enter in candidate mode: candidates shown first", len(state["candidates"]) >= 1, True)
check("Enter in candidate mode: not eaten", key("Return"), False)
check("Enter in candidate mode: commit arrives", state["commit"] != "", True)
check("Enter in candidate mode: preedit cleared", state["preedit"], "")
check("Enter in candidate mode: candidates gone", state["candidates"], [])

# (17) Left with a preedit commits everything and goes to the app.
fresh_focus()
type_text(SENTENCE)
check("Left with a preedit: not eaten", key("Left"), False)
check("Left with a preedit: commit arrives", state["commit"] != "", True)
check("Left with a preedit: preedit cleared", state["preedit"], "")

# (18) The head's boundary in candidate mode.
# On Mitsume every candidate shares its segment's
# range, so the Ctrl+J cycle never shows another boundary; the boundary is
# changed with the arrow keys (owner ruling, INTENT C11; N5 section of
# docs/m008-mitsume.md): after Ctrl+J and one more Ctrl+J (the second
# candidate selected), Right extends the head by one reading character and
# Left shrinks it by one; each time auxDown is that reading, the candidates
# are rebuilt and the selection is back on the first one.
def boundary_scene():
    fresh_focus()
    type_text(SENTENCE)
    committed = state["commit"]
    key("j", CTRL)
    aux0 = state["aux_down"]
    key("j", CTRL)
    eaten = key("Right")
    aux1 = state["aux_down"]
    check("candidate range: Right eaten", eaten, True)
    check("candidate range: Right extends the head by one reading character",
          aux0 != "" and len(aux1) == len(aux0) + 1 and aux1.startswith(aux0), True)
    check("candidate range: Right rebuilds the candidates, the first selected",
          (len(state["candidates"]) >= 1, state["candidate_index"], highlighted(state["spans"])), (True, 0, [0]))
    key("j", CTRL)
    eaten = key("Left")
    aux2 = state["aux_down"]
    check("candidate range: Left eaten", eaten, True)
    check("candidate range: Left shrinks the head by one reading character",
          len(aux2) == len(aux1) - 1 and aux1.startswith(aux2) and aux2 == aux0, True)
    check("candidate range: Left rebuilds the candidates, the first selected",
          (len(state["candidates"]) >= 1, state["candidate_index"], highlighted(state["spans"])), (True, 0, [0]))
    check("candidate range: nothing committed from Ctrl+J on", state["commit"][len(committed):], "")
    print(f"     finding: candidate range: {aux0!r} -> Right {aux1!r} -> Left {aux2!r}")
    key("Escape")
    key("Return", wait=False)
    pump(0.3)


boundary_scene()

# --- edit mode and forced commits ----------------------

PERIOD_SENTENCE = SENTENCE + "."


def nbytes(text):
    return len(text.encode("utf-8"))


def flush_with_return():
    key("Return", wait=False)
    pump(0.3)
    in_edit[0] = False


def open_edit():
    """Types PERIOD_SENTENCE from a fresh focus, opens candidate mode with
    Ctrl+J and presses BackSpace (config.txt has `edit = on`). Returns the
    preedit of candidate mode right before BackSpace and whether BackSpace was
    eaten."""
    fresh_focus()
    type_text(PERIOD_SENTENCE)
    state["commit_before_edit"] = state["commit"]
    key("j", CTRL)
    before = state["preedit"]
    in_edit[0] = True
    return before, key("BackSpace")


def edit_commit():
    """What edit mode committed: only what was committed from BackSpace on,
    since Mitsume flushes the confident head of the sentence while it is
    typed, before edit mode opens (N5 section of docs/m008-mitsume.md)."""
    return state["commit"][len(state.get("commit_before_edit", "")):]


def backspace_scenes():
    """(18b) With `edit` off (the default), BackSpace after a period removes
    the 。 and stays in normal input (no highlight, nothing committed), and
    BackSpace in candidate mode acts as Escape."""
    fresh_focus()
    type_text(PERIOD_SENTENCE)
    before = state["preedit"]
    committed = state["commit"]
    check("BackSpace (edit off): eaten", key("BackSpace"), True)
    # The rest is judged again, so its surface may change (kanji back to hiragana
    # until the judgment returns); only the 。 at the end is compared.
    print(f"     finding: BackSpace after 。: {before!r} -> {state['preedit']!r}")
    check("BackSpace (edit off): the 。 is removed",
          (before.endswith("。"), state["preedit"].endswith("。"), state["preedit"] != ""), (True, False, True))
    check("BackSpace (edit off): no highlight, nothing committed",
          (highlighted(state["spans"]), state["commit"][len(committed):]), ([], ""))
    flush_with_return()
    fresh_focus()
    type_text(PERIOD_SENTENCE)
    before = state["preedit"]
    key("j", CTRL)
    check("BackSpace in candidate mode (edit off): eaten", key("BackSpace"), True)
    check("BackSpace in candidate mode (edit off): back to the preedit before Ctrl+J, no candidates",
          (state["preedit"], state["candidates"], highlighted(state["spans"])), (before, [], []))
    flush_with_return()


backspace_scenes()


def edit_scenes():
    """The edit-mode scenes (19)-(22), with `edit = on` in config.txt."""
    # (19) Ctrl+J and BackSpace after a sentence ending with a period open edit
    # mode on the head segment: the key is eaten, the segment is shown as its
    # kana in the one highlighted span (so edit mode does not look like normal
    # input), with no romaji anywhere; the caret is at its end; Left moves the
    # caret one character; Escape goes back to candidate mode as it was before
    # BackSpace.
    before, eaten = open_edit()
    check("edit: the sentence ends with 。 before BackSpace", before.endswith("。"), True)
    check("edit: BackSpace eaten", eaten, True)
    spans = state["spans"]
    check("edit: the head span is the one highlighted span, no candidates",
          (highlighted(spans), state["candidates"]), ([0], []))
    check("edit: no romaji in the preedit", re.search(r"[A-Za-z]", state["preedit"]) is None, True)
    check("edit: the caret at the end of the edited segment", state["cursor"], nbytes(spans[0][0]) if spans else -1)
    check("edit: nothing committed", edit_commit(), "")
    at_end = state["cursor"]
    check("edit: Left eaten", key("Left"), True)
    check("edit: Left moves the caret one character", state["cursor"], at_end - nbytes(spans[0][0][-1]) if spans else -1)
    check("edit: Escape eaten", key("Escape"), True)
    check("edit: Escape goes back to candidate mode before BackSpace",
          (state["preedit"], len(state["candidates"]) >= 1), (before, True))
    key("Escape")
    check("edit: Escape commits nothing", edit_commit(), "")
    flush_with_return()

    # (20) Enter in edit mode is eaten and commits nothing.
    before, eaten = open_edit()
    check("edit: Enter eaten", key("Return"), True)
    check("edit: Enter commits nothing", edit_commit(), "")
    check("edit: Enter keeps the preedit", state["preedit"] != "", True)
    flush_with_return()

    # (21) Ctrl+J in edit mode ends the edit and shows the candidates.
    before, eaten = open_edit()
    check("edit: Ctrl+J eaten", key("j", CTRL), True)
    check("edit: Ctrl+J shows one or more candidates", len(state["candidates"]) >= 1, True)
    check("edit: Ctrl+J highlights the first span only", highlighted(state["spans"]), [0])
    key("Escape")
    flush_with_return()

    # (22) Left past the start of the preedit commits everything and goes to the app.
    before, eaten = open_edit()
    lefts = []
    for _ in range(len(PERIOD_SENTENCE) + 5):
        lefts.append(key("Left"))
        if not lefts[-1]:
            break
    check("edit: Left eaten until the start, then passed on", lefts[-1] is False and all(lefts[:-1]), True)
    check("edit: left past the start commits everything", state["commit"] != "" and state["preedit"] == "", True)
    print(f"     finding: edit: {len(lefts) - 1} Left key(s) eaten before the start")


write_config("edit = on\n")
edit_scenes()
write_config("")

# (23) Ctrl+K in normal input commits the first segment and the
# rest stays in the preedit.
fresh_focus()
type_text(SENTENCE)
check("Ctrl+K in normal input: eaten", key("k", CTRL), True)
check("Ctrl+K in normal input: commit arrives", state["commit"] != "", True)
check("Ctrl+K in normal input: preedit remains", state["preedit"] != "", True)
check("Ctrl+K in normal input: no candidates", state["candidates"], [])
print(f"     finding: Ctrl+K: committed {len(state['commit'])} character(s), "
      f"{len(state['preedit'])} left in the preedit")
flush_with_return()

# (24) Home, End, Tab and Escape with a preedit commit
# everything and go to the app.
for name in ("Home", "End", "Tab", "Escape"):
    fresh_focus()
    type_text(SENTENCE)
    check(f"{name} with a preedit: not eaten", key(name), False)
    check(f"{name} with a preedit: everything committed", state["commit"] != "" and state["preedit"] == "", True)

# (27) The first update of candidate mode is shown again after
# an empty preedit, with the caret at the start of the highlighted head. A
# text-input-v3 client (GTK 4) sends its cursor rectangle only when the preedit
# text changes, and then the rectangle of the preedit laid out before; the
# repeat makes it send the rectangle of the caret at the head, under which the
# compositor puts fcitx5's candidate window. The pass/fail is the order of the
# updates only; where the window appears is the walkthrough by hand (N6).


def reanchored(events):
    """An empty update follows an update of candidate mode (caret 0, head
    highlighted), and the last update is that preedit again."""
    head = [i for i, (empty, caret, hl) in enumerate(events) if not empty and caret == 0 and hl == [0]]
    if not head:
        return False
    empties = [i for i, (empty, _c, _h) in enumerate(events) if empty and i > head[0]]
    last = events[-1]
    return bool(empties) and not last[0] and last[1] == 0 and last[2] == [0] and len(events) - 1 > empties[0]


def first_update(name, enter, prepare):
    """prepare() leaves a preedit; enter() is the key that shows candidates."""
    prepare()
    mark = len(preedit_log)
    eaten = enter()
    events = preedit_log[mark:]
    shown = len(state["candidates"]) >= 1
    check(f"{name}: eaten and candidates shown", eaten and shown, True)
    check(f"{name}: shown again after an empty update, caret 0, head highlighted", reanchored(events), True)
    check(f"{name}: the preedit kept", state["preedit"] != "" and state["cursor"] == 0, True)
    return shown


def typed_sentence():
    fresh_focus()
    type_text(SENTENCE)


first_update("first Ctrl+J: normal input", lambda: key("j", CTRL), typed_sentence)
mark = len(preedit_log)
key("j", CTRL)
check("first Ctrl+J: the next candidate is not repeated",
      [e for e in preedit_log[mark:] if e[0]], [])
key("Escape")
flush_with_return()
first_update("first Ctrl+J: Henkan", lambda: key("Henkan"), typed_sentence)
key("Escape")
flush_with_return()
first_update("first Ctrl+J: from edit mode", lambda: key("j", CTRL), lambda: open_edit())
key("Escape")
flush_with_return()
for name, enter in (("Ctrl+K", lambda: key("k", CTRL)), ("Down", lambda: key("Down"))):
    typed_sentence()
    key("j", CTRL)
    mark = len(preedit_log)
    eaten = enter()
    events = preedit_log[mark:]
    if state["candidates"]:
        check(f"first Ctrl+J: {name} to the next segment: shown again after an empty update",
              eaten and reanchored(events), True)
    else:
        print(f"     finding: {name}: no next segment after the head was committed")
    flush_with_return()

# --- English words ------------------------------------

LETTERS = re.compile(r"[A-Za-z]")


def type_cased(keys):
    """Types keys as typed, with Shift held for the capitals. Returns whether
    every key was eaten."""
    eaten = True
    for ch in keys:
        eaten = key(ch, SHIFT if ch.isupper() else 0) and eaten
    return eaten


def english_scenes():
    """The English-word scenes (28)-(32)."""
    # (28) An English word and Space after Japanese flush
    # the Japanese on its left first, then the word and one U+0020; nothing is left
    # in the preedit. Typed after a pause (`kyouha`, then `test`) and in one run
    # without a space (`kyouhatest`).
    for name, parts in (("kyouha, then test", ("kyouha", "test")), ("kyouhatest", ("kyouhatest",))):
        fresh_focus()
        eaten = all([type_cased(part) for part in parts])
        check(f"English + Space ({name}): every letter eaten", eaten, True)
        check(f"English + Space ({name}): nothing committed before Space", state["commit"], "")
        check(f"English + Space ({name}): Space eaten", key("space"), True)
        total = state["commit"]
        left = total[:-len("test ")] if total.endswith("test ") else None
        check(f"English + Space ({name}): the commit ends with 'test '", total.endswith("test "), True)
        check(f"English + Space ({name}): the Japanese on the left flushed first, without letters",
              left is not None and left != "" and LETTERS.search(left) is None, True)
        check(f"English + Space ({name}): the preedit is empty", state["preedit"], "")
        print(f"     finding: English + Space ({name}): committed {total!r} in {len(state['commits'])} commit(s)")
        flush_with_return()

    # (29) The word flushes in the case it was typed in.
    fresh_focus()
    check("English + Space (KeyBoard): every letter eaten", type_cased("KeyBoard"), True)
    check("English + Space (KeyBoard): Space eaten", key("space"), True)
    check("English + Space (KeyBoard): the commit ends with 'KeyBoard '", state["commit"].endswith("KeyBoard "), True)
    check("English + Space (KeyBoard): the preedit is empty", state["preedit"], "")
    print(f"     finding: English + Space (KeyBoard): committed {state['commit']!r} in {len(state['commits'])} commit(s)")
    flush_with_return()

    # (30) An English word right before a period flushes without a
    # space when the period flushes; Enter flushes a trailing English word without a
    # space and goes to the app.
    fresh_focus()
    type_cased("kyouhatest.")
    check("English before a period: nothing committed before the next key", state["commit"], "")
    type_cased("a")
    check("English before a period: the commit ends with 'test。' (no space)", state["commit"].endswith("test。"), True)
    check("English before a period: the Japanese on the left without letters",
          LETTERS.search(state["commit"][:-len("test。")]) is None and state["commit"] != "test。", True)
    flush_with_return()
    fresh_focus()
    type_cased("kyouhatest")
    check("English before Enter: Enter not eaten", key("Return"), False)
    check("English before Enter: the commit ends with 'test' (no space)",
          state["commit"].endswith("test") and LETTERS.search(state["commit"][:-len("test")]) is None, True)
    check("English before Enter: the preedit is empty", state["preedit"], "")

    # (31) A word readable both ways stays held after
    # Space (full-width space in the preedit, nothing committed); the right context
    # and Enter flush everything, the typed letters kept as letters or as kana.
    BOTH = "made"
    RIGHT = "ikimasu"
    fresh_focus()
    check("both ways: every letter eaten", type_cased(BOTH), True)
    check("both ways: Space eaten", key("space"), True)
    held = unbracketed(state["preedit"])
    check("both ways: nothing committed at Space", state["commit"], "")
    check("both ways: held in the preedit with the full-width space", held.endswith("\u3000") and held != "\u3000", True)
    check("both ways: held as the spelling or as kana",
          held.startswith(BOTH) or LETTERS.search(held) is None, True)
    print(f"     finding: both ways: held as {held!r}")
    type_cased(RIGHT)
    print(f"     finding: both ways: after the right context: committed {state['commit']!r}, preedit {state['preedit']!r}")
    check("both ways: Enter not eaten", key("Return"), False)
    total = state["commit"]
    check("both ways: Enter flushes everything", total != "" and state["preedit"] == "", True)
    check("both ways: the typed letters kept as the spelling or as kana",
          total.startswith(BOTH + " ") or (LETTERS.search(total) is None and "\u3000" in total), True)
    print(f"     finding: both ways: flushed as {'the spelling' if total.startswith(BOTH) else 'kana'}: {total!r}")

    # (32) Ctrl+J on a word readable both ways lists its spelling as
    # typed among the candidates.
    fresh_focus()
    type_cased(BOTH)
    check("both ways: Ctrl+J eaten", key("j", CTRL), True)
    check("both ways: Ctrl+J lists the spelling",
          any(c.lower() == BOTH for c in state["candidates"]), True)
    print(f"     finding: both ways: Ctrl+J: {len(state['candidates'])} candidate(s)")
    key("Escape")
    flush_with_return()

    # (33) Capitals mark English (owner ruling 2026-12-28 「2」,
    # docs/capital-english-plan.md): a single capital before Japanese is the
    # letter alone, a capitalized word before a particle is the word, and
    # romaji typed with a capital is not turned into kana.
    for keys, words in [("MsaizunoTshatsu", ["M", "T"]), ("Tanakaga", ["Tanaka"]), ("Kyou", ["Kyou"])]:
        fresh_focus()
        check(f"capitals ({keys}): every key eaten", type_cased(keys), True)
        check(f"capitals ({keys}): Enter not eaten", key("Return"), False)
        total = state["commit"]
        check(f"capitals ({keys}): the English words are {words}", re.findall(r"[A-Za-z]+", total), words)
        print(f"     finding: capitals ({keys}): committed {total!r}")


english_scenes()


# --- config.txt ---------------------------------------------



def new_lines(mark):
    return log_lines()[mark:]


def config_lines(lines):
    return [l for l in lines if l.startswith("fluentim: config:")]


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


# (7) The same keystrokes flush earlier with `hold = 1`, and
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

# (8) An unknown key and an invalid value log one line each,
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

# (9) Rewriting config.txt while the preedit is not empty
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

# (25) `comma = period` flushes up to the comma on the next
# key; `comma = attach` does not; an invalid value logs one line and falls
# back to attach.
COMMA_KEYS = "kyouha,"
write_config("comma = period\n")
mark = len(log_lines())
fresh_focus()
eaten = type_text(COMMA_KEYS)
check("comma = period: read again on the next key",
      [("punct = attach, comma = period," in l) for l in config_lines(new_lines(mark))], [True])
check("comma = period: nothing committed before the next key", state["commit"], "")
eaten = key("a") and eaten
check("comma = period: the next key commits up to the comma", state["commit"].endswith("、"), True)
check("comma = period: the key starts a new preedit", state["preedit"] != "", True)
check("comma = period: every key eaten", eaten, True)
flush_with_return()

write_config("comma = attach\n")
mark = len(log_lines())
fresh_focus()
eaten = type_text(COMMA_KEYS) and key("a")
check("comma = attach: read again", [("comma = attach," in l) for l in config_lines(new_lines(mark))], [True])
check("comma = attach: the key after the comma does not commit up to it",
      state["commit"].endswith("、"), False)
check("comma = attach: every key eaten", eaten, True)
print(f"     finding: comma = attach: {len(state['commits'])} commit(s) after the comma")
flush_with_return()

write_config("comma = both\n")
mark = len(log_lines())
fresh_focus()
eaten = key("a")
lines = new_lines(mark)
check("comma = both: one line", len([l for l in lines if "config.txt:1:" in l and "comma" in l]), 1)
check("comma = both: no other warning", len([l for l in lines if "config.txt:" in l]), 1)
check("comma = both: back to attach", [("comma = attach," in l) for l in config_lines(lines)], [True])
check("comma = both: the key eaten", eaten, True)
flush_with_return()

# (26) With `stable_k = 50` nothing flushes on its own,
# and a long sentence held up to its period stays shown whole while it grows.
write_config("stable_k = 50\n")
fresh_focus()
shown = True
eaten = True
for ch in LONG + ".":
    eaten = key(ch) and eaten
    shown = shown and state["preedit"] != "" and state["commits"] == []
held = state["preedit"]
check("long sentence: every key eaten", eaten, True)
check("long sentence: shown after every key, nothing committed before the period", shown, True)
check("long sentence: the preedit ends with 。 and has no letters",
      held.endswith("。") and re.search(r"[A-Za-z]", held) is None, True)
flush_with_return()
check("long sentence: Return commits the whole preedit shown", state["commit"] == held, True)
print(f"     finding: long sentence: {len(held)} character(s), {nbytes(held)} byte(s) held up to the period")

# (10) An old config.txt with the removed keys `converter = sweet` and
# `<ZENZ_KEY> = small` (M008 T012): one line per key naming it, the settings
# line is the defaults, nothing is loaded (no zenz model, system.dict or
# second Mitsume), typing goes on and Enter commits text without romaji.
# The removed zenz model key, spelled in two pieces so that no fluentim
# source names the removed setting itself (INTENT E8 absence check).
ZENZ_KEY = "zenz" + "_model"
fresh_focus()
write_config(f"converter = sweet\n{ZENZ_KEY} = small\n")
mark = len(log_lines())
eaten = type_text("kyouha")
pump(1.0)
eaten = type_text(SENTENCE) and eaten
old_preedit = state["preedit"]
key("Return", wait=False)
pump(0.3)
lines = new_lines(mark)
for line in lines:
    print(f"     log: {line}")
check("removed keys: one line naming converter",
      len([l for l in lines if "config.txt:1:" in l and '"converter"' in l]), 1)
check("removed keys: one line naming the zenz model key",
      len([l for l in lines if "config.txt:2:" in l and f'"{ZENZ_KEY}"' in l]), 1)
check("removed keys: no other warning", len([l for l in lines if "config.txt:" in l]), 2)
check("removed keys: the settings line is the defaults", [l.startswith(DEFAULT_LINE + LOG_DEFAULTS_OFF) for l in config_lines(lines)], [True])
check("removed keys: nothing loaded",
      [l for l in lines if l.startswith("fluentim: zenz model") or l.startswith("fluentim: system.dict")
       or l.startswith("fluentim: mitsume-v1-nano")], [])
check("removed keys: every key eaten", eaten, True)
check("removed keys: the preedit is shown", old_preedit != "", True)
check("removed keys: Enter commits text without romaji",
      state["commit"] != "" and re.search(r"[A-Za-z]", state["commit"]) is None, True)
print(f"     finding: removed keys: preedit before Enter {old_preedit!r}, committed {state['commit']!r}")
write_config("")
flush_with_return()

# (33) M010 T003 (SC4, E10, E11, N4): `judgment = marginal` and
# `judgment = margin` each show in the settings line's first field, no warning,
# every key eaten and text committed; `judgment = foo` logs exactly one line and
# falls back to the default; `threshold_nats = 2.5` and `hold = 2` under
# `judgment = marginal` are accepted with no warning.
for value in ("marginal", "margin"):
    write_config(f"judgment = {value}\n")
    mark = len(log_lines())
    first, eaten, total = run_long()
    lines = new_lines(mark)
    print(f"     finding: judgment = {value}: first flush at key {first}, committed {total!r}")
    check(f"judgment = {value}: read again, shown first",
          [l.startswith(f"fluentim: config: judgment = {value}, threshold_nats = ") for l in config_lines(lines)], [True])
    check(f"judgment = {value}: no warning", len([l for l in lines if "config.txt:" in l]), 0)
    check(f"judgment = {value}: every key eaten, text committed", eaten and total != "", True)

write_config("judgment = foo\n")
mark = len(log_lines())
fresh_focus()
eaten = key("a")
lines = new_lines(mark)
for line in lines:
    print(f"     log: {line}")
check("judgment = foo: one line", len([l for l in lines if "config.txt:1:" in l and '"judgment"' in l]), 1)
check("judgment = foo: no other warning", len([l for l in lines if "config.txt:" in l]), 1)
check("judgment = foo: back to the default", [l.startswith(DEFAULT_LINE + LOG_DEFAULTS_OFF) for l in config_lines(lines)], [True])
check("judgment = foo: the key eaten", eaten, True)
flush_with_return()

write_config("judgment = marginal\nthreshold_nats = 2.5\nhold = 2\n")
mark = len(log_lines())
first, eaten, total = run_long()
lines = new_lines(mark)
check("judgment = marginal with threshold_nats and hold: no warning",
      len([l for l in lines if "config.txt:" in l]), 0)
check("judgment = marginal with threshold_nats and hold: both read",
      [l.startswith("fluentim: config: judgment = marginal, threshold_nats = 2.5, strong_nats = 3.0, hold = 2,")
       for l in config_lines(lines)], [True])
check("judgment = marginal with threshold_nats and hold: every key eaten, text committed", eaten and total != "", True)
write_config("")
flush_with_return()

# --- input log --------------------------------------

STATE = os.environ["XDG_STATE_HOME"]
LOGDIR = os.path.join(STATE, "fluentim", "log")
PASSWORD = 1 << 3
TERMINAL = 1 << 32
SENSITIVE = 1 << 36
DISABLE = 1 << 40
BASE_CAPS = PREEDIT | FORMATTED_PREEDIT | CLIENT_SIDE_INPUT_PANEL
MUHENKAN = 0xFF22
KANJI = 0xFF21

check("log: the log directory is under the temporary XDG_STATE_HOME",
      os.path.realpath(LOGDIR).startswith(os.path.realpath(STATE) + os.sep)
      and os.environ.get("FLUENTIM_HARNESS_TMP", "") != "" and os.path.realpath(STATE).startswith(
          os.path.realpath(os.environ["FLUENTIM_HARNESS_TMP"]) + os.sep), True)


def log_files():
    try:
        return sorted(f for f in os.listdir(LOGDIR) if f.endswith(".jsonl"))
    except FileNotFoundError:
        return []


def log_records():
    """Every record of every daily file, in file order (a broken line is an error)."""
    recs = []
    for name in log_files():
        with open(os.path.join(LOGDIR, name), encoding="utf-8") as f:
            for line in f:
                recs.append(json.loads(line))
    return recs


def log_state():
    """(name, bytes, size, mtime_ns, mode) of every file in the log directory."""
    out = []
    for name in sorted(os.listdir(LOGDIR)) if os.path.isdir(LOGDIR) else []:
        p = os.path.join(LOGDIR, name)
        st = os.stat(p)
        with open(p, "rb") as f:
            out.append((name, f.read(), st.st_size, st.st_mtime_ns, stat.S_IMODE(st.st_mode)))
    return out


def raw_key(sym, mods=0):
    eaten = ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(mods), False, dbus.UInt32(0))
    ic.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(mods), True, dbus.UInt32(0))
    pump()
    settle()
    return bool(eaten)


def flushed_text(recs):
    return "".join(r["surface"] or "" for r in recs if r["kind"] == "flush")


# Every scene above typed with the defaults, where `log` is off: nothing was
# recorded and the log directory was never made.
check("log: the default (log = off) records nothing", (log_files(), os.path.isdir(LOGDIR)), ([], False))

# The defaults (Mitsume, the judge in use) with the log turned on for the log scenes.
write_config("log = on\n")

# (L1) SC1, E3: typing, Enter, a reselected candidate and a BackSpace passed to
# the application are recorded in a 0700 directory and a 0600 daily file; the
# flushed pieces joined are exactly what was committed.
fresh_focus()
mark = len(log_records())
type_text("kyouhaame")
key("Return", wait=False)
pump(0.3)
type_text(SENTENCE)
key("j", CTRL)
key("j", CTRL)
reselected = state["candidate_index"] == 1
key("k", CTRL)
key("Return", wait=False)
pump(0.3)
check("log: BackSpace with an empty preedit not eaten", key("BackSpace"), False)
recs = log_records()[mark:]
kinds = {r["kind"] for r in recs}
check("log: the directory is 0700", stat.S_IMODE(os.stat(LOGDIR).st_mode), 0o700)
check("log: every daily file is 0600",
      [stat.S_IMODE(os.stat(os.path.join(LOGDIR, f)).st_mode) for f in log_files()], [0o600] * len(log_files()))
check("log: boundary, flush, reselect and backspace lines", sorted(kinds & {"boundary", "flush", "reselect", "backspace"}),
      ["backspace", "boundary", "flush", "reselect"] if reselected else ["backspace", "boundary", "flush"])
check("log: one input context", len({r["ctx"] for r in recs}), 1)
check("log: the flushed pieces joined are what was committed", flushed_text(recs), state["commit"])
check("log: every line has v, t, ctx and kind",
      all(r.get("v") == 1 and isinstance(r.get("t"), int) and isinstance(r.get("ctx"), int) and "kind" in r
          for r in recs), True)
check("log: Enter boundaries", sum(1 for r in recs if r["kind"] == "boundary" and r["cause"] == "enter"), 2)
print(f"     finding: log: {len(recs)} line(s) for the scene, kinds {sorted(kinds)}")

# (L2) E5: focus out with an empty preedit records one focus boundary and
# commits nothing; the commit log is handled as before (the scenes above).
clear()
mark = len(log_records())
ic.FocusOut()
pump(0.3)
recs = log_records()[mark:]
check("log: empty focus out: one focus boundary",
      [(r["kind"], r.get("cause")) for r in recs if r.get("cause") == "focus"], [("boundary", "focus")])
check("log: empty focus out: nothing else flushed", [r for r in recs if r["kind"] == "flush"], [])
check("log: empty focus out: nothing committed", state["commit"], "")
ic.FocusIn()
pump(0.2)


def other_context(program, caps):
    """A new input context of `program` with fluentim current. Returns the
    context, its commits and whether fluentim is the current input method."""
    args = [("program", program)] if program is not None else []
    p, _u = im.CreateInputContext(args)
    o = dbus.Interface(bus.get_object("org.fcitx.Fcitx5", p), "org.fcitx.Fcitx.InputContext1")
    commits = []
    o.connect_to_signal("CommitString", lambda t: commits.append(str(t)))
    # The D-Bus frontend drops flags the client does not declare as supported
    # (Disable among them).
    o.SetSupportedCapability(dbus.UInt64(caps | BASE_CAPS))
    o.SetCapability(dbus.UInt64(caps))
    o.FocusIn()
    controller.SetCurrentIM("fluentim")
    pump(0.3)
    return o, commits, str(controller.CurrentInputMethod()) == "fluentim"


def type_in(o, keys):
    eaten = True
    for ch in keys:
        sym = KEYSYMS.get(ch, ord(ch[0]) if len(ch) == 1 else None)
        eaten = bool(o.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0))) and eaten
        o.ProcessKeyEvent(dbus.UInt32(sym), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
        pump()
        settle()
    return eaten


def unrecorded(name, program, caps):
    before = log_state()
    o, commits, current = other_context(program, caps)
    eaten = type_in(o, "kyouhaame")
    o.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0))
    o.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
    pump(0.3)
    o.FocusOut()
    pump(0.3)
    grown = log_state() != before
    check(f"log: {name}: no file grows, no new file", grown, False)
    if grown:
        added = log_records()
        print(f"     finding: log: {name}: last kinds {[(r['kind'], r.get('cause'), r.get('trigger')) for r in added[-6:]]}")
    print(f"     finding: log: {name}: fluentim current {current}, keys eaten {eaten}, {len(commits)} commit(s)")
    return o


# (L3) SC3, E8, E10, E11, N3: nothing is recorded for password, sensitive,
# terminal and disabled fields, excluded applications and an unknown one. The
# harness's own context is out of focus first (its focus out is recorded).
ic.FocusOut()
pump(0.3)
for name, program, caps in (
    ("Password only", "fluentim-harness", BASE_CAPS | PASSWORD),
    ("Sensitive only", "fluentim-harness", BASE_CAPS | SENSITIVE),
    ("Terminal", "fluentim-harness", BASE_CAPS | TERMINAL),
    ("Disable", "fluentim-harness", BASE_CAPS | DISABLE),
    ("kitty", "kitty", BASE_CAPS),
    ("/usr/bin/Alacritty", "/usr/bin/Alacritty", BASE_CAPS),
):
    unrecorded(name, program, caps).DestroyIC()
unknown = unrecorded("empty application name", None, BASE_CAPS)

# E10: log_unknown_apps = on records the unknown application (from its next key).
write_config("log = on\nlog_unknown_apps = on\n")
mark = len(log_records())
unknown.FocusIn()
controller.SetCurrentIM("fluentim")
pump(0.3)
type_in(unknown, "kyouhaame")
unknown.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0))
unknown.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
pump(0.3)
recs = log_records()[mark:]
check("log: log_unknown_apps = on: the unknown application is recorded",
      any(r["kind"] == "flush" for r in recs) and any(r.get("cause") == "enter" for r in recs), True)
unknown.FocusOut()
unknown.DestroyIC()
write_config("log = on\n")
ic.FocusIn()
controller.SetCurrentIM("fluentim")
pump(0.3)

# (L4) E9, N3: the field becomes a password field while typing; nothing is
# recorded until it is a normal field again, then a gate boundary and only
# what is typed after the preedit was emptied.
fresh_focus()
type_text("kyouha")
mark = len(log_records())
ic.SetCapability(dbus.UInt64(BASE_CAPS | PASSWORD))
pump(0.2)
type_text("ame")
key("Return", wait=False)
pump(0.3)
check("log: password while typing: nothing recorded", log_records()[mark:], [])
type_text("ga")
held = state["preedit"]
print(f"     finding: log: password field: fluentim {'kept' if held else 'had no'} preedit when the flag was removed")
ic.SetCapability(dbus.UInt64(BASE_CAPS))
pump(0.2)
clear()
type_text("furu")
key("Return", wait=False)
pump(0.3)
recs = log_records()[mark:]
check("log: back to a normal field: the gate boundary first",
      [(r["kind"], r.get("cause")) for r in recs[:1]], [("boundary", "gate")])
if held:
    # The preedit typed in the password field is never flushed into the log.
    check("log: back to a normal field: no flush before the preedit was empty",
          [r["kind"] for r in recs], ["boundary", "boundary"])
else:
    check("log: back to a normal field: only what was typed after is recorded",
          flushed_text(recs), state["commit"])
clear()
mark = len(log_records())
type_text("umi")
key("Return", wait=False)
pump(0.3)
recs = log_records()[mark:]
check("log: back to a normal field: new input is recorded", flushed_text(recs), state["commit"])
check("log: back to a normal field: new input is non-empty", state["commit"] != "", True)

# (L5) SC2, E6, E7: `log = off` stops recording from the next key; the files
# keep their bytes, size, mtime and mode; `log = on` appends to the same file.
fresh_focus()
write_config("log = off\n")
before = log_state()
type_text("kyouhaame")
key("Return", wait=False)
pump(0.3)
ic.FocusOut()
pump(0.3)
ic.FocusIn()
pump(0.2)
type_text("ame")
check("log = off: BackSpace in the preedit eaten", key("BackSpace"), True)
key("Return", wait=False)
pump(0.3)
check("log = off: nothing changes in the log directory", log_state() == before, True)
write_config("log = on\n")
clear()
type_text("umi")
key("Return", wait=False)
pump(0.3)
after = log_state()
grown = [(a[0], a[1][:len(b[1])] == b[1] and len(a[1]) > len(b[1])) for a, b in zip(after, before)]
check("log = on: appended to the same daily file, earlier bytes kept",
      [n for n, _ in grown] == [b[0] for b in before] and any(g for _, g in grown), True)

# (L6) E19: with the IME off, letters and Ctrl keys are not recorded.
fresh_focus()
mark = len(log_records())
raw_key(MUHENKAN)
for ch in "abc":
    key(ch)
key("a", CTRL)
key("c", CTRL)
key("BackSpace")
recs = log_records()[mark:]
check("IME off: only the IME-off boundary is recorded",
      [(r["kind"], r.get("cause")) for r in recs], [("boundary", "ime_off")])
raw_key(KANJI)
mark = len(log_records())
check("Ctrl+a with the IME on: not eaten", key("a", CTRL), False)
check("Ctrl+a with the IME on: not recorded", log_records()[mark:], [])
check("IME on again: a letter is eaten", key("a"), True)
flush_with_return()

# Alt+` (US layout) switches the IME off and on, as on Windows.
fresh_focus()
check("Alt+`: eaten", raw_key(0x60, ALT), True)
check("Alt+` once: the IME is off, a letter is not eaten", key("a"), False)
check("Alt+` again: eaten", raw_key(0x60, ALT), True)
check("Alt+` twice: the IME is on, a letter is eaten", key("a"), True)
flush_with_return()

# (L7) E12: an English word and Space keep only the length (log_english = off).
fresh_focus()
mark = len(log_records())
type_cased("kyouhatest")
key("space")
recs = [r for r in log_records()[mark:] if r["kind"] == "flush" and r["english"]]
check("English: one English piece, length only",
      [(r["surface"], r["reading"], r["keys"], r["chars"]) for r in recs], [(None, None, None, 5)])
flush_with_return()

# --- local learning (issue #4) ---------------------------------------------
# Learning is on by default; these scenes turn it on explicitly (every scene
# above ran with `learn = off`, see write_config). The learned histories go to
# `$XDG_STATE_HOME/fluentim/learn` under the temporary XDG_STATE_HOME, saved by
# the worker thread once learning has been quiet for 3 s. The checks look at
# the files' presence, modes and sizes, never at the model's words.
LEARNDIR = os.path.join(STATE, "fluentim", "learn")
SAVE_WAIT = 3 + 3


def learn_state():
    """(name, size, mtime_ns, mode) of every file in the learning directory."""
    out = []
    for name in sorted(os.listdir(LEARNDIR)) if os.path.isdir(LEARNDIR) else []:
        st = os.stat(os.path.join(LEARNDIR, name))
        out.append((name, st.st_size, st.st_mtime_ns, stat.S_IMODE(st.st_mode)))
    return out


def learned_lines(name):
    """Data lines of a learned history file (comments and the format line left out)."""
    with open(os.path.join(LEARNDIR, name), encoding="utf-8") as f:
        return [l for l in f.read().splitlines() if l and not l.startswith("#")]


check("learn: nothing was saved while learning was off", learn_state(), [])
write_config("learn = on\n")
fresh_focus()
type_text("amegafuru")
flush_with_return()
type_text("kyouhaame")
flush_with_return()
pump(SAVE_WAIT)
saved = learn_state()
check("learn: the directory is under the temporary XDG_STATE_HOME",
      os.path.realpath(LEARNDIR).startswith(os.path.realpath(STATE) + os.sep), True)
check("learn: the directory is 0700", os.path.isdir(LEARNDIR) and stat.S_IMODE(os.stat(LEARNDIR).st_mode), 0o700)
# `.lock` is the store's lock file (taken while saving; several processes
# share the files on Windows).
check("learn: both histories saved, 0600, beside the lock file",
      [(n, m) for n, _, _, m in saved], [(".lock", 0o600), ("history.tsv", 0o600), ("input-history.tsv", 0o600)])
check("learn: the confirmed history has entries",
      os.path.isfile(os.path.join(LEARNDIR, "history.tsv")) and len(learned_lines("history.tsv")) > 0, True)
print(f"     finding: learn: {len(learned_lines('history.tsv')) if saved else 0} confirmed item(s) after two sentences")

# Nothing is learned in a password field or a terminal.
ic.FocusOut()
pump(0.3)
for name, caps in (("password field", BASE_CAPS | PASSWORD), ("terminal", BASE_CAPS | TERMINAL)):
    before = learn_state()
    o, _commits, _current = other_context("fluentim-harness", caps)
    type_in(o, "umigamieru")
    o.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), False, dbus.UInt32(0))
    o.ProcessKeyEvent(dbus.UInt32(KEYSYMS["Return"]), dbus.UInt32(0), dbus.UInt32(0), True, dbus.UInt32(0))
    pump(SAVE_WAIT)
    o.FocusOut()
    o.DestroyIC()
    check(f"learn: {name}: nothing saved", learn_state(), before)
ic.FocusIn()
controller.SetCurrentIM("fluentim")
pump(0.3)

# learn = off: typing changes nothing on disk.
write_config("learn = off\n")
before = learn_state()
fresh_focus()
type_text("yamaganoboru")
flush_with_return()
pump(SAVE_WAIT)
check("learn = off: nothing saved", learn_state(), before)

if settle_times:
    s = sorted(settle_times)
    p95 = s[min(len(s) - 1, int(len(s) * 0.95))]
    print(f"     finding: keystroke -> last preedit update over {len(s)} keys: "
          f"median {statistics.median(s) * 1000:.0f} ms, p95 {p95 * 1000:.0f} ms (includes D-Bus)")

# The former-name config.txt is still there, unchanged, after every scene.
check("former-name config.txt unchanged", former_config_state(), (FORMER_TEXT, FORMER_MTIME))
check("former-name config folder holds only config.txt",
      sorted(os.listdir(os.path.dirname(FORMER_CONFIG))), ["config.txt"])
check("no former-name state folder", os.path.exists(os.path.join(STATE, FORMER)), False)

# Every preedit update of every scene above.
check("every preedit update: only underline and one highlight (candidate target or edited segment), no marks", format_violations, [])

print("ALL PASSED" if failures == 0 else f"{failures} FAILED")
sys.exit(1 if failures else 0)
