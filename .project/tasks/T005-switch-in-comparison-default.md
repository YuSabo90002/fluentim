---
id: T005
title: 切り替える — 基準と測り直した遅延に対する比較（--against）、旧採点器とのスコアの差の分布（--score-delta）、悪くないと出てから既定を自前のランタイムにする
wave: 3
deps: [T003, T004]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/tests/scorer_seam.rs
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
  - docs/evaluation.md
  - docs/walkthrough.md
  - eval/baseline/own-xsmall-score-delta.txt
  - eval/baseline/own-x86_64-small.txt
---

# T005 — 切り替える — 基準と測り直した遅延に対する比較（--against）、旧採点器とのスコアの差の分布（--score-delta）、悪くないと出てから既定を自前のランタイムにする

## Context

Wave 1 landed the own runtime behind the `ScorerKind` seam (default still sweet-zenz) and the golden hash; wave 2 (T004) sped the runtime up, made int8 activations with int32 accumulation the runtime's default (`fluentim_runtime::Activations::Int8`; the f32 path stays selectable with `--activations f32`), checked and recorded the thresholds' re-calibration at 3.0 / 1.39 (N4, docs/evaluation.md 「int8 化と再較正」), and committed the quiet-host reports: `eval/baseline/own-x86_64-xsmall.txt` (own int8, full, 3 latency passes at 8 threads) and `eval/baseline/x86_64-xsmall-remeasured.txt` (sweet-zenz re-measured the same way with the owner's VM stopped); `eval/baseline/own-x86_64-xsmall-f32.txt` records the separately measured f32 step. M005 SC2: the evaluation command's comparison against the committed baseline on this machine must show wrong-commit rate not higher, hold rate and keystrokes until flush not higher, AJIMEE accuracy not lower, and judgment latency p95 not higher, together with the score-delta distribution against the old scorer. Quality compares against the committed `eval/baseline/x86_64-xsmall.txt`; p95 against the re-measured old scorer (E5). Only after that comparison passes does the own runtime become the default (E7, charter "replacements switched only when not worse and not slower"); sweet-zenz stays selectable until T006 deletes it. Read INTENT.md (SC2, E5–E7, N4–N6).

## Approach

- `--against` (`crates/eval/src/against.rs`) parses the printed lines of the three reports; it runs nothing and loads no model. Equal counts as not higher / not lower. It is a permanent part of the command (M006 reuses it).
- `--score-delta` (`crates/eval/src/delta.rs`): the sweet-zenz scores of each own score-log entry come through a `fluentim-rule` API added in `crates/rule/src/engine.rs` (for example a second, sweet-zenz-backed scorer inside `Engine` used only for this); `crates/eval` itself gains no `sweet-zenz` dependency. The own runtime's results, the replay and the golden hash are unchanged by the delta mode. Nonzero deltas are expected (E6); only the `--against` verdict decides the switch.
- Run `--against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt` first. If the verdict is `worse`, do not flip the default: stop with `NEEDS-ORCHESTRATOR: --against says worse (<failing lines>) — readings: (a) owner ruling to revise the plan (e.g. a recorded threshold re-fit, N4), (b) owner ruling to change the intent through $gsd-path-define`. Never change thresholds or the judgment statistic to pass (N4). The own runtime runs with its default int8 activations everywhere in this task.
- When not worse: set `ScorerKind::DEFAULT` to `Own` (one place; the IME and the eval default follow it), update tests that pin the default (`crates/rule/tests/scorer_seam.rs`, `crates/fcitx5/tests/runtime_env.rs`, `crates/eval/tests/golden.rs`), and add to `crates/fcitx5/tests/dbus_harness.py` a check that the start-up load line contains `(runtime: own, kernel: ` (keep every existing check). `FLUENTIM_RUNTIME=sweet-zenz` still selects the old scorer until T006 (N5: the daily IME works at this commit).
- Commit `eval/baseline/own-xsmall-score-delta.txt` (`--runtime own --score-delta --subset full --latency-passes 0`) and `eval/baseline/own-x86_64-small.txt` (`--runtime own --model small --subset full --latency-passes 0`, labelled uncalibrated by the existing header), both unedited stdout. No latency run is needed here (T004's quiet-host reports are the latency evidence).
- `docs/evaluation.md`: `--against` and its lines, `--score-delta` and its section, the verdict of the switch (the `--against` output and the delta summary), the new files, and that the default runtime is now own; `docs/walkthrough.md`: `FLUENTIM_RUNTIME` default is now `own`.

## Interface contract

- `fluentim_rule::ScorerKind { SweetZenz, Own }` (Clone, Copy, Debug, PartialEq, Eq) with `pub const DEFAULT: ScorerKind` (`SweetZenz` until T005 sets it to `Own`), `pub fn key(self) -> &'static str` (`sweet-zenz` or `own`) and `pub fn parse(s: &str) -> Option<ScorerKind>`.
- `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, scorer: ScorerKind, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; `Engine::load(dict, model, opts)` keeps its signature and equals `load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())`; `runtime` is ignored for `SweetZenz`. `Engine::scorer(&self) -> ScorerKind`; `Engine::kernel(&self) -> Option<fluentim_runtime::Kernel>` (`None` for `SweetZenz`).
- Score log: `Engine::set_score_log(&mut self, on: bool)` (off by default; turning it off clears it) and `Engine::take_score_log(&mut self) -> Vec<ScoreCall>` (drains, in call order); `pub struct ScoreCall { pub family: fluentim_runtime::Family, pub prompt: String, pub candidates: Vec<String>, pub scored: fluentim_runtime::Scored }` (Clone, Debug, PartialEq): one entry per scorer call actually made (memo hits are not logged); sweet-zenz calls log `Scored::Scores`. `ScorerKind` and `ScoreCall` are re-exported from the crate root.
- IME: crates/fcitx5 reads the environment variable `FLUENTIM_RUNTIME` (`own` or `sweet-zenz`) whenever it loads a model (start and `select_model`); unset or empty → `ScorerKind::DEFAULT`; another value → one stderr line `fluentim: unknown FLUENTIM_RUNTIME <value>; using <default key>` and the default. Load lines: `fluentim: zenz model loaded from <model dir> (runtime: <key>[, kernel: <label>]; system.dict: <dict>)` and `fluentim: zenz model <size> loaded from <model dir> (runtime: <key>[, kernel: <label>])`, where `, kernel: <label>` appears for `own` only. No config.txt key.
- Evaluation CLI: `fluentim-eval` gains `--runtime own|sweet-zenz` (default `fluentim_rule::ScorerKind::DEFAULT`) and `--kernel auto|scalar` (default `auto`; `--kernel scalar` with the sweet-zenz runtime is a usage error, exit 2). The own runtime gets `fluentim_runtime::Options { threads: <--threads>, kernel }`. The canonical `args:` value is the M004 form followed by ` --kernel <auto|scalar>`; `--runtime` is not part of `args:`.
- Activations option (T004): `fluentim-eval --activations int8|f32` (default `int8`; `--activations f32` with the sweet-zenz runtime is a usage error, exit 2); the own runtime gets `Options { threads: <--threads>, kernel: <--kernel>, activations: <--activations> }`. An own-runtime report's canonical `args:` ends with ` --activations <int8|f32>` right after ` --kernel <auto|scalar>`; sweet-zenz reports' `args:` is unchanged. `--compare` of an own-runtime report whose `args:` has no `--activations` reruns with `f32` (every own report made before T004). The option is not scorer selection and stays after T006.
- Report header: a line `runtime: own|sweet-zenz` right after `emulation:`; `feature path:` is the loaded own runtime's `Kernel::label()` (`avx2`, `neon` or `scalar`) and stays the M004 `avx2+fma|generic` mirror for sweet-zenz.
- `--compare <file>` reruns with the file's `args:` and the runtime its `runtime:` header line names; a header without a `runtime:` line means `sweet-zenz` (every M004 baseline). Sweet-zenz reports stay byte-identical to the M004 baselines in the comparable part.
- Own-runtime reports only: `== typing ==` ends with the line `length-bound holds: <n>` (typing-replay judgments whose `Response.length_bound` is true), and a `== golden ==` section follows `== distributions ==` (before `== latency ==`, so it is compared) with exactly the lines `score calls: <n>`, `too-long calls: <n>`, `score-dump hash: <16 lowercase hex digits>`, `cold-prefill hash: <16 lowercase hex digits>`.
- Hash: 64-bit FNV-1a (offset basis 0xcbf29ce484222325, prime 0x100000001b3) over the score-log entries of the quality sections (typing replay, AJIMEE, Mozc) in call order; per entry one byte family (0 `Context`, 1 `Homophone`), u32 LE byte length then the UTF-8 bytes of the prompt, u32 LE candidate count, per candidate u32 LE byte length then its UTF-8 bytes, then for `Scores` each value's `f32::to_bits()` as u32 LE, for `TooLong` the u32 0xFFFFFFFF followed by `tokens` as u32 LE. `cold-prefill hash` encodes the same entries re-scored in the same order on a separately loaded own `Runtime` with `clear_cache()` before every call.
- Committed reduced reports (stdout of the command, unedited): f32 path — `eval/baseline/own-x86_64-xsmall-reduced.txt` and `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` (T003; `args:` without `--activations`, i.e. f32; equal `score-dump hash: bfceb4f8fd0daa2f`); int8 path — `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` (T004; `--runtime own --subset reduced --latency-passes 0`, `args:` ending ` --activations int8`).
- Committed latency reports (stdout, unedited, quiet host with the owner's Windows VM stopped, same machine): `eval/baseline/x86_64-xsmall-remeasured.txt` (sweet-zenz, `--runtime sweet-zenz --subset full --threads 8 --latency-passes 3`, 2026-12-12; comparable part equal to `eval/baseline/x86_64-xsmall.txt`); `eval/baseline/own-x86_64-xsmall-f32.txt` (own f32, same command with `--runtime own`, 2026-12-13, the separately measured f32 step); `eval/baseline/own-x86_64-xsmall.txt` (own int8, `--runtime own --subset full --threads 8 --latency-passes 3`, `args:` ending ` --activations int8`). Each has `judgment p95: <x.xx> ms` in `== latency ==`; the int8 value is not higher than the re-measured sweet-zenz value, and the int8 report's four quality lines are not worse than `eval/baseline/x86_64-xsmall.txt`.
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

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/against.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-rule -p sweet-fcitx5 -p fluentim-eval && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -qF '(runtime: own, kernel: ' crates/fcitx5/tests/dbus_harness.py && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt > "$t/v.txt" && cat "$t/v.txt" && grep -qx 'verdict: not worse' "$t/v.txt" && test "$(grep -c ': yes$' "$t/v.txt")" -eq 5 && unshare -rn "$ev/bin/fluentim-eval" --subset smoke --latency-passes 0 > "$t/d.txt" && grep -qx 'runtime: own' "$t/d.txt" && unshare -rn "$ev/bin/fluentim-eval" --runtime own --score-delta --subset reduced --latency-passes 0 > "$t/delta.txt" && grep -qx '== score delta ==' "$t/delta.txt" && grep -Eq '^delta \(own - sweet-zenz\): min -?[0-9]+\.[0-9]{3}, p10 ' "$t/delta.txt" && grep -qx "$(grep -E '^score-dump hash: ' eval/baseline/own-x86_64-xsmall-reduced-int8.txt)" "$t/delta.txt" && grep -qx '== score delta ==' eval/baseline/own-xsmall-score-delta.txt && grep -qx 'model: zenz-v3.1-small (uncalibrated)' eval/baseline/own-x86_64-small.txt && grep -qx 'runtime: own' eval/baseline/own-x86_64-small.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && for w in '--against' '--score-delta' 'own-xsmall-score-delta.txt' 'verdict: not worse'; do grep -qF -- "$w" docs/evaluation.md || exit 1; done && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
- 2026-12-12 — plan build-repair (planner): renumbered from T004 (file `T004-switch-in-comparison-default.md`) to T005 in wave 3; deps now [T003, T004] (the latency reports come from T004); contract references to T004/T005 renumbered; the committed-reports line split into the reduced and latency lines.
- 2026-12-13 — plan build-repair 3 (planner): owner ruling 「計画を直し int8 化を入れる（推奨）」 — T004 now also makes int8 activations the default and records the re-calibration; this task compares the int8 report `eval/baseline/own-x86_64-xsmall.txt`, its score-delta run checks the int8 reduced hash (`eval/baseline/own-x86_64-xsmall-reduced-int8.txt`), the contract gains T004's `--activations` line and the updated reduced/latency report lines; worse-verdict readings updated.
