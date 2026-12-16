---
id: T005
title: IME 向けの Mitsume の判定（固定区間・打鍵と english.dat の英語・綴りの大文字小文字・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる
wave: 2
deps: [T004, T003]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/mitsume/Cargo.toml
  - crates/mitsume/src/lib.rs
  - crates/mitsume/src/judge.rs
  - crates/mitsume/src/ime.rs
  - crates/mitsume/tests/ime.rs
  - crates/mitsume/tests/judge.rs
  - Cargo.lock
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/tests/dbus_harness.py
  - docs/m008-mitsume.md
---

# T005 — IME 向けの Mitsume の判定（固定区間・打鍵と english.dat の英語・綴りの大文字小文字・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる

## Context

INTENT E5 (owner ruling C4 "固定区間と英語は必須、保留条件は測って決める (推奨)"): edit-mode fixed spans and English spellings (`judge_spelled`) work on the Mitsume path before it becomes default; the D-Bus harness's edit-mode and English + Space scenes pass with Mitsume. SYNTHESIS decisions bound here: § English spellings (keys path with `english.dat`; the ticket's `spellings` restore the typed case on a Mitsume English segment over the same span and are added to that segment's candidates; a spelling crossing a fixed boundary is unused), § Fixed spans (split the reading at every fixed end; a decided span `surface: Some` is emitted as given; each unfixed stretch is converted separately with left context = request context + the surfaces before it; `surface: None` spans are hard boundaries; map back to byte offsets of the whole reading), § Hold conditions under E4 (`Homophones`/`strong_nats` and `Disagreement` dropped: `homophone_gap = +inf`, `agree = true`; `Reselected` carried unchanged — it is input-level; `UnknownWord` carried if T001 found a signal, decided finally by T007's dev rule), § Mitsume input length bound (`Response.length_bound = true` when the reading exceeds what the pruner sequence admits, `256 − 3` tokens with the context tail shrinking first, instead of an error), § Segment confidence (margin = top-1/top-2 alternative gap, `MitsumeConfidence::Gap`), § Converter selection (the adapter calls only `convert`/`open_keys` — never `convert_live`, `record_input`, `commit`, `set_user_lexicon`, `add_extra_dict`). Read INTENT.md (E5, E6, N2, N5, N7), `docs/m008-mitsume.md` (T001's wave-1 results) and `crates/mitsume/src/{lib,judge}.rs`.

## Approach

- `crates/mitsume/src/ime.rs`: `ImeJudge` over one `Mitsume` (Interface contract). Per request: split at fixed ends; for each unfixed stretch, convert with `convert_keys` when the request carries keys and the stretch's chunks map to it exactly (sub-ranges of `Request.chunks` whose kana concatenate to the stretch), else with `convert`; `k = 10`. Segment views as `judge::segment_views_by` does (byte offsets, gap margin, `+inf` with fewer than two alternatives). For each spelling in `judge_spelled` that lies inside one stretch and coincides with a Mitsume segment whose surface is the same word in another case (ASCII case-insensitive), the segment surface becomes the spelling as typed; a spelling over the same span is added to that segment's candidates (first if it is the surface). `agree = true`, `homophone_gap = f64::INFINITY`, `unconstrained_differs = None`, `unknown = segment.unknown == Some(true) && CARRY_UNKNOWN_WORD`. Decided spans: surface as given, margin `f64::INFINITY`, candidates `[surface]`. `draft(reading)` = the segments of a plain conversion. `cut` as the IME sends it (`Some(reading.len())`) and `None`; any other cut is an error naming it (the IME never sends one).
- Length bound: compute from the bundle's pruner limits whether a stretch is admissible; when not, return the hiragana segmentation (one segment per stretch) with `length_bound = true` rather than an error; pin the bound by a test at the boundary length.
- Learning veto (N2, judgment; the reviewer checks it). Must not: "learn from the user's typing (Mitsume input history, user lexicon, any learning feature)". Detail: "Charter veto on learning and user dictionaries: the reviewer checks the IME configures Mitsume with history and user features unfed and that nothing typed is persisted for conversion". `crates/mitsume/src` calls none of `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict`, any `commit`; a test converts the same input on a fresh `ImeJudge` and after many other conversions and gets identical `Response` values (scores by bits).
- N7 (judgment; the reviewer checks it). Must not: "keep the old converter or dictionary alive by copying sweet-engine converter/dictionary code into a fluentim crate". Detail: "The reviewer checks the Mitsume path does not reintroduce sweet-engine lattice/dictionary code under another name (provenance)". `ImeJudge` uses only Mitsume's lattice and lexicon and fluentim's own rule helpers (`fluentim_rule::logic` functions may be reused where they are converter-independent); no code from `crates/engine` is copied.
- Hash for the evaluation: `ImeJudge` keeps a call counter and a running FNV-1a hash with exactly `judge::hash_call(h, context, stretch_reading, &converted)` per conversion it makes, in call order (T006 prints them).
- `CARRY_UNKNOWN_WORD`: `true` when `docs/m008-mitsume.md` records `unknown-word signal: yes`, else `false` (T007 may set it to `false` by the E4 dev rule).
- IME: replace T003's loader so `converter = mitsume` builds `ImeJudge::open(bundle, ime_threads())` (log line unchanged).
- `crates/mitsume/tests/ime.rs` (reads `FLUENTIM_TEST_MITSUME_IME`, the installed bundle with `english.dat`): fixed spans (decided surface kept, boundary-only span respected, offsets on multibyte kana correct, left context of a later stretch includes the earlier surfaces); keys path (`kyouhatest` → a segment `test` after 今日は; `KeyBoard` typed with spellings → surface `KeyBoard`); a request without keys equals `convert`; spelling crossing a fixed boundary unused; length bound at the boundary; repeat identity (N2); `agree`/`homophone_gap` values; cut errors. Keep `crates/mitsume/tests/judge.rs` (M006 judge) passing; it may gain a test that `MitsumeJudge` ignores `keys`.
- D-Bus harness (`crates/fcitx5/tests/dbus_harness.py`): add a block under `converter = mitsume` that repeats the edit-mode scene (19)–(22) and the English scenes (28)–(32) with the same assertions and then sets `converter = sweet` back; the existing scenes on the default converter stay unchanged. If a Mitsume scene cannot meet an existing assertion, do not loosen it silently: N5 (judgment; the reviewer checks it). Must not: "silently change what the owner sees or commits while typing". Detail: "The reviewer checks every D-Bus harness or test case changed by the converter switch is recorded in `docs/` with the reason, and every dropped hold condition or extra appears in the SC2 list". Record each Mitsume-specific difference (scene, old expectation, Mitsume behaviour, reason — e.g. fixed-span stretch edges differing from the old in-lattice constraint) in an N5 section of `docs/m008-mitsume.md`; if an E5-required behaviour (edit mode or English + Space) cannot work, stop with NEEDS-ORCHESTRATOR.
- No default changes; `converter` stays `sweet` by default.

## Interface contract

- `fluentim_mitsume::ime::ImeJudge` (`Send`): `pub fn open(bundle: &std::path::Path, threads: usize) -> anyhow::Result<ImeJudge>`; `impl fluentim_rule::Judge` (`judge`, `draft`, `judge_spelled`); `pub fn take_calls(&mut self) -> u64` (conversions since the last take); `pub fn hasher(&self) -> u64` (running FNV-1a over every conversion, each added with `fluentim_mitsume::judge::hash_call(h, context, reading_converted, &converted)` in call order); `pub fn has_english(&self) -> bool`; `pub fn backend(&self) -> String`. Re-exported as `fluentim_mitsume::ImeJudge`.
- `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime` — whether `SegmentView.unknown` reflects Mitsume's unknown-word signal (`false` ⇒ always `false`).
- `ImeJudge` responses: `agree == true`, `homophone_gap == f64::INFINITY`, `unconstrained_differs == None` for every segment; `length_bound == true` instead of an error for an inadmissible reading.
- Crate `fluentim-mitsume` (lib `fluentim_mitsume`, `crates/mitsume`), depending on `mitsume-core` and `mitsume-ggml` (git `https://github.com/sizumita/mitsume-engine`, rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`), `fluentim-rule`, `anyhow`:
  - `pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";`, `pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];`
  - `pub fn ime_threads() -> usize` — `std::thread::available_parallelism()` clamped to `1..=8` (1 when unknown): the IME's Mitsume thread count.
  - `pub fn cpu_features() -> Vec<&'static str>` (as before).
  - `pub struct Mitsume` (`Send`): `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (as before; `GgmlRuntime::open` loads the english.dat inside dir when present), `pub fn backend(&self) -> String`, `pub fn has_english(&self) -> bool`, `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (unchanged), `pub fn convert_keys(&mut self, context: &str, keys: &str, chunks: &[fluentim_rule::KeyChunk], k: usize) -> anyhow::Result<Converted>` (keyed conversion with the three-tier LM fusion; `Converted` spans are char indices of the reading = concatenation of the chunks' kana).
  - `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }`; `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)>, pub unknown: Option<bool> }`; `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (Clone, Debug, PartialEq).
  - `pub mod judge`: `MitsumeJudge` (`new(Mitsume)`, `take_calls`, `hasher`, `engine_mut`; `impl fluentim_rule::Judge`), `hash_call`, `segment_views`, `segment_views_by`, `trait Converter`, `ConvertJudge`, `MitsumeConfidence` — M006 behaviour and hash definition unchanged; `unknown` is not hashed.
- `fluentim_rule::KeyChunk` (`crates/rule/src/keys.rs`): `#[derive(Clone, Debug, PartialEq, Eq)] pub struct KeyChunk { pub start: usize, pub end: usize, pub kana: String }` — `start..end` are char indices of the typed keys; a chunk list covers the keys contiguously from 0 to the key count, each `end > start` and `kana` non-empty; the concatenation of `kana` is the reading (hiragana, a letter the composer left over is its own chunk with itself as `kana`).
- Installed bundle: `$out/share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` — the four pinned files unmodified and `english.dat` byte-identical to `$(nix build .#mitsume-english-dat --print-out-paths)/english.dat`. Tests read it through `FLUENTIM_TEST_MITSUME_IME`; `FLUENTIM_TEST_MITSUME` stays the bundle without `english.dat` (`.#mitsume-v1-nano`).
- Fixed in `crates/fcitx5/src/lib.rs` for T005 to replace: the private function that builds the Mitsume judge from the bundle dir and `ime_threads()`.
- Seam types live in `crates/rule/src/judge.rs` and are re-exported from `fluentim_rule` with unchanged names: `SpanCandidate`, `FixedSpan`, `Request`, `SegmentView`, `Response`, `Judge`.
- `fluentim_rule::Request<'a>` = the existing fields (`left_context`, `reading`, `fixed`, `right_context`, `detect`, `cut`) plus `pub keys: &'a str` and `pub chunks: &'a [fluentim_rule::KeyChunk]`. Both empty: no typed keys (convert the reading). Non-empty: `chunks` cover the chars of `keys` contiguously from 0 (`fluentim_rule::KeyChunk` as T001 defines it: `start..end` char indices, `end > start`, non-empty `kana`) and the concatenation of the chunks' `kana` equals `reading`.
- `fluentim_input::JudgeTicket` gains `pub keys: String` and `pub chunks: Vec<fluentim_rule::KeyChunk>` with the same invariant; `JudgeTicket::request()` passes them.

## Intent coverage

- None

## Acceptance criteria

1. (E5) `ImeJudge` honours fixed spans, converts typed keys with `english.dat` English edges, restores typed case from spellings, returns `length_bound` instead of an error, and sets `unknown` only per `CARRY_UNKNOWN_WORD`; `crates/mitsume/tests/ime.rs` passes.
2. (E5) With `converter = mitsume` the IME judges through `ImeJudge`; the D-Bus harness passes including the Mitsume repeats of the edit-mode (19)–(22) and English (28)–(32) scenes; every changed expectation is recorded in the N5 section of `docs/m008-mitsume.md`.
3. (N2, E6) `crates/mitsume/src` contains no call to `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict` or a commit API; repeated conversion of the same input is identical; no `sweet_engine` reference in `crates/mitsume`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/mitsume/src/ime.rs && test -f crates/mitsume/tests/ime.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-mitsume && nix develop -c cargo test --locked -p sweet-fcitx5 && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ! grep -rnE 'record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict|\.commit\(' crates/mitsume/src && ! git grep -n 'sweet_engine' -- crates/mitsume && grep -q 'N5' docs/m008-mitsume.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
