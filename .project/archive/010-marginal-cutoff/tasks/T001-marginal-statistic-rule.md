---
id: T001
title: 既定の Mitsume の道（IME の判定器）で各区切りに fused_marginals の周辺確率（なければ attn_marginal）を result hash の外で持たせ、共有の規則に深さごとの ρ_d で hold なしに確定する marginal の判断を足し、評価で --judgment と --rho を選べるようにして、margin の判断の出力が M008 と同じことを確かめる
wave: 1
deps: []
status: done
agent: build_T001
base: b87618d286250463109805c1a1e33901dc6340e0
worktree: null
task_branch: null
files:
  - crates/mitsume/src/lib.rs
  - crates/mitsume/src/judge.rs
  - crates/mitsume/src/ime.rs
  - crates/mitsume/tests/marginal.rs
  - crates/mitsume/tests/ime.rs
  - crates/mitsume/tests/judge.rs
  - crates/mitsume/tests/repeat.rs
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
  - crates/eval/tests/cutoff_marginal.rs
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
- 2026-12-17 — build_T001: reachability proven. New test `crates/mitsume/tests/marginal.rs` (new file; needs `git add -N`) `fused_marginals_reach_mitsume_convert` passed on the installed bundle (`/nix/store/l570nqfykxk1gz41gb6gj9bdl0frbfy3-fluentim-0.1.0/share/fluentim/mitsume-v1-nano`, `cargo test --locked -p fluentim-mitsume --test marginal`): all 6 fixed readings (きょうはいいてんきです, わたしはがくせいです, きょうは, 今日は+いいてんきです, あしたはともだちとえいがをみにいくよていです, かれはとうきょうだいがくでけいざいがくをべんきょうしている) had a pruned DAG and `fused_marginal` Some on every edge, in [0, 1]; every candidate-0 segment matched a DAG edge. `crates/mitsume/src/lib.rs`: `DagEdge.fused_marginal: Option<f32>` added, read from `conv.fused_marginals()` in `dag_edges`; `hash_call` untouched. Full Verify not run (verify-once ruling).
- 2026-12-17 — build_T001: NEEDS-ORCHESTRATOR: Adding `DagEdge.fused_marginal` (Approach) breaks the `DagEdge { .. }` struct literal at `crates/eval/tests/cutoff_marginal.rs:20`, which Verify compiles (`--test cutoff_marginal`) but which is not in `files`; how should it be resolved? — readings: (a) add `crates/eval/tests/cutoff_marginal.rs` to `files` so its `edge()` helper gains `fused_marginal: None` (AC4 allows edits "for the added struct fields"; recommended, a one-line change); (b) leave `DagEdge` unchanged and carry the fused marginals out of band (for example a `Mitsume` accessor for the last conversion's fused marginals, parallel to `Converted.dag`), which departs from the Approach bullet for `crates/mitsume/src/lib.rs`. No other unlisted literal site breaks (grep of `DagEdge {`, `SegmentView {`, `RuleConfig {`, `Options {`: all other sites are in `files` or use `..Default`).
- 2026-12-17 — orchestrator: Orchestrator answer: (a) — add `crates/eval/tests/cutoff_marginal.rs` to `files` and give its `edge()` helper `fused_marginal: None`; the Approach adds `DagEdge.fused_marginal`, AC4 allows edits for added struct fields, and the Verify compiles `--test cutoff_marginal` (T001 Approach, Acceptance criteria, Verify). Plan defect repaired: `files` gained `crates/eval/tests/cutoff_marginal.rs` (T003 also lists it; T003 depends on T001, so no concurrent overlap).
- 2026-12-17 — build_T001 (after orchestrator answer (a)): implementation complete in declared files. `crates/eval/tests/cutoff_marginal.rs` `edge()` gains `fused_marginal: None`. rule: `Judgment {Margin, Marginal}`, `RuleConfig.{judgment, rho: [f64; 4], marginal_with_gap}` (defaults Margin, [1.0; 4], false), `SegmentView.marginal`, new `marginal_hold_reasons(resp, cfg, reselected, instant, depth)` + `depth_bucket` (`hold_reasons` refactored onto a shared helper with identical semantics; `rho` uses a literal `[f64; 4]` because `[f64; RHO_BUCKETS]` hit a rustc ICE in rule_core.rs). input: `apply_judgment` computes survival/depth before the mode branches (pure), Margin path uses `hold_reasons` + `flush_count` as before; Marginal flushes the leading met run, capped at n-1. mitsume: `judge::{match_statistic, Statistic, has_fused}`, `segment_views_by` fills `marginal` (fused, attn fallback); `ime::{MarginalSource, MarginalCounts}`, `ImeJudge::{set_marginal_source, take_marginal_counts}`; decided 1.0, trailing spelling 0.0, non-trailing spelling 1.0, hiragana no-candidate stretch 0.0, length bound 0.0; `hash_call` untouched. eval: `--judgment`/`--rho`, `RECORDED_JUDGMENT`, `ime_judgment`, `judgment_label`, canonical-args suffix, USAGE, `compare::rerun_options` prepends `--judgment margin`, `marginal_lines` appended to `== mitsume ==` only under Marginal; `crates/eval/src/mitsume.rs` re-exports the two new types. fcitx5 config: Margin, `RuleConfig::default().rho`, false. New files (need `git add -N`): `crates/mitsume/tests/marginal.rs`, `crates/rule/tests/marginal.rs`, `crates/input/tests/marginal.rs`, `crates/eval/tests/marginal_cli.rs`.
- 2026-12-17 — build_T001: targeted checks (not the full Verify): `cargo test -p fluentim-rule -p fluentim-input` all pass; `-p fluentim-mitsume --test marginal` 6/6, `--test ime` 13/13, `--test judge` 4/4, `--test engine` 4/4; `-p fluentim-fcitx5 --test worker --test config_txt` pass; `-p fluentim-eval --test marginal_cli --test ablation --test cutoff_marginal --test hold_sweep --test mitsume_judge --test replay` pass; `cargo test --workspace --no-run` compiles. FAIL: `-p fluentim-mitsume --test repeat` `repeated_conversions_at_ime_threads_are_identical` at repeat.rs:103 `assert_eq!(a, b)`: its `bits()` dump (candidates, segments, DAG marginal/attn bits) is identical, but the new `DagEdge.fused_marginal` of the first conversion of a fresh engine (きょうはいいてんきですね) differs from its repeat after other conversions on 5 of 53 edges by at most 1.8e-13 (probe). Same history gives the same values. Also observed: conversions with at most 2 candidates (を, 、, ー) have a pruned DAG but no fused marginals; they take the counted attn fallback (E2).
- 2026-12-17 — build_T001: NEEDS-ORCHESTRATOR: `crates/mitsume/tests/repeat.rs` (in Verify via `cargo test -p fluentim-mitsume`, not in `files`) fails because `Converted` equality now includes `fused_marginal`, which is not bit-repeatable on a fresh engine's first conversion (≤1.8e-13); how should it be resolved? — readings: (a) add `crates/mitsume/tests/repeat.rs` to `files` and narrow its `assert_eq!(a, b)` to the converter output (compare `Converted` with `fused_marginal` cleared, the `bits()` dump already covers the rest) with a comment recording the drift (recommended: it keeps the engine fact visible, like the hash exclusion C10); (b) hand-write `PartialEq` for `DagEdge` that ignores `fused_marginal` (no test edit, but equality silently hides the field); (c) move fused marginals out of `DagEdge` (reverses answer (a) of the previous question).
- 2026-12-17 — orchestrator: Orchestrator answer: (a) — add `crates/mitsume/tests/repeat.rs` to `files` and narrow the `repeated_conversions_at_ime_threads_are_identical` equality so it ignores `DagEdge.fused_marginal`, with a comment recording the measured first-conversion drift (≤1.8e-13 on 5/53 edges; identical for identical conversion history); the converter-determinism contract is the existing bit dump and `result hash`, from which fused marginals are deliberately excluded (INTENT.md E4, C10 "hash に入れない (推奨)"; T001 Interface contract). Plan defect repaired: `files` gained `crates/mitsume/tests/repeat.rs`. Calibration (T002) must keep a fixed conversion order so its rerun reproduces byte for byte (INTENT.md SC3, E6).
- 2026-12-17 — build_T001 (after orchestrator answer (a) on repeat.rs): `crates/mitsume/tests/repeat.rs` `assert_eq!(a, b)` narrowed to `without_fused(a) == without_fused(b)` (clears `DagEdge.fused_marginal`), with a comment recording the measured drift (≤1.8e-13, 5/53 edges, first conversion of a fresh engine; identical for identical history). `cargo test --locked -p fluentim-mitsume --test repeat`: 2/2 pass. Ready for the orchestrator's isolated Verify (not run locally).
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): fail, exit 1; output tail:
  ```
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: NG code: crates/ のソースの Command::new が許可と一致しません:
    crates/eval/tests/marginal_cli.rs: 実測 1 箇所、許可 0 箇所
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
  check-privacy: 失敗
  ```
- 2026-12-17 — orchestrator: Verify rejection (attempt 1, base 83ae674): the isolated Verify (`dispatch_driver.py finish`, evidence `.git/gsd-path/dispatch/gsd-path-M010/T001/manual-2026-12-17T144146+0000/verify.json`) failed at `CHECK_PRIVACY_SCOPE=generated bash scripts/check-privacy.sh`: `check-privacy: NG code: crates/ のソースの Command::new が許可と一致しません: crates/eval/tests/marginal_cli.rs: 実測 1 箇所、許可 0 箇所`. All cargo test sets before it passed. Rejected diff: 25 paths under crates/ (sha256 20817cae15f73c4a0fc26a93b8d1635e7c9f5135932d18400e7bcfcc20e389c2, saved at .git/gsd-path-orchestrator/m010-t001-attempt1.patch). One logged redispatch: the retry starts from the new clean base, may reapply that patch, and must test the exit codes without `std::process::Command` (no privacy allowance is added; INTENT.md Constraints).
- 2026-12-17 — build_T001 (retry 1, base b87618d): reapplied the attempt-1 patch (`git apply`, sha256 20817cae…c2, clean). `crates/eval/tests/marginal_cli.rs` `usage_errors_exit_2` rewritten without a child process: each of the four argument sets must make `cli::parse` return `Err(cli::UsageError)` with the expected message (`main` maps every `UsageError` to exit 2 before any output, crates/eval/src/main.rs:40-45). No `Command::new` in any added or changed file under crates/ (grep). Targeted checks: `nix develop -c cargo test --locked -p fluentim-eval --test marginal_cli` 8/8 pass; `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh` "すべて ok", exit 0 (outside the devShell its cargo tree/metadata steps fail, as expected; the Verify runs it in the devShell). Full Verify not run (verify-once ruling). New files (need `git add -N`): `crates/mitsume/tests/marginal.rs`, `crates/rule/tests/marginal.rs`, `crates/input/tests/marginal.rs`, `crates/eval/tests/marginal_cli.rs`.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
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
