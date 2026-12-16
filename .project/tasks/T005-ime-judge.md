---
id: T005
title: IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる
wave: 2
deps: [T003]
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

# T005 — IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる

## Context

INTENT E5 (owner ruling C4 "固定区間と英語は必須、保留条件は測って決める (推奨)", corrected by C9 "fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。…"): edit-mode fixed spans and English spellings (`judge_spelled`) work on the Mitsume path before it becomes default — English is decided by fluentim's SCOWL classification (M007) and each spelling is passed through as its own segment with the typed case, the remaining reading converted by the pinned engine's public reading `convert`; Mitsume's own keys/English path (`open_keys`) is not used; the D-Bus harness's edit-mode and English + Space scenes pass with Mitsume. E7 as corrected: `english.dat` is installed but recorded in `docs/` as not used by the IME. SYNTHESIS decisions bound here: § Fixed spans (split the reading at every fixed end; a decided span `surface: Some` is emitted as given; each unfixed stretch is converted separately with left context = request context + the surfaces before it; `surface: None` spans are hard boundaries; map back to byte offsets of the whole reading) — spellings use the same mechanism; § Hold conditions under E4 (`Homophones`/`strong_nats` and `Disagreement` dropped: `homophone_gap = +inf`, `agree = true`; `Reselected` carried unchanged — it is input-level; `UnknownWord` carried if T001 found a signal, decided finally by T007's dev rule), § Mitsume input length bound (`Response.length_bound = true` when the reading exceeds what the pruner sequence admits, `256 − 3` tokens with the context tail shrinking first, instead of an error), § Segment confidence (margin = top-1/top-2 alternative gap, `MitsumeConfidence::Gap`), § Converter selection (the adapter calls only `convert` — never `open_keys`, `convert_live`, `record_input`, `commit`, `set_user_lexicon`, `add_extra_dict`). SYNTHESIS § English spellings (keys path, `english.dat` English edges) is superseded by C9. Read INTENT.md (E5, E6, E7, N2, N5, N7, C9), `docs/m008-mitsume.md` (T001's wave-1 results), `crates/mitsume/src/{lib,judge}.rs`, `crates/rule/src/logic.rs` (`check_spellings`, `usable_spellings`, `truncate_spellings`, `fixed_layout`) and the `# Words readable both ways` section of `crates/input/src/lib.rs`.

## Approach

- `crates/mitsume/src/ime.rs`: `ImeJudge` over one `Mitsume` (Interface contract). Per request: check spellings as the old path does (`logic::check_spellings`), drop spellings that cross a fixed span (`logic::usable_spellings`) or lie beyond the cut (`logic::truncate_spellings`); then split the reading at every fixed end and at both ends of every remaining spelling. A decided fixed span is emitted as given (margin `f64::INFINITY`, candidates `[surface]`). A spelling span is its own segment whose surface is the spelling as typed (case kept); its candidates are the spelling first, then the alternatives Mitsume gives when that span's kana is converted as its own stretch with the same left context (so Ctrl+J on a word readable both ways still lists kana and the spelling); its margin is the gap of that candidate list (`f64::INFINITY` with fewer than two). Each other stretch is converted with `Mitsume::convert(request context + surfaces before it, stretch, 10)`. Segment views as `judge::segment_views_by` does (byte offsets, gap margin, `+inf` with fewer than two alternatives). `agree = true`, `homophone_gap = f64::INFINITY`, `unconstrained_differs = None`, `unknown = segment.unknown == Some(true) && CARRY_UNKNOWN_WORD`. `draft(reading)` = the segments of a plain conversion. `cut` as the IME sends it (`Some(reading.len())`) and `None`; any other cut is an error naming it (the IME never sends one). `judge` = `judge_spelled` with no spellings.
- `english.dat` unused (E7, C9): the adapter never reads or consults `english.dat` (the engine's `open` may load it; reading conversion never uses it). Prove it in `crates/mitsume/tests/ime.rs`: `ImeJudge` opened on the installed bundle (`FLUENTIM_TEST_MITSUME_IME`, with `english.dat`) and on `.#mitsume-v1-nano` (`FLUENTIM_TEST_MITSUME`, without) give identical `Response` values (scores by bits) for a fixed list of requests including spellings, fixed spans and Latin-bearing readings. Record in `docs/m008-mitsume.md` the exact line `english.dat in the IME: unused` with that test as evidence and C9 quoted.
- Length bound: compute from the bundle's pruner limits whether a stretch is admissible; when not, return the hiragana segmentation (one segment per stretch) with `length_bound = true` rather than an error; pin the bound by a test at the boundary length.
- Learning veto (N2, judgment; the reviewer checks it). Must not: "learn from the user's typing (Mitsume input history, user lexicon, any learning feature)". Detail: "Charter veto on learning and user dictionaries: the reviewer checks the IME configures Mitsume with history and user features unfed and that nothing typed is persisted for conversion". `crates/mitsume/src` calls none of `open_keys`, `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict`, any `commit`; a test converts the same input on a fresh `ImeJudge` and after many other conversions and gets identical `Response` values (scores by bits).
- N7 (judgment; the reviewer checks it). Must not: "keep the old converter or dictionary alive by copying sweet-engine converter/dictionary code into a fluentim crate". Detail: "The reviewer checks the Mitsume path does not reintroduce sweet-engine lattice/dictionary code under another name (provenance)". `ImeJudge` uses only Mitsume's lattice and lexicon and fluentim's own rule helpers (`fluentim_rule::logic` functions may be reused where they are converter-independent); no code from `crates/engine` is copied.
- Hash for the evaluation: `ImeJudge` keeps a call counter and a running FNV-1a hash with exactly `judge::hash_call(h, context, stretch_reading, &converted)` per conversion it makes, in call order (T006 prints them).
- `CARRY_UNKNOWN_WORD`: `true` when `docs/m008-mitsume.md` records `unknown-word signal: yes`, else `false` (T007 may set it to `false` by the E4 dev rule).
- IME: replace T003's loader so `converter = mitsume` builds `ImeJudge::open(bundle, ime_threads())` (log line unchanged).
- `crates/mitsume/tests/ime.rs` (reads `FLUENTIM_TEST_MITSUME_IME`, the installed bundle, and `FLUENTIM_TEST_MITSUME`): fixed spans (decided surface kept, boundary-only span respected, offsets on multibyte kana correct, left context of a later stretch includes the earlier surfaces); spellings (`kyouhatest`'s reading with spelling `test` → a segment `test` after the converted `きょうは` stretch; `KeyBoard` typed with its spelling → surface `KeyBoard`; the spelling listed first among that segment's candidates with kana alternatives after it); a request without spellings or fixed spans equals one `convert`; spelling crossing a fixed boundary unused; length bound at the boundary; repeat identity (N2); `english.dat` unused (above); `agree`/`homophone_gap` values; cut errors. Keep `crates/mitsume/tests/judge.rs` (M006 judge) passing.
- D-Bus harness (`crates/fcitx5/tests/dbus_harness.py`): add a block under `converter = mitsume` that repeats the edit-mode scene (19)–(22) and the English scenes (28)–(32) with the same assertions and then sets `converter = sweet` back; the existing scenes on the default converter stay unchanged. If a Mitsume scene cannot meet an existing assertion, do not loosen it silently: N5 (judgment; the reviewer checks it). Must not: "silently change what the owner sees or commits while typing". Detail: "The reviewer checks every D-Bus harness or test case changed by the converter switch is recorded in `docs/` with the reason, and every dropped hold condition or extra appears in the SC2 list". Record each Mitsume-specific difference (scene, old expectation, Mitsume behaviour, reason — e.g. fixed-span or spelling stretch edges differing from the old in-lattice constraint) in an N5 section of `docs/m008-mitsume.md`; if an E5-required behaviour (edit mode or English + Space) cannot work, stop with NEEDS-ORCHESTRATOR.
- No default changes; `converter` stays `sweet` by default.

## Interface contract

- `fluentim_mitsume::ime::ImeJudge` (`Send`): `pub fn open(bundle: &std::path::Path, threads: usize) -> anyhow::Result<ImeJudge>`; `impl fluentim_rule::Judge` (`judge`, `draft`, `judge_spelled`); `pub fn take_calls(&mut self) -> u64` (conversions since the last take); `pub fn hasher(&self) -> u64` (running FNV-1a over every conversion, each added with `fluentim_mitsume::judge::hash_call(h, context, reading_converted, &converted)` in call order); `pub fn has_english(&self) -> bool`; `pub fn backend(&self) -> String`. Re-exported as `fluentim_mitsume::ImeJudge`.
- `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime` — whether `SegmentView.unknown` reflects Mitsume's unknown-word signal (`false` ⇒ always `false`).
- `ImeJudge` responses: `agree == true`, `homophone_gap == f64::INFINITY`, `unconstrained_differs == None` for every segment; `length_bound == true` instead of an error for an inadmissible reading; identical with or without `english.dat` in the bundle.
- Crate `fluentim-mitsume` (lib `fluentim_mitsume`, `crates/mitsume`), depending on `mitsume-core` and `mitsume-ggml` (git `https://github.com/sizumita/mitsume-engine`, rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`), `fluentim-rule`, `anyhow`:
  - `pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";`, `pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];`
  - `pub fn ime_threads() -> usize` — `std::thread::available_parallelism()` clamped to `1..=8` (1 when unknown): the IME's Mitsume thread count.
  - `pub fn cpu_features() -> Vec<&'static str>` (as before).
  - `pub struct Mitsume` (`Send`): `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (as before; `GgmlRuntime::open` loads the english.dat inside dir when present), `pub fn backend(&self) -> String`, `pub fn has_english(&self) -> bool`, `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (unchanged; the only conversion entry point).
  - `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }`; `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)>, pub unknown: Option<bool> }`; `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (Clone, Debug, PartialEq).
  - `pub mod judge`: `MitsumeJudge` (`new(Mitsume)`, `take_calls`, `hasher`, `engine_mut`; `impl fluentim_rule::Judge`), `hash_call`, `segment_views`, `segment_views_by`, `trait Converter`, `ConvertJudge`, `MitsumeConfidence` — M006 behaviour and hash definition unchanged; `unknown` is not hashed.
- Installed bundle: `$out/share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` — the four pinned files unmodified and `english.dat` byte-identical to `$(nix build .#mitsume-english-dat --print-out-paths)/english.dat`. Tests read it through `FLUENTIM_TEST_MITSUME_IME`; `FLUENTIM_TEST_MITSUME` stays the bundle without `english.dat` (`.#mitsume-v1-nano`).
- Fixed in `crates/fcitx5/src/lib.rs` for T005 to replace: the private function that builds the Mitsume judge from the bundle dir and `ime_threads()`.

## Intent coverage

- None

## Acceptance criteria

1. (E5 as corrected by C9) `ImeJudge` honours fixed spans, passes each usable spelling through as its own segment with the typed case (spelling first among its candidates), converts every other stretch with the public `convert` and the extended left context, returns `length_bound` instead of an error, and sets `unknown` only per `CARRY_UNKNOWN_WORD`; `crates/mitsume/tests/ime.rs` passes.
2. (E5) With `converter = mitsume` the IME judges through `ImeJudge`; the D-Bus harness passes including the Mitsume repeats of the edit-mode (19)–(22) and English (28)–(32) scenes; every changed expectation is recorded in the N5 section of `docs/m008-mitsume.md`.
3. (E7 as corrected by C9) Responses are identical with and without `english.dat` in the bundle (`crates/mitsume/tests/ime.rs`); `docs/m008-mitsume.md` records `english.dat in the IME: unused`.
4. (N2, E6) `crates/mitsume/src` contains no call to `open_keys`, `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict` or a commit API; repeated conversion of the same input is identical; no `sweet_engine` reference in `crates/mitsume`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/mitsume/src/ime.rs && test -f crates/mitsume/tests/ime.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-mitsume && nix develop -c cargo test --locked -p sweet-fcitx5 && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ! grep -rnE 'open_keys|record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict|\.commit\(' crates/mitsume/src && ! git grep -n 'sweet_engine' -- crates/mitsume && grep -q 'N5' docs/m008-mitsume.md && grep -qx 'english.dat in the IME: unused' docs/m008-mitsume.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): keys path (`convert_keys`, `english.dat` English edges, `Request.keys`/`chunks`) replaced by spellings as own segments + public `convert` per stretch; `english.dat`-unused test and docs line added (AC3); deps `[T004, T003]` → `[T003]`; consumed contracts trimmed to the T001 crate (no `convert_keys`), the installed bundle and the T003 loader.
