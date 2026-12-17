# Review — wave 3, cycle 1

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Inspection mode: immutable patch (combined checkout at review HEAD 4f28e3f0bf4fc17878e61aa959ec99eba70e634f; report-write authority only). Review record of build recovery base bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a, judged against the current INTENT.md (C1–C12). No task Verify, project Verify, nix build, evaluation or harness was re-run.

## T007 — 未知語の保留条件を Mitsume に持ち込むかを dev の評価で決める（english.dat の頻度選びは C9 でやめた）: pass

- ✅ Identity — `git rev-parse da119519^` = `174488ec8db496ed8b117d6cdd9dcdb6f7508a36` = task `base`; landing commit is an ancestor of review HEAD; `git diff da119519 HEAD -- crates/mitsume/src/ime.rs eval/baseline/m008-mitsume-dev-ablation.txt` is empty, so the checkout blobs equal the landing blobs for those paths.
- ✅ Changed paths — `git show --stat da119519`: `crates/mitsume/src/ime.rs`, `docs/m008-mitsume.md`, `eval/baseline/m008-mitsume-dev-ablation.txt` (all declared `files`) plus `.project/tasks/T007-unknown-word.md` with only `status`/`agent`/`base` frontmatter changes and appended Log entries.
- ✅ T007/AC1 — `docs/m008-mitsume.md:61` (at da119519) is the line `unknown_word on Mitsume: dropped` under § 未知語の保留の持ち込み, citing the main pass `wrong-commit rate: 3.06%` and `unknown_word off: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298`; both numbers match the committed report `eval/baseline/m008-mitsume-dev-ablation.txt` lines 61 and 105; report `args:` (line 15) carries `--adapter ime`, `--typing-split dev`, `--ablation`, `--latency-passes 0`; `== ablation ==` at line 101. The rule (carry when main ≤ `unknown_word off`) gives 3.06 > 3.05 ⇒ dropped, and `crates/mitsume/src/ime.rs:74` `pub const CARRY_UNKNOWN_WORD: bool = false;` matches. The `unknown_word off` line differing from the main pass shows the run had the condition on (`CARRY_UNKNOWN_WORD = true` at run time, as the Log states). T001's `unknown-word signal: yes` (docs line 41) is the precondition for running. Recorded isolated Verify: ledger entry for da119519 (sidecar task-t007-verify, base 174488e) exit 0, `cargo test -p fluentim-mitsume --test ime` `13 passed; 0 failed`; task Log `orchestrator Verify … pass, exit 0`.
- ✅ T007/AC2 — `git ls-tree -r --name-only da119519` has no `eval/baseline/m008-english-dev-*` file (also none at HEAD); `git grep` of `flake.nix`/`nix/` at da119519 finds only the single fixed `englishCount = 50` (`nix/mitsume.nix:101`), no per-count package; the Verify's `test -z "$(git ls-files 'eval/baseline/m008-english-dev-*')"` step passed (exit 0).
- ✅ T007/IF1 — `crates/mitsume/src/ime.rs:74` `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime`; `ime.rs:294` `v.unknown = CARRY_UNKNOWN_WORD && seg.unknown == Some(true);` so `false` ⇒ always `false`.
- ✅ T007/IF2 — the report's `args:` line records `--adapter ime` with `--engine mitsume`, and `--ablation`, as given.
- ✅ T007/IF3 — report lines 102–105 are `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`.

Warnings (non-blocking):
- The Verify checks only that the decision line and constant agree and that the report has an `unknown_word off` line; it does not compare the two wrong-commit numbers. The reviewer checked that comparison against the committed report (3.06 vs 3.05).
- `docs/m008-mitsume.md` was later extended by T008 (86f47bf) and T009 (528dcab); the T007 decision line and section are unchanged at HEAD.

Contract violations (blocking):
- none

## T008 — 前の既定の dev の報告を作り、1 つのコマンドで dev の閾値（threshold_nats と strong_nats）を格子探索して、出た値を IME と評価の Mitsume の既定の閾値にする: pass

- ✅ Identity — `git rev-parse 86f47bf9^` = `4e55b0516ecdeb9c1f28c35804a2fbb1745afc61` = task `base`; landing is an ancestor of review HEAD; `git diff 86f47bf9 HEAD` is empty for `crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/config_txt.rs`, `crates/fcitx5/tests/dbus_harness.py` and both baseline files (only `docs/m008-mitsume.md` and `docs/evaluation.md` gained later additions from T009).
- ✅ Changed paths — `git show --stat 86f47bf9`: `crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/config_txt.rs`, `docs/evaluation.md`, `docs/m008-mitsume.md`, `eval/baseline/m008-mitsume-dev-sweep.txt`, `eval/baseline/m008-previous-dev.txt` (all declared; `dbus_harness.py` untouched, it pins no Mitsume threshold value — its only threshold line is the sweet `DEFAULT_LINE` 2.7/1.39 at line 332) plus the task file with only `status`/`agent`/`base` and appended Log entries.
- ✅ T008/AC1 — sweep file line 1 `command: fluentim-eval --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --sweep --reference eval/baseline/m008-previous-dev.txt` (dev only, reference = committed previous-dev report); 220 grid lines; last line `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)`. Reviewer recomputed the written `rule:` over the 220 lines: 99 feasible (feasible ⇔ hold ≤ 69.39 holds on every line), minimum wrong-commit 2.94%, tie-break larger threshold then larger strong ⇒ (1.0, 3.0), equal to the printed choice. `crates/fcitx5/src/config.rs:51` `MITSUME_THRESHOLD_NATS: f64 = 1.0`, `:59` `MITSUME_STRONG_NATS: f64 = 3.0`; new test `mitsume_defaults_are_the_dev_sweep_choice` in `config_txt.rs` parses the last `chosen:` line and asserts equality digit for digit. Recorded isolated Verify (ledger entry for 86f47bf9, sidecar task-t008-verify, base 4e55b05, exit 0 under `set -o pipefail` and an `&&` chain): `config_txt` `26 passed; 0 failed` incl. `mitsume_defaults_are_the_dev_sweep_choice ... ok`, then the rebuilt `.#eval` re-ran the `command:` args and `cmp` against the committed sweep succeeded (chain continued to harness and doc greps). Coder Log also records a second run `cmp` identical.
- ✅ T008/AC2 — `docs/m008-mitsume.md` § 閾値の合わせ直し (at 86f47bf9) gives the command (exactly the `command:` args), the rule (quoted from the `rule:` line), the reference file and how it was produced, the chosen values, and that `strong_nats` is swept with `threshold_nats` quoting the 2026-12-16 owner ruling verbatim. Recorded Verify output: D-Bus harness `ALL PASSED`, including `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True` (scene 29) and the other `mitsume: English + Space` checks.
- ✅ T008/IF1 — sweep file is the `--sweep` stdout; its first line is `command: fluentim-eval <args>` and the Verify's re-run `cmp` reproduced it byte for byte.
- ✅ T008/IF2 — `eval/baseline/m008-previous-dev.txt` header: `model: zenz-v3.1-xsmall`, `args: --model xsmall … --latency-passes 0 … --threshold-nats 2.7 --strong-nats 1.39 --typing-split dev`, no `== latency ==` (Verify greps passed), `wrong-commit rate: 6.19%`, `hold rate: 69.39%`, matching the sweep's `reference` line.
- ✅ T008/IF3 — constants equal the `chosen:` values (1.0, 3.0), see AC1.
- ✅ T008/IF4 — `pub const MITSUME_STRONG_NATS: f64` in `crates/fcitx5/src/config.rs:59`, re-exported at `crates/fcitx5/src/lib.rs:70` (`pub use config::{…, MITSUME_STRONG_NATS, MITSUME_THRESHOLD_NATS, …}`); `config_txt.rs` `mitsume_without_strong_line_uses_the_mitsume_strong_nats` asserts the rule's `strong_nats` is `MITSUME_STRONG_NATS` with `converter = mitsume` and no line (passed in the 26).
- ✅ T008/IF5 — the sweep `command:` records `--adapter ime` with `--engine mitsume`, `--sweep --reference eval/baseline/m008-previous-dev.txt` with `--typing-split dev`; `crates/eval/src/cli.rs:489,492` read `sweet_fcitx5::MITSUME_THRESHOLD_NATS`/`MITSUME_STRONG_NATS` as the `--adapter ime` defaults.
- ✅ T008/IF6 — stdout shape: line 1 `command:`, line 2 `rule: …`, line 3 `reference zenz-v3.1-xsmall (…): …`, 220 lines `threshold-nats <x> strong-nats <y>: wrong-commit rate …, hold rate …, keystrokes until flush mean …, feasible: yes|no` (threshold ascending, then strong ascending, e.g. lines 48–58 for 1.0), last line `chosen: … (dev hold rate 47.68% <= reference dev hold rate 69.39%)`.

Warnings (non-blocking):
- The `command:` line carries `--threshold-nats 2.0 --strong-nats 1.39`; they are the adapter's provisional echo and do not affect the grid (the docs say so), but a reader may misread them as the chosen values.
- At threshold 1.0 every `strong_nats` value gives the same wrong-commit and hold rate, so `strong_nats` 3.0 comes from the tie-break rule only (documented in § 閾値の合わせ直し).
- The `converter = mitsume` harness scenes (28) passed at this landing; the later Mitsume-default regression (`kyouhatest` → `今日hatest `) is handled by C11/T013/T010, outside this wave.

Contract violations (blocking):
- none

## Intent coverage

### SC6 — The re-fitted margin thresholds and their sweep are committed, and the documented sweep command reproduces the chosen values exactly.: pass
- ✅ Sweep stdout `eval/baseline/m008-mitsume-dev-sweep.txt` and its dev reference `eval/baseline/m008-previous-dev.txt` are committed in 86f47bf9 and unchanged at HEAD; the documented command (`docs/m008-mitsume.md` § 閾値の合わせ直し, `docs/evaluation.md` reproduce block = the `command:` line) was re-run in T008's isolated Verify and `cmp` matched byte for byte (ledger exit 0). E9: one command, dev split only (`--typing-split dev`), written `rule:` line, printed `chosen:` line; reviewer recomputation of the rule over all 220 lines gives (1.0, 3.0). N8: no test split in the command; `MITSUME_THRESHOLD_NATS` 1.0 / `MITSUME_STRONG_NATS` 3.0 equal the printed choice, asserted by `mitsume_defaults_are_the_dev_sweep_choice` (passed). No `held-out` edge or `judgment` prohibition is attached to SC6.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: T008 `command:` line echoes provisional `--threshold-nats 2.0 --strong-nats 1.39` (no effect on the grid); `strong_nats` 3.0 decided by tie-break only.
