---
id: T001
title: 既定の Mitsume の道（IME の判定器）で各区切りに fused_marginals の周辺確率（なければ attn_marginal）を result hash の外で持たせ、共有の規則に深さごとの ρ_d で hold なしに確定する marginal の判断を足し、評価で --judgment と --rho を選べるようにして、margin の判断の出力が M008 と同じことを確かめる
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/mitsume/src/lib.rs
  - crates/mitsume/src/judge.rs
  - crates/mitsume/src/ime.rs
  - crates/mitsume/tests/marginal.rs
  - crates/mitsume/tests/ime.rs
  - crates/mitsume/tests/judge.rs
  - crates/rule/src/lib.rs
  - crates/rule/src/rule.rs
  - crates/rule/src/judge.rs
  - crates/rule/src/punct.rs
  - crates/rule/tests/marginal.rs
  - crates/rule/tests/rule_core.rs
  - crates/rule/tests/punct.rs
  - crates/input/src/lib.rs
  - crates/input/tests/marginal.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/reload.rs
  - crates/input/tests/stable_k.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/mitsume.rs
  - crates/eval/src/mitsume_judge.rs
  - crates/eval/tests/marginal_cli.rs
  - crates/eval/tests/ablation.rs
  - crates/eval/tests/support/mod.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/worker.rs
---

# T001 — 既定の Mitsume の道（IME の判定器）で各区切りに fused_marginals の周辺確率（なければ attn_marginal）を result hash の外で持たせ、共有の規則に深さごとの ρ_d で hold なしに確定する marginal の判断を足し、評価で --judgment と --rho を選べるようにして、margin の判断の出力が M008 と同じことを確かめる

## Context

INTENT SC1/E2/E3 (owner ruling C1 "fused を主にし attn も並べる (推奨)") asks for the M006 prototype's statistic on the default Mitsume path. Each candidate-0 segment is matched to the first pruned-DAG edge with equal start, end and surface; an unmatched segment gets 0 and is counted. The value is read from Mitsume's post-LM `Conversion::fused_marginals()`, and falls back to `attn_marginal`, with the fallback recorded, when the engine returns none. The SYNTHESIS judgment form says segment i may flush when its statistic reaches ρ_d. d is the count of typed segments to its right, as counted today (`Counting::Eng`, or `stable_counts` with `stable_k > 1`), bucketed 0, 1, 2, ≥3 (E7, C3). This replaces `threshold_nats` plus the fixed `hold`. The homophone hold, the forced hold of a trailing English spelling and the always-met decided spans apply unchanged (E12, C7). The margin judgment must stay byte-identical, and the statistic stays out of `result hash` (E4, N2, C10), so `--compare eval/baseline/m008-mitsume-reduced.txt` keeps printing `compare: identical`. LESSONS 008: the inspection did not trace whether `fused_marginals` is populated on the `GgmlRuntime::convert` path (the assignment is in `fuse_dag_lm`, `<cargo git cache>/mitsume-engine-0519bcf3e717755a/2eb5023 mitsume-core engine.rs`, accessor at :375). This task proves it first.

## Approach

- Reachability first: `crates/mitsume/tests/marginal.rs` (bundle `FLUENTIM_TEST_MITSUME_IME`, or `$FLUENTIM_TEST_ASSETS/mitsume-v1-nano`, the pattern of `crates/mitsume/tests/ime.rs:47-60`; serialise model use as that file does). It converts a few fixed readings (for example `きょうはいいてんきです`, `わたしはがくせいです`) with `Mitsume::convert`. If any conversion that has a pruned DAG returns `fused_marginals() == None`, stop with `NEEDS-ORCHESTRATOR: fused_marginals unavailable on Mitsume::convert — readings: <readings>` before building the rest. The attn fallback is in the contract, but the owner must see that the primary source is missing.
- `crates/mitsume/src/lib.rs`: `DagEdge` gains `fused_marginal: Option<f32>`, read from `conv.fused_marginals()` at the same index as `marginals`/`attn_marginals` (`dag_edges`, lib.rs:253-272). Leave `judge::hash_call` byte-for-byte as it is (judge.rs:141-167): no new field is hashed.
- `crates/mitsume/src/judge.rs`: add the fused matching beside `match_marginals` (keep `match_marginals` and `MitsumeConfidence` unchanged for the M006 `--curves`). `segment_views_by` fills `SegmentView.marginal` for every path. M006/`ConvertJudge` outputs must not change.
- `crates/mitsume/src/ime.rs`: set `SegmentView.marginal` per piece. A stretch segment gets its matched fused value, or attn when that conversion has no fused marginals, or attn always under `MarginalSource::Attn`; unmatched gives 0.0 and is counted. A decided span gets 1.0. A trailing spelling (`sp.end == reading.len()`) gets 0.0, the forced hold (E12). A non-trailing spelling gets 1.0: SCOWL decides its surface, so no DAG edge can match it. A hiragana stretch with no Mitsume candidate gets 0.0. Every length-bound segment gets 0.0. Count conversions, attn fallbacks, segments and unmatched in `MarginalCounts`. The homophone gap, the margin values and the call/hash sequence stay exactly as today.
- `crates/rule`: `Judgment`, the new `RuleConfig` fields and the `SegmentView.marginal` field (Interface contract). Keep the signatures and Margin semantics of `hold_reasons`, `flush_count` and `right_counts` unchanged; existing callers such as `crates/eval/tests/cutoff_marginal.rs` and `crates/input/tests/counting.rs` keep compiling unedited. Put the depth-aware marginal condition in a new public function. A NaN statistic never meets ρ_d. `attach_punct` rule 5 extends to `marginal`: the receiving segment keeps its own (punct.rs:68-72 doc).
- `crates/input/src/lib.rs` `apply_judgment` (lib.rs:1024-1150): with `Judgment::Marginal`, compute the per-segment depth the same way `right_done` is computed today (lines 1129-1137). Evaluate the marginal condition with it, then flush the leading met run with no `hold` requirement, and never flush the last segment implicitly. Period, punctuation lead, candidate/edit mode, length bound and the preedit limit behave as today. The Margin path must be byte-identical.
- `crates/eval/src/cli.rs`/`lib.rs`/`compare.rs`: the flags, defaults, canonical args, `RECORDED_JUDGMENT` rerun rule and `== mitsume ==` lines of the Interface contract. `ImeJudge` statistics are always computed, but nothing prints them unless the judgment is Marginal. `run_ime` with `--judgment marginal` prints the two lines from `take_marginal_counts()` taken after the quality passes. Update `USAGE` (cli.rs:10).
- Literal sites that gain the new fields (plan-time grep): `crates/fcitx5/src/config.rs:215-230` (T001 sets `judgment: Judgment::Margin`, `rho: RuleConfig::default().rho`, `marginal_with_gap: false`; KEYS, summary and parsing are T003's), `crates/fcitx5/tests/worker.rs:50`, `crates/eval/tests/{ablation.rs:79, support/mod.rs:56}`, `crates/input/tests/{support/mod.rs:171, reload.rs, stable_k.rs}`, `crates/rule/tests/{rule_core.rs, punct.rs}`, `crates/rule/src/{judge.rs, punct.rs}`.
- Tests named after INTENT ids (repo convention): `crates/rule/tests/marginal.rs` covers bucket index min(d, 3), `>=` at equality (E5 zero tolerance), NaN, the last segment, `instant`, `marginal_with_gap`, and the homophone/disagreement/unknown/length-bound holds unchanged (E12). `crates/input/tests/marginal.rs` uses the mock judge in `tests/support`: the leading run flushes at ρ_d without `hold`, the last segment never flushes, `stable_k = 2` counts depth by `stable_counts`, Margin gives the same flushes as before, a trailing spelling stays held, and decided spans flush. `crates/eval/tests/marginal_cli.rs` covers flags, usage errors, the canonical-args round trip, `compare::rerun_options` of an `args:` line without `--judgment` giving Margin, and `Options::default()` args unchanged from HEAD.
- Coders skip the full Verify locally ("T002 は手元の検査を省く"); run the new unit tests. New files need `git add -N` before a Nix build sees them.

## Interface contract

- `fluentim_rule::Judgment`: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Judgment { Margin, Marginal }`, re-exported at the crate root.
- `fluentim_rule::RuleConfig` gains `pub judgment: Judgment`, `pub rho: [f64; 4]` and `pub marginal_with_gap: bool`. `rho` holds raw-statistic thresholds for right-context depth buckets 0, 1, 2, ≥3, indexed by `min(d, 3)`; a value above 1.0 means "never at that depth". `RuleConfig::default()` has `judgment: Judgment::Margin`, `rho: [1.0; 4]`, `marginal_with_gap: false`; every other field and default is unchanged.
- `fluentim_rule::SegmentView` gains `pub marginal: f64`: the per-segment statistic in [0, 1]. It comes from fused marginals, or from attn under the fallback or `MarginalSource::Attn`. Unmatched → 0.0. Decided span → 1.0. Trailing spelling → 0.0. Non-trailing spelling → 1.0.
- Marginal rule (one code path for the IME and the replay, through `InputMachine::apply_judgment`): with `judgment == Judgment::Marginal`, segment i of a reflected judgment meets the threshold condition when its reading is `instant`, or when `marginal >= rho[min(d_i, 3)]` (and, with `marginal_with_gap`, also `margin >= threshold_nats`). The last segment of the response is excluded. d_i is the right count `right_counts(n, Counting::Eng)` with `stable_k = 1`, or `stable_counts(survival, stable_k)` with `stable_k > 1`. Every other hold condition applies as under Margin. The leading run of met segments flushes with no `hold` requirement, and the last segment never flushes implicitly. With `judgment == Judgment::Margin`, behaviour is byte-identical to HEAD f83a394.
- `fluentim_mitsume::ime::MarginalSource`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum MarginalSource { #[default] Fused, Attn }`. `ImeJudge::set_marginal_source(&mut self, MarginalSource)` selects it. `Fused` falls back to attn per conversion when the engine returns no fused marginals.
- `fluentim_mitsume::ime::MarginalCounts`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct MarginalCounts { pub conversions: u64, pub attn_fallback: u64, pub segments: u64, pub unmatched: u64 }`. `ImeJudge::take_marginal_counts(&mut self) -> MarginalCounts` returns the counts since the last take and resets them. `conversions` counts stretch conversions; `attn_fallback` counts those of them without fused marginals; `segments` counts stretch segments given a matched-or-unmatched statistic; `unmatched` counts those of them with no matching DAG edge.
- `fluentim_eval::cli::Options` gains `pub judgment: fluentim_rule::Judgment` and `pub rho: [f64; 4]`. Defaults are `fluentim_fcitx5::Settings::default().input.rule.judgment` and `.rho`, and `Options::input_config()` carries both. Flags: `--judgment margin|marginal` and `--rho <r0>,<r1>,<r2>,<r3>` (four finite values ≥ 0). `--rho` without the marginal judgment is a usage error (exit 2), and so is `--judgment marginal` with the M006 adapter; the M006 adapter always uses Margin. `canonical_args()` appends ` --judgment marginal --rho {r0:?},{r1:?},{r2:?},{r3:?}` only when the judgment is Marginal, after the `--strong-nats`/`--quality-threads` part and before `--hold`/`--typing-split`. `pub const RECORDED_JUDGMENT: Judgment = Judgment::Margin`: an `args:` line without `--judgment` reruns under `--compare` with the margin judgment, whatever the current default.
- With `--judgment marginal` (IME adapter), the `== mitsume ==` section adds two lines after `result hash:`: `marginal source: fused <conversions - attn_fallback>/<conversions>, attn fallback <attn_fallback>/<conversions>` and `marginal unmatched: <unmatched>/<segments>`, from the quality passes' `MarginalCounts`. With Margin the report is byte-identical to HEAD f83a394.
- `fluentim_rule::Judgment { Margin, Marginal }` and the `RuleConfig` fields `judgment: Judgment`, `rho: [f64; 4]` (depth buckets 0, 1, 2, ≥3, index `min(d, 3)`, raw-statistic thresholds) and `marginal_with_gap: bool`, with the marginal rule above.
- After T001, `crates/fcitx5/src/config.rs` has `Settings::default().input.rule` with `judgment: Judgment::Margin`, `rho: RuleConfig::default().rho` (`[1.0; 4]`) and `marginal_with_gap: false`, every other field unchanged; `KEYS`, `Settings::summary`, `Settings::set`/`reset` and `parse_config` are unchanged by T001.
- The evaluation's defaults follow `fluentim_fcitx5::Settings::default().input.rule.{judgment, rho}` (`fluentim_eval::cli::Options`). `fluentim-eval --judgment marginal --rho <r0>,<r1>,<r2>,<r3>` replays the marginal judgment through the IME adapter. Its `== mitsume ==` section adds `marginal source: fused <f>/<c>, attn fallback <a>/<c>` and `marginal unmatched: <u>/<s>`. An `args:` line without `--judgment` means the margin judgment (`RECORDED_JUDGMENT`).
## Intent coverage

- None

## Acceptance criteria

1. `crates/mitsume/tests/marginal.rs` passes on the installed bundle. Each conversion with a pruned DAG has `fused_marginal` `Some` on every edge, with values in [0, 1]. `ImeJudge` (default `MarginalSource::Fused`) on those readings reports `attn_fallback == 0`. Two `ImeJudge` instances that differ only in `MarginalSource` give the same `hasher()` and the same `margin`/`homophone_gap` per segment (E4). Otherwise the task is blocked with the NEEDS-ORCHESTRATOR line above.
2. `SegmentView.marginal` follows the Interface contract: matched fused value, attn fallback counted, unmatched 0.0 counted (E3), decided span 1.0, trailing spelling 0.0, non-trailing spelling 1.0; tests in `crates/mitsume/tests/marginal.rs` and `crates/rule/tests/marginal.rs` show each case.
3. Under `Judgment::Marginal`, `InputMachine` flushes the leading run whose statistic reaches `rho[min(d, 3)]` with no `hold`, never flushes the last segment implicitly, keeps the homophone, trailing-spelling and decided-span behaviour (E12), and counts depth by `stable_counts` when `stable_k = 2` (C11). `crates/input/tests/marginal.rs` and `crates/rule/tests/marginal.rs` pass.
4. Under `Judgment::Margin`, every pre-existing test passes unedited except for the added struct fields, and `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt` prints `compare: identical` (N2, E4).
5. The evaluation CLI matches the Interface contract: flags, usage errors (exit 2), canonical args only when Marginal, the round trip, `RECORDED_JUDGMENT` for args without `--judgment`, and the two `== mitsume ==` lines only under `--judgment marginal`. `crates/eval/tests/marginal_cli.rs` passes, and `Options::default().canonical_args()` is unchanged from HEAD f83a394.
6. No file under `eval/baseline/` is changed, and `hash_call` hashes no new field.

## Verify

```bash
set -o pipefail; test -f crates/mitsume/tests/marginal.rs && test -f crates/rule/tests/marginal.rs && test -f crates/input/tests/marginal.rs && test -f crates/eval/tests/marginal_cli.rs && out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-rule -p fluentim-input -p fluentim-mitsume && nix develop -c cargo test --locked -p fluentim-fcitx5 --test worker --test config_txt && nix develop -c cargo test --locked -p fluentim-eval --test marginal_cli --test ablation --test cutoff_marginal --test hold_sweep --test mitsume_judge --test replay && test -z "$(git diff --name-only f83a394 -- eval/baseline)" && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-17 — created by planner
