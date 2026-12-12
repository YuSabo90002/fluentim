---
id: T002
title: 判定の層に採点器の継ぎ目を入れる — sweet-zenz と自前のランタイムを選べる ScorerKind、採点の記録、長さの上限の保留（HoldReason::LengthBound）、IME の環境変数 FLUENTIM_RUNTIME、メモの LRU 上限
wave: 1
deps: [T001]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - Cargo.lock
  - crates/rule/Cargo.toml
  - crates/rule/src/engine.rs
  - crates/rule/src/rule.rs
  - crates/rule/src/lib.rs
  - crates/rule/tests/rule_core.rs
  - crates/rule/tests/english_model.rs
  - crates/rule/tests/scorer_seam.rs
  - crates/rule/tests/length_hold.rs
  - crates/input/src/lib.rs
  - crates/input/tests/support/mod.rs
  - crates/input/tests/length_bound.rs
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/worker.rs
  - crates/fcitx5/tests/runtime_env.rs
  - crates/eval/tests/support/mod.rs
  - docs/walkthrough.md
---

# T002 — 判定の層に採点器の継ぎ目を入れる — sweet-zenz と自前のランタイムを選べる ScorerKind、採点の記録、長さの上限の保留（HoldReason::LengthBound）、IME の環境変数 FLUENTIM_RUNTIME、メモの LRU 上限

## Context

`fluentim_rule::Engine` (`crates/rule/src/engine.rs`) holds a concrete `sweet_zenz::Zenz` and calls `Zenz::load`/`prompt`/`score`: per judgment two `score` calls on the full-reading prompt, two per truncated reading, then context-free homophone prompts (`Zenz::prompt(reading, "")`) and the optional detect scoring. SYNTHESIS § Settled Replacement seam: the own runtime (T001's `fluentim_runtime`) sits behind this seam beside the old scorer, selected by the evaluation flag (T003) and an environment variable read by the IME, with no config.txt key (INTENT user ruling "評価の旗＋環境変数（推奨）"; `crates/fcitx5/tests/config_txt.rs` pins the key list and must keep passing unchanged). The old scorer stays the default until T004 (N5). The length bound (E8) must become a hold through `Judge`/`Response`/`InputMachine`, not only inside the runtime (evidence-codebase: the silent clamp). The `Engine` memo, `segment_cands` and `homophone` maps are unbounded today and become LRU-capped (SYNTHESIS § KV reuse). Read INTENT.md (SC3, SC5, E7, E8, N4, N5, N7).

## Approach

- `crates/rule/Cargo.toml` gains the `fluentim-runtime` path dependency beside `sweet-zenz`. Engine keeps one backend (sweet-zenz or own); the own backend uses `fluentim_runtime::prompt` and passes `Family::Context` for the full, truncated and detect prompts and `Family::Homophone` for the homophone prompts. Thresholds, the judgment statistic and the call order stay as they are (N4); the sweet-zenz path must judge exactly as before (the M004 baselines compare identical in T003).
- Length bound: when a scoring returns `Scored::TooLong`, the judgment still returns segments (follow the draft conversion's segmentation; margin/gap values are not used) with `length_bound: true`, and `hold_reasons` returns only `LengthBound` for each segment, so nothing flushes implicitly; forced commits (Enter, period forcing) are unchanged. The sweet-zenz backend never reports a length bound (it keeps its clamp until T005 deletes it).
- LRU caps: the memo, `segment_cands` and `homophone` maps get `pub const` caps with least-recently-used eviction; results stay deterministic (an evicted entry is recomputed to the same value).
- IME (`crates/fcitx5/src/lib.rs`): read `FLUENTIM_RUNTIME` in `load_model` (start and `select_model`, so `zenz_model = small` also uses the selected runtime); the IME uses `fluentim_runtime::Options::default()`. Keep the load-line prefixes that `crates/fcitx5/tests/dbus_harness.py` checks (`fluentim: zenz model loaded from <dir>` followed by end of line or a space). Never print typed text. No new `config.txt` key; `crates/fcitx5/tests/config_txt.rs` is not touched and passes.
- If the D-Bus harness with `FLUENTIM_RUNTIME=own` fails only because a hard-coded expected conversion differs under the own runtime's scores, stop with NEEDS-ORCHESTRATOR (the harness file is not in this task) rather than loosening anything.
- Every literal `Response { … }` in tests and mocks gets `length_bound: false` (`crates/rule/tests/rule_core.rs`, `crates/rule/tests/english_model.rs`, `crates/input/tests/support/mod.rs`, `crates/fcitx5/tests/worker.rs`, `crates/eval/tests/support/mod.rs`, and the ones in `crates/rule/src/engine.rs`).
- Tests: `crates/rule/tests/scorer_seam.rs` — `fluentim_runtime::prompt` equals `sweet_zenz::Zenz::prompt` byte for byte over a fixed set (empty, short and >40-character contexts with spaces and CR/LF, hiragana/katakana/kanji/ASCII readings, a space in the reading); with the real assets (`FLUENTIM_TEST_ASSETS`, the `share/fluentim` of `nix build .#fluentim`, panic when unset) an own-backed `Engine` judges a few readings, its score log names the right families, and own and sweet-zenz scores of the same calls agree within a small tolerance (|Δ| ≤ 0.05 nats per candidate; this catches a wrong end-of-sequence token or normalization early); `ScorerKind::parse`/`key` round-trip. `crates/rule/tests/length_hold.rs` — `hold_reasons` on a `length_bound` response; an own-backed `Engine` on a reading long enough to pass 1024 tokens returns `length_bound: true`. `crates/input/tests/length_bound.rs` — with a mock judge returning `length_bound: true`, typing never flushes implicitly and Enter commits the reading. `crates/fcitx5/tests/runtime_env.rs` — the value parsing (unset, empty, `own`, `sweet-zenz`, unknown) through a pub helper in the fcitx5 crate.
- `docs/walkthrough.md`: document `FLUENTIM_RUNTIME` beside `FLUENTIM_DICT`/`FLUENTIM_ZENZ` (try the own runtime in the daily IME; not a config.txt key; removed with the old scorer).
- `crates/input/src/lib.rs` may change only where the new field or hold reason requires it (and its comments naming sweet-zenz's prompt).

## Interface contract

- Crate `fluentim-runtime` (lib `fluentim_runtime`) at `crates/runtime`, a workspace member; dependencies only from crates already in `Cargo.lock` plus `libm` 0.2.16.
- `pub struct Options { pub threads: usize, pub kernel: KernelChoice }`; `Default`: `threads` = `std::thread::available_parallelism()` clamped to 1..=8, `kernel` = `KernelChoice::Auto`; `threads == 0` is treated as 1.
- `pub enum KernelChoice { Auto, Scalar }`; `pub enum Kernel { Scalar, Avx2, Neon }` with `pub fn label(self) -> &'static str` returning `scalar`, `avx2` or `neon`. `Auto` selects `Avx2` on x86_64 when AVX2 is detected at run time, `Neon` on aarch64, otherwise `Scalar`. Both derive Clone, Copy, Debug, PartialEq, Eq.
- `pub enum Family { Context, Homophone }` (Clone, Copy, Debug, PartialEq, Eq, Hash): each family has its own KV slot(s); `Context` for conversion-context prompts (with or without left context, including the unconstrained detect scoring), `Homophone` for the context-free homophone prompts.
- `pub enum Scored { Scores(Vec<f32>), TooLong { tokens: usize } }` (Clone, Debug, PartialEq). `Scores`: one value per candidate in input order, the natural-log probability of the candidate's tokens followed by the end-of-sequence token, given the prompt (the quantity `sweet_zenz::Zenz::score` returns). `TooLong`: prompt tokens + the longest candidate's tokens > `n_positions`; `tokens` is that sum. An empty candidate list gives `Scores(vec![])`.
- `pub struct Runtime` (`Send`): `pub fn load(model_dir: &std::path::Path, opts: Options) -> anyhow::Result<Runtime>` (reads `config.json`, `vocab.json`, `merges.txt`, `model.safetensors` unmodified from a Hugging Face style directory; zenz-v3.1-xsmall and zenz-v3.1-small); `pub fn kernel(&self) -> Kernel`; `pub fn n_positions(&self) -> usize`; `pub fn encode(&self, text: &str) -> Vec<u32>`; `pub fn score(&mut self, family: Family, prompt: &str, candidates: &[String]) -> Scored`; `pub fn clear_cache(&mut self)` (drops every KV slot; the next `score` is a cold prefill).
- `pub fn prompt(reading: &str, left_context: &str) -> String`: byte for byte the conversion-context prompt `sweet_zenz::Zenz::prompt` builds — `[U+EE02 + the last 40 characters of the left context with spaces → U+3000 and CR/LF dropped, omitted when empty] U+EE00 + the reading with hiragana → katakana, space → U+3000, CR/LF dropped + U+EE01`. Candidates are normalized the same way (space → U+3000, CR/LF dropped) before tokenizing.
- Determinism: for one model, `score` returns bit-identical values for the same (family, prompt, candidates) whatever `Options.threads`, `KernelChoice`, ISA (x86_64, aarch64) and cache state (warm prefix or cold prefill).
- `fluentim_rule::ScorerKind { SweetZenz, Own }` (Clone, Copy, Debug, PartialEq, Eq) with `pub const DEFAULT: ScorerKind` (`SweetZenz` until T004 sets it to `Own`), `pub fn key(self) -> &'static str` (`sweet-zenz` or `own`) and `pub fn parse(s: &str) -> Option<ScorerKind>`.
- `Engine::load_with(dict: &Path, model: &Path, opts: EngineOptions, scorer: ScorerKind, runtime: fluentim_runtime::Options) -> anyhow::Result<Engine>`; `Engine::load(dict, model, opts)` keeps its signature and equals `load_with(dict, model, opts, ScorerKind::DEFAULT, fluentim_runtime::Options::default())`; `runtime` is ignored for `SweetZenz`. `Engine::scorer(&self) -> ScorerKind`; `Engine::kernel(&self) -> Option<fluentim_runtime::Kernel>` (`None` for `SweetZenz`).
- Score log: `Engine::set_score_log(&mut self, on: bool)` (off by default; turning it off clears it) and `Engine::take_score_log(&mut self) -> Vec<ScoreCall>` (drains, in call order); `pub struct ScoreCall { pub family: fluentim_runtime::Family, pub prompt: String, pub candidates: Vec<String>, pub scored: fluentim_runtime::Scored }` (Clone, Debug, PartialEq): one entry per scorer call actually made (memo hits are not logged); sweet-zenz calls log `Scored::Scores`. `ScorerKind` and `ScoreCall` are re-exported from the crate root.
- Length bound: `Response` gains `pub length_bound: bool`, true when a scoring of that judgment returned `Scored::TooLong`; `HoldReason` gains the last variant `LengthBound`, and `hold_reasons` gives every segment of a `length_bound` response exactly `[HoldReason::LengthBound]`.
- IME: crates/fcitx5 reads the environment variable `FLUENTIM_RUNTIME` (`own` or `sweet-zenz`) whenever it loads a model (start and `select_model`); unset or empty → `ScorerKind::DEFAULT`; another value → one stderr line `fluentim: unknown FLUENTIM_RUNTIME <value>; using <default key>` and the default. Load lines: `fluentim: zenz model loaded from <model dir> (runtime: <key>[, kernel: <label>]; system.dict: <dict>)` and `fluentim: zenz model <size> loaded from <model dir> (runtime: <key>[, kernel: <label>])`, where `, kernel: <label>` appears for `own` only. No config.txt key.

## Intent coverage

- None

## Acceptance criteria

1. `Engine::load` still uses sweet-zenz (`ScorerKind::DEFAULT == SweetZenz`) and judges exactly as before; `Engine::load_with(…, ScorerKind::Own, …)` judges through the own runtime with per-family slots, and the score log records each scorer call.
2. (E8 plumbing) A judgment whose scoring returns `Scored::TooLong` yields `Response.length_bound == true` and `hold_reasons` gives every segment `[LengthBound]`; `InputMachine` then never flushes implicitly, and Enter still commits (tests `crates/rule/tests/length_hold.rs`, `crates/input/tests/length_bound.rs`).
3. `fluentim_runtime::prompt` equals `sweet_zenz::Zenz::prompt` byte for byte on the fixed set, and own and sweet-zenz scores of the same calls agree within 0.05 nats (`crates/rule/tests/scorer_seam.rs`).
4. The IME reads `FLUENTIM_RUNTIME` per the contract; the D-Bus harness passes with it unset (sweet-zenz) and with `FLUENTIM_RUNTIME=own`; `crates/fcitx5/tests/config_txt.rs` passes unchanged (no new config key).
5. The memo, `segment_cands` and `homophone` maps are LRU-capped by `pub const` caps; workspace tests of rule, input, fcitx5 and eval pass.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && test -f crates/rule/tests/scorer_seam.rs && test -f crates/rule/tests/length_hold.rs && test -f crates/input/tests/length_bound.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-rule -p fluentim-input -p sweet-fcitx5 -p fluentim-eval -p fluentim-runtime && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && FLUENTIM_RUNTIME=own nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && grep -q 'FLUENTIM_RUNTIME' docs/walkthrough.md && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-12 — created by planner
