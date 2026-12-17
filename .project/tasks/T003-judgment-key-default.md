---
id: T003
title: config.txt に judgment = margin | marginal を足して較正した ρ_d を IME に入れ、D-Bus ハーネスで両方を確かめ、記録した結果だけで既定を決め（verdict: pass のときだけ marginal を既定にし、そうでなければ margin のまま）、測った結果と既定の判断を docs に残し、古い文書 2 件を直す
wave: 3
deps: [T001, T002]
status: done
agent: build_T003
base: 70be5873acee004782b0a54463532211316667d5
worktree: null
task_branch: null
files:
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/log_gate.rs
  - crates/fcitx5/tests/log_recorder.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/eval/tests/hold_sweep.rs
  - crates/eval/tests/slices.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/mitsume_judge.rs
  - crates/eval/tests/replay.rs
  - crates/eval/tests/report_determinism.rs
  - crates/eval/tests/cutoff_marginal.rs
  - crates/eval/tests/marginal_cli.rs
  - crates/eval/tests/ablation.rs
  - crates/eval/tests/sweep.rs
  - crates/eval/tests/support/mod.rs
  - docs/m010-marginal.md
  - docs/m006-mitsume.md
  - docs/m008-mitsume.md
  - docs/walkthrough.md
  - README.md
  - eval/calibration/m010-ime-marginal.txt
  - eval/calibration/m010-default-check.txt
---

# T003 — config.txt に judgment = margin | marginal を足して較正した ρ_d を IME に入れ、D-Bus ハーネスで両方を確かめ、記録した結果だけで既定を決め（verdict: pass のときだけ marginal を既定にし、そうでなければ margin のまま）、測った結果と既定の判断を docs に残し、古い文書 2 件を直す

## Context

SC4 (owner ruling C8 "judgment のキーを足す (推奨)"): `judgment = margin | marginal` in `config.txt` selects either judgment, and the settings summary line shows `judgment`. Under `marginal`, `threshold_nats` and `hold` are accepted and unused, with no warning (E10). No key gives the default, and an invalid value gives one warning and the default (E11). An existing `config.txt` keeps loading without a new warning (N4), and the D-Bus harness passes with both values. SC2: the marginal judgment becomes the IME default only with `verdict: pass` from the same-machine `--default-check`, and a mixed result counts as negative (E13, N5). Previous = `eval/baseline/m008-mitsume.txt` (the converter is proven unchanged: reduced `--compare` identical, C10). Baseline = `eval/baseline/x86_64-xsmall.txt`. Zero tolerance applies (E5). A latency measurement happens only for a changed default, on a quiet host, after explicit owner confirmation (LESSONS 005, "測り直しは最小限で"). When the margin judgment stays default, the file-only `--default-check` reproduces `eval/baseline/m008-default-check.txt` byte for byte. SC5: `docs/` records the measurement's outcome (curves, dev selection, test comparison, default decision); when it is negative, the record says the margin judgment stays default. DOCS-AUDIT fix-doc #6 and #7 (owner ruling C12 "古い 4 件とメモのパスを直す (推奨)").

## Approach

- `crates/fcitx5/src/config.rs` (and the re-exports in `crates/fcitx5/src/lib.rs`):
  - `judgment` becomes the first entry of `KEYS`. The summary therefore reads `judgment = <v>, threshold_nats = …`, and the rest of the line is unchanged (N4).
  - Values are `margin | marginal`. An invalid value resets to the default with the existing one-warning-per-line pattern (config.rs:385-417).
  - Add `pub const MARGINAL_RHO: [f64; 4]`, the four `rho` values of the `chosen:` line of `eval/calibration/m010-marginal-params.txt`. Add `pub const DEFAULT_JUDGMENT: fluentim_rule::Judgment`.
  - `Settings::default().input.rule` gets `judgment: DEFAULT_JUDGMENT` and `rho: MARGINAL_RHO` (always, so `judgment = marginal` uses the calibrated ρ_d). `marginal_with_gap` stays `false`. `threshold_nats`/`hold` parse exactly as today under either judgment.
  - Update the module docs.
- The default decision (SC2, N5, E13) follows exactly one of these paths. Record the path in the Log and in `docs/m010-marginal.md`.
  - Path A (negative without measurement). The test wrong-commit rate on the `marginal chosen (rho …):` line of `eval/calibration/m010-marginal-curves.txt` is higher, in printed hundredths, than the `wrong-commit rate:` of `eval/baseline/m008-mitsume.txt` (2.79 %). That line cannot pass `--default-check`, so no latency run happens. Set `DEFAULT_JUDGMENT = Judgment::Margin` and create no `eval/calibration/m010-*` report.
  - Path B (otherwise). Stop with `NEEDS-ORCHESTRATOR: owner quiet-host confirmation for one latency run of the marginal judgment (unshare -rn "$ev/bin/fluentim-eval" --judgment marginal --rho <chosen rho> --slices --ablation, 8 threads, 3 latency passes, about 10–15 min) — readings: quiet host confirmed / declined (margin stays default, recorded as not measured)`. Do not measure before the answer.
    - On confirmation, write the stdout verbatim to `eval/calibration/m010-ime-marginal.txt`. Then write `"$ev/bin/fluentim-eval" --default-check eval/baseline/m008-mitsume.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/calibration/m010-ime-marginal.txt` verbatim to `eval/calibration/m010-default-check.txt`.
    - `verdict: pass` sets `DEFAULT_JUDGMENT = Judgment::Marginal`. `verdict: fail`, or any `no` line, keeps `Judgment::Margin` (E13), and both new files stay as the record.
    - When the owner declines, keep `Judgment::Margin` and create no report.
- Tests that pin the default (plan-time grep; LESSONS 005 T005). Update only what the chosen path breaks; never weaken an assertion about the margin judgment's own behaviour.
  - `crates/fcitx5/tests/config_txt.rs`: `DEFAULT_SUMMARY` and new tests. The first pins `MARGINAL_RHO` to the parameter file's `chosen:` line (read through `CARGO_MANIFEST_DIR`, the pattern of `mitsume_defaults_are_the_dev_sweep_choice`, config_txt.rs:508-518). The second checks that the default is `Marginal` iff `eval/calibration/m010-default-check.txt` exists and its last line is `verdict: pass`. Others cover E10, E11 and N4, and both values in the summary.
  - On path B with `verdict: pass` only, the eval mock tests that read `Settings::default()` (`hold_sweep`, `slices`, `golden`, `mitsume_judge`, `replay`, `report_determinism`, `cutoff_marginal`, `ablation`, `sweep`, `crates/eval/tests/support/mod.rs`) and `crates/fcitx5/tests/{worker, log_gate, log_recorder}.rs`: where a test is about the margin judgment, set Margin explicitly.
- `crates/fcitx5/tests/dbus_harness.py`:
  - `DEFAULT_LINE` (line 337) gains the leading `judgment = <default>, ` field and nothing else (N4).
  - Add scenes for `judgment = marginal` and `judgment = margin`: each value shows in the summary, every key is eaten, and text is committed. Add a scene for `judgment = foo`, which gives exactly one warning and the default. Add a scene where `threshold_nats = 2.5` and `hold = 2` under `judgment = marginal` give no warning.
  - If the default becomes marginal, the `hold` scenes ((7), E6, E8, lines 887-945) write `judgment = margin` with their `hold` lines, so they still test `hold` (LESSONS 008: list the scenes a default flip depends on).
- `docs/m010-marginal.md` (new, Japanese like `docs/m00N-*.md`):
  - The calibration command and file names.
  - The `chosen:` line, quoted verbatim.
  - The test curves' `marginal chosen`, ablation, `marginal source:`, `marginal unmatched:` and `better:` lines, quoted verbatim from `eval/calibration/m010-marginal-curves.txt`.
  - On path B, the `--default-check` output, quoted verbatim.
  - The path taken, with its reason.
  - One line exactly `default judgment: marginal` or `default judgment: margin`.
  - When the outcome is negative, a sentence stating that the margin judgment stays the default (「margin の判断を既定のままにします」).
- `README.md` (key list, line 60) and `docs/walkthrough.md` (summary line 351 and the key explanation): add `judgment`.
- DOCS-AUDIT fix-doc (C12):
  - #6, `docs/m006-mitsume.md:52`: replace the private absolute path `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` with a public source or a statement that the source is the owner's private note, without the path.
  - #7, `docs/m008-mitsume.md:7`: mark the `compare: identical` sentence as the result at T001. Note that `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` has been refused (exit 1) since T011.
- Never edit an existing file under `eval/baseline/`. Coders skip the full Verify locally; the D-Bus harness and the file-only `--default-check` run in this task's Verify.

## Interface contract

- `fluentim_rule::Judgment { Margin, Marginal }` and the `RuleConfig` fields `judgment: Judgment`, `rho: [f64; 4]` (depth buckets 0, 1, 2, ≥3, index `min(d, 3)`, raw-statistic thresholds) and `marginal_with_gap: bool`, with the marginal rule above.
- After T001, `crates/fcitx5/src/config.rs` has `Settings::default().input.rule` with `judgment: Judgment::Margin`, `rho: RuleConfig::default().rho` (`[1.0; 4]`) and `marginal_with_gap: false`, every other field unchanged; `KEYS`, `Settings::summary`, `Settings::set`/`reset` and `parse_config` are unchanged by T001.
- The evaluation's defaults follow `fluentim_fcitx5::Settings::default().input.rule.{judgment, rho}` (`fluentim_eval::cli::Options`). `fluentim-eval --judgment marginal --rho <r0>,<r1>,<r2>,<r3>` replays the marginal judgment through the IME adapter. Its `== mitsume ==` section adds `marginal source: fused <f>/<c>, attn fallback <a>/<c>` and `marginal unmatched: <u>/<s>`. An `args:` line without `--judgment` means the margin judgment (`RECORDED_JUDGMENT`).
- `eval/calibration/m010-marginal-params.txt` is the stdout of the calibration command. Its first line is `command: fluentim-eval <args>`, where `<args>` contains `--calibrate`. `"$ev/bin/fluentim-eval" <args>` reprints the file byte for byte. Its last line, and only line starting `chosen: level `, has the form `chosen: level <q:?> rho <r0:?>,<r1:?>,<r2:?>,<r3:?> dev wrong-commit rate <w>%, dev hold rate <h>% (<reason>)`. The four `rho` values are Rust `{:?}` f64 texts that parse back to the exact `f64`, and are directly usable as `--rho <r0>,<r1>,<r2>,<r3>`.
- `eval/calibration/m010-marginal-curves.txt` is a full quality-only report (`--latency-passes 0`, test split, margin default) whose `args:` line ends ` --curves --calibration eval/calibration/m010-marginal-params.txt`. Its `== curves ==` section contains exactly one line each starting `marginal chosen (rho `, of the form `marginal chosen (rho <r0>,<r1>,<r2>,<r3>): wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>, implicit flushes <n>`, where the rho values equal the `chosen:` line's. It also contains one line each starting `marginal source: `, `marginal unmatched: ` and `better: `. The last has the form `better: <marginal|margin> (W(<H>%): marginal <a|none>%, margin <b|none>%, attn <c|none>%; ties go to margin)`.
## Intent coverage

- SC2
- SC4
- SC5

## Acceptance criteria

1. SC4: `judgment = margin` and `judgment = marginal` in `config.txt` select either judgment, and the summary line starts `judgment = <v>, threshold_nats = `. No key gives `DEFAULT_JUDGMENT`. An invalid value gives exactly one warning naming the line and key, and the default (E11). `threshold_nats`/`hold` lines load with no warning under both values (E10, N4). Under `judgment = marginal` the IME flushes by `MARGINAL_RHO` with no fixed `hold`. The harness's `DEFAULT_LINE` differs from M008's only by the leading `judgment = <default>, ` field. `crates/fcitx5/tests/config_txt.rs` covers each case, and the D-Bus harness passes with scenes for both values and for the invalid value.
2. `MARGINAL_RHO` equals the `rho` of the parameter file's `chosen:` line, pinned by a `config_txt.rs` test that reads the file. `Settings::default().input.rule.rho == MARGINAL_RHO` under either default.
3. The default follows exactly one path (A, B-pass, B-fail, B-declined), recorded in the Log. No latency run happens on path A or before the owner's explicit quiet-host confirmation (LESSONS 005). `DEFAULT_JUDGMENT` is `Marginal` only when `eval/calibration/m010-default-check.txt` exists and ends `verdict: pass` (N5, E13), pinned by a `config_txt.rs` test.
4. SC2: the file-only `--default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` reproduces `eval/baseline/m008-default-check.txt` byte for byte. On path B, `eval/calibration/m010-default-check.txt` is the verbatim output of `--default-check eval/baseline/m008-mitsume.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/calibration/m010-ime-marginal.txt`. That output prints the wrong-commit, AJIMEE and judgment-p95 lines with hold rate and keystrokes until flush, and it reproduces from the files. `eval/calibration/m010-ime-marginal.txt`'s `args:` carries `--judgment marginal --rho <chosen rho>` and `--latency-passes 3`. When the margin judgment stays default, no `m010-ime-marginal.txt` exists unless path B-fail produced it.
5. No pre-existing file under `eval/baseline/` changes. Every eval and fcitx5 test that pins the default passes against the chosen default.
6. SC5: `docs/m010-marginal.md` quotes verbatim the parameter file's `chosen:` line, the curves report's `marginal chosen`, ablation, `marginal source:`, `marginal unmatched:` and `better:` lines, and (path B) the `--default-check` output. It names the path and has exactly one `default judgment: marginal|margin` line that agrees with `DEFAULT_JUDGMENT`. On a negative outcome (A, B-fail, B-declined) it says that the margin judgment stays the default (E13).
7. README and `docs/walkthrough.md` list the `judgment` key and show the new default summary line. DOCS-AUDIT #6: `docs/m006-mitsume.md` contains no `/home/yuta/` path. #7: `docs/m008-mitsume.md` marks its `compare: identical` sentence as the result at T001 and states that the own-x86_64 compare has been refused since T011.

## Verify

```bash
set -o pipefail; export CARGO_NET_OFFLINE=true && test -f docs/m010-marginal.md && nix develop -c cargo test --locked -p fluentim-fcitx5 --test config_txt --test worker --test log_gate --test log_recorder && nix develop -c cargo test --locked -p fluentim-input && nix develop -c cargo test --locked -p fluentim-eval --test hold_sweep --test slices --test golden --test mitsume_judge --test replay --test report_determinism --test cutoff_marginal && t=$(mktemp -d) && nix develop -c cargo run --locked -q -p fluentim-eval --bin fluentim-eval -- --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && if test -e eval/calibration/m010-default-check.txt; then { nix develop -c cargo run --locked -q -p fluentim-eval --bin fluentim-eval -- --default-check eval/baseline/m008-mitsume.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/calibration/m010-ime-marginal.txt > "$t/m.txt" || true; } && cmp "$t/m.txt" eval/calibration/m010-default-check.txt; fi && test -z "$(git diff --name-only --diff-filter=MDRT f83a394 -- eval/baseline)" && grep -Eqx 'default judgment: (marginal|margin)' docs/m010-marginal.md && grep -qF "$(tail -n 1 eval/calibration/m010-marginal-params.txt)" docs/m010-marginal.md && grep -qF "$(grep '^better: ' eval/calibration/m010-marginal-curves.txt)" docs/m010-marginal.md && grep -qF 'judgment = marginal' crates/fcitx5/tests/dbus_harness.py && grep -qE 'judgment = margin([^a-z]|$)' crates/fcitx5/tests/dbus_harness.py && grep -qF 'judgment' README.md && grep -qF 'judgment = ' docs/walkthrough.md && ! grep -qF '/home/yuta/' docs/m006-mitsume.md && ! grep -qF '移した後も `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` と `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です' docs/m008-mitsume.md && out=$(nix build .#fluentim --no-link --print-out-paths) && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-17 — created by planner
- 2026-12-18 — orchestrator: Plan defect repaired (owner ruling, verbatim: "報告を eval/calibration/ へ移す (推奨) — 曲線の報告を中身を変えず eval/calibration/m010-marginal-curves.txt に移します（測り直しなし）。T002・T003 の取り決めと文書・計画のパスをそれに合わせ、T003 で遅延を測る場合の報告もそこに置きます。計画の直しとして記録します。その後 T002 の検査をもう 1 回回します（較正の再実行がもう 1 回入り、約 12 分）。"): the first finish (evidence `.git/gsd-path/dispatch/gsd-path-M010/T002/manual-2026-12-17T154533+0000/verify.json`) passed T002's own Verify, including the SC3 calibration rerun `cmp`, but the T001 regression Verify failed on `test -z "$(git diff --name-only f83a394 -- eval/baseline)"` because the new curves report was added under eval/baseline/. All `eval/baseline/m010-*` paths in T002, T003, PLAN.md and docs/evaluation.md became `eval/calibration/m010-*`; the curves report moved byte-for-byte (no re-measurement).
- 2026-12-18 — orchestrator: Owner ruling for the Path B quiet-host question, asked before dispatch with the T002 numbers (test: marginal chosen wrong-commit 2.60 %, hold 85.24 %, implicit flushes 732; margin 1.0 2.79 %, 52.73 %, 2579; `better: margin`), the selected option verbatim: "測らず margin を既定のまま (推奨) — 曲線の比べ（better: margin）と保留率 85 % から、marginal を既定にすると自動の確定が大きく減ります。測定（約 10〜15 分、静かな機械）を省き、「測らなかった」と記録して margin を既定に残します。judgment = marginal は設定で選べます。" Orchestrator answer: take path B-declined — `DEFAULT_JUDGMENT = Judgment::Margin`, no latency run, no `eval/calibration/m010-ime-marginal.txt` or `m010-default-check.txt`; record it in `docs/m010-marginal.md` as not measured with the owner's words (T003 Approach Path B, INTENT.md SC5, E13, N5).
- 2026-12-18 — build_T003: BLOCKED at preflight (plan defect, no product path changed). Path B-declined is accepted as instructed, but completion needs an undeclared file. Approach and AC2 require `Settings::default().input.rule.rho == MARGINAL_RHO` under either default; `crates/eval/src/cli.rs:281-282` makes `Options::default().rho` follow it (`ime_judgment()`). T001's `crates/eval/tests/marginal_cli.rs` pins the old value in three asserts: line 32 `(Judgment::Margin, [1.0; 4], false)` for `Settings::default().input.rule`, line 57 `o.rho == [1.0; 4]` for `--judgment marginal` without `--rho`, line 63 `Options::default().input_config()` rho `[1.0; 4]`. T001's Verify (`--test marginal_cli`) is a regression Verify for this task (shared `crates/fcitx5/src/config.rs`) and would fail; AC5 ("every eval ... test that pins the default passes") also needs it. `crates/eval/tests/marginal_cli.rs` is not in this task's `files`. Fix: add `crates/eval/tests/marginal_cli.rs` to T003 `files` (change only those three asserts to `fluentim_fcitx5::config::MARGINAL_RHO`; the Margin judgment, `marginal_with_gap` and the canonical args stay pinned). No other undeclared site found (grep of `[1.0; 4]`, `RuleConfig::default().rho`, `ime_judgment` over crates/; `crates/rule/tests/marginal.rs:69` and `crates/input/tests/marginal.rs:134` pin `RuleConfig::default()`, which T003 does not change; `--calibrate` resets rho to `RuleConfig::default().rho` at cli.rs:567, so T002's calibration rerun is unaffected).
- 2026-12-18 — orchestrator: Orchestrator answer: add `crates/eval/tests/marginal_cli.rs` to `files` and change only its three default-rho asserts (lines 32, 57, 63) from `[1.0; 4]` to `fluentim_fcitx5::config::MARGINAL_RHO`; AC2 pins `Settings::default().input.rule.rho == MARGINAL_RHO` and AC5 requires every eval test pinning the default to pass (T003 Acceptance criteria; T001 Interface contract: eval defaults follow `Settings::default()`). Plan defect repaired: `files` gained `crates/eval/tests/marginal_cli.rs` (T001 is done; no concurrent overlap). Bookkeeping reset to pending and checkpointed so the repaired contract is at the new task base; then T003 is redispatched (question redispatch).
- 2026-12-18 — build_T003: path B-declined (Path A ruled out: test `marginal chosen` wrong-commit 2.60 % is not higher than `eval/baseline/m008-mitsume.txt` 2.79 %; owner declined the quiet-host latency run). `DEFAULT_JUDGMENT = Judgment::Margin`; no latency run, no eval run; `eval/calibration/m010-ime-marginal.txt` and `m010-default-check.txt` not created. Implementation: `crates/fcitx5/src/config.rs` — `judgment` first in `KEYS` (16 keys), values `margin|marginal` (invalid → one warning + default via the existing reset path), `pub const MARGINAL_RHO` = the `chosen:` rho of `eval/calibration/m010-marginal-params.txt`, `pub const DEFAULT_JUDGMENT`, `Settings::default().input.rule` = `{judgment: DEFAULT_JUDGMENT, rho: MARGINAL_RHO, marginal_with_gap: false}`, module docs; `crates/fcitx5/src/lib.rs` re-exports both. `crates/eval/tests/marginal_cli.rs` lines 32/57/63 assert `fluentim_fcitx5::config::MARGINAL_RHO` (per orchestrator answer). `crates/fcitx5/tests/config_txt.rs`: `DEFAULT_SUMMARY` gains `judgment = margin, `; ALL_SET sets `judgment = marginal` (appended-line number 11→12); key-order test 16 keys; Mitsume-default summary prefix; invalid-value cases for `judgment`; new tests `sc4_default_judgment_and_rho`, `sc4_judgment_selects_either_value`, `e11_missing_or_invalid_judgment_gives_the_default`, `e10_threshold_and_hold_load_under_both_judgments`, `marginal_rho_is_the_calibration_choice` (reads the params file via CARGO_MANIFEST_DIR), `default_judgment_follows_the_recorded_default_check`. `crates/fcitx5/tests/dbus_harness.py`: `DEFAULT_LINE` gains only the leading `judgment = margin, `; new scene (33): `judgment = marginal` / `judgment = margin` (summary first field, no warning, every key eaten, text committed), `judgment = foo` (one warning, default line), `judgment = marginal` + `threshold_nats = 2.5` + `hold = 2` (no warning, both read). The hold scenes are unchanged (default stays margin). Docs: new `docs/m010-marginal.md` (calibration commands, `chosen:` line and dev points, test `margin 1.0`/`marginal chosen`/ablation/`marginal source:`/`marginal unmatched:`/`better:` lines verbatim, path B-declined with the owner's words verbatim, "not measured", `default judgment: margin`, 「margin の判断を既定のままにします」); README key list + judgment sentence; `docs/walkthrough.md` key table row + summary line; DOCS-AUDIT #6 `docs/m006-mitsume.md` private path replaced by a statement that the source is the owner's private note; #7 `docs/m008-mitsume.md` sentence marked as the T001-time result, own-x86_64 compare refused (exit 1) since M008 T011 (compare.rs). Untouched: eval mock tests and worker/log_gate/log_recorder (default judgment unchanged), every `eval/baseline/` file. New file (`git add -N`): `docs/m010-marginal.md`.
- 2026-12-18 — build_T003: targeted checks only (full Verify not run per owner ruling; no nix build, no D-Bus harness run): `cargo test --locked -p fluentim-fcitx5 --test config_txt --test worker --test log_gate --test log_recorder` pass (30/8/14/10); `cargo test --locked -p fluentim-eval --test marginal_cli --test hold_sweep --test slices --test golden --test mitsume_judge --test replay --test report_determinism --test cutoff_marginal` pass; `dbus_harness.py` parses (ast); the Verify's grep clauses on docs/README/walkthrough/harness pass; `CHECK_PRIVACY_SCOPE=generated scripts/check-privacy.sh` all ok. Not run here: the D-Bus harness (new scene 33 is unexercised until the isolated Verify), the file-only `--default-check` cmp.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
  (process:1424708): GLib-GIRepository-WARNING **: 04:10:46.304: Failed to load shared library '/nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/6rbmc3cha6plfjlzii95vic5c4xkkcrx-glib-2.90.1/lib/libglib-2.0.so.0)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t003-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API はない
  check-privacy: ok code: crates/paths/src で環境変数を読むのは XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけ
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  ```
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t003-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t003-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API はない
  check-privacy: ok code: crates/paths/src で環境変数を読むのは XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけ
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  ```
