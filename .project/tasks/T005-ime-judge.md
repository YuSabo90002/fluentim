---
id: T005
title: IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる
wave: 2
deps: [T003]
status: done
agent: build_T005
base: 5986006f0649be654d559c9b4f6e2abcfb109dab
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
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - docs/m008-mitsume.md
---

# T005 — IME 向けの Mitsume の判定（固定区間・SCOWL で英語と決めた綴りを区切りとして大文字小文字のまま通し残りを convert・長さの上限・未知語）を作り、converter = mitsume の IME で使い、編集と英語＋Space の場面を D-Bus ハーネスで確かめる

## Context

INTENT E5 (owner ruling C4 "固定区間と英語は必須、保留条件は測って決める (推奨)", corrected by C9 "fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。…"): edit-mode fixed spans and English spellings (`judge_spelled`) work on the Mitsume path before it becomes default — English is decided by fluentim's SCOWL classification (M007) and each spelling is passed through as its own segment with the typed case, the remaining reading converted by the pinned engine's public reading `convert`; Mitsume's own keys/English path (`open_keys`) is not used; the D-Bus harness's edit-mode and English + Space scenes pass with Mitsume. E7 as corrected: `english.dat` is installed but recorded in `docs/` as not used by the IME. SYNTHESIS decisions bound here: § Fixed spans (split the reading at every fixed end; a decided span `surface: Some` is emitted as given; each unfixed stretch is converted separately with left context = request context + the surfaces before it; `surface: None` spans are hard boundaries; map back to byte offsets of the whole reading) — spellings use the same mechanism; § Hold conditions under E4 (`Disagreement` dropped: `agree = true`; `Homophones`/`strong_nats` — SYNTHESIS dropped them, superseded by the owner ruling of 2026-12-16 "同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。…" (PLAN.md Dependency notes): carried, the last segment's `homophone_gap` derived from Mitsume's candidates, `strong_nats` re-fitted by T008's sweep; `Reselected` carried unchanged — it is input-level; `UnknownWord` carried if T001 found a signal, decided finally by T007's dev rule), § Mitsume input length bound (`Response.length_bound = true` when the reading exceeds what the pruner sequence admits, `256 − 3` tokens with the context tail shrinking first, instead of an error), § Segment confidence (margin = top-1/top-2 alternative gap, `MitsumeConfidence::Gap`), § Converter selection (the adapter calls only `convert` — never `open_keys`, `convert_live`, `record_input`, `commit`, `set_user_lexicon`, `add_extra_dict`). SYNTHESIS § English spellings (keys path, `english.dat` English edges) is superseded by C9. Read INTENT.md (E5, E6, E7, N2, N5, N7, C9), `docs/m008-mitsume.md` (T001's wave-1 results), `crates/mitsume/src/{lib,judge}.rs`, `crates/rule/src/logic.rs` (`check_spellings`, `usable_spellings`, `truncate_spellings`, `fixed_layout`) and the `# Words readable both ways` section of `crates/input/src/lib.rs`.

## Approach

- `crates/mitsume/src/ime.rs`: `ImeJudge` over one `Mitsume` (Interface contract). Per request: check spellings as the old path does (`logic::check_spellings`), drop spellings that cross a fixed span (`logic::usable_spellings`) or lie beyond the cut (`logic::truncate_spellings`); then split the reading at every fixed end and at both ends of every remaining spelling. A decided fixed span is emitted as given (margin `f64::INFINITY`, candidates `[surface]`). A spelling span is its own segment whose surface is the spelling as typed (case kept); its candidates are the spelling first, then the alternatives Mitsume gives when that span's kana is converted as its own stretch with the same left context (so Ctrl+J on a word readable both ways still lists kana and the spelling); its margin is the gap of that candidate list (`f64::INFINITY` with fewer than two) — except a trailing spelling segment (`end == reading.len()`, the English word still being typed), whose margin is `0.0` so the threshold always holds it until Space, punctuation or Enter flushes it (owner ruling 2026-12-16 "末尾の英単語は保留 (推奨) …"; its `homophone_gap` stays `f64::INFINITY`); spelling segments that end earlier keep the gap margin. Each other stretch is converted with `Mitsume::convert(request context + surfaces before it, stretch, 10)`. Segment views as `judge::segment_views_by` does (byte offsets, gap margin, `+inf` with fewer than two alternatives). `agree = true`, `homophone_gap` as below, `unconstrained_differs = None`, `unknown = segment.unknown == Some(true) && CARRY_UNKNOWN_WORD`. `draft(reading)` = the segments of a plain conversion. `cut` as the IME sends it (`Some(reading.len())`) and `None`; any other cut is an error naming it (the IME never sends one). `judge` = `judge_spelled` with no spellings.
- Homophone gap (owner ruling 2026-12-16, carried under E4; fixes attempt 1's scene (29) `KeyBoard` + Space → `家yboard `): for the last segment of the whole reading (`end == reading.len()`) when it comes from a `Mitsume::convert` stretch, convert that segment's reading alone with empty left context, `Mitsume::convert("", &reading[start..end], 10)`, and set `homophone_gap = fluentim_rule::logic::homophone_gap(&surfaces, &scores)` over that result's `candidates` (`f32` scores as `f64`; infinity with fewer than two distinct surfaces) — the sweet path's definition (a segment reading scored alone, `crates/rule/src/engine.rs` `homophone_gap`) with Mitsume's candidate list in place of zenz. It differs from `margin` (in-context gap): attempt 1 measured `け` in the harness context at margin ≥ 2.0 but 0.64–0.89 without context, below the IME's `strong_nats` 1.39, so the existing `Homophones` condition (`crates/rule/src/rule.rs`, last segment only, `gap <= strong_nats`) holds it. Every other segment, a decided fixed span, a spelling segment (fluentim decided it, not Mitsume's homophone choice) and every segment of a `length_bound` response keep `f64::INFINITY`. No memo: the extra conversion runs on every request with a qualifying last segment, is counted by `take_calls` and added to `hasher` with `judge::hash_call(h, "", segment_reading, &converted)` after that request's stretch conversions; an error of it is the request's error.
- `MITSUME_STRONG_NATS` (`crates/fcitx5/src/config.rs`): add the constant (provisional `1.39`, the IME's current value, so no config line changes) and use it as the rule's `strong_nats` when `converter = mitsume` and no `strong_nats` line is given, mirroring `MITSUME_THRESHOLD_NATS`; test it in `crates/fcitx5/tests/config_txt.rs` (no existing assertion changes). T008 sets it to the sweep's choice.
- Attempt 2 (`/home/yuta/.gsd-path/preserve/M008-T005-attempt2.patch`, 10 paths in `/home/yuta/.gsd-path/preserve/M008-T005-attempt2.paths`; it supersedes attempt 1 and applies on the base) may be re-applied as the starting point; it already carries the homophone gap and `MITSUME_STRONG_NATS`, and its N5 table (edit-mode commit difference) stands. Its non-trailing spelling-segment margin stands; add the trailing-spelling margin `0.0` (above) on top. Scene (29) must then pass unchanged — do not record it as an N5 difference. Attempt 2's diagnosis: with the harness's left context the trailing spelling `KeyBoa` (reading `けyぼあ`) got margin 3.30 ≥ threshold 2.0, was decided while still typed, and `KeyBoard` + Space committed `家yboard `.
- `english.dat` unused (E7, C9): the adapter never reads or consults `english.dat` (the engine's `open` may load it; reading conversion never uses it). Prove it in `crates/mitsume/tests/ime.rs`: `ImeJudge` opened on the installed bundle (`FLUENTIM_TEST_MITSUME_IME`, with `english.dat`) and on `.#mitsume-v1-nano` (`FLUENTIM_TEST_MITSUME`, without) give identical `Response` values (scores by bits) for a fixed list of requests including spellings, fixed spans and Latin-bearing readings. Record in `docs/m008-mitsume.md` the exact line `english.dat in the IME: unused` with that test as evidence and C9 quoted.
- Length bound: compute from the bundle's pruner limits whether a stretch is admissible; when not, return the hiragana segmentation (one segment per stretch) with `length_bound = true` rather than an error; pin the bound by a test at the boundary length.
- Learning veto (N2, judgment; the reviewer checks it). Must not: "learn from the user's typing (Mitsume input history, user lexicon, any learning feature)". Detail: "Charter veto on learning and user dictionaries: the reviewer checks the IME configures Mitsume with history and user features unfed and that nothing typed is persisted for conversion". `crates/mitsume/src` calls none of `open_keys`, `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict`, any `commit`; a test converts the same input on a fresh `ImeJudge` and after many other conversions and gets identical `Response` values (scores by bits).
- N7 (judgment; the reviewer checks it). Must not: "keep the old converter or dictionary alive by copying sweet-engine converter/dictionary code into a fluentim crate". Detail: "The reviewer checks the Mitsume path does not reintroduce sweet-engine lattice/dictionary code under another name (provenance)". `ImeJudge` uses only Mitsume's lattice and lexicon and fluentim's own rule helpers (`fluentim_rule::logic` functions may be reused where they are converter-independent); no code from `crates/engine` is copied.
- Hash for the evaluation: `ImeJudge` keeps a call counter and a running FNV-1a hash with exactly `judge::hash_call(h, context, stretch_reading, &converted)` per conversion it makes, in call order (T006 prints them).
- `CARRY_UNKNOWN_WORD`: `true` when `docs/m008-mitsume.md` records `unknown-word signal: yes`, else `false` (T007 may set it to `false` by the E4 dev rule).
- IME: replace T003's loader so `converter = mitsume` builds `ImeJudge::open(bundle, ime_threads())` (log line unchanged).
- `crates/mitsume/tests/ime.rs` (reads `FLUENTIM_TEST_MITSUME_IME`, the installed bundle, and `FLUENTIM_TEST_MITSUME`): fixed spans (decided surface kept, boundary-only span respected, offsets on multibyte kana correct, left context of a later stretch includes the earlier surfaces); spellings (`kyouhatest`'s reading with spelling `test` → a segment `test` after the converted `きょうは` stretch; `KeyBoard` typed with its spelling → surface `KeyBoard`; the spelling listed first among that segment's candidates with kana alternatives after it); spelling margin: in one request with a spelling that ends before the reading's end and a trailing spelling (`end == reading.len()`), the trailing spelling's margin is exactly `0.0` (and its `homophone_gap` infinite) while the earlier spelling's margin equals the top-1/top-2 gap of its candidate list (by bits), and with left context the trailing `KeyBoa` spelling of reading `けyぼあ` (context `今日はtest `) has margin `0.0`; a request without spellings or fixed spans equals one `convert`; spelling crossing a fixed boundary unused; length bound at the boundary; repeat identity (N2); `english.dat` unused (above); `agree` values; `homophone_gap`: on a request whose last segment is Mitsume-converted it equals `logic::homophone_gap` over `Mitsume::convert("", <that segment's reading>, 10).candidates` computed independently in the test (by bits), finite for the reading `け` alone and for `け` after a left context, and infinite on every other segment, on a last fixed span, on a last spelling and on a `length_bound` response; calls/hash include the extra conversion; cut errors. Keep `crates/mitsume/tests/judge.rs` (M006 judge) passing.
- D-Bus harness (`crates/fcitx5/tests/dbus_harness.py`): add a block under `converter = mitsume` that repeats the edit-mode scene (19)–(22) and the English scenes (28)–(32) with the same assertions and then sets `converter = sweet` back; the existing scenes on the default converter stay unchanged. If a Mitsume scene cannot meet an existing assertion, do not loosen it silently: N5 (judgment; the reviewer checks it). Must not: "silently change what the owner sees or commits while typing". Detail: "The reviewer checks every D-Bus harness or test case changed by the converter switch is recorded in `docs/` with the reason, and every dropped hold condition or extra appears in the SC2 list". Record each Mitsume-specific difference (scene, old expectation, Mitsume behaviour, reason — e.g. fixed-span or spelling stretch edges differing from the old in-lattice constraint) in an N5 section of `docs/m008-mitsume.md`; if an E5-required behaviour (edit mode or English + Space) cannot work, stop with NEEDS-ORCHESTRATOR.
- No default changes; `converter` stays `sweet` by default.

## Interface contract

- `fluentim_mitsume::ime::ImeJudge` (`Send`): `pub fn open(bundle: &std::path::Path, threads: usize) -> anyhow::Result<ImeJudge>`; `impl fluentim_rule::Judge` (`judge`, `draft`, `judge_spelled`); `pub fn take_calls(&mut self) -> u64` (conversions since the last take); `pub fn hasher(&self) -> u64` (running FNV-1a over every conversion, each added with `fluentim_mitsume::judge::hash_call(h, context, reading_converted, &converted)` in call order); `pub fn has_english(&self) -> bool`; `pub fn backend(&self) -> String`. Re-exported as `fluentim_mitsume::ImeJudge`.
- `pub const CARRY_UNKNOWN_WORD: bool` in `fluentim_mitsume::ime` — whether `SegmentView.unknown` reflects Mitsume's unknown-word signal (`false` ⇒ always `false`).
- `ImeJudge` responses: `agree == true`, `unconstrained_differs == None` for every segment; `homophone_gap` is finite only on the last segment of the reading (`end == reading.len()`) when Mitsume converted it (not a decided fixed span, not a spelling, not in a `length_bound` response): `fluentim_rule::logic::homophone_gap(&surfaces, &scores)` over the `candidates` of `Mitsume::convert("", &reading[start..end], 10)` (empty left context; scores `f32` as `f64`; infinity with fewer than two distinct surfaces); every other segment `f64::INFINITY`; `length_bound == true` instead of an error for an inadmissible reading; identical with or without `english.dat` in the bundle; a spelling segment ending at the reading's end (`end == reading.len()`) has `margin == 0.0`, a spelling segment that ends earlier the top-1/top-2 gap of its candidate list (spelling first, then Mitsume's alternatives for its kana; `f64::INFINITY` with fewer than two).
- `pub const MITSUME_STRONG_NATS: f64` in `sweet_fcitx5::config`, re-exported at the crate root (`sweet_fcitx5::MITSUME_STRONG_NATS`; provisional `1.39` until T008 sets the sweep's choice): with `converter = mitsume` and no `strong_nats` line, the rule's `strong_nats` is `MITSUME_STRONG_NATS`.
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

1. (E5 as corrected by C9) `ImeJudge` honours fixed spans, passes each usable spelling through as its own segment with the typed case (spelling first among its candidates; a trailing spelling, `end == reading.len()`, has margin `0.0`, an earlier one the kana-candidate gap), converts every other stretch with the public `convert` and the extended left context, returns `length_bound` instead of an error, sets `unknown` only per `CARRY_UNKNOWN_WORD`, and gives the last Mitsume-converted segment the finite context-free `homophone_gap` of the Interface contract (every other segment infinite); `crates/mitsume/tests/ime.rs` passes.
2. (E5) With `converter = mitsume` the IME judges through `ImeJudge`; the D-Bus harness passes including the Mitsume repeats of the edit-mode (19)–(22) and English (28)–(32) scenes, with scene (29) `KeyBoard` + Space committing `KeyBoard ` unchanged; `MITSUME_STRONG_NATS` (provisional 1.39) is the Mitsume default `strong_nats` (`crates/fcitx5/tests/config_txt.rs`); every changed expectation is recorded in the N5 section of `docs/m008-mitsume.md`.
3. (E7 as corrected by C9) Responses are identical with and without `english.dat` in the bundle (`crates/mitsume/tests/ime.rs`); `docs/m008-mitsume.md` records `english.dat in the IME: unused`.
4. (N2, E6) `crates/mitsume/src` contains no call to `open_keys`, `record_input`, `convert_live`, `set_history_items`, `set_user_lexicon`, `add_extra_dict`, `remove_extra_dict` or a commit API; repeated conversion of the same input is identical; no `sweet_engine` reference in `crates/mitsume`.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/mitsume/src/ime.rs && test -f crates/mitsume/tests/ime.rs && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-mitsume && nix develop -c cargo test --locked -p sweet-fcitx5 && grep -q 'pub const MITSUME_STRONG_NATS: f64' crates/fcitx5/src/config.rs && grep -q 'homophone_gap(' crates/mitsume/src/ime.rs && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ! grep -rnE 'open_keys|record_input|convert_live|set_history_items|set_user_lexicon|add_extra_dict|remove_extra_dict|\.commit\(' crates/mitsume/src && ! git grep -n 'sweet_engine' -- crates/mitsume && grep -q 'N5' docs/m008-mitsume.md && grep -qx 'english.dat in the IME: unused' docs/m008-mitsume.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): keys path (`convert_keys`, `english.dat` English edges, `Request.keys`/`chunks`) replaced by spellings as own segments + public `convert` per stretch; `english.dat`-unused test and docs line added (AC3); deps `[T004, T003]` → `[T003]`; consumed contracts trimmed to the T001 crate (no `convert_keys`), the installed bundle and the T003 loader.
- 2026-12-16 — coder build_T005: implemented `crates/mitsume/src/ime.rs` (`ImeJudge`, `CARRY_UNKNOWN_WORD = true`; fixed spans, spellings as own segments with spelling-first candidates + Mitsume alternatives of their kana, per-stretch public `convert` with extended left context, length bound from config.json `pruner.max_tokens` − 3 = 253 chars, hash/calls), re-export in `lib.rs`, `serde_json` dep + `fluentim-input` dev-dep (Cargo.toml, Cargo.lock), `crates/fcitx5/src/lib.rs` loader → `ImeJudge::open`, `crates/mitsume/tests/ime.rs` (11 tests), D-Bus harness (10b) Mitsume repeats of (19)–(22) and (28)–(32) (scenes wrapped in `edit_scenes()`/`english_scenes()`, default runs unchanged), docs `english.dat in the IME: unused` + N5 table. Spelling-span margin = top-1/top-2 gap of the Mitsume candidates of its kana (the spelling has no score). Results: `cargo test -p fluentim-mitsume` all pass (ime 11/11, judge, repeat, stretch, engine); `cargo test -p sweet-fcitx5` pass; D-Bus harness against a package built from a copy of this tree (`path:` flake, new files untracked) fails 1 check: `mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard '` — committed `家yboard ` (edit-mode scenes pass with the N5-recorded relative commit count). Cause: after `Ke` the reading `け` is judged `家`; with `homophone_gap = +inf` (contract) only the threshold (2.0) can hold it, and with the harness's left context its gap reached the threshold, so the segment is `decided` and the input machine starts the letter run after it (`english_tail`), giving the spelling `yboard`. On sweet the homophone condition holds a lone last segment. Probe without that context: margin 0.64–0.89 (held), and a synchronous replay of `KeyBoard ` commits `KeyBoard `. New untracked files: crates/mitsume/src/ime.rs, crates/mitsume/tests/ime.rs.
- NEEDS-ORCHESTRATOR: E5 English + Space (`KeyBoard`, scene 29) fails under Mitsume because the contract drops the homophone hold (`homophone_gap = f64::INFINITY`) that kept a lone trailing single-kana segment (`け`→`家`) undecided while the word is typed; which fix is approved? — readings: (a) keep the contract and record (29) as a Mitsume difference in N5 (violates "E5-required behaviour must work"); (b) give the last segment of a stretch that ends at the reading end a finite `homophone_gap` from its Mitsume alternatives (top-1 minus best other surface) so the existing Homophones condition holds it (contradicts `homophone_gap == INFINITY` in the Interface contract); (c) a different hold for the trailing segment decided by T007's E4 rule (harness stays failing until then).
- 2026-12-16 — orchestrator: attempt 1 blocked (NEEDS-ORCHESTRATOR above: D-Bus scene (29) KeyBoard + Space commits `家yboard ` under Mitsume because `homophone_gap` is fixed at infinity). Attempt-1 work preserved at /home/yuta/.gsd-path/preserve/M008-T005-attempt1.patch (sha256 a8e3ca52128e6e56c59785bb813e9bf0ae7d8693891dcf382b5e32967728f5ef; 8 paths in /home/yuta/.gsd-path/preserve/M008-T005-attempt1.paths); the primary was restored to the base. Owner ruling (verbatim): "同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。E4 の「継ぐか落とすかを測って報告」の範囲内で、意図（INTENT）は変えません。計画と判断の文書の「同音は落とす」を「継ぐ」に直し、strong_nats も合わせ直しの対象に入れます。" INTENT unchanged (E4 allows carrying); the plan contract changes, so the build returns to plan repair; T005 returns to pending.
- 2026-12-16 — planner (build repair after the homophone ruling): owner ruling "同音の保留を Mitsume で継ぐ (推奨) …" — `homophone_gap` of the last Mitsume-converted segment is now the context-free gap of Mitsume's candidates for its reading (Interface contract, Approach, AC1/AC2); `MITSUME_STRONG_NATS` (provisional 1.39) added in `crates/fcitx5/src/config.rs` (+ `config_txt.rs` test), files gain those two paths; attempt-1 patch may be re-applied; scene (29) must pass unchanged.
- 2026-12-16 — coder build_T005 (attempt 2): re-applied the attempt-1 patch; added the homophone gap in `crates/mitsume/src/ime.rs` (last segment from a converted stretch: `logic::homophone_gap` over `Mitsume::convert("", segment reading, 10).candidates`, counted and hashed after the stretch conversions; decided spans, spellings, `length_bound` and other segments `f64::INFINITY`), `MITSUME_STRONG_NATS = 1.39` in `crates/fcitx5/src/config.rs` (+ crate-root re-export in `lib.rs`, test `mitsume_without_strong_line_uses_the_mitsume_strong_nats` in `tests/config_txt.rs`), `crates/mitsume/tests/ime.rs` updated (12 tests incl. `homophone_gap_of_the_last_segment`), docs updated. Verify (driver, not evidence): `cargo test -p fluentim-mitsume` all ok (ime 12/12), `cargo test -p sweet-fcitx5` all ok; D-Bus harness 1 FAILED: `mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard '` — committed `家yboard `. The homophone hold works (`け` alone: gap 0.015 ≤ 1.39, held), but the failure has another cause, reproduced by a synchronous InputMachine + ImeJudge replay with left context `今日はtest ` (and `わたしは`): at `KeyBoa` the request is reading `けyぼあ` with spelling `KeyBoa`; the spelling segment's margin (the contract's rule: top-1/top-2 gap of Mitsume's candidates for its kana, `家yboa` … ) is 3.30 (2.52 with `わたしは`) ≥ threshold 2.0, so the trailing spelling is decided while the word is still typed; at `KeyBoar` the English tail restarts after it (spelling `r`), `けyぼあ` is converted as `家`/`y`/`boa` and Space commits `家yboard `. Without context the margin is 1.90 (< 2.0), so the context-free replay commits `KeyBoard `. Attempt 1's diagnosis (`け` decided) was wrong. Neither lever the contract leaves can hold it: the spelling margin rule "stands" (Approach) and a last spelling must keep `homophone_gap = f64::INFINITY` (Interface contract).
- NEEDS-ORCHESTRATOR: How must a trailing spelling segment (end == reading.len(), the English word still being typed) be kept undecided under Mitsume so scene (29) commits `KeyBoard `? — readings: (a) a spelling segment that ends at the reading's end gets margin 0.0 (held by the threshold; earlier spellings keep the kana-candidate gap); (b) every spelling segment gets margin 0.0 (fluentim, not Mitsume, decided it; English flushes on Space/punctuation/Enter as on sweet), dropping attempt 1's spelling-margin choice; (c) a trailing spelling gets a finite `homophone_gap` from its kana candidates converted alone (contradicts the Interface contract, and `けyぼあ` alone gives ≈1.9 > 1.39, so it would not hold here).
- 2026-12-16 — orchestrator: attempt 2 blocked (NEEDS-ORCHESTRATOR above: with left context the trailing spelling `KeyBoa` gets the kana-candidate margin 3.30 ≥ threshold 2.0, is decided while still typed, and scene (29) commits `家yboard `). Attempt-2 work preserved at /home/yuta/.gsd-path/preserve/M008-T005-attempt2.patch (sha256 5faab33218967330522e5d27da323456e1854342ee56e13aab8bea8e1a03909d; 10 paths in /home/yuta/.gsd-path/preserve/M008-T005-attempt2.paths); the primary was restored to the base. Owner ruling (verbatim): "末尾の英単語は保留 (推奨) — 読みの最後にある英単語（まだ打っている途中）は必ず未確定にし、Space などで確定させます。途中にある英単語は今の決め方のままです。直す範囲がいちばん狭く、打っている途中の語を勝手に確定しないという N5 の狙いにも合います。" INTENT unchanged; the task contract (spelling-segment margin) changes, so the build returns to plan repair; T005 returns to pending.
- 2026-12-16 — planner (build repair after the trailing-spelling ruling): owner ruling (verbatim) "末尾の英単語は保留 (推奨) — 読みの最後にある英単語（まだ打っている途中）は必ず未確定にし、Space などで確定させます。途中にある英単語は今の決め方のままです。直す範囲がいちばん狭く、打っている途中の語を勝手に確定しないという N5 の狙いにも合います。" — a spelling segment with `end == reading.len()` gets margin `0.0` (held by the threshold; `homophone_gap` stays infinite), earlier spelling segments keep the kana-candidate gap (Approach, Interface contract, AC1, `crates/mitsume/tests/ime.rs` test); attempt-2 patch supersedes attempt 1 as the starting point; scene (29) must pass unchanged. Files, deps, Verify unchanged; the shared `ImeJudge` responses contract carries the margin rule, mirrored verbatim in T006; INTENT, SYNTHESIS, PLAN.md and T007–T012 unchanged (no text there states the spelling margin).
- 2026-12-16 — coder build_T005 (attempt 3): re-applied the attempt-2 patch; `crates/mitsume/src/ime.rs`: a spelling segment with `end == reading.len()` gets margin `0.0` (its kana still converted for the candidates; `homophone_gap` stays `f64::INFINITY`), earlier spellings keep the kana-candidate gap; module doc updated. `crates/mitsume/tests/ime.rs`: new test `trailing_spelling_is_held` (one request `てst`+`けyぼあ` with spellings `test`, `KeyBoa`: trailing margin bits == 0.0, homophone_gap infinite, earlier margin == top-1/top-2 gap of `Mitsume::convert("", "てst", 10)` by bits, 2 calls; `KeyBoa`/`けyぼあ` with context `今日はtest ` margin 0.0). `docs/m008-mitsume.md`: trailing-spelling rule with the owner ruling verbatim and the (29) cause; (29) not listed in N5. Verify (driver `dispatch_driver.py verify`, not evidence): status pass, exit 0 — `cargo test -p fluentim-mitsume` ok (ime 13/13), `cargo test -p sweet-fcitx5` ok, D-Bus harness 279 ok lines, no failure, incl. `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True`; grep checks pass. New untracked files: crates/mitsume/src/ime.rs, crates/mitsume/tests/ime.rs.
- 2026-12-16 — orchestrator: ran `git add -N crates/mitsume/src/ime.rs crates/mitsume/tests/ime.rs` (new files, intent-to-add for landing).
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling fluentim-log v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify/crates/log)
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify/crates/fcitx5)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 1.61s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-d4cd581e64ce7daf)
       Running tests/config_txt.rs (target/debug/deps/config_txt-e6ffec3907138688)
       Running tests/keysym.rs (target/debug/deps/keysym-f61b9a359983e9b4)
       Running tests/log_gate.rs (target/debug/deps/log_gate-84b1ed32438344ba)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-2984b855d7008a86)
       Running tests/worker.rs (target/debug/deps/worker-cb16bfa0063a57cc)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:2061995): GLib-GIRepository-WARNING **: 17:01:14.418: Failed to load shared library '/nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-16 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t005-verify): fail, exit 101; output tail:
  ```
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.02s
       Running unittests src/lib.rs (target/debug/deps/fluentim_mitsume-be0a24c71c612185)
       Running tests/engine.rs (target/debug/deps/engine-3d54b7f8cd1b44ca)
       Running tests/ime.rs (target/debug/deps/ime-6491d3c06aa46024)
  error: test failed, to rerun pass `-p fluentim-mitsume --test ime`
  ```
- 2026-12-16 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
- 2026-12-16 — coder build_T005 (attempt 3, regression fix): orchestrator regression Verify of T001 failed (`open_reads_the_limit_and_english`, `english_dat_is_unused`: "FLUENTIM_TEST_MITSUME_IME is not set"). `crates/mitsume/tests/ime.rs` `installed()` now falls back to `$FLUENTIM_TEST_ASSETS/mitsume-v1-nano` when `FLUENTIM_TEST_MITSUME_IME` is unset and panics only when neither is set (no skip). T001-style run (`FLUENTIM_TEST_ASSETS`, `FLUENTIM_TEST_MITSUME` only, `cargo test --locked -p fluentim-mitsume`): all ok (engine 4, ime 13, judge 4, repeat 2, stretch 2). T005 Verify (driver, not evidence): status pass, exit 0; ime 13/13, D-Bus harness 279 ok lines, no failure, incl. `ok   mitsume: English + Space (KeyBoard): the commit ends with 'KeyBoard ': True`.
- 2026-12-16 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
     Compiling fluentim-log v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify/crates/log)
     Compiling sweet-fcitx5 v0.1.0 (/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify/crates/fcitx5)
      Finished `test` profile [unoptimized + debuginfo] target(s) in 1.61s
       Running unittests src/lib.rs (target/debug/deps/sweet_fcitx5-d4cd581e64ce7daf)
       Running tests/config_txt.rs (target/debug/deps/config_txt-e6ffec3907138688)
       Running tests/keysym.rs (target/debug/deps/keysym-f61b9a359983e9b4)
       Running tests/log_gate.rs (target/debug/deps/log_gate-84b1ed32438344ba)
       Running tests/log_recorder.rs (target/debug/deps/log_recorder-2984b855d7008a86)
       Running tests/worker.rs (target/debug/deps/worker-cb16bfa0063a57cc)
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t005-verify' is dirty
  run-dbus-harness: leaving out /home/yuta/.nix-profile/share (former product name)
  
  (process:2098034): GLib-GIRepository-WARNING **: 17:51:09.935: Failed to load shared library '/nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0' referenced by the typelib: /nix/store/pagq7gjgxqbi09g0091x2cxwq2kwxyx8-glibc-2.42-103/lib/libc.so.6: version `GLIBC_2.43' not found (required by /nix/store/72hvf71q0vfmbyms50qgf59cnzabawm9-glib-2.90.1/lib/libglib-2.0.so.0)
  ```
- 2026-12-16 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 81/100
  fluentim-eval: Mozc row 82/100
  fluentim-eval: Mozc row 83/100
  fluentim-eval: Mozc row 84/100
  fluentim-eval: Mozc row 85/100
  fluentim-eval: Mozc row 86/100
  fluentim-eval: Mozc row 87/100
  fluentim-eval: Mozc row 88/100
  fluentim-eval: Mozc row 89/100
  fluentim-eval: Mozc row 90/100
  fluentim-eval: Mozc row 91/100
  fluentim-eval: Mozc row 92/100
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  ```
- 2026-12-16 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t005-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
