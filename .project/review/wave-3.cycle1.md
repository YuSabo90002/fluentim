# Review — wave 3, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch. Supplied checkout is the review HEAD `37e7f0098c55d428e9180e293501639b9fdb13ec` (report-write authority only). Identity proofs: `git rev-parse da11951^` = `174488ec8db496ed8b117d6cdd9dcdb6f7508a36` (T007 base), `git rev-parse 86f47bf^` = `4e55b0516ecdeb9c1f28c35804a2fbb1745afc61` (T008 base). `git diff --stat 86f47bf 37e7f00` touches only `.project/build/verify-ledger.jsonl`. The blobs at the review HEAD equal the landing blobs: `crates/mitsume/src/ime.rs` `c6da5ce…` and `eval/baseline/m008-mitsume-dev-ablation.txt` `747387e…` (T007); `crates/fcitx5/src/config.rs` `71b2c61…`, `crates/fcitx5/tests/config_txt.rs` `eaa8709…`, `docs/m008-mitsume.md` `3e8937e…`, `docs/evaluation.md` `9b760df…`, `eval/baseline/m008-mitsume-dev-sweep.txt` `c806f34…` and `eval/baseline/m008-previous-dev.txt` `b95a661…` (T008). Verify evidence: the `.project/build/verify-ledger.jsonl` entries for `da11951…` and `86f47bf…` (exit 0, sidecars `gsd-path-verify/task-t007-verify` and `task-t008-verify` at the recorded bases). The evidence files they name are `…/T007/manual-2026-12-16T103002+0000/verify.json` (exit 0, 2 regressions exit 0) and `…/T008/manual-2026-12-16T130443+0000/verify.json` (exit 0, 4 regressions exit 0). Each task Log is also cited. No task Verify, project Verify, nix build, evaluation, D-Bus harness or latency measurement was re-run. The checks below use `git show`/`git diff`, `grep`, `awk` and reads of the recorded output.

## T007 — 未知語の保留条件を Mitsume に持ち込むかを dev の評価で決める（english.dat の頻度選びは C9 でやめた）: pass

- ✅ T007/AC1 — T001's lines in `docs/m008-mitsume.md` are `unknown-word signal: yes` (line 41) and `quality threads 1 vs 8 (reduced result hash): equal` (line 33), so the run correctly omits `--quality-threads 8`.
  - The committed `eval/baseline/m008-mitsume-dev-ablation.txt` (new file, 111 lines) contains: `args: --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --ablation` (line 15); main pass `wrong-commit rate: 3.06%` (line 61); `== ablation ==` (line 101); `unknown_word off: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298` (line 105). Header `commit: 174488e…-dirty` matches the task base.
  - 3.06 > 3.05, so the E4 rule drops the condition. `docs/m008-mitsume.md:61` records exactly `unknown_word on Mitsume: dropped`, and its new section cites both numbers with their report lines.
  - `crates/mitsume/src/ime.rs` changes `CARRY_UNKNOWN_WORD: bool = true` to `false`.
  - Recorded isolated Verify (ledger `da11951…`, exit 0) ran the grep chain and `cargo test -p fluentim-mitsume --test ime`, with `test result: ok. 13 passed` in the evidence stdout.
- ✅ T007/AC2 — `git ls-tree -r --name-only da11951 | grep m008-english-dev` gives no match, and the Verify's `test -z "$(git ls-files 'eval/baseline/m008-english-dev-*')"` passed. `flake.nix` at `da11951` has only the single `mitsume-english-dat` package from the fixed `englishCount` (C9), with no per-count package. The commit adds no Nix change.
- ✅ T007/IF1 — `pub const CARRY_UNKNOWN_WORD: bool` stays in `fluentim_mitsume::ime`. Its doc comment says `false` makes `SegmentView.unknown` always `false`, and the use site `unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true)` is unchanged.
- ✅ T007/IF2 — the committed report's `args:` line records `--adapter ime` (with `--engine mitsume`) and `--ablation`; no `--sweep`/`--slices` was given. T007 changes no argument parsing.
- ✅ T007/IF3 — the `== ablation ==` lines 102–105 follow `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement` and `unknown_word`.

Warnings (non-blocking):
- The decision margin is one hundredth of a percentage point (3.06 % compared with 3.05 %). The rule is applied as written.

Contract violations (blocking):
- none — the changed paths are `crates/mitsume/src/ime.rs`, `docs/m008-mitsume.md` and `eval/baseline/m008-mitsume-dev-ablation.txt` (all in `files`), plus the task file. The task-file diff changes only `status`/`agent`/`base` (hunk `@@ -3,9`) and appends Log entries.

## T008 — 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする: pass

- ✅ T008/AC1 — sweep and reference:
  - Line 1 of `eval/baseline/m008-mitsume-dev-sweep.txt` is `command: fluentim-eval --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --sweep --reference eval/baseline/m008-previous-dev.txt`. It names only the dev split, and its reference is the committed previous-default report.
  - The file is followed by `rule:`, a `reference zenz-v3.1-xsmall (eval/baseline/m008-previous-dev.txt): … hold rate 69.39%` line, 220 grid lines and the last line `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)` (line 224).
  - Reproduction: the recorded isolated Verify (ledger `86f47bf…`, exit 0 under `set -o pipefail` with an `&&` chain) ran `unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" "$s"` with `$a` taken from that `command:` line, so the rerun was byte-identical. The coder Log also records a second run with `cmp` identical.
  - Constants: `crates/fcitx5/src/config.rs:51` `MITSUME_THRESHOLD_NATS: f64 = 1.0` and `:59` `MITSUME_STRONG_NATS: f64 = 3.0` equal the `chosen:` values.
  - The new test `mitsume_defaults_are_the_dev_sweep_choice` in `crates/fcitx5/tests/config_txt.rs` reads the sweep file relative to `CARGO_MANIFEST_DIR`. It requires exactly one `chosen:` line, as the last line, and asserts that the parsed values and their `{:?}` text equal the two constants. The evidence stdout shows `test mitsume_defaults_are_the_dev_sweep_choice ... ok` and `26 passed`.
  - Rule check: recomputing the rule over the 220 grid lines with `awk` (hold ≤ 69.39, lowest wrong-commit, ties larger threshold then larger strong) gives `1.0 / 3.0` (2.94 %, 47.68 %), which matches the printed choice.
  - Previous-default reference: `eval/baseline/m008-previous-dev.txt` has `model: zenz-v3.1-xsmall`, `runtime: own`, `commit: 4e55b05…-dirty` (task base) and `args: --model xsmall … --latency-passes 0 … --threshold-nats 2.7 --strong-nats 1.39 --typing-split dev`. It has no `== latency ==`, and its `hold rate: 69.39%` is the reference value. `--engine zenz` is the parser default (`crates/eval/src/cli.rs:365-369`), which is why it does not appear in `args:`.
- ✅ T008/AC2 — `docs/m008-mitsume.md` adds the section `### 閾値の合わせ直し（T008、INTENT SC6・E9・N8）` with:
  - the exact `command:` arguments in a fenced block;
  - the `rule:` text;
  - the reference file and how it was produced (`--engine zenz --typing-split dev --latency-passes 0`, before deletion);
  - the chosen line and values;
  - `strong_nats` searched together with `threshold_nats`, with the owner ruling of 2026-12-16 quoted in full (「同音の保留を Mitsume で継ぐ (推奨) — … strong_nats も合わせ直しの対象に入れます。」), noting that it supersedes SYNTHESIS's "not swept".
  `docs/evaluation.md` lists both baseline files and the `sed -n '1s/^command: fluentim-eval //p' … | cmp` reproduce command.

  The recorded Verify's harness step (`run-dbus-harness.sh "$out"`) is in the same exit-0 chain. Its evidence stdout ends `ALL PASSED` and includes `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True` (scene 29) at the new defaults 1.0 / 3.0.
- ✅ T008/IF1 — the sweep file is the verbatim `--sweep` stdout, with line 1 `command: fluentim-eval <args>`; the reproduction is proven by the recorded `cmp` (AC1).
- ✅ T008/IF2 — `eval/baseline/m008-previous-dev.txt` is the verbatim quality-only previous-default dev report (header, `== data ==`, `== typing ==`; no latency section). It was produced by `--engine zenz --typing-split dev --latency-passes 0`, as the Log and `args:` show.
- ✅ T008/IF3 — `sweet_fcitx5::MITSUME_THRESHOLD_NATS` = 1.0 and `sweet_fcitx5::MITSUME_STRONG_NATS` = 3.0 are re-exported at `crates/fcitx5/src/lib.rs:70`, equal the `chosen:` values, and are asserted by the new test.
- ✅ T008/IF4 — `pub const MITSUME_STRONG_NATS: f64` stays in `sweet_fcitx5::config` and is re-exported at the crate root. `mitsume_without_strong_line_uses_the_mitsume_strong_nats` (passing in the 26) checks that `converter = mitsume` with no `strong_nats` line gives `MITSUME_STRONG_NATS`. The eval's `--adapter ime` defaults read both constants (`crates/eval/src/cli.rs:489,492`).
- ✅ T008/IF5 — the sweep's `command:` arguments include `--adapter ime` with `--engine mitsume` and `--sweep --reference eval/baseline/m008-previous-dev.txt` with `--typing-split dev`. T008 changes no argument parsing.
- ✅ T008/IF6 — sweep stdout format: `command:`, `rule:` and `reference …`, then 220 grid lines (20 `GAP_GRID` × 11 `STRONG_GRID`) in the form `threshold-nats <x> strong-nats <y>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, feasible: yes|no`. The lines run from `0.0 / 0.25` to `10.0 / 3.0`, threshold ascending then strong ascending. The last line is `chosen: … (dev hold rate 47.68% <= reference dev hold rate 69.39%)`.

Warnings (non-blocking):
- At threshold 1.0, every `strong_nats` gives the same wrong-commit and hold rates (2.94 % / 47.68 %). The choice 3.0 comes from the written tie-break (larger strong-nats), which `docs/m008-mitsume.md` states. Its keystrokes mean is 16.000, compared with 15.998 for 0.25–1.0. This is not a requirement of the rule.
- The `command:` line carries `--threshold-nats 2.0 --strong-nats 1.39` (the pre-change defaults recorded in `args:`). The sweep output does not depend on them, and the recorded `cmp` with the post-change `.#eval` proves this.
- `crates/fcitx5/tests/dbus_harness.py` (declared) is unchanged; the Log says it pins no Mitsume threshold value. The harness passes at the new defaults.

Contract violations (blocking):
- none — the changed paths are `crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/config_txt.rs`, `docs/evaluation.md`, `docs/m008-mitsume.md`, `eval/baseline/m008-mitsume-dev-sweep.txt` and `eval/baseline/m008-previous-dev.txt` (all in `files`), plus the task file. The task-file diff changes only `status`/`agent`/`base` and appends Log entries. `hold` (3), the zenz defaults (2.7 / 1.39) and the default converter are not touched in `config.rs`.

## Intent coverage

### SC6 — The re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly.: pass
- ✅ Committed: `eval/baseline/m008-mitsume-dev-sweep.txt`, `eval/baseline/m008-previous-dev.txt` and `MITSUME_THRESHOLD_NATS = 1.0` / `MITSUME_STRONG_NATS = 3.0` (`crates/fcitx5/src/config.rs:51,59`).
  - Reproduction: the recorded isolated Verify reran the `command:` line's arguments and `cmp` was identical (ledger `86f47bf…`, exit 0). `mitsume_defaults_are_the_dev_sweep_choice` passed, binding the constants to the printed `chosen:` line.
  - E9 (`criterion SC6`): one documented command searches the grid on `--typing-split dev` only, applies the printed `rule:` and prints `chosen:`. The output reproduces byte for byte, and the test split is not used.
  - N8 (`criterion SC6`): the committed values equal the sweep's printed dev choice. The sweep `command:` names only `--typing-split dev`, no other run picks a threshold, and the test assertion forbids a value the sweep did not print.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: the T007 unknown-word drop rests on a 0.01-point wrong-commit difference. T008's `strong_nats` 3.0 is decided by the tie-break only, because all `strong_nats` values tie at threshold 1.0.
