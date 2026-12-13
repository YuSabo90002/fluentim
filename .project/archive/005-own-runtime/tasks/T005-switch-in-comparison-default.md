---
id: T005
title: 切り替える — 基準と測り直した遅延に対する比較（--against）、旧採点器とのスコアの差の分布（--score-delta）、悪くないと出てから既定を自前のランタイムにする
wave: 3
deps: [T003, T004]
status: done
agent: build_T005
base: 2e9c71ac8c7887d12e4e268f71a334325e0f7c48
worktree: null
task_branch: null
files:
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/tests/scorer_seam.rs
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/runtime_env.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/against.rs
  - crates/eval/src/delta.rs
  - crates/eval/tests/against.rs
  - crates/eval/tests/golden.rs
  - crates/eval/tests/report_determinism.rs
  - docs/evaluation.md
  - docs/walkthrough.md
  - README.md
  - eval/baseline/own-xsmall-score-delta.txt
  - eval/baseline/own-x86_64-small.txt
---

# T005 — 切り替える — 基準と測り直した遅延に対する比較（--against）、旧採点器とのスコアの差の分布（--score-delta）、悪くないと出てから既定を自前のランタイムにする

## Context

Wave 1 landed the own runtime behind the `ScorerKind` seam (default still sweet-zenz) and the golden hash; wave 2 (T004) sped the runtime up, made int8 activations with int32 accumulation the runtime's default (`fluentim_runtime::Activations::Int8`; the f32 path stays selectable with `--activations f32`), reduced the int8 score error and recorded the thresholds' re-calibration (N4, docs/evaluation.md 「int8 化と再較正」: 3.0 / 1.39 failed hold by 0.02 pt and the dev re-fit failed on test, so the first passing point of a fixed `threshold_nats` grid 2.95…2.55 at 1.39 was selected on the test split, owner ruling 「うーん。現状で実用できるので正直検証を打ち切りたい」; the values are the threshold suffix of `eval/baseline/own-x86_64-xsmall.txt`'s `args:`), and committed the quiet-host reports: `eval/baseline/own-x86_64-xsmall.txt` (own int8, full, 3 latency passes at 8 threads) and `eval/baseline/x86_64-xsmall-remeasured.txt` (sweet-zenz re-measured the same way with the owner's VM stopped); `eval/baseline/own-x86_64-xsmall-f32.txt` records the separately measured f32 step. M005 SC2: the evaluation command's comparison against the committed baseline on this machine must show wrong-commit rate not higher, hold rate and keystrokes until flush not higher, AJIMEE accuracy not lower, and judgment latency p95 not higher, together with the score-delta distribution against the old scorer. Quality compares against the committed `eval/baseline/x86_64-xsmall.txt`; p95 against the re-measured old scorer (E5). Only after that comparison passes does the own runtime become the default (E7, charter "replacements switched only when not worse and not slower"); sweet-zenz stays selectable until T006 deletes it. Read INTENT.md (SC2, E5–E7, N4–N6).

## Approach

- `--against` (`crates/eval/src/against.rs`) parses the printed lines of the three reports; it runs nothing and loads no model. Equal counts as not higher / not lower. It is a permanent part of the command (M006 reuses it).
- `--score-delta` (`crates/eval/src/delta.rs`): the sweet-zenz scores of each own score-log entry come through a `fluentim-rule` API added in `crates/rule/src/engine.rs` (for example a second, sweet-zenz-backed scorer inside `Engine` used only for this); `crates/eval` itself gains no `sweet-zenz` dependency. The own runtime's results, the replay and the golden hash are unchanged by the delta mode. Nonzero deltas are expected (E6); only the `--against` verdict decides the switch.
- Run `--against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt` first. If the verdict is `worse`, do not flip the default: stop with `NEEDS-ORCHESTRATOR: --against says worse (<failing lines>) — readings: (a) owner ruling to revise the plan, (b) owner ruling to change the intent through $gsd-path-define`. Never choose threshold values here and never change the judgment statistic (N4): the only thresholds this task may set are T004's recorded ones. The own runtime runs with its default int8 activations everywhere in this task.
- When not worse: set `ScorerKind::DEFAULT` to `Own` (one place; the IME and the eval default follow it), update tests that pin the default (`crates/rule/tests/scorer_seam.rs`, `crates/fcitx5/tests/runtime_env.rs`, `crates/eval/tests/golden.rs`, and in `crates/eval/tests/report_determinism.rs` only the assertion that pins the default `args:` ending), and add to `crates/fcitx5/tests/dbus_harness.py` a check that the start-up load line contains `(runtime: own, kernel: ` (keep every existing check). `FLUENTIM_RUNTIME=sweet-zenz` still selects the old scorer until T006 (N5: the daily IME works at this commit).
- Thresholds (N4, the Re-calibration record in the Interface contract): when `eval/baseline/own-x86_64-xsmall.txt`'s `args:` carries ` --threshold-nats <x> --strong-nats <y>`, switch the IME's default thresholds to exactly those recorded values (`<x>` and `<y>`) in the same commit as the default-scorer flip (never one without the other): `Settings::default()` and the module documentation in `crates/fcitx5/src/config.rs`, `e7_defaults_are_the_measured_values` and `DEFAULT_SUMMARY` in `crates/fcitx5/tests/config_txt.rs`, `DEFAULT_LINE` in `crates/fcitx5/tests/dbus_harness.py`, README.md's config.txt paragraph (`閾値 <x>・strong <y>`, saying they are the own runtime's recorded re-calibration) and `docs/walkthrough.md` (the config.txt table defaults and the summary line). The eval's default thresholds follow `Settings::default()` by the contract. Do not add a config.txt key (`KEYS` and `m008_log_keys_follow_zenz_model_in_order` unchanged) and do not change `fluentim_rule::RuleConfig::default()`. Until T006, `FLUENTIM_RUNTIME=sweet-zenz` runs the old scorer at the same (new) defaults; say so in docs/walkthrough.md. Without a suffix, change none of these values. The score-delta and small-model runs below use the defaults after the switch.
- Commit `eval/baseline/own-xsmall-score-delta.txt` (`--runtime own --score-delta --subset full --latency-passes 0`) and `eval/baseline/own-x86_64-small.txt` (`--runtime own --model small --subset full --latency-passes 0`, labelled uncalibrated by the existing header), both unedited stdout. No latency run is needed here (T004's quiet-host reports are the latency evidence).
- `docs/evaluation.md`: `--against` and its lines, `--score-delta` and its section, the verdict of the switch (the `--against` output and the delta summary), the new files, that the default runtime is now own and, after a re-fit, that the default thresholds are now T004's recorded values; `docs/walkthrough.md`: `FLUENTIM_RUNTIME` default is now `own`.
- Waiting on long runs: never leave a wait loop that can match itself. A previous `until ! pgrep -f '<pattern>'` loop matched its own command line and never ended. Wait on the process id you started (`wait <pid>`, or `while kill -0 <pid>; do sleep 30; done`), or use `pgrep -x` on an exact process name; stop every loop and background run you started before you return.

## Interface contract

- `fluentim_rule::ScorerKind { SweetZenz, Own }` (Clone, Copy, Debug, PartialEq, Eq) with `pub const DEFAULT: ScorerKind` (`SweetZenz` until T005 sets it to `Own`), `pub fn key(self) -> &'static str` (`sweet-zenz` or `own`) and `pub fn parse(s: &str) -> Option<ScorerKind>`.
- `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, scorer: ScorerKind, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; `Engine::load(dict, model, opts)` keeps its signature and equals `load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())`; `runtime` is ignored for `SweetZenz`. `Engine::scorer(&self) -> ScorerKind`; `Engine::kernel(&self) -> Option<fluentim_runtime::Kernel>` (`None` for `SweetZenz`).
- Score log: `Engine::set_score_log(&mut self, on: bool)` (off by default; turning it off clears it) and `Engine::take_score_log(&mut self) -> Vec<ScoreCall>` (drains, in call order); `pub struct ScoreCall { pub family: fluentim_runtime::Family, pub prompt: String, pub candidates: Vec<String>, pub scored: fluentim_runtime::Scored }` (Clone, Debug, PartialEq): one entry per scorer call actually made (memo hits are not logged); sweet-zenz calls log `Scored::Scores`. `ScorerKind` and `ScoreCall` are re-exported from the crate root.
- IME: crates/fcitx5 reads the environment variable `FLUENTIM_RUNTIME` (`own` or `sweet-zenz`) whenever it loads a model (start and `select_model`); unset or empty → `ScorerKind::DEFAULT`; another value → one stderr line `fluentim: unknown FLUENTIM_RUNTIME <value>; using <default key>` and the default. Load lines: `fluentim: zenz model loaded from <model dir> (runtime: <key>[, kernel: <label>]; system.dict: <dict>)` and `fluentim: zenz model <size> loaded from <model dir> (runtime: <key>[, kernel: <label>])`, where `, kernel: <label>` appears for `own` only. No config.txt key.
- Evaluation CLI: `fluentim-eval` gains `--runtime own|sweet-zenz` (default `fluentim_rule::ScorerKind::DEFAULT`) and `--kernel auto|scalar` (default `auto`; `--kernel scalar` with the sweet-zenz runtime is a usage error, exit 2). The own runtime gets `fluentim_runtime::Options { threads: <--threads>, kernel }`. The canonical `args:` value is the M004 form followed by ` --kernel <auto|scalar>`; `--runtime` is not part of `args:`.
- Activations option (T004): `fluentim-eval --activations int8|f32` (default `int8`; `--activations f32` with the sweet-zenz runtime is a usage error, exit 2); the own runtime gets `Options { threads: <--threads>, kernel: <--kernel>, activations: <--activations> }`. An own-runtime report's canonical `args:` ends with ` --activations <int8|f32>` right after ` --kernel <auto|scalar>`; sweet-zenz reports' `args:` is unchanged. `--compare` of an own-runtime report whose `args:` has no `--activations` reruns with `f32` (every own report made before T004). The option is not scorer selection and stays after T006.
- Threshold and split options (T004): `fluentim-eval --threshold-nats <x> --strong-nats <y>` (finite and ≥ 0, the same rule as config.txt's keys, else usage error exit 2; default: the IME's defaults, `sweet_fcitx5::Settings::default().input.rule`) set the judgment thresholds of the run's replay and latency passes; `--typing-split test|dev` (default `test`; `dev` only with `--subset full`, else usage error exit 2) replays the non-excluded UD GSD dev sentences instead of test (`corpus: ud-gsd dev, lines: <n>`; AJIMEE and Mozc unchanged). Canonical `args:` appends ` --threshold-nats <x> --strong-nats <y>` (Rust `{:?}` of the f64, e.g. `3.2`) exactly when (x, y) ≠ (3.0, 1.39), after ` --activations <a>` for own reports and after ` --kernel <k>` for sweet-zenz reports, and then ` --typing-split dev` when dev. `--compare` of a report whose `args:` lacks them reruns with 3.0 / 1.39 and the test split, whatever the current defaults (every report before T004, and the sweet-zenz baselines). These options are not scorer selection and stay after T006.
- Report header: a line `runtime: own|sweet-zenz` right after `emulation:`; `feature path:` is the loaded own runtime's `Kernel::label()` (`avx2`, `neon` or `scalar`) and stays the M004 `avx2+fma|generic` mirror for sweet-zenz.
- `--compare <file>` reruns with the file's `args:` and the runtime its `runtime:` header line names; a header without a `runtime:` line means `sweet-zenz` (every M004 baseline). Sweet-zenz reports stay byte-identical to the M004 baselines in the comparable part.
- Own-runtime reports only: `== typing ==` ends with the line `length-bound holds: <n>` (typing-replay judgments whose `Response.length_bound` is true), and a `== golden ==` section follows `== distributions ==` (before `== latency ==`, so it is compared) with exactly the lines `score calls: <n>`, `too-long calls: <n>`, `score-dump hash: <16 lowercase hex digits>`, `cold-prefill hash: <16 lowercase hex digits>`.
- Hash: 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3) over the score-log entries of the quality sections (typing replay, AJIMEE, Mozc) in call order; per entry one byte family (0 `Context`, 1 `Homophone`), u32 LE byte length then the UTF-8 bytes of the prompt, u32 LE candidate count, per candidate u32 LE byte length then its UTF-8 bytes, then for `Scores` each value's `f32::to_bits()` as u32 LE, for `TooLong` the u32 0xFFFFFFFF followed by `tokens` as u32 LE. `cold-prefill hash` encodes the same entries re-scored in the same order on a separately loaded own `Runtime` with `clear_cache()` before every call.
- Committed reduced reports (stdout of the command, unedited): f32 path — `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (T003; `args:` without `--activations`, i.e. f32, at 3.0 / 1.39; equal `score-dump hash: bfceb4f8fd0daa2f`); int8 path — `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` (T004; `--runtime own --subset reduced --latency-passes 0` at the recorded thresholds, `args:` ending ` --activations int8` plus the re-calibration's threshold suffix when there is one).
- Committed latency reports (stdout, unedited, quiet host with the owner's Windows VM stopped, same machine): `eval/baseline/x86_64-xsmall-remeasured.txt` (sweet-zenz, `--runtime sweet-zenz --subset full --threads 8 --latency-passes 3`, 2026-12-12; comparable part equal to `eval/baseline/x86_64-xsmall.txt`); `eval/baseline/own-x86_64-xsmall-f32.txt` (own f32, same command with `--runtime own`, 2026-12-13, the separately measured f32 step); `eval/baseline/own-x86_64-xsmall.txt` (own int8, `--runtime own --subset full --threads 8 --latency-passes 3` at the recorded thresholds, `args:` ending ` --activations int8` plus the re-calibration's threshold suffix when there is one). Each has `judgment p95: <x.xx> ms` in `== latency ==`; the int8 value is not higher than the re-measured sweet-zenz value, and the int8 report's four quality lines are not worse than `eval/baseline/x86_64-xsmall.txt`.
- Re-calibration record (T004): the thresholds the own int8 runtime is judged and switched in at are the ` --threshold-nats <x> --strong-nats <y>` suffix of `eval/baseline/own-x86_64-xsmall.txt`'s `args:`. T004 commits `eval/baseline/own-x86_64-xsmall-test-sweep.txt` (one line per test-split run `threshold_nats <x> strong_nats <y>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, ajimee exact match <a>/<n>, pass: yes|no`, last line `chosen: threshold_nats <x> strong_nats <y> (selected on the test split)`) and, as an informational record of the failed dev re-fit, `eval/baseline/x86_64-xsmall-dev.txt`, `eval/baseline/own-x86_64-xsmall-dev.txt` and `eval/baseline/own-x86_64-xsmall-dev-sweep.txt`; T005 switches the IME's default thresholds (`sweet_fcitx5::Settings::default()`) to exactly the recorded values together with the default-scorer flip; `fluentim_rule::RuleConfig::default()` and the config.txt key list stay unchanged.
- `--against <quality baseline> --latency-against <latency baseline> --report <report>`: all three together (with any other option except `--data`/`--assets` it is a usage error, exit 2); reads the three report files, runs nothing, and prints to stdout exactly: `== against ==`, `wrong-commit rate: <report>% vs <baseline>%: not higher: yes|no`, `hold rate: <report>% vs <baseline>%: not higher: yes|no`, `keystrokes until flush mean: <report> vs <baseline>: not higher: yes|no`, `ajimee exact match: <report>% vs <baseline>%: not lower: yes|no`, `judgment p95: <report> ms vs <latency baseline> ms: not higher: yes|no`, `verdict: not worse|worse` (one per line, values as printed in the files; quality from `--against`, p95 from `--latency-against`; equal counts as not higher / not lower). Exit 0 for `not worse`, 1 for `worse`; a missing line, or reports of different model or subset, is one stderr line and exit 1.
- `--score-delta` (own runtime only; usage error with sweet-zenz): canonical `args:` gains ` --score-delta`; the report gains a `== score delta ==` section right after `== golden ==` with exactly the lines `scored candidates: <n>`, `nonzero deltas: <n>`, `delta (own - sweet-zenz): min <x>, p10 <x>, p50 <x>, p90 <x>, max <x>`, `abs delta: p50 <x>, p95 <x>, max <x>` (3 decimals; one delta per candidate of each `Scored::Scores` entry; `TooLong` entries are skipped). Removed by T006.
- From T005 on `ScorerKind::DEFAULT == ScorerKind::Own`; `crates/fcitx5/tests/dbus_harness.py` checks that the start-up load line contains `(runtime: own, kernel: `. Committed: `eval/baseline/own-xsmall-score-delta.txt` (`--runtime own --score-delta --subset full --latency-passes 0`) and `eval/baseline/own-x86_64-small.txt` (`--runtime own --model small --subset full --latency-passes 0`).

## Intent coverage

- SC2

## Acceptance criteria

1. (SC2) `fluentim-eval --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt` prints every comparison line with `yes` and `verdict: not worse`, and the committed `eval/baseline/own-xsmall-score-delta.txt` shows the score-delta distribution (own − sweet-zenz) on the full xsmall run; docs/evaluation.md records both.
2. (E7) The default flips to the own runtime only after that verdict: `ScorerKind::DEFAULT == Own`, the evaluation command without `--runtime` prints `runtime: own`, and the D-Bus harness (no `FLUENTIM_RUNTIME`) passes with its new check that the IME loaded `runtime: own`.
3. `--runtime sweet-zenz` and `FLUENTIM_RUNTIME=sweet-zenz` still select the old scorer, and `--compare eval/baseline/x86_64-xsmall-reduced.txt` still prints `compare: identical`.
4. `--against` and `--score-delta` follow the contract (tests in `crates/eval/tests/against.rs` cover yes/no per line, equality, a missing line, a worse verdict's exit 1), and `eval/baseline/own-x86_64-small.txt` is committed.
5. (N4) The IME's and the evaluation command's default thresholds equal T004's record: the suffix of `eval/baseline/own-x86_64-xsmall.txt`'s `args:` (or 3.0 / 1.39 without one) is what `Settings::default()` gives, what the D-Bus harness's `DEFAULT_LINE`, `crates/fcitx5/tests/config_txt.rs`, README.md and docs/walkthrough.md show, and what a default eval run prints in `args:`; the config.txt key list and `RuleConfig::default()` are unchanged; the thresholds switch in the same commit as the scorer flip.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/against.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-rule -p sweet-fcitx5 -p fluentim-eval && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -qF '(runtime: own, kernel: ' crates/fcitx5/tests/dbus_harness.py && L='( --threshold-nats [0-9]+\.[0-9]+ --strong-nats [0-9]+\.[0-9]+)?' && sfx() { sed -nE "s/^args: .* --kernel auto --activations int8$L\$/X\1/p" "$1"; } && th0=$(sfx eval/baseline/own-x86_64-xsmall.txt) && test -n "$th0" && th=${th0#X} && if [ -n "$th" ]; then set -- $th; T=$2; S=$4; else T=3.0; S=1.39; fi && echo "thresholds: $T / $S" && grep -qF "threshold_nats = $T, strong_nats = $S, hold = 3, " crates/fcitx5/tests/dbus_harness.py && grep -qF "threshold_nats = $T, strong_nats = $S, hold = 3, " crates/fcitx5/tests/config_txt.rs && grep -qF "threshold_nats = $T, strong_nats = $S, hold = 3, " docs/walkthrough.md && grep -qF "閾値 $T・strong $S" README.md && grep -qF "threshold_nats: $T," crates/fcitx5/src/config.rs && grep -qF "strong_nats: $S," crates/fcitx5/src/config.rs && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt > "$t/v.txt" && cat "$t/v.txt" && grep -qx 'verdict: not worse' "$t/v.txt" && test "$(grep -c ': yes$' "$t/v.txt")" -eq 5 && unshare -rn "$ev/bin/fluentim-eval" --subset smoke --latency-passes 0 > "$t/d.txt" && grep -qx 'runtime: own' "$t/d.txt" && test "$(sfx "$t/d.txt")" = "$th0" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --score-delta --subset reduced --latency-passes 0 > "$t/delta.txt" && grep -qx '== score delta ==' "$t/delta.txt" && grep -Eq '^delta \(own - sweet-zenz\): min -?[0-9]+\.[0-9]{3}, p10 ' "$t/delta.txt" && grep -qx "$(grep -E '^score-dump hash: ' eval/baseline/own-x86_64-xsmall-reduced-int8.txt)" "$t/delta.txt" && grep -qx '== score delta ==' eval/baseline/own-xsmall-score-delta.txt && grep -qx 'model: zenz-v3.1-small (uncalibrated)' eval/baseline/own-x86_64-small.txt && grep -qx 'runtime: own' eval/baseline/own-x86_64-small.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && for w in '--against' '--score-delta' 'own-xsmall-score-delta.txt' 'verdict: not worse'; do grep -qF -- "$w" docs/evaluation.md || exit 1; done && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
- 2026-12-12 — plan build-repair (planner): renumbered from T004 (file `T004-switch-in-comparison-default.md`) to T005 in wave 3; deps now [T003, T004] (the latency reports come from T004); contract references to T004/T005 renumbered; the committed-reports line split into the reduced and latency lines.
- 2026-12-13 — plan build-repair 3 (planner): owner ruling 「計画を直し int8 化を入れる（推奨）」 — T004 now also makes int8 activations the default and records the re-calibration; this task compares the int8 report `eval/baseline/own-x86_64-xsmall.txt`, its score-delta run checks the int8 reduced hash (`eval/baseline/own-x86_64-xsmall-reduced-int8.txt`), the contract gains T004's `--activations` line and the updated reduced/latency report lines; worse-verdict readings updated.
- 2026-12-13 — plan build-repair 4 (planner): owner ruling 「計画を直し精度＋しきい値（推奨）」 — T004 now reduces the int8 error and, only if quality still fails at 3.0 / 1.39, re-fits the thresholds on the UD GSD dev split (recorded as the threshold suffix of `eval/baseline/own-x86_64-xsmall.txt`'s `args:`); this task switches the IME's default thresholds to that record in the same commit as the scorer flip (files gain `crates/fcitx5/src/config.rs`, `crates/fcitx5/tests/config_txt.rs`, README.md; new AC5; Verify reads the record and checks `Settings::default()`, the harness `DEFAULT_LINE`, config_txt.rs, README, walkthrough and a default eval run's `args:`); contract gains T004's threshold/split options and re-calibration record and the updated reduced/latency report lines; explicit rule against self-matching `pgrep -f` wait loops.
- 2026-12-13 — plan build-repair 5 (planner): T004's re-calibration is now a fixed test-split grid (dev re-fit failed on test; owner ruling 「うーん。現状で実用できるので正直検証を打ち切りたい」); Context and the Re-calibration record contract updated to T004's (test sweep file, dev files informational). Verify unchanged.
- 2026-12-13 — build_T005 (coder): `--against` (crates/eval/src/against.rs; printed-line parse only, equal = not worse, exit 0/1, model/subset mismatch or missing line = one stderr line exit 1; usage error unless all three, only `--data`/`--assets` beside) and `--score-delta` (crates/eval/src/delta.rs; sweet-zenz scores via new `fluentim_rule::sweet_zenz_scores(model, calls)` in crates/rule/src/engine.rs after the golden section; eval gains no sweet-zenz dependency) added; tests in crates/eval/tests/against.rs. `--against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt` ran first: 6.83% vs 6.88% yes, 72.62% vs 73.42% yes, 34.425 vs 34.800 yes, 73.37% vs 73.37% yes, 60.46 ms vs 66.80 ms yes, `verdict: not worse` (exit 0). Then `ScorerKind::DEFAULT = Own` and IME default thresholds 2.7 / 1.39 (T004 record) in config.rs, config_txt.rs, dbus_harness.py `DEFAULT_LINE`, README, walkthrough; harness gains the `(runtime: own, kernel: ` check; scorer_seam/runtime_env/golden tests updated. Committed `eval/baseline/own-xsmall-score-delta.txt` (598461 candidates, 598460 nonzero, delta min -5.257 p10 -0.085 p50 0.000 p90 0.083 max 4.216, abs p50 0.038 p95 0.156 max 5.257; comparable part otherwise equal to own-x86_64-xsmall.txt, hash 9f1421d1cce4bf95) and `eval/baseline/own-x86_64-small.txt` (uncalibrated, hash 8304a13e6953f746). docs/evaluation.md: options, `score delta` and `--against` sections, new files, 切り替えの判定.
- 2026-12-13 — build_T005 checks (coder run, not evidence): D-Bus harness ALL PASSED (load line `runtime: own, kernel: avx2`); `--subset smoke` default prints `runtime: own` and args suffix ` --threshold-nats 2.7 --strong-nats 1.39`; reduced `--score-delta` hash 4c396d84eb45a662 = int8 reduced baseline; `--compare eval/baseline/x86_64-xsmall-reduced.txt` → `compare: identical`; privacy check ok. dispatch_driver verify: fail (exit 101) — only `crates/eval/tests/report_determinism.rs:156` `assert!(compare::recorded_args(&a).unwrap().ends_with(" --kernel auto"))` fails: that test's `report()` uses `Options::default()`, whose args now end with ` --activations int8 --threshold-nats 2.7 --strong-nats 1.39` after the required default flip. The file is not in `files`; not edited.
- NEEDS-ORCHESTRATOR: Verify fails outside the declared files: `crates/eval/tests/report_determinism.rs:156` pins the old default args (` --kernel auto`) and fails once `ScorerKind::DEFAULT == Own` with the 2.7 / 1.39 defaults; may `crates/eval/tests/report_determinism.rs` be added to `files` so line 156 becomes `assert!(compare::recorded_args(&a).unwrap().ends_with(" --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39"));`? — readings: (a) add the file to `files` and apply that one-line change (all other Verify steps already pass in coder runs), (b) plan revision.
- 2026-12-13 — Orchestrator answer: reading (a) needs a task contract change (`files`), so build plan repair: add `crates/eval/tests/report_determinism.rs` to `files` (only line 156's pinned default args ending may change). Work preserved at `refs/gsd-preserve/T005-wip` (6db490497971c6ccfa8f16b0b31d7d099ade6e65, parent 5012782) and `~/.gsd-path/preserve/fluentim-M005-T005-wip.patch`.
- 2026-12-13 — build_T005 (coder, after plan repair): preserved work re-applied from `refs/gsd-preserve/T005-wip`; `crates/eval/tests/report_determinism.rs:156` now pins ` --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39`. dispatch_driver verify (coder run, not evidence): pass, exit 0 — `verdict: not worse`, thresholds 2.7 / 1.39, D-Bus harness ALL PASSED.
- 2026-12-13 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-12-13 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-12-13 — orchestrator regression Verify of T004 (supersedes T003) (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: cold-prefill call 257/763
  fluentim-eval: cold-prefill call 513/763
  fluentim-eval: cold-prefill call 763/763
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
- 2026-12-13 — orchestrator regression Verify of T003 retired: superseded by T004
