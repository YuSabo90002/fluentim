---
id: T001
title: Mitsume を fluentim-mitsume クレートに移し、打鍵からの変換（open_keys と三段の LM）・IME のスレッド数での繰り返し・1 と 8 スレッドの結果・未知語の信号を確かめる
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - Cargo.toml
  - Cargo.lock
  - crates/mitsume/Cargo.toml
  - crates/mitsume/src/lib.rs
  - crates/mitsume/src/judge.rs
  - crates/mitsume/src/keys.rs
  - crates/mitsume/tests/engine.rs
  - crates/mitsume/tests/judge.rs
  - crates/mitsume/tests/keys.rs
  - crates/mitsume/tests/repeat.rs
  - crates/rule/src/keys.rs
  - crates/rule/src/lib.rs
  - crates/input/src/kana.rs
  - crates/input/tests/kana.rs
  - crates/eval/Cargo.toml
  - crates/eval/src/mitsume.rs
  - crates/eval/src/mitsume_judge.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/cutoff.rs
  - crates/eval/src/bin/fluentim-mitsume-probe.rs
  - crates/eval/tests/mitsume_engine.rs
  - crates/eval/tests/mitsume_judge.rs
  - crates/eval/tests/cutoff_curves.rs
  - crates/eval/tests/cutoff_marginal.rs
  - docs/m008-mitsume.md
  - docs/evaluation.md
---

# T001 — Mitsume を fluentim-mitsume クレートに移し、打鍵からの変換（open_keys と三段の LM）・IME のスレッド数での繰り返し・1 と 8 スレッドの結果・未知語の信号を確かめる

## Context

SYNTHESIS § Integration shape: a new workspace crate `fluentim-mitsume` (`crates/mitsume`) depends on `mitsume-core` and `mitsume-ggml` at the pinned rev and holds the adapter for both the IME and the evaluation; the eval's `mitsume.rs` / `mitsume_judge.rs` move into it and the eval keeps its call counter and `result hash` so the M006 hash definition is unchanged. This task also burns four of the five wave-1 blockers (SYNTHESIS § For the planner): (b) the English path — `Engine::open_keys(context, keys, chunks, k)` followed by the same three-tier LM fusion `GgmlRuntime::convert` runs, from the pinned crates' public items; with no Latin keys it must give the same candidates and score bits as `convert` on the `reduced` subset, and `kyouhatest` must yield `今日はtest` with an `english.dat`; (c) repeat identity at the IME thread count and the 1-vs-IME-thread `result hash` on `reduced`; (d) whether a Mitsume segment's lexicon coverage (unknown word) is readable from the pinned API. Determinism scope (INTENT E6, C6): identical repeated results at the IME thread setting, no two engines converting at once; equality across thread counts is not required, but SYNTHESIS § Evaluation thread count makes later reports run their quality pass at the IME thread count when 1 and 8 differ. Read INTENT.md (E5, E6, N2, N9), SYNTHESIS.md (§ English spellings, § Converter selection, § Evaluation thread count, § Still unknown) and evidence-codebase.md (§ The Mitsume `Judge` adapter, § Two Mitsume runtimes …).

## Approach

- Move, don't rewrite: `crates/eval/src/mitsume.rs` (the runtime wrapper `Mitsume`, `Converted`, `MitsumeSegment`, `DagEdge`, `cpu_features`, `THREADS_ENV`, `BUNDLE_FILES`) and `crates/eval/src/mitsume_judge.rs` (`MitsumeJudge`, `hash_call`, `segment_views`, `segment_views_by`, `Converter`, `ConvertJudge`, `MitsumeConfidence`) go to `crates/mitsume/src/lib.rs` and `crates/mitsume/src/judge.rs` with behaviour and the hash definition unchanged. `crates/eval/src/mitsume.rs` keeps only the build-time baked functions (`default_bundle_dir`, `engine_commit`, `model_revision`) plus `pub use fluentim_mitsume::{…}`; `crates/eval/src/mitsume_judge.rs` becomes `pub use fluentim_mitsume::judge::*;`, so eval code and its other tests keep their paths. Move `crates/eval/tests/mitsume_engine.rs` → `crates/mitsume/tests/engine.rs` and `crates/eval/tests/mitsume_judge.rs` → `crates/mitsume/tests/judge.rs` (same assertions; they read `FLUENTIM_TEST_MITSUME`). Add the crate to the workspace members and keep the `[profile.dev.package.mitsume-*]` opt-level; `crates/eval/Cargo.toml` depends on `fluentim-mitsume` (drop the direct mitsume deps only if nothing in eval names them; the `Cargo.toml` comment "never in the IME" is rewritten in T003, leave it accurate for now).
- `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` must stay `compare: identical`. If the move changes a Mitsume `result hash`, stop with NEEDS-ORCHESTRATOR quoting the diff; never edit a committed baseline.
- Keys and chunks: add `fluentim_rule::KeyChunk` (`crates/rule/src/keys.rs`, re-exported from `crates/rule/src/lib.rs`; nothing else in the rule crate changes) and `fluentim_input::kana::key_chunks(keys)` built on the own composer (`Composer::push` per key, then `flush`), shapes in the Interface contract; test it in `crates/input/tests/kana.rs` (kana concatenation equals `to_hiragana(keys)`, contiguous cover, leftover letters as their own chunks, `kyouhatest`).
- Keyed conversion `Mitsume::convert_keys`: `engine.open_keys(context, keys, chunks, k)` then the three-tier LM fusion exactly as `GgmlRuntime::convert` (mitsume-engine source, file mitsume-ggml/src/lib.rs, lines 1029-1078) does after `open`, same `ThreeTierConfig` from `RuntimeOptions`. Static read at plan time: `GgmlRuntime.engine` and `mitsume_core::lm_plan::{run_three_tier, ForwardDagCache, LmBackend}` and `GgmlCharLM::from_bundle` are public; `GgmlRuntime.lm`, `GgmlRuntime.lm_cache` and the `LmHolder` enum are private. If the fusion can be driven only by copying private glue (e.g. re-implementing `LmHolder` dispatch or the bundle's LM loading beyond calling public constructors) or by patching mitsume-engine, stop with NEEDS-ORCHESTRATOR describing exactly what is public and what would have to be copied — readings: (1, recommended in SYNTHESIS § Still unknown) spellings forced as their own segments on plain `convert`, `english.dat` built and installed but unused by the IME, E7 count selection waived by owner ruling; (2) `open_keys` on the pruner-only path, measured; (3) a charter-level ruling to pin a different mitsume-engine revision (N9 amended). Never patch or vendor-modify the pinned engine (N9).
- Keys equality probe: extend `bin/fluentim-mitsume-probe` (it already has the baked data and bundle in `.#eval`) with `--keys-equality --subset <s>`: for every reading the evaluation judges on that subset (UD GSD typed lines' readings, AJIMEE, Mozc), derive keys with `fluentim_eval::keys::romanize`, chunks with `key_chunks`, and compare `convert_keys` against `convert` (same context as the evaluation passes, `k = 10`, 1 thread): candidates, score bits, segments. Print exactly one line `keys-equality: readings <n>, differ <d>` (plus one stderr line per differing reading). Every difference must be explained by Mitsume's `FULL_WIDTH_KEYS` rule (mitsume-engine source, mitsume-core/src/engine.rs, `open_typed`, the `half` positions for `(` `)` `!` `?`); list each in `docs/m008-mitsume.md`. Any other difference: stop with NEEDS-ORCHESTRATOR.
- English check (`crates/mitsume/tests/keys.rs`): build an `english.dat` in a temp dir from `crates/input/src/english_words.txt` (every non-`#`, non-empty line as `word<TAB>50`) with `mitsume_core::english::EnglishLexicon::build` and the bundle's `lexicon.dict`, place it in a temp bundle dir beside links to the four bundle files, open `Mitsume` there, and assert `convert_keys("", "kyouhatest", key_chunks("kyouhatest"), 10)` has top candidate `今日はtest`. Also assert a no-Latin input gives bit-equal results through `convert_keys` and `convert`.
- Repeat identity (`crates/mitsume/tests/repeat.rs`): at `ime_threads()` threads, a fresh engine converts a fixed list of at least 20 readings (with and without left context, long ones, ー/っ/punctuation), then converts other readings, then the list again: identical `Converted` values (scores by bits). Engines in this test run sequentially, never two converting at once (M006 finding). If repeat identity fails at the IME thread count, stop with NEEDS-ORCHESTRATOR (E6 cannot be met; owner ruling needed, e.g. 1 thread in the IME).
- `--quality-threads <n>` (eval, Mitsume only; zenz → usage error exit 2): the quality pass's Mitsume thread count; absent ⇒ 1; written in `args:` only when not 1; `crates/eval/src/compare.rs` treats an `args:` without it as 1, so every committed report reproduces. Then run `--engine mitsume --subset reduced --latency-passes 0 --threshold-nats 2.7 --quality-threads 8` and compare its `result hash` with `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt`'s.
- Unknown-word signal: read the pinned `mitsume-core` (`engine.rs` `Conversion`, `Segment`, `edge_info`, lexicon types) for a per-segment indication that the segment's path has no lexicon edge (e.g. an unknown/fallback edge kind). Expose it as `MitsumeSegment.unknown: Option<bool>` — `Some` only when the pinned public API gives it, else always `None`; it is not part of `hash_call` (the M006 hash stays identical). Cite the source lines in the docs.
- `docs/m008-mitsume.md` (new, Japanese, the milestone's outcome document that later tasks extend): a section for the wave-1 checks containing these exact lines (one each) and the evidence behind them: `English path (open_keys + three-tier LM from public items): yes`, the probe's `keys-equality: …` line verbatim with the list of differing readings and their `FULL_WIDTH_KEYS` reason, `repeat at IME threads: identical`, `quality threads 1 vs 8 (reduced result hash): equal` or `…: differs` with both hashes, `unknown-word signal: yes` or `unknown-word signal: no` with sources. `docs/evaluation.md`: document `--quality-threads` and the probe's new mode.
- N2 (learning veto): the crate calls only `open`/`convert`/`open_keys` and the LM fusion — never `convert_live`, `record_input`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `commit`.
- No IME, Nix, threshold or default change in this task; `crates/eval/src/cutoff.rs` and the two cutoff tests change only their import paths if the move needs it.
- Task-local shape (no other task consumes it): `docs/m008-mitsume.md` exists with the five exact result lines named in Approach.

## Interface contract

- Crate `fluentim-mitsume` (lib `fluentim_mitsume`, `crates/mitsume`), depending on `mitsume-core` and `mitsume-ggml` (git `https://github.com/sizumita/mitsume-engine`, rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`), `fluentim-rule`, `anyhow`:
  - `pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";`, `pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];`
  - `pub fn ime_threads() -> usize` — `std::thread::available_parallelism()` clamped to `1..=8` (1 when unknown): the IME's Mitsume thread count.
  - `pub fn cpu_features() -> Vec<&'static str>` (as before).
  - `pub struct Mitsume` (`Send`): `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (as before; `GgmlRuntime::open` loads the english.dat inside dir when present), `pub fn backend(&self) -> String`, `pub fn has_english(&self) -> bool`, `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (unchanged), `pub fn convert_keys(&mut self, context: &str, keys: &str, chunks: &[fluentim_rule::KeyChunk], k: usize) -> anyhow::Result<Converted>` (keyed conversion with the three-tier LM fusion; `Converted` spans are char indices of the reading = concatenation of the chunks' kana).
  - `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }`; `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)>, pub unknown: Option<bool> }`; `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (Clone, Debug, PartialEq).
  - `pub mod judge`: `MitsumeJudge` (`new(Mitsume)`, `take_calls`, `hasher`, `engine_mut`; `impl fluentim_rule::Judge`), `hash_call`, `segment_views`, `segment_views_by`, `trait Converter`, `ConvertJudge`, `MitsumeConfidence` — M006 behaviour and hash definition unchanged; `unknown` is not hashed.
- `fluentim_rule::KeyChunk` (`crates/rule/src/keys.rs`): `#[derive(Clone, Debug, PartialEq, Eq)] pub struct KeyChunk { pub start: usize, pub end: usize, pub kana: String }` — `start..end` are char indices of the typed keys; a chunk list covers the keys contiguously from 0 to the key count, each `end > start` and `kana` non-empty; the concatenation of `kana` is the reading (hiragana, a letter the composer left over is its own chunk with itself as `kana`).
- `fluentim_input::kana::key_chunks(keys: &str) -> Vec<fluentim_rule::KeyChunk>` — the own composer's chunks for `keys` composed and flushed; concatenated `kana` equals `fluentim_input::kana::to_hiragana(keys)`.
- `fluentim-eval` argument `--quality-threads <n>` (`n >= 1`, Mitsume only; with `--engine zenz` a usage error, exit 2): Mitsume's thread count for the quality pass; absent ⇒ 1; in `args:` only when `n != 1`; `--compare` treats a recorded `args:` without it as 1.
- `fluentim_eval::mitsume` keeps `default_bundle_dir()`, `engine_commit()`, `model_revision()` and re-exports the crate's items; `fluentim_eval::mitsume_judge` re-exports `fluentim_mitsume::judge::*`.

## Intent coverage

- None

## Acceptance criteria

1. `fluentim-mitsume` holds the Mitsume runtime and the M006 judge; `crates/eval/tests/mitsume_engine.rs` and `mitsume_judge.rs` are moved to `crates/mitsume/tests/`; `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` print `compare: identical`.
2. (E5 English path, SYNTHESIS blocker b) `convert_keys` runs `open_keys` with the three-tier LM fusion from public items; `crates/mitsume/tests/keys.rs` passes (`kyouhatest` → `今日はtest` with an in-test `english.dat`; no-Latin input bit-equal to `convert`); the probe's `--keys-equality --subset reduced` line is recorded verbatim in `docs/m008-mitsume.md` and every difference it counts is a listed `FULL_WIDTH_KEYS` reading.
3. (E6, blocker c) `crates/mitsume/tests/repeat.rs` passes at `ime_threads()`; `docs/m008-mitsume.md` records `repeat at IME threads: identical` and the 1-vs-8 `reduced` result-hash line matching a fresh `--quality-threads 8` run; `--quality-threads` with `--engine zenz` exits 2.
4. (blocker d) `docs/m008-mitsume.md` records `unknown-word signal: yes|no` with source lines, and `MitsumeSegment.unknown` is `Some` only when the signal exists.
5. `fluentim_rule::KeyChunk` and `fluentim_input::kana::key_chunks` exist as contracted and `crates/input/tests/kana.rs` tests them; no IME behaviour, default or Nix file changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/mitsume/tests/keys.rs && test -f crates/mitsume/tests/repeat.rs && ! test -e crates/eval/tests/mitsume_engine.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-mitsume && nix develop -c cargo test --locked -p fluentim-input --test kana && nix develop -c cargo test --locked -p fluentim-eval --test cutoff_curves --test cutoff_marginal --test report_determinism && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-mitsume-probe" --keys-equality --subset reduced > "$t/k.txt" && k=$(grep -E '^keys-equality: readings [1-9][0-9]*, differ [0-9]+$' "$t/k.txt") && grep -qxF "$k" docs/m008-mitsume.md && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 0 --threshold-nats 2.7 --quality-threads 8 > "$t/q8.txt" && h1=$(sed -n 's/^result hash: //p' eval/baseline/mitsume-v1-nano-x86_64-reduced.txt) && h8=$(sed -n 's/^result hash: //p' "$t/q8.txt") && test -n "$h1" && test -n "$h8" && if [ "$h1" = "$h8" ]; then grep -qx 'quality threads 1 vs 8 (reduced result hash): equal' docs/m008-mitsume.md; else grep -qx 'quality threads 1 vs 8 (reduced result hash): differs' docs/m008-mitsume.md; fi && grep -qx 'English path (open_keys + three-tier LM from public items): yes' docs/m008-mitsume.md && grep -qx 'repeat at IME threads: identical' docs/m008-mitsume.md && grep -Eqx 'unknown-word signal: (yes|no)' docs/m008-mitsume.md && { "$ev/bin/fluentim-eval" --engine zenz --quality-threads 8 >/dev/null 2>&1; test $? -eq 2; } && grep -qF -- '--quality-threads' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — build_T001 (coder): NEEDS-ORCHESTRATOR: the English path (open_keys + three-tier LM fusion) cannot be driven from public items of the pinned mitsume-engine 2eb50237 without copying private glue — readings: (1, recommended in SYNTHESIS § Still unknown) English via fluentim's `spellings` forced as their own segments on plain `convert`, `english.dat` built and installed but recorded unused by the IME, E7 count selection waived by owner ruling; (2) `open_keys` on the pruner-only path for readings with Latin keys, measured (no LM fusion); (3) a charter-level ruling to pin a different mitsume-engine revision exposing keys + LM (N9 amended). Evidence (static read of /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/crates): public — `Engine::open_keys` (mitsume-core/src/engine.rs:1434), `run_three_tier<B: Backend, L: LmBackend>(engine, conv, context, limit, cfg, cache, lm)` and `trait LmBackend` (mitsume-core/src/lm_plan.rs:1077, 1041), `ForwardDagCache`, `GgmlRuntime.engine` (mitsume-ggml/src/lib.rs:834), `GgmlCharLM::from_bundle`/`clear_cache`/`prefill_prefix` (lib.rs:575, 666, 670). Private — `GgmlRuntime.lm: LmHolder` and `GgmlRuntime.lm_cache` (lib.rs:835-836), `enum LmHolder` and its only ggml `impl LmBackend` (lib.rs:756-822), every LM evaluation method of `GgmlCharLM` (`eval_dag_fwd` 676, `eval_dag_rev` 699, `eval_exact_fwd` 717, `eval_exact_rev` 734) and its fields `raw`/`max_context`/`rev_max_context`/`rev_bos` (560-563), and the `extern "C"` `mg_charlm_*` declarations (lib.rs:90-190). `GgmlRuntime::convert` (1029-1078) calls only `engine.open(context, reading, ..)` and no public method accepts a `Conversion` or keys. `mitsume-ffi` (rlib, depends on mitsume-core only) offers `mitsume_conversion_open_keys` + `mitsume_conversion_fuse_three_tier`, but the fusion needs a caller-supplied `MitsumeLmBackend` callback table (mitsume-ffi/src/lib.rs:1957-2010), which again needs the private ggml LM evaluation. So an `LmBackend` over the ggml LM requires re-implementing `LmHolder` and `GgmlCharLM`'s evaluation/loading (declaring `mg_charlm_*` ourselves and calling `mg_charlm_create` from a copied `from_bundle`) or patching the engine — both excluded by the Approach and N7/N9. No product path changed; the rest of T001 (crate move, repeat, 1-vs-8 hash, unknown-word signal, KeyChunk) was not started because the keys contract (`convert_keys`, AC2, Verify's keys-equality line) depends on this ruling.
- 2026-12-16 — orchestrator: attempt 1 blocked (NEEDS-ORCHESTRATOR above; no product file changed, Verify not run). The owner asked "え、なんでだ", was shown the pinned engine's two entry points (GgmlRuntime::convert takes a kana reading only; the keys/English path open_keys with LM fusion is exposed only through mitsume-ffi with host-supplied LM callbacks, the ggml LM pieces being private), and ruled (verbatim): "fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。" The ruling changes E7 (and the keys path of T001's contract), so the build returns to define corrections; T001 returns to pending.
