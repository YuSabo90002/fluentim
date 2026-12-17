# Plan — fluentim marginal-cutoff: calibrated per-depth marginal cut-off judgment (program M010, branch gsd-path/M010)

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && test -z "$(git diff --name-only --diff-filter=MDRT f83a394 -- eval/baseline)" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && if test -e eval/calibration/m010-default-check.txt; then { "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-mitsume.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/calibration/m010-ime-marginal.txt > "$t/m.txt" || true; } && cmp "$t/m.txt" eval/calibration/m010-default-check.txt; fi && grep -Eq '^chosen: level [0-9.]+ rho ' eval/calibration/m010-marginal-params.txt && grep -Eq '^better: (marginal|margin) ' eval/calibration/m010-marginal-curves.txt && grep -Eqx 'default judgment: (marginal|margin)' docs/m010-marginal.md`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — risk burn-down and walking skeleton: the marginal statistic on the default Mitsume path and the marginal judgment in the shared rule

Goal: T001 burns the three SYNTHESIS wave-1 blockers in one vertical slice. (1) LESSONS 008: a test on the installed IME bundle proves that `Conversion::fused_marginals()` is populated on the `GgmlRuntime::convert` path that `Mitsume::convert` uses; if it is not, T001 stops with NEEDS-ORCHESTRATOR before anything else builds on it (the recorded `attn_marginal` fallback, E2, is already in the contract). (2) Each candidate-0 segment of the IME judge (`ImeJudge`) carries the M006-matched statistic in the new `SegmentView.marginal`, outside `result hash` (E4, C10). (3) The shared rule (`fluentim-rule` and `InputMachine::apply_judgment`) gains the marginal judgment (ρ_d per depth bucket 0, 1, 2, ≥3, no fixed `hold`). The margin judgment stays byte-identical: `--compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical`. The evaluation command can replay either judgment (`--judgment`, `--rho`). If any evaluation byte changes under the margin judgment, T001 stops with NEEDS-ORCHESTRATOR naming the first differing line; waves 2 and 3 are then re-planned through build recovery.
Review depth: full

## Wave 2 — calibration and the first measurement on the replay

Goal: T002 writes the calibration command and the IME-adapter risk-coverage curves on top of the final rule and replay code from wave 1, so ρ_d is not recomputed later (INTENT Constraints). T002 runs each heavy run once. The calibration fits per-depth isotonic maps on a seeded 1000-line typable UD GSD train sample, chooses ρ_d on dev against the margin judgment's dev wrong-commit rate, and writes the parameter file. The test-split curves report comes next: margin, calibrated marginal and uncalibrated `attn` curves, the chosen point, the ablation and LocalAgreement points, and the `better:` line. This is the first measurement before the IME switch is wired (Scope in). T002's isolated Verify is the single SC3 reproduction rerun (C5). DOCS-AUDIT fix-doc #2, #3 and #4 (`docs/evaluation.md`) are fixed here.
Review depth: full

## Wave 3 — the `judgment` key, the default decision and the outcome record

Goal: T003 adds `judgment = margin | marginal` to `config.txt` with the calibrated ρ_d (the parameter file's `chosen:` line) and the D-Bus harness scenes for both values. It then decides the default from recorded evidence only. When T002's chosen test wrong-commit rate exceeds the margin default's 2.79 %, the outcome is negative with no new measurement. Otherwise T003 stops with NEEDS-ORCHESTRATOR for the owner's quiet-host confirmation, measures one full report, and runs `--default-check`. Only `verdict: pass` flips the IME default (N5). The negative end is a fully planned outcome: the margin judgment stays default, and `docs/m010-marginal.md` says so (SC5, E13). DOCS-AUDIT fix-doc #6 and #7 are fixed here.
Review depth: full

## Surface contract

### evaluation command — T002

Criteria: SC1
Entry: `ev=$(nix build .#eval --no-link --print-out-paths)`; `unshare -rn "$ev/bin/fluentim-eval" --latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt` (no `--engine`: Mitsume through the IME adapter, UD GSD test split). The committed output is `eval/calibration/m010-marginal-curves.txt`; its `args:` line records the exact command.
States: empty — `--curves` with the IME adapter and no `--calibration` is a usage error: one line on stderr, exit 2, nothing on stdout; loading — progress lines (`fluentim-eval: curves …`) on stderr only; error — a missing or malformed `--calibration` file prints one `fluentim-eval: error:` line naming the file and exits 1 with nothing on stdout; success — the report's `== curves ==` section lists the `margin <t>:`, `marginal <q>:` and `attn <t>:` points (hold rate, wrong-commit rate, keystrokes until flush mean, implicit flushes), the `marginal chosen (rho …):` line and its ablation and `stable_k 2` lines, `marginal source: fused <f>/<c>, attn fallback <a>/<c>`, `marginal unmatched: <u>/<s>`, and one `better: <marginal|margin> (…)` line under the W(H) rule at the margin default's test hold rate.
Walkthrough:
1. Open `eval/calibration/m010-marginal-curves.txt`. Its `args:` line ends with `--curves --calibration eval/calibration/m010-marginal-params.txt` and has no `--typing-split` (test split). Its `== typing ==` section is byte-identical to the `== typing ==` section of `eval/baseline/m008-mitsume.txt` (the margin default is unchanged).
2. In `== curves ==`, find the `margin 1.0:` point. Its hold rate is H. Confirm the `better:` line names H. Recompute W(H) by hand from the printed `marginal` and `margin` points: the minimum wrong-commit rate among points with hold rate ≤ H. A tie names `margin` (E1). Confirm that the `marginal source:` and `marginal unmatched:` lines are present (E2, E3).
3. Run `"$ev/bin/fluentim-eval" --curves --latency-passes 0` (no `--calibration`). It exits 2 with one usage line. Nothing is replayed.

### fcitx5 IME — T003

Criteria: SC4
Entry: the fcitx5 input method `fluentim` from `nix build .#fluentim`, driven by `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`; the owner's `$XDG_CONFIG_HOME/fluentim/config.txt` with `judgment = margin` or `judgment = marginal`.
States: empty — with no `config.txt` the summary line `fluentim: config: judgment = <default>, threshold_nats = 1.0, …` shows the default judgment and typing flushes by it; loading — the bundle opens off the main loop on first use, and keys typed meanwhile wait in the preedit (unchanged); error — `judgment = foo` gives exactly one warning line naming line and key, and the default judgment applies (E11); `threshold_nats`/`hold` lines under `judgment = marginal` load with no warning and are unused (E10, N4); success — under `judgment = marginal`, leading segments flush once their statistic reaches ρ_d at their depth, with no fixed `hold`; under `judgment = margin`, behaviour is the M008 behaviour; the homophone hold, the trailing English spelling hold and decided spans apply under both (E12).
Walkthrough:
1. `out=$(nix build .#fluentim --no-link --print-out-paths)`; `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` exits 0 with no FAIL line. The default summary scene's line starts `fluentim: config: judgment = <default from docs/m010-marginal.md>, threshold_nats = 1.0, strong_nats = 3.0, hold = 3,`. The `judgment = marginal` and `judgment = margin` scenes each show their value in the summary, eat every key and commit text. The `judgment = foo` scene shows one warning.
2. Read `crates/fcitx5/tests/config_txt.rs`. `MARGINAL_RHO` equals the `rho` of the `chosen:` line of `eval/calibration/m010-marginal-params.txt`. The default judgment is `marginal` exactly when `eval/calibration/m010-default-check.txt` exists and ends `verdict: pass`. An existing `config.txt` with `threshold_nats = 2.5` and `hold = 2` loads with no warning under both values.
3. Install the package as the daily IME, restart fcitx5, type a sentence with each `judgment` value in `config.txt`, and press Enter. Text commits under both values, and the owner's existing `config.txt` produces no new warning (N4).

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T002 | AC6 |
| SC2 | T003 | AC4 |
| SC3 | T002 | AC5 |
| SC4 | T003 | AC1 |
| SC5 | T003 | AC6 |

## Dependency notes

- T002 → T001, data: T002 replays both judgments through `Options.judgment`/`Options.rho`, `--judgment`/`--rho`, `RuleConfig.{judgment, rho, marginal_with_gap}`, `SegmentView.marginal`, `MarginalSource` and `ImeJudge::take_marginal_counts` (Interface contract "T001 → T002"). The file scopes overlap in `crates/eval/src/cli.rs`, `crates/eval/src/lib.rs` and `crates/eval/tests/support/mod.rs`, so T002 lands only with T001's Verify passing (reduced `--compare` stays `identical` after T002's eval changes). Prerequisite effect: the calibration must run on the final rule and replay code (INTENT Constraints "the calibration task sits after the replay and rule code it depends on is final"). A reviewer sees wave 1's review pass before T002's base.
- T003 → T001, data: T003 sets `Settings::default().input.rule.{judgment, rho}` and the `judgment` key on the fields T001 defines (Interface contract "T001 → T003"), and it runs `--judgment marginal --rho …` for the only possible new measurement. The file scopes overlap in `crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/worker.rs`, `crates/eval/tests/ablation.rs` and `crates/eval/tests/support/mod.rs`, so T003 lands with T001's Verify passing (the reduced `--compare` reruns, which is cheap and proves the converter is still unchanged after T003).
- T003 → T002, data: T003 reads the `chosen:` line of `eval/calibration/m010-marginal-params.txt` (ρ_d constants and a pinning test) and the `marginal chosen (rho …):` and `better:` lines of `eval/calibration/m010-marginal-curves.txt` (the gate before any latency run, and the outcome record) (Interface contract "T002 → T003"). T003's files are disjoint from T002's, so T002's Verify (the calibration rerun) never reruns at T003's landing. That keeps the "calibration rerun once" rule (C5).
- Cost discipline ("測り直しは最小限で", "T002 は手元の検査を省く", C5, C6; owner records: dev full quality run ≈180 s, dev 220-point sweep ≈790 s, 1000-line train replay ≈5–12 min). The calibration command runs twice in the whole milestone: once by T002's coder to produce the file, and once as T002's isolated Verify (`cmp`). The test curves run once, by T002's coder only. The project Verify cites both results and reruns neither. No task reruns the M008 dev sweep. A latency run happens at most once, only on T003's path B, and only after the owner's explicit quiet-host confirmation (LESSONS 005). Coders do not run their task's full Verify locally; they run the targeted unit tests they write.
- Expected Verify times: T001 about 35–50 min (`.#fluentim` and `.#eval` builds, the mitsume model tests, the reduced `--compare`); T002 about 25–40 min (`.#eval` build, mock-based tests, one calibration rerun of about 10–20 min); T003 about 25–35 min (`.#fluentim` build and the D-Bus harness, which is SC4's surface: LESSONS 008 says to run the harness under the new judgment before or with a default flip; mock-based tests; file-only `--default-check`), plus T001's Verify at its landing. Project Verify about 50–70 min. All three tasks are `Heavy: yes` and sit in different waves.
- Plan-time greps (LESSONS 005 T005; INTENT Constraints "a task that changes a default greps every test, harness line and doc pinning it"), at HEAD f83a394:
  - `SegmentView {` literals: `crates/{rule/src/judge.rs, rule/src/punct.rs, mitsume/src/ime.rs, mitsume/src/judge.rs, rule/tests/punct.rs, rule/tests/rule_core.rs, input/tests/support/mod.rs, eval/tests/ablation.rs, eval/tests/support/mod.rs, fcitx5/tests/worker.rs}`.
  - `RuleConfig {` literals: `crates/{fcitx5/src/config.rs, input/tests/reload.rs, input/tests/stable_k.rs, input/tests/support/mod.rs, rule/src/rule.rs, rule/tests/rule_core.rs}`.
  - All of these are in T001's files.
  - Default pinners, in T003's files: `Settings::default`/`Options::default`/`ime_*` in `crates/eval/tests/{ablation, cutoff_marginal, golden, hold_sweep, mitsume_judge, replay, report_determinism, slices, sweep}.rs` and `crates/fcitx5/tests/{config_txt, log_gate, log_recorder, worker}.rs`; `DEFAULT_LINE` and the `hold` scenes (7), E6 and E8 of `crates/fcitx5/tests/dbus_harness.py`; `DEFAULT_SUMMARY` in `config_txt.rs`; the summary line in `docs/walkthrough.md:351`; the key list in `README.md:60`.
  - `crates/eval/tests/cutoff_curves.rs` (pins `parse(&["--curves"]).is_err()`) belongs to T002. `reading_sample.rs` needs no change.
- Planner operationalisations (inside the settled decisions, stated so reviewers judge against them):
  - "Choose ρ_d on dev from the wrong-commit-versus-hold risk-coverage curve" (program SYNTHESIS § Cut-off calibration) is a one-parameter curve. Each level q of a fixed grid gives per-depth raw thresholds ρ_d(q), obtained by inverting each depth's fitted isotonic map. The chosen level fixes the four ρ_d.
  - Train labels come from the replay under today's margin default, so they reflect the states the IME passes through today.
  - The still-typed last segment of a response is never an implicit flush candidate under the marginal judgment. This follows from E7's "still-typed rightmost segment excluded" and matches today's rule, where no rightmost segment can flush.
  - A decided span carries statistic 1.0. A trailing English spelling carries 0.0 (held, E12). A non-trailing spelling carries 1.0: SCOWL decides its surface, not Mitsume, so no DAG edge can match it. Its flush still waits for its depth threshold.
  - If calibration finds no level that meets the margin dev wrong-commit rate, the `chosen:` line names the lowest-wrong-commit level. That keeps `judgment = marginal` selectable, and the outcome is negative.
- Privacy (LESSONS 001, 006): task Verifies run `CHECK_PRIVACY_SCOPE=generated`; the strict tree check runs only in the project Verify. New files must be staged or added with `git add -N` before a Nix build or a `git ls-files`-based check can see them. New data files use `.txt`: `scripts/check-privacy.sh` rejects unlisted tracked `*.tsv`.
- `eval/baseline/`: no existing file is edited or re-measured (Scope out). New reports are new files (`m010-marginal-curves.txt`; on T003's path B only, `m010-ime-marginal.txt` and `m010-default-check.txt`). The project Verify checks `git diff --name-only --diff-filter=MDRT f83a394 -- eval/baseline` is empty.
