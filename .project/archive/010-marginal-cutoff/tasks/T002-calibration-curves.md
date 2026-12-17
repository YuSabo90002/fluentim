---
id: T002
title: 較正のコマンド（seed 付きの UD GSD train 1000 行で深さごとの単調な当てはめ、dev で ρ_d を選ぶ）と IME の判定器の上の危険と保留の曲線を書き、それぞれ 1 回だけ実行して、パラメータのファイルと test の曲線の報告を新しいファイルとして残す
wave: 2
deps: [T001]
status: done
agent: build_T002
base: fa0409e9b892ed2cd04cd4a8aeff39f878cbaf2e
worktree: null
task_branch: null
files:
  - crates/eval/src/calibrate.rs
  - crates/eval/src/cutoff.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/subset.rs
  - crates/eval/src/corpus/mod.rs
  - crates/eval/tests/calibrate.rs
  - crates/eval/tests/ime_curves.rs
  - crates/eval/tests/cutoff_curves.rs
  - crates/eval/tests/subset.rs
  - docs/evaluation.md
  - eval/calibration/m010-marginal-params.txt
  - eval/calibration/m010-marginal-curves.txt
---

# T002 — 較正のコマンド（seed 付きの UD GSD train 1000 行で深さごとの単調な当てはめ、dev で ρ_d を選ぶ）と IME の判定器の上の危険と保留の曲線を書き、それぞれ 1 回だけ実行して、パラメータのファイルと test の曲線の報告を新しいファイルとして残す

## Context

Program SYNTHESIS § Cut-off calibration and the M010 Settled list define the calibration. Labels come from the replay: a flush is correct when the committed text stays a gold prefix. A monotone per-depth map is fitted on the UD GSD train subset, a seeded 1000-line sample of the typable train lines (about 3972; E8, C6). ρ_d is chosen on dev as the lowest dev hold rate whose dev wrong-commit rate is not above the margin judgment's (E9, C2). Test is reported only (N1). The data selection, command, fitted parameters per depth (0, 1, 2, ≥3; E7, C3), chosen ρ_d with the dev selection line, and calibration curve are committed as new files. Rerunning the documented command reproduces the parameter file byte for byte (SC3, E6, N3; charter SC4). That rerun is this task's isolated Verify and happens nowhere else (C5). SC1 asks the evaluation command, on UD GSD test with the default converter (Mitsume through the IME adapter), to print risk-coverage curves for three judgments: the calibrated marginal (fused), the margin (today's gap rule) and the uncalibrated `attn_marginal`. It also prints one `better:` line under M006's W(H) rule (`docs/m006-mitsume.md` § 比べ方の決まり: the minimum wrong-commit rate among points with hold rate ≤ H) at the margin default's test hold rate, with ties going to margin (E1), plus the statistic's source and unmatched count (E2, E3). Scope in adds ablation points for the score gap and the homophone gap (C7) and the existing `stable_k = 2` overlaid on the marginal judgment as one point (C11). This report is the first measurement before the IME switch is wired. Owner cost constraints ("測り直しは最小限で", "T002 は手元の検査を省く"): each heavy run happens once by the coder, quality only (`--latency-passes 0`), and is never repeated locally.

## Approach

- Build only on T001's seam (Interface contract). Do not change the rule, the IME judge or the replay: the calibration must run on final code (INTENT Constraints). If a defect there blocks you, stop with NEEDS-ORCHESTRATOR; do not patch T001's files.
- `--calibrate` (a flag; new module `crates/eval/src/calibrate.rs`; `cli.rs`, `main.rs`, `lib.rs`). Its stdout is the parameter file, and its first line is `command: fluentim-eval <canonical args> --calibrate`, the pattern of `--sweep` (`sweep.rs:168`, `cli.rs:539`). It prints no `commit:`, machine, time or path-of-data line, so a rerun at another commit prints the same bytes. It uses the IME adapter at `--quality-threads` (1 by default, deterministic), the run's `--seed` (default 20261211) and the IME default `InputConfig` (Margin, `threshold_nats 1.0`, `strong_nats 3.0`, `hold 3`). It refuses `--typing-split`, `--curves`, `--compare`, `--sweep`, `--slices`, `--ablation`, `--judgment` and a non-zero `--latency-passes` with usage errors.
- Train sample: the typable UD GSD train lines (`corpus::typing_lines_of(..., "train")` order) reduced to 1000 by `subset::seeded_sample` with the seed and a dedicated salt. Print the seed, the typable count and the 1000 sent_ids in sample order in their own section, so the selection is committed and reproducible (E8).
- Labels (planner operationalisation, PLAN Dependency notes): replay the sample with the margin default on `ImeJudge` (`MarginalSource::Fused`), the same `InputMachine` path as `replay::replay_keys`. At every reflected judgment that is not length-bound, after `attach_punct` as the machine applies it, record a sample for each segment i except the last whose preceding segments keep committed text plus their surfaces a gold prefix (`typing::fold`). A sample is (depth bucket of `right_counts(n, Counting::Eng)[i]`, `marginal`, correct = the text through segment i is still a gold prefix).
- Fit: per bucket, a non-decreasing isotonic map from statistic to P(correct) by pool-adjacent-violators, with equal statistics pooled and a deterministic order. Print each map's steps and a ten-bin reliability table per bucket (count, mean statistic, observed rate, fitted rate). That table is the calibration curve. Print every number with fixed decimals.
- Dev selection: `LEVEL_GRID`, a fixed ascending `const` of at most 32 levels in (0, 1]. For level q, ρ_d(q) is the smallest train statistic at which bucket d's map reaches q, or 2.0 when it never does (never at that depth). Replay the full UD GSD dev split once per level under `--judgment marginal`, plus once under the margin default (the reference). Use shared inference (`cutoff::replay_configs`). Print one dev curve line per level, the reference line, the `rule:` line, and the `chosen:` line last (Interface contract T002 → T003). Rule text: `rule: among levels whose dev wrong-commit rate <= the margin judgment's dev wrong-commit rate, the lowest dev hold rate; ties: the higher level; when no level qualifies: the lowest dev wrong-commit rate, ties: the higher level`. Compare rates as printed in hundredths (`sweep::hundredths`, zero tolerance, E5).
- IME curves: `--curves` with the IME adapter requires `--calibration <params file>`, which reads that file's fit and `chosen:` line. It prints one point per configuration in `== curves ==`, after the run's quality sections and before `== mitsume ==`. That is `margin <t>:` over `GAP_GRID` (the IME default with only `threshold_nats` varied, `hold` 3), `marginal <q>:` over `LEVEL_GRID` (ρ_d(q) from the file, fused statistic) and `attn <t>:` over `MARGINAL_GRID` (`MarginalSource::Attn`, the same raw t at every depth, marginal rule). Then come the `marginal chosen (rho …):` line, three ablation lines with the chosen ρ_d (`marginal chosen + gap:` with `marginal_with_gap` at `threshold_nats 1.0`, `marginal chosen homophones off:`, and `marginal chosen stable_k 2:`), `marginal source:`, `marginal unmatched:`, and last the `better:` line. All point lines use `cutoff::curve_line`'s number formats. W(H): H is the hold rate of the `margin 1.0` point. The curves' inference is shared through a per-line `JudgeCache` (the `--sweep` pattern); the attn source needs its own judge or cache. `--curves --calibration <file>` appears in canonical args as ` --curves --calibration <file>`, with the file as given. Usage errors: `--calibration` without `--curves`, `--curves` with the IME adapter without `--calibration`. Keep the M006 `--curves` unchanged.
- `--compare` of reports made without `--curves`/`--calibrate` must not change. T001's Verify reruns the reduced `--compare` at this task's landing, because the files overlap.
- Runs (once each, recorded in the Log with wall time; estimates from the owner's records: 1000-line train replay ≈5–12 min, dev curve ≤ 32 levels ≈2–4 min, test curves ≈5–8 min). (1) `ev=$(nix build .#eval --no-link --print-out-paths)`; `unshare -rn "$ev/bin/fluentim-eval" --calibrate > eval/calibration/m010-marginal-params.txt`. (2) `unshare -rn "$ev/bin/fluentim-eval" --latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt > eval/calibration/m010-marginal-curves.txt`. Do not rerun either to check it; the reproduction is this task's isolated Verify (C5, "T002 は手元の検査を省く"). If (1) or (2) fails, fix the code and run that command again once, and note it in the Log. Build `.#eval` from the final tree with the new files staged (`git add -N`).
- `docs/evaluation.md`: document `--judgment`, `--rho`, `--calibrate`, `--curves --calibration`, the two new files, the label/fit/selection definitions and the W(H) rule. Also apply DOCS-AUDIT fix-doc rulings ("古い 4 件とメモのパスを直す (推奨)"): #2, so the `feature path:` row (line 92) describes the joined ggml CPU features of new reports and labels `Kernel::label()` as the meaning in zenz read-only records only; #3, so the `runtime:` row (line 94) drops "今はいつも `own`", says new reports write `runtime: mitsume` and that `own` marks zenz read-only records; #4, so line 153 is in the past tense and notes that `crates/runtime` was deleted in M008.
- Tests (mock or synthetic, no model): `crates/eval/tests/calibrate.rs` covers PAV monotonicity and determinism, ρ_d(q) inversion including 2.0, the selection rule with ties and the no-level fallback, the deterministic 1000-of-N sample, the output format (first `command:` line, last `chosen:` line) and the usage errors. `crates/eval/tests/ime_curves.rs` covers the `--calibration` requirements, the canonical args, the W(H) computation with ties → margin and a curve with no point ≤ H → that curve cannot win, and parsing of the `chosen:` line. Update `crates/eval/tests/cutoff_curves.rs` only where the IME-curves usage changes.

## Interface contract

- `fluentim_rule::Judgment`: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Judgment { Margin, Marginal }`, re-exported at the crate root.
- `fluentim_rule::RuleConfig` gains `pub judgment: Judgment`, `pub rho: [f64; 4]` and `pub marginal_with_gap: bool`. `rho` holds raw-statistic thresholds for right-context depth buckets 0, 1, 2, ≥3, indexed by `min(d, 3)`; a value above 1.0 means "never at that depth". `RuleConfig::default()` has `judgment: Judgment::Margin`, `rho: [1.0; 4]`, `marginal_with_gap: false`; every other field and default is unchanged.
- `fluentim_rule::SegmentView` gains `pub marginal: f64`: the per-segment statistic in [0, 1]. It comes from fused marginals, or from attn under the fallback or `MarginalSource::Attn`. Unmatched → 0.0. Decided span → 1.0. Trailing spelling → 0.0. Non-trailing spelling → 1.0.
- Marginal rule (one code path for the IME and the replay, through `InputMachine::apply_judgment`): with `judgment == Judgment::Marginal`, segment i of a reflected judgment meets the threshold condition when its reading is `instant`, or when `marginal >= rho[min(d_i, 3)]` (and, with `marginal_with_gap`, also `margin >= threshold_nats`). The last segment of the response is excluded. d_i is the right count `right_counts(n, Counting::Eng)` with `stable_k = 1`, or `stable_counts(survival, stable_k)` with `stable_k > 1`. Every other hold condition applies as under Margin. The leading run of met segments flushes with no `hold` requirement, and the last segment never flushes implicitly. With `judgment == Judgment::Margin`, behaviour is byte-identical to HEAD f83a394.
- `fluentim_mitsume::ime::MarginalSource`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub enum MarginalSource { #[default] Fused, Attn }`. `ImeJudge::set_marginal_source(&mut self, MarginalSource)` selects it. `Fused` falls back to attn per conversion when the engine returns no fused marginals.
- `fluentim_mitsume::ime::MarginalCounts`: `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct MarginalCounts { pub conversions: u64, pub attn_fallback: u64, pub segments: u64, pub unmatched: u64 }`. `ImeJudge::take_marginal_counts(&mut self) -> MarginalCounts` returns the counts since the last take and resets them. `conversions` counts stretch conversions; `attn_fallback` counts those of them without fused marginals; `segments` counts stretch segments given a matched-or-unmatched statistic; `unmatched` counts those of them with no matching DAG edge.
- `fluentim_eval::cli::Options` gains `pub judgment: fluentim_rule::Judgment` and `pub rho: [f64; 4]`. Defaults are `fluentim_fcitx5::Settings::default().input.rule.judgment` and `.rho`, and `Options::input_config()` carries both. Flags: `--judgment margin|marginal` and `--rho <r0>,<r1>,<r2>,<r3>` (four finite values ≥ 0). `--rho` without the marginal judgment is a usage error (exit 2), and so is `--judgment marginal` with the M006 adapter; the M006 adapter always uses Margin. `canonical_args()` appends ` --judgment marginal --rho {r0:?},{r1:?},{r2:?},{r3:?}` only when the judgment is Marginal, after the `--strong-nats`/`--quality-threads` part and before `--hold`/`--typing-split`. `pub const RECORDED_JUDGMENT: Judgment = Judgment::Margin`: an `args:` line without `--judgment` reruns under `--compare` with the margin judgment, whatever the current default.
- With `--judgment marginal` (IME adapter), the `== mitsume ==` section adds two lines after `result hash:`: `marginal source: fused <conversions - attn_fallback>/<conversions>, attn fallback <attn_fallback>/<conversions>` and `marginal unmatched: <unmatched>/<segments>`, from the quality passes' `MarginalCounts`. With Margin the report is byte-identical to HEAD f83a394.
- `eval/calibration/m010-marginal-params.txt` is the stdout of the calibration command. Its first line is `command: fluentim-eval <args>`, where `<args>` contains `--calibrate`. `"$ev/bin/fluentim-eval" <args>` reprints the file byte for byte. Its last line, and only line starting `chosen: level `, has the form `chosen: level <q:?> rho <r0:?>,<r1:?>,<r2:?>,<r3:?> dev wrong-commit rate <w>%, dev hold rate <h>% (<reason>)`. The four `rho` values are Rust `{:?}` f64 texts that parse back to the exact `f64`, and are directly usable as `--rho <r0>,<r1>,<r2>,<r3>`.
- `eval/calibration/m010-marginal-curves.txt` is a full quality-only report (`--latency-passes 0`, test split, margin default) whose `args:` line ends ` --curves --calibration eval/calibration/m010-marginal-params.txt`. Its `== curves ==` section contains exactly one line each starting `marginal chosen (rho `, of the form `marginal chosen (rho <r0>,<r1>,<r2>,<r3>): wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>, implicit flushes <n>`, where the rho values equal the `chosen:` line's. It also contains one line each starting `marginal source: `, `marginal unmatched: ` and `better: `. The last has the form `better: <marginal|margin> (W(<H>%): marginal <a|none>%, margin <b|none>%, attn <c|none>%; ties go to margin)`.
## Intent coverage

- SC1
- SC3

## Acceptance criteria

1. The calibration command (one `fluentim-eval` invocation with `--calibrate`) prints the parameter file to stdout and exits 0. The file has the sections described in Approach: the seed and 1000 ordered train sent_ids drawn from the typable train lines (E8); the per-bucket isotonic maps for 0, 1, 2 and ≥3 (E7) and their reliability tables; one dev curve line per `LEVEL_GRID` level; the margin reference line; the `rule:` line; and the `chosen:` line last. No line depends on the commit, machine, time or data path (E6).
2. The margin reference line's wrong-commit rate, hold rate and keystrokes-until-flush mean equal the committed `threshold-nats 1.0 strong-nats 3.0:` line of `eval/baseline/m008-mitsume-dev-sweep.txt` (2.94 %, 47.68 %, 16.000). This is a free consistency check that the margin judgment is unchanged on dev.
3. ρ_d is chosen on dev only. No test-split line is read or printed by the calibration command (N1). The `chosen:` line follows the stated rule; when no level qualifies, the line says so and names the lowest-wrong-commit level (E9, C2).
4. `eval/calibration/m010-marginal-params.txt` and `eval/calibration/m010-marginal-curves.txt` are new files and match the Interface contract T002 → T003. No pre-existing file under `eval/baseline/` changes.
5. SC3: the committed parameter file is the verbatim output of its own `command:` line. This task's isolated Verify reruns that command once with `.#eval` built from the landed tree and `cmp`s the result with the committed file, byte for byte (E6, N3, C5). `docs/evaluation.md` documents that command.
6. SC1: `eval/calibration/m010-marginal-curves.txt`, produced by the evaluation command on UD GSD test with the default converter, has these lines in its `== curves ==` section: the `margin`, `marginal` and `attn` curve points; the `marginal chosen` line with its three ablation lines (`+ gap`, `homophones off`, `stable_k 2`; C7, C11); `marginal source:` (E2); `marginal unmatched:` (E3); and a `better:` line that applies W(H) at the `margin 1.0` point's hold rate, ties to margin (E1). Its `== typing ==` section is byte-identical to that of `eval/baseline/m008-mitsume.txt`.
7. `docs/evaluation.md` no longer says the feature path comes from `Kernel::label()` for new reports (#2), no longer says "今はいつも `own`" (#3), and states in the past tense that `crates/runtime` was deleted in M008 (#4).
8. `crates/eval/tests/calibrate.rs` and `crates/eval/tests/ime_curves.rs` pass without a model.

## Verify

```bash
set -o pipefail; export CARGO_NET_OFFLINE=true && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && export FLUENTIM_TEST_MITSUME="$mn" && nix develop -c cargo test --locked -p fluentim-eval --test calibrate --test ime_curves --test cutoff_curves --test subset && p=eval/calibration/m010-marginal-params.txt && a=$(sed -n '1s/^command: fluentim-eval //p' "$p") && test -n "$a" && printf '%s\n' "$a" | grep -qF -- '--calibrate' && tail -n 1 "$p" | grep -Eq '^chosen: level [0-9.e-]+ rho [0-9.e-]+,[0-9.e-]+,[0-9.e-]+,[0-9.e-]+ dev wrong-commit rate ' && c=eval/calibration/m010-marginal-curves.txt && grep -Eq '^args: .* --curves --calibration eval/calibration/m010-marginal-params.txt$' "$c" && grep -Eq '^marginal chosen \(rho ' "$c" && grep -Eq '^marginal source: fused [0-9]+/[0-9]+, attn fallback [0-9]+/[0-9]+$' "$c" && grep -Eq '^marginal unmatched: [0-9]+/[0-9]+$' "$c" && grep -Eq '^better: (marginal|margin) \(W\(' "$c" && cmp <(sed -n '/^== typing ==$/,/^== /p' "$c") <(sed -n '/^== typing ==$/,/^== /p' eval/baseline/m008-mitsume.txt) && test -z "$(git diff --name-only --diff-filter=MDRT f83a394 -- eval/baseline)" && ! grep -qF '今はいつも `own`' docs/evaluation.md && ! grep -qF '読み込んだランタイムが選んだ経路（`Kernel::label()`）: `avx2`' docs/evaluation.md && ! grep -qF '返すように作ってあります（`crates/runtime/src/lib.rs`）' docs/evaluation.md && grep -qF -- '--calibrate' docs/evaluation.md && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/p.txt" && cmp "$t/p.txt" "$p" && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-17 — created by planner
- 2026-12-18 — build_T002: implementation in declared files only. `crates/eval/src/calibrate.rs` (new): train sample (`seeded_sample(seed ^ TRAIN_SALT 0x43414c545241494e, typable, 1000)`), labels on the `replay_keys` path (`label_lines`/`judgment_samples`: reflected, not length-bound judgments, after `attach_punct` per `cfg.punct`, segments but the last whose preceding text is a folded gold prefix), integer-exact PAV `fit` with equal statistics pooled, `rho_at`/`rhos` (2.0 = never), `LEVEL_GRID` (20 levels), `select` + `RULE`, `render`, `read_params`/`parse_chosen` (the chosen rho must equal the fit's ρ_d at its level), `run`. `cli.rs`: `--calibrate` flag (`CALIBRATE_REFUSES`, non-full `--subset`, non-zero `--latency-passes`, M006 adapter → usage errors; forces margin, latency 0), `--calibration <file>` (needs `--curves`; IME `--curves` needs it; M006 refuses it), canonical ` --curves --calibration <file>`, `calibrate_command()`, USAGE. `cutoff.rs`: `ime_fused_configs`/`ime_attn_configs`/`ime_curves_of`/`ime_section`, `w_at`, `marginal_better` (ties and no point ≤ H → margin), `better_line`, `rates`; the M006 curves are unchanged. `lib.rs`: `pub mod calibrate`, `ime_curves_section` (fused set, then attn set on its own `replay_configs` cache; source/unmatched counted on the fused replay) inserted after extra sections, before `== mitsume ==`; hash and calls taken before it. `main.rs`: `--calibrate` dispatch. Tests (new, no model, no child process): `crates/eval/tests/calibrate.rs` 13 pass, `crates/eval/tests/ime_curves.rs` 7 pass; `cutoff_curves` (6, with `FLUENTIM_TEST_MITSUME` set — 3 of its tests need that env var), `subset`, `marginal_cli`, `slices`, `hold_sweep`, `mitsume_judge`, `golden`, `composer_check`, `default_check` pass unchanged; `cutoff_curves.rs` not edited (USAGE keeps `[--curves]`). `docs/evaluation.md`: options block and rows for `--judgment`, `--rho`, `--calibrate`, `--calibration`, `--curves`/`--adapter ime` rows, new section "M010 の周辺確率の判断" (label/fit/selection/W(H) definitions, both files, commands); DOCS-AUDIT #2 (`feature path:` row), #3 (`runtime:` row), #4 (past tense, `crates/runtime` deleted in M008). `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh`: すべて ok.
- 2026-12-18 — build_T002: heavy runs, each once, `.#eval` = /nix/store/fa7z7fj9s7q4xn6zbcqknfchrm190kp9-fluentim-eval-0.1.0 (built from the final code tree with new files `git add -N`, 61 s). (1) `unshare -rn "$ev/bin/fluentim-eval" --calibrate > eval/calibration/m010-marginal-params.txt`: exit 0, wall 691 s (train 1000 lines + dev 284 lines × 21 configurations; 68629 inference calls, 219509 reused). Typable train 3972; 50734 judgments, 0 length-bound; train source fused 51258/51333, attn fallback 75/51333; unmatched 0/310912. Margin reference line = 2.94 %, 47.68 %, 16.000 (AC2, equals m008-mitsume-dev-sweep.txt). `chosen: level 0.95 rho 0.9821035861968994,0.9744698405265808,0.9727813601493835,0.9538576602935791 dev wrong-commit rate 2.76%, dev hold rate 83.99% (the lowest dev hold rate among levels with a dev wrong-commit rate <= the margin judgment's 2.94%)`. (2) `unshare -rn "$ev/bin/fluentim-eval" --latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt > eval/baseline/m010-marginal-curves.txt`: exit 0, wall 1153 s (67372 inference calls, 150295 reused). `marginal chosen (rho …): wrong-commit rate 2.60%, hold rate 85.24%, keystrokes until flush mean 6.136, implicit flushes 732`; `marginal source: fused 91870/92674, attn fallback 804/92674`; `marginal unmatched: 0/643423`; `better: margin (W(52.73%): marginal 4.51%, margin 2.73%, attn 5.08%; ties go to margin)`. `== typing ==` byte-identical to m008-mitsume.txt; no pre-existing eval/baseline file changed. Neither run repeated; the SC3 rerun (`cmp`) is left to the isolated Verify. Note: this report's `== distributions ==` (96306 vs 96307 segments), `convert calls` (33849 vs 33903) and `result hash` (8cfb5bd630fe3225 vs f019231b68f8de4d) differ from m008-mitsume.txt (recorded at 39ccee6, before M008 T013 079d8ce changed `english_tail`); typing and conversion sections are identical. Full Verify not run (verify-once ruling).
- New files (need `git add -N`, already done): `crates/eval/src/calibrate.rs`, `crates/eval/tests/calibrate.rs`, `crates/eval/tests/ime_curves.rs`, `eval/calibration/m010-marginal-params.txt`, `eval/baseline/m010-marginal-curves.txt`.
- 2026-12-18 — orchestrator: Plan defect repaired (Verify only): the Verify now exports `FLUENTIM_TEST_MITSUME` from `nix build .#mitsume-v1-nano` before `cargo test`, because three model tests in `--test cutoff_curves` panic without it (coder report; same pattern as T001's Verify). No other field changed.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: calibrate: 68629 inference calls, 219509 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t002-verify): fail, exit 1; output tail:
  ```
       Running tests/rule_core.rs (target/debug/deps/rule_core-1d1e7c7c6fad1a70)
       Running tests/stable.rs (target/debug/deps/stable-48793794a8f404eb)
       Running tests/values.rs (target/debug/deps/values-6cadb0cd6c5168a4)
     Doc-tests fluentim_input
     Doc-tests fluentim_mitsume
     Doc-tests fluentim_rule
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
     Compiling fluentim-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify/crates/fcitx5)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.70s
       Running tests/config_txt.rs (target/debug/deps/config_txt-44a05b1a649886ce)
       Running tests/worker.rs (target/debug/deps/worker-0593f37e8fbc77b1)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
     Compiling fluentim-eval v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify/crates/eval)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.81s
       Running tests/ablation.rs (target/debug/deps/ablation-6a044e5eeaa98e6f)
       Running tests/cutoff_marginal.rs (target/debug/deps/cutoff_marginal-543de0d69534d903)
       Running tests/hold_sweep.rs (target/debug/deps/hold_sweep-81d8c66526c2bc33)
       Running tests/marginal_cli.rs (target/debug/deps/marginal_cli-22b48e765b4c77c2)
       Running tests/mitsume_judge.rs (target/debug/deps/mitsume_judge-0a06c88650d68c78)
       Running tests/replay.rs (target/debug/deps/replay-7bda7dc6f47d2ba1)
  ```
- 2026-12-18 — orchestrator: Plan defect repaired (owner ruling, verbatim: "報告を eval/calibration/ へ移す (推奨) — 曲線の報告を中身を変えず eval/calibration/m010-marginal-curves.txt に移します（測り直しなし）。T002・T003 の取り決めと文書・計画のパスをそれに合わせ、T003 で遅延を測る場合の報告もそこに置きます。計画の直しとして記録します。その後 T002 の検査をもう 1 回回します（較正の再実行がもう 1 回入り、約 12 分）。"): the first finish (evidence `.git/gsd-path/dispatch/gsd-path-M010/T002/manual-2026-12-17T154533+0000/verify.json`) passed T002's own Verify, including the SC3 calibration rerun `cmp`, but the T001 regression Verify failed on `test -z "$(git diff --name-only f83a394 -- eval/baseline)"` because the new curves report was added under eval/baseline/. All `eval/baseline/m010-*` paths in T002, T003, PLAN.md and docs/evaluation.md became `eval/calibration/m010-*`; the curves report moved byte-for-byte (no re-measurement).
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: calibrate: 68629 inference calls, 219509 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
- 2026-12-18 — orchestrator: the second finish refused landing (`landing allow-list differs from the base task: missing eval/baseline/m010-marginal-curves.txt; extra eval/calibration/m010-marginal-curves.txt`) because the repaired contract was not yet at the task base. Bookkeeping: the unchanged attempt diff (product paths under crates/, docs/, eval/) is saved at .git/gsd-path-orchestrator/m010-t002-attempt1.patch; the repaired contracts are checkpointed and T002 is redispatched from the new clean base to reapply that diff with no new heavy run (plan-defect redispatch, not an implementation failure).
- 2026-12-18 — coder (build_T002 redispatch): reapplied the unchanged attempt diff .git/gsd-path-orchestrator/m010-t002-attempt1.patch (sha256 d182a126167ba28be3c065fb87f2a7af697181213212b5a31f5bce16ef7b52e3 verified) on the new clean base with `git apply` (clean, no conflicts); `git add -N` on the 5 new files. Changed: crates/eval/src/{calibrate.rs (new),cli.rs,cutoff.rs,lib.rs,main.rs}, crates/eval/tests/{calibrate.rs,ime_curves.rs} (new), docs/evaluation.md, eval/calibration/m010-marginal-{curves,params}.txt (new); all within `files`; `git status --short eval/baseline` empty. No heavy command run (verify-once ruling); orchestrator isolated Verify is authoritative. Not committed.
- 2026-12-17 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: calibrate: 68629 inference calls, 219509 reused
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
- 2026-12-17 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
