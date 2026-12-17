---
id: T013
title: 入力側の english_tail が、打っている途中の綴りのために判定が入れた決定の区切りを英単語の探し始めに使わないようにし、kyouhatest + Space が左の日本語のあと test を流すことを Mitsume に依らないテストで確かめる
wave: 4
deps: []
status: done
agent: build_T013
base: efdbc2976ad99aef5b20e3028244240d04dbf9f6
worktree: null
task_branch: null
files:
  - crates/input/src/lib.rs
  - crates/input/tests/english_decided_boundary.rs
  - crates/input/tests/support/mod.rs
---

# T013 — 入力側の english_tail が、打っている途中の綴りのために判定が入れた決定の区切りを英単語の探し始めに使わないようにし、kyouhatest + Space が左の日本語のあと test を流すことを Mitsume に依らないテストで確かめる

## Context

INTENT C11 (owner rulings, approved C12) adds exactly one composer fix to this milestone (E11, Scope in): `english_tail` (`crates/input/src/lib.rs:1964-1985`) must not start its English-word search at a decided boundary whose right neighbour is the pending English-spelling segment the judge cut for the word being typed. Cause (T010 Log, orchestrator investigation 2026-12-17, confirmed by running): at the keystrokes `kyouhates`, `english_word` (`crates/input/src/english.rs`) cuts the SCOWL word `hates` as a spelling; the Mitsume IME judge (`crates/mitsume/src/ime.rs:186-240`) converts the left `きょう` alone as a sentence end and decides it (preedit `橋〔hates〕t`); on the last `t`, `english_tail`'s re-scan (lib.rs:1972-1978: "Segments decided by a reflected judgment") moves `start` to that decided boundary, so `english_word("hatest")` sees the reading はてst with ≤ 2 kana before the first leftover letter (`SHORT_KANA`, english.rs:47,64) and makes the whole `hatest` English → `今日hatest ` / `橋hatest `; harness scene (L7) (chars 7 vs 5) is the same mechanism. Probe numbers (`kyouhatest` + Space): on the attempted Mitsume default 1.0 / 3.0 it failed 2/3; thresholds 2.7 / 5.0 / 20.0 pass 9/9 only by masking it; at HEAD `converter = mitsume` 1.0 / 3.0 passed 3/3 only because `きょう` came out 今日 (not decided alone). The verified fix (prototype in the investigation) passed 4/4 at 1.0 and kept all of `cargo test -p fluentim-input` green, including C5 (`kyouhais` → `今日はis `, `crates/input/tests/english_space.rs` test `word_after_a_boundary_flushes_with_a_space`, near line 82); the rejected alternative "prefer the whole-run word" broke that C5 test. Mitsume's choice of 今日/橋/居/渠/虚 for `きょう` with an empty left context varies across builds and key histories (INTENT Risks), so the regression test must not depend on Mitsume.

## Approach

- Change only the decided-boundary re-scan in `english_tail`: a decided boundary may still start a word (INTENT C5 and the existing "after a decided segment" behaviour: `kyouhatest` with `きょうは` decided commits `今日はtest `; `kyouhais` with `きょうは` decided commits `今日はis `) except when the decided segment that ends there is immediately followed by the pending spelling segment (`self.spellings`, its reading range starting at that boundary) cut for the letter run being typed. Keep `english_space`, `compute_spellings` and the line-1760 / line-2022 callers' contracts as they are; the coder owns the exact predicate.
- Do not change `english_word`, `SHORT_KANA`, the SCOWL table, the judge (`crates/mitsume`), thresholds or the addon; the fix is composer-only (INTENT E11 as corrected by C11).
- Regression test in the new `crates/input/tests/english_decided_boundary.rs` with the test `Mock` judge (`crates/input/tests/support/mod.rs`: `Mock::new`, `segments_spelled`, `spell_first`/`spell_margin`; extend `support` only if the mock cannot express the situation, without changing what existing tests see): a judgment decides `きょう` alone (e.g. surface `橋`, sure, with a hold large enough that it stays in the preedit) while `hates` is a pending spelling segment cut by the judge, then the last `t` and Space. The test must fail on the pre-fix code (run it once without the fix and record that in the Log) and must not depend on Mitsume or any model file.
- Evaluation replays type through `fluentim_input::InputMachine` (`crates/eval/src/replay.rs`), so the fix could change committed evaluation output. If any `--compare` or the dev sweep reproduction in Verify stops being identical, stop with NEEDS-ORCHESTRATOR (name the report and the first differing line); never re-commit or re-measure a report in this task.

## Interface contract

- `fluentim_input::english_word` and the public `InputMachine` API are unchanged; T010 relies only on the landed behaviour (Dependency notes): with the Mitsume default, `kyouhatest` + Space commits the Japanese left part then `test ` (harness (28), (L7) chars 5).

## Intent coverage

- None

## Acceptance criteria

1. (C11) `crates/input/tests/english_decided_boundary.rs` reproduces, with a mock judge only, a decided `きょう` whose right neighbour is the pending spelling segment `hates`; after `t` and Space the commit is the Japanese left part then `test ` (it ends with `test `, the letters `ha` are not in the English piece, and nothing typed is lost); the same test fails on the code before this task.
2. C5 keeps working: `kyouhais` + Space after a decided `きょうは` commits `今日はis ` (existing `english_space.rs` test unchanged and passing), and every `cargo test -p fluentim-input` test passes with no existing test edited.
3. The D-Bus harness passes on `nix build .#fluentim` (current default, including its `converter = mitsume` English scenes (28)-(32)); `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` `--compare` identical, and the committed dev sweep command reproduces `eval/baseline/m008-mitsume-dev-sweep.txt` byte for byte.

## Verify

```bash
set -o pipefail; test -f crates/input/tests/english_decided_boundary.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-input --test english_decided_boundary --test english_space && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-input && out=$(nix build .#fluentim --no-link --print-out-paths) && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ev=$(nix build .#eval --no-link --print-out-paths) && for b in own-x86_64-xsmall-reduced mitsume-v1-nano-x86_64-reduced; do unshare -rn "$ev/bin/fluentim-eval" --compare "eval/baseline/$b.txt" | grep -qx 'compare: identical' || exit 1; done && a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$a" && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt
```

Heavy: yes

## Log

- 2026-12-17 — created by planner (build repair after INTENT C11/C12: composer fix before the default flip; appended as T013 so T011/T012 and the non-wave PLAN.md sections keep their ids and bytes).
- 2026-12-17 — build_T013: implementation. `crates/input/src/lib.rs`: `Seg` gains `spelled_cut` (decided, and first decided by a judgment whose ticket had an English spelling starting at its end; a decided segment with the same range and surface carries the flag from the previous judgment, and edit mode keeps it with `decided`); `english_tail`'s decided-boundary re-scan skips ends with `spelled_cut` (comment and module docs updated). So a boundary decided before the spelling existed still starts a word (C5 `kyouhais` → `今日はis `, `kyouhatest` → `今日はtest `), while one the judge decided for the spelling being typed does not. `english_word`, `SHORT_KANA`, the judge, thresholds and the addon untouched; `support/mod.rs` unchanged (two Mock instances express the situation). New `crates/input/tests/english_decided_boundary.rs`: Mock with nothing decided for `kyouhate`, then Mock `きょう`→橋 SURE + `はてs` spelling segment (`spell_first` `hates`) for `st` → preedit `橋hatest` (`橋〔hates〕t`), Space → asserts `橋はtest `. Pre-fix run (lib.rs at base, new test only): FAILED, `left: "橋hatest "` vs `right: "橋はtest "` (the bug reproduced); post-fix: passes. `nix develop -c cargo test --locked -p fluentim-input`: all test binaries ok (english_space.rs unchanged, passing).
- 2026-12-17 — build_T013: NEEDS-ORCHESTRATOR: intent-to-add crates/input/tests/english_decided_boundary.rs (new file; Verify's `test -f`, nix build and dispatch_driver verify need it known to Git). Verify not yet run.
- 2026-12-17 — orchestrator: Orchestrator answer: ran `git add -N crates/input/tests/english_decided_boundary.rs` (new declared file, intent-to-add so the Nix flake sees it; same as earlier tasks).
- 2026-12-17 — build_T013: Verify via `dispatch_driver.py verify --task-id T013`: status pass, exit 0 (not evidence; landing reruns). Covered: english_decided_boundary + english_space tests, full `cargo test -p fluentim-input`, `nix build .#fluentim`, D-Bus harness "ALL PASSED", both `--compare` (own-x86_64-xsmall-reduced, mitsume-v1-nano-x86_64-reduced) identical, dev sweep reproduces `eval/baseline/m008-mitsume-dev-sweep.txt` (cmp). A first attempt was killed by the coder's own 10-minute background limit before output (tool limit, not a Verify result); rerun as above.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t013-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: curves line 266/284
  fluentim-eval: curves line 267/284
  fluentim-eval: curves line 268/284
  fluentim-eval: curves line 269/284
  fluentim-eval: curves line 270/284
  fluentim-eval: curves line 271/284
  fluentim-eval: curves line 272/284
  fluentim-eval: curves line 273/284
  fluentim-eval: curves line 274/284
  fluentim-eval: curves line 275/284
  fluentim-eval: curves line 276/284
  fluentim-eval: curves line 277/284
  fluentim-eval: curves line 278/284
  fluentim-eval: curves line 279/284
  fluentim-eval: curves line 280/284
  fluentim-eval: curves line 281/284
  fluentim-eval: curves line 282/284
  fluentim-eval: curves line 283/284
  fluentim-eval: curves line 284/284
  fluentim-eval: sweep: 37965 inference calls, 2920007 reused
  ```
