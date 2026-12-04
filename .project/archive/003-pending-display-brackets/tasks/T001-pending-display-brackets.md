---
id: T001
title: preedit の保留中と未判定の部分を確定時の表記で出し、〔〕で囲う（状態機械・テスト・D-Bus の確認）
wave: 1
deps: []
status: done
agent: build_T001
base: dc6fc2382baddde13f23c056d29a0d5e79e6a669
worktree: null
task_branch: null
files:
  - crates/input/src/lib.rs
  - crates/input/tests/candidate.rs
  - crates/input/tests/comma.rs
  - crates/input/tests/counting.rs
  - crates/input/tests/edit_mode.rs
  - crates/input/tests/english_candidates.rs
  - crates/input/tests/english_classify.rs
  - crates/input/tests/english_edit.rs
  - crates/input/tests/english_hold.rs
  - crates/input/tests/english_space.rs
  - crates/input/tests/escape.rs
  - crates/input/tests/flush_rule.rs
  - crates/input/tests/forced.rs
  - crates/input/tests/keys.rs
  - crates/input/tests/log_events.rs
  - crates/input/tests/pending_romaji.rs
  - crates/input/tests/period.rs
  - crates/input/tests/preedit_limit.rs
  - crates/input/tests/punct.rs
  - crates/input/tests/reload.rs
  - crates/input/tests/reselected.rs
  - crates/input/tests/short_sentence.rs
  - crates/input/tests/stable_k.rs
  - crates/input/tests/stale.rs
  - crates/input/tests/pending_display.rs
  - crates/input/tests/support/mod.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/log_recorder.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/run-dbus-harness.sh
---

# T001 — preedit の保留中と未判定の部分を確定時の表記で出し、〔〕で囲う（状態機械・テスト・D-Bus の確認）

## Context

fluentim's preedit (`InputMachine::preedit` → `render` in crates/input/src/lib.rs, around lines 851–920) today shows: decided segments and everything up to a period as their judged surface (`SpanKind::Decided`); held segments (decision conditions not met, `Seg::decided == false`) as hiragana (`SpanKind::Pending`), except a held word readable both as English and Japanese (`is_both_word`) as its surface; the not-yet-judged reading (gaps not covered by `segs`) as hiragana; unresolved romaji at the end as typed (`SpanKind::Romaji`). Flushing (`flush_prefix` → `text_units`) emits judged segments as their surface and the rest as hiragana, so Enter already commits held segments as their surface. `enforce_limit` (around line 1618) measures `self.preedit().text.len()` against `PREEDIT_MAX_BYTES` = 4000 (the Wayland input-method-unstable-v2 message limit). The D-Bus harness checks every `UpdateFormattedPreedit` for marks with `MARKS = set("▽▼▲△■□◆◇●○*|[]【】《》〔〕_^")` (dbus_harness.py line 105) and span formats (check "every preedit update: only underline and the leading highlight, no marks"). Baseline at 08441d3: `cargo test --workspace` 313 passed / 4 ignored; harness 209 ok, ALL PASSED. User request (verbatim): "保留中の表示 — sekkai の preedit の未決の文節を判定の1番目の表記（全部流したときに決まる形）で出し、右の文脈がそろっても流れない本当に迷っている文節だけを「〔 〕」で囲う"; "ひらがなとするのをやめて現在の有力候補(改行全流し時に確定する漢字候補)を表示するようにする。未判定も囲う". Read .project/intent/INTENT.md fully: SC1–SC7, E1–E6, E8, N1–N3 bind this task.

## Approach

- Change only the display. In `render` (and wherever `preedit` composes text), show a held judged segment as its judged surface and a not-yet-judged gap as hiragana (exactly what `text_units` would emit), and wrap each maximal run of held/unjudged parts in one 〔 … 〕 pair (U+3014, U+3015). Decided segments and everything up to a period keep their surface with no brackets. Held both-way words are held, so they are bracketed. Unresolved romaji at the end follows the closing 〕. When nothing is held or unjudged, no brackets.
- Candidate and edit mode: `preedit` calls `render` for the parts before/after the selected candidate and the edited romaji; apply the same rule to each rendered part, so a pair never spans across the selected candidate or the edited romaji.
- Spans: the brackets belong to the `SpanKind::Pending` span they wrap (underlined); add no new `SpanKind` that the fcitx5 side would format differently, no colour. Keep caret positions consistent with the new text (normal mode caret at the end, after any romaji; candidate mode caret 0; edit mode caret inside the edited romaji).
- `enforce_limit` keeps measuring `preedit().text` (now with surfaces and brackets): never return a preedit longer than 4000 bytes. Do not change what it flushes beyond what the new byte count implies.
- Do not change flushing, judging, decision conditions, hold, stable_k, punctuation, the commit log or log events. Brackets must never reach `take_commit`, the commit log (left context in `JudgeTicket`/`Request`) or `LogEvent`s — they exist only in the returned `Preedit`.
- Tests: add crates/input/tests/pending_display.rs pinning each SC2 rule (held → 〔surface〕; unjudged → 〔hiragana〕; adjacent runs joined; decided-waiting unbracketed; period; romaji after 〕; no brackets when nothing held; both-way word; candidate mode; edit mode), SC3 (preedit text == commit_all text with the pairs inserted, for scenes with no romaji tail), SC4 (no 〔〕 in committed text, commit log, log events across judgment/period/Enter/Ctrl+K/moving-key/limit flushes), SC6 (a near-limit scene with held segments never yields a preedit over 4000 bytes), and E6 (a mock judge surface containing 〔 or 〕 is committed exactly once as given; the display adds only the outer pair). Use the existing mock judge in crates/input/tests/support/mod.rs.
- Existing tests: update only expected preedit text/spans that change because held or unjudged parts now show surface and brackets; never change an expected committed text, flush trigger or log event (SC5). If an existing expectation of committed text would have to change, stop and report it (NEEDS-ORCHESTRATOR).
- D-Bus harness: add a scene whose checks are labelled starting with `pending display:` — type a sentence where the real engine holds at least one segment, check the `UpdateFormattedPreedit` text contains that segment's judged surface inside 〔 〕 (not its hiragana), press Enter and check the committed text equals the last preedit text without the 〔〕 pairs. Remove 〔 and 〕 from `MARKS` only (every other mark stays rejected) and keep the span-format check (only underline and the leading highlight). Update any other harness expectation that compares preedit text containing held/unjudged parts. Keep the harness ending with ALL PASSED.
- Do not touch README.md, docs/, scripts/, .project/ (other than this task's Log), .claude/, .gsd-path/, AGENTS.md, WORKFLOW.md.

## Interface contract

- The D-Bus harness checks for the new display have labels beginning with the exact prefix `pending display:` in crates/fcitx5/tests/dbus_harness.py; T002's walkthrough cites that prefix.

## Intent coverage

- SC1
- SC2
- SC3
- SC4
- SC5
- SC6
- SC7

## Acceptance criteria

1. (SC1) The harness against the built package prints `ok` for every `pending display:` check — a held segment shown as its judged surface inside 〔 〕 and Enter committing the preedit text without the pairs — and ends with `ALL PASSED`, no `FAIL`.
2. (SC2, E1–E4) crates/input/tests/pending_display.rs pins every display rule listed in Approach, in normal, candidate and edit mode.
3. (SC3) For each pending_display scene with no romaji tail, the preedit text equals the commit_all text with 〔/〕 inserted around each held/unjudged run.
4. (SC4, E8, N1) No 〔/〕 added by the display appears in committed text, the commit log or log events for any flush trigger tested.
5. (SC5, N2) `git diff` of existing tests changes only expected preedit text/spans; `CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` passes with 0 failed.
6. (SC6) A near-limit scene with held segments never returns a preedit text over 4000 bytes.
7. (SC7, N3) Brackets are inside the underlined pending span; no new span format or colour; the harness format check accepts 〔〕 and still rejects every other entry of MARKS.
8. (E6) held-out: crates/input/tests/pending_display.rs has a test where the mock judge's surface contains 〔 or 〕; the committed text contains that surface exactly once as given and the preedit adds only the outer pair — ruling: "a judged surface that itself contains 〔 or 〕 (e.g. a symbol candidate) is committed exactly once as the engine gave it; only the display adds the outer pair".

## Verify

```bash
set -o pipefail; test -f crates/input/tests/pending_display.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-input --test pending_display && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked 2>&1 | tee /dev/stderr | awk '/^test result:/{f+=$6} END{print "failed",f; exit !(f==0)}' && grep -q 'pending display:' crates/fcitx5/tests/dbus_harness.py && out=$(nix build .#fluentim --no-link --print-out-paths) && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" 2>&1 | tee /dev/stderr | grep -q 'ALL PASSED'
```

Heavy: yes

## Log

- 2026-12-04 — created by orchestrator (quick lane)
- 2026-12-05 — coder build_T001: `render` (crates/input/src/lib.rs) now shows held segments as their judged surface and unjudged gaps as hiragana, each maximal held/unjudged run wrapped in one 〔…〕 (new pub consts `PENDING_OPEN`/`PENDING_CLOSE`); 〔 starts the run's first `Pending` span, 〕 ends its last (per-part spans kept, no new SpanKind); `is_both_word` removed (now unused); flushing, judging, enforce_limit logic untouched. Added crates/input/tests/pending_display.rs (13 tests: SC2 rules normal/candidate/edit, SC3, SC4 for Judgment/Period/Enter/Approve/Move/CommitAll/Candidate/Limit triggers, SC6, E6) and `unbracketed` helper in tests/support/mod.rs. Existing tests: only expected preedit text/spans updated (candidate, comma, edit_mode, english_candidates, english_hold, english_space, escape, flush_rule, forced, keys, pending_romaji, period, preedit_limit [compare unbracketed preedit], reselected, stale, fcitx5 worker.rs); no committed text, trigger or log event expectation changed. Harness: 〔〕 removed from MARKS, `marks_in` helper, new `pending display:` scene (first sentence with a surfaced pair: 'kouseiwotanomu' → '〔構成を頼む〕', Enter committed '構成を頼む'), both-ways check compares the unbracketed preedit. Pre-Verify local runs: cargo test --workspace 326 passed / 0 failed / 4 ignored; harness 217 ok, ALL PASSED.
- 2026-12-05 — coder build_T001: dispatch_driver verify (coder preview, not evidence): status pass, exit 0 — cargo test failed 0, harness ALL PASSED. Ready for orchestrator Verify.
- 2026-12-04 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
  ok   log: password while typing: nothing recorded: []
       finding: log: password field: fluentim had no preedit when the flag was removed
  ok   log: back to a normal field: the gate boundary first: [('boundary', 'gate')]
  ok   log: back to a normal field: only what was typed after is recorded: 'フル'
  ok   log: back to a normal field: new input is recorded: '海'
  ok   log: back to a normal field: new input is non-empty: True
  ok   log = off: BackSpace in the preedit eaten: True
  ok   log = off: nothing changes in the log directory: True
  ok   log = on: appended to the same daily file, earlier bytes kept: True
  ok   IME off: only the IME-off boundary is recorded: [('boundary', 'ime_off')]
  ok   Ctrl+a with the IME on: not eaten: False
  ok   Ctrl+a with the IME on: not recorded: []
  ok   IME on again: a letter is eaten: True
  ok   English: one English piece, length only: [(None, None, None, 5)]
       finding: keystroke -> last preedit update over 1152 keys: median 0 ms, p95 34 ms (includes D-Bus)
  ok   former-name config.txt unchanged: ('hold = 1\nstable_k = 5\nthreshold_nats = 9.0\nlog = off\n', 1000000000)
  ok   former-name config folder holds only config.txt: ['config.txt']
  ok   no former-name state folder: False
  ok   every preedit update: only underline and the leading highlight, no marks: []
  ALL PASSED
  ```
