---
id: T003
title: 入力の状態機械と評価の打鍵生成を自前の合成器と SCOWL だけの英日判別に切り替え、fluentim-input・fluentim-eval から sweet_engine の import と直接の依存を外す（等価の報告は残し、それを作るモードと古い比べのテストは消す）
wave: 2
deps: [T001, T002]
supersedes: [T001, T002]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/input/src/lib.rs
  - crates/input/src/english.rs
  - crates/input/src/own_english.rs
  - crates/input/src/kana.rs
  - crates/input/src/words.rs
  - crates/input/Cargo.toml
  - crates/input/tests/old_new_parity.rs
  - crates/input/tests/pending_romaji.rs
  - crates/input/tests/english_classify.rs
  - crates/input/tests/english_space.rs
  - crates/input/tests/english_hold.rs
  - crates/input/tests/english_candidates.rs
  - crates/input/tests/english_edit.rs
  - crates/eval/src/keys.rs
  - crates/eval/src/equality.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/main.rs
  - crates/eval/Cargo.toml
  - crates/eval/tests/equality.rs
  - crates/eval/tests/keystrokes.rs
  - Cargo.lock
  - docs/evaluation.md
---

# T003 — 入力の状態機械と評価の打鍵生成を自前の合成器と SCOWL だけの英日判別に切り替え、fluentim-input・fluentim-eval から sweet_engine の import と直接の依存を外す（等価の報告は残し、それを作るモードと古い比べのテストは消す）

## Context

SC3: in the fcitx5 IME typing romaji and English words shows the same preedit and commits as before (D-Bus harness passes), and `fluentim-input` and `fluentim-eval` contain no `sweet_engine` import. E8 (owner ruling "テストと Cargo.toml の直接依存まで (推奨)"): search space `crates/input/` and `crates/eval/` (src, tests, Cargo.toml); check = grep for `sweet_engine` in `*.rs` (comments included) and a `sweet-engine` dependency line in the two Cargo.toml; absent = zero matches; the transitive dependency through `fluentim-rule` / `sweet-fcitx5` stays until M008/M009 and is outside the space. SYNTHESIS: `keys::round_trip` switches only after a zero-difference corpus report, and the equality report is committed before the old imports go (E4) — T002 committed `eval/baseline/composer-equality.txt`. Because the old parity test (T001) and the `--equality` mode (T002) need sweet-engine's composer, this task removes both and supersedes T001 and T002; the committed report stays as the SC1 record. Read INTENT.md (SC3, E8, E10, N3) and evidence-codebase.md § Complete list of `sweet_engine::romaji` / `sweet_engine::english` uses.

## Approach

- Before changing anything, check the landed `eval/baseline/composer-equality.txt`: its `total:` line must read `round-trip differs 0, reading differs 0, …, unexplained 0`; otherwise stop with NEEDS-ORCHESTRATOR (the switch is not allowed).
- `crates/input/src/lib.rs`: `InputMachine` uses `crate::kana::Composer` everywhere it used `sweet_engine::romaji::Composer` (`compose`, `clean_cut`, `cover`, the clone-and-flush sites, the re-composition after a cut; evidence-codebase.md lists lines 211, 503-509, 1193, 1366-1389, 1700, 1736, 1871-1877, 1899, 1922, 1988, 2076-2102). `fluentim_input::{classify, english_word}` become the own path (SCOWL-only `words`, own composer); `own_english` is deleted (or folded into `english.rs`), and the module docs no longer name sweet-engine with `sweet_engine` (E8 greps comments too). The index must not be built inside a judge call.
- `crates/input/Cargo.toml` and `crates/eval/Cargo.toml`: drop the `sweet-engine = { path = "../engine" }` lines; update `Cargo.lock` with `--offline`. `fluentim-rule` (and `sweet-fcitx5` for eval) still bring sweet-engine in transitively — expected (E8). Nothing else in these crates names a sweet-engine item (checked at plan time); if the compiler shows otherwise, stop with NEEDS-ORCHESTRATOR rather than keep the dependency.
- `crates/eval/src/keys.rs`: `compose` and `round_trip` use `fluentim_input::kana::Composer` (one `push` per key, then `flush`), so the evaluation's keystroke generator round-trips against the own composer. The doc comment no longer says `sweet_engine`.
- Remove `--equality`: delete `crates/eval/src/equality.rs` and `crates/eval/tests/equality.rs`, its `pub mod`, CLI option, USAGE alternative and `main.rs` dispatch (`--equality` becomes an unknown argument, exit 2). Keep `eval/baseline/composer-equality.txt` byte-identical (not in this task's files). In `docs/evaluation.md` say the mode was removed with the old composer in this task and the committed file is the record of the comparison (how and from which tree it was produced).
- Tests: delete `crates/input/tests/old_new_parity.rs`; `crates/input/tests/pending_romaji.rs` uses `fluentim_input::kana::to_hiragana`; `crates/eval/tests/keystrokes.rs` (held-out E5 from M004, its rule text unchanged) feeds the generated keys through `fluentim_input::kana::Composer` and its doc comment names the own composer. `crates/input/tests/english_*.rs` should pass unchanged (none uses a word that came only from the dropped tables); change an assertion there only when `eval/baseline/composer-equality.txt` lists the difference that causes it, quoting that line in the Log.
- N3 (judgment; the reviewer checks it). Must not: "silently change what the owner sees or commits while typing". Detail: "The reviewer checks the D-Bus harness passes and that every known composer difference outside the corpora (E5) and every dropped-table class change (E3) is listed in the report, not hidden". So: no undisclosed behaviour change — every class change the drop causes is the one the report's table section lists, every composer difference is in its corner-case section, and the harness runs unmodified (`crates/fcitx5/tests/dbus_harness.py` is not in this task's files).
- Baseline reproducibility (INTENT "Do not break"): after the switch `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` must print `compare: identical`. If either differs, stop with NEEDS-ORCHESTRATOR quoting the differing lines — SC2's allowed dropped-table effect against the "Do not break" line needs an owner ruling; never edit a committed baseline.
- No IME default, converter, scorer, threshold or `hold` changes; `crates/engine` is untouched (it keeps its own composer copy and the three tables for the converter until M008/M009).

## Interface contract

- `fluentim_input::kana` (file `crates/input/src/kana.rs`, `pub mod kana` in `crates/input/src/lib.rs`): `#[derive(Clone, Debug, Default)] pub struct Composer` with `pub fn new() -> Composer`, `pub fn push(&mut self, key: char)`, `pub fn push_str(&mut self, keys: &str)`, `pub fn flush(&mut self)`, `pub fn kana(&self) -> &str`, `pub fn pending(&self) -> &str`; every key is lowercased before composition; and `pub fn to_hiragana(keys: &str) -> String` (`Composer::new()`, `push` of every key, `flush`, `kana()`). On every key sequence the four corpora type it gives the same `kana()` and `pending()` after every key and after `flush` as `sweet_engine::romaji::Composer` with the default table.
- `fluentim_input::words` (file `crates/input/src/words.rs`, `pub mod words`): `pub fn is_known_word(word: &str) -> bool` (the lowercased word is a word line of the SCOWL list; nothing else) and `pub fn split_words(raw: &str, reading: &str) -> Vec<(String, String)>` ((reading span, keys) pairs as `sweet_engine::english::split_words` defines them, with the known-span test using only the own SCOWL reading index, built without sweet-engine's bundled-reading exclusion).
- `fluentim_input::own_english` (file `crates/input/src/own_english.rs`, `pub mod own_english`): `pub fn classify(keys: &str) -> WordClass` and `pub fn english_word(run: &str) -> Option<(usize, WordClass)>`, with the same contracts and the same `fluentim_input::WordClass` type as `fluentim_input::{classify, english_word}`, built on `kana` and `words` only (no `sweet_engine`). Until T003, `fluentim_input::{classify, english_word}` stay the old sweet-engine path; T003 makes them the own path and deletes `own_english`.
- SCOWL path: the list lives only at `crates/input/src/english_words.txt`, byte-identical to `crates/engine/src/english_words.txt` at 85b2180 (`git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt`); `crates/engine/src/english_words.txt` does not exist; `crates/engine/src/english.rs` reads it with `include_str!("../../input/src/english_words.txt")`, `crates/engine/build.rs` from `<CARGO_MANIFEST_DIR>/../input/src/english_words.txt`, and `crates/input/src/words.rs` with `include_str!("english_words.txt")`.
- Equality report: `fluentim-eval --equality` (only `--data <dir>` may accompany it; any other option is a usage error, exit 2) loads no model and no assets, runs offline, exits 0 when the report is written (whatever it shows) and 1 on a runtime error, and prints to stdout, deterministic byte for byte (no commit, machine or timing line), the sections `== composer equality ==`, `== corpora ==`, `== corpus differences ==`, `== table spellings ==`, `== composer corner cases ==` in this order. `== corpora ==` has one line per corpus in the order `ud-gsd train`, `ud-gsd dev`, `ud-gsd test`, `ita`, `ajimee`, `mozc`: `<corpus>: lines <n>, round-trip old <a>, round-trip own <b>, round-trip differs <d>, reading differs <r>, runs <k>, class differs <x>, start differs <y>`, then exactly one line `total: round-trip differs <d>, reading differs <r>, class differs <x>, start differs <y>, unexplained <z>`. `== corpus differences ==` has one line `by table: english.tsv <a>, tech_terms.tsv <b>, vrchat.tsv <c>, unexplained <z>` and then one tab-separated line per distinct difference `<corpus>\t<run>\told <none|Class@start>\town <none|Class@start>\t<table:spelling,…|unexplained>\t<count>`. `== table spellings ==` has, for `english.tsv`, `tech_terms.tsv`, `vrchat.tsv` in this order, the line `<table>: spellings <n>, class differs <x>, start differs <y>` followed by its tab-separated differences `<spelling>\t<keys>\told <none|Class@start>\town <none|Class@start>`. `== composer corner cases ==` has one tab-separated line per probe `<keys>\told <kana>|<pending>\town <kana>|<pending>\t<same|differs>`. The committed copy is `eval/baseline/composer-equality.txt`, the unedited stdout of `unshare -rn "$ev/bin/fluentim-eval" --equality`; T003 deletes the mode and keeps the file unchanged.
- Switch effect consumed by T004: after T003, `InputMachine`, `fluentim_input::{classify, english_word}` and `fluentim_eval::keys::{compose, round_trip}` run on `fluentim_input::kana::Composer` and `fluentim_input::words`; `fluentim-eval` has no `--equality` option; the old composer build is `.#eval` built at T003's frontmatter `base` SHA.

## Intent coverage

- SC3

## Acceptance criteria

1. (SC3, E8, N3) `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` passes on the switched package with the harness unmodified; `grep -rn sweet_engine crates/input crates/eval --include='*.rs'` prints nothing (comments included) and neither `crates/input/Cargo.toml` nor `crates/eval/Cargo.toml` has a `sweet-engine` dependency line; every class change the switch causes is one the committed equality report lists.
2. `InputMachine` and `keys::round_trip` use the own composer and SCOWL-only classes; the switch was made only with the committed report's `total:` line at zero round-trip, reading and unexplained differences; `eval/baseline/composer-equality.txt` is unchanged.
3. `crates/input/tests/old_new_parity.rs`, `crates/eval/src/equality.rs`, `crates/eval/tests/equality.rs` and `crates/input/src/own_english.rs` are gone; `--equality` is a usage error (exit 2); `crates/input/tests/pending_romaji.rs` and `crates/eval/tests/keystrokes.rs` (held-out E5 rule unchanged) pass on the own composer; the offline workspace tests pass.
4. `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` print `compare: identical`; the SCOWL list stays byte-identical at `crates/input/src/english_words.txt`; `docs/evaluation.md` records that `--equality` was removed and where its report is; no IME default changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && ! grep -rn 'sweet_engine' crates/input crates/eval --include='*.rs' && ! grep -nE '^[[:space:]]*sweet-engine[[:space:]]*=' crates/input/Cargo.toml crates/eval/Cargo.toml && ! test -e crates/input/tests/old_new_parity.rs && ! test -e crates/input/src/own_english.rs && ! test -e crates/eval/src/equality.rs && ! test -e crates/eval/tests/equality.rs && grep -q 'kana::' crates/eval/src/keys.rs && git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt && grep -Eqx 'total: round-trip differs 0, reading differs 0, class differs [0-9]+, start differs [0-9]+, unexplained 0' eval/baseline/composer-equality.txt && ev=$(nix build .#eval --no-link --print-out-paths) && { "$ev/bin/fluentim-eval" --equality >/dev/null 2>&1; test $? -eq 2; } && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — build_T003 (coder): blocked. Preflight: `eval/baseline/composer-equality.txt` `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0` (switch allowed). Implemented in the worktree (not reverted, nothing staged): `english.rs` reads only `kana::to_hiragana` + `words::{is_known_word, split_words}` (old `Words` backend and `own_english.rs` removed); `lib.rs` uses `kana::Composer`, drops `pub mod own_english`, and `InputMachine::with_config` calls new `pub(crate) words::warm()` so the reading index is built at machine construction, not in a judgment; `eval/src/keys.rs` and `eval/tests/keystrokes.rs` use `fluentim_input::kana::Composer`; `pending_romaji.rs` uses `fluentim_input::kana::to_hiragana`; `--equality` wiring reverted in `cli.rs`/`main.rs`/`lib.rs`; `equality.rs`, `tests/equality.rs`, `old_new_parity.rs` deleted; `sweet-engine` lines dropped from both Cargo.toml, Cargo.lock updated offline; `docs/evaluation.md` records the removal and the report's provenance (3ea86c5). `grep sweet_engine` over crates/input, crates/eval `*.rs` is empty.
  Verify (dispatch_driver.py verify, not evidence): fail, exit 101 at `cargo test --workspace`: `english_space.rs` `case_is_restored_and_not_used`, `held_segments_left_of_the_word_flush_first`, `period_and_enter_flush_the_word_without_a_space` — `GitHub` + Space now commits `ぎてゅb ` (was `GitHub `), `GitHub.`+Enter commits `ぎてゅb。`. The report lists this difference (table spellings, tech_terms.tsv): `GitHub	GitHub	old English@0	own English@5` (`github` is not in SCOWL; old cut at 0 came from the dropped table). The same `GitHub` behaviour is asserted outside this task's files: `crates/input/tests/log_events.rs:469-470, 477-485` (not in `files`) and the D-Bus harness `crates/fcitx5/tests/dbus_harness.py:735-738` ("the commit ends with 'GitHub '"), which the Approach says must run unmodified and AC1 says must pass. The harness was not reached (cargo test failed first), but it cannot pass on the switched package.
  NEEDS-ORCHESTRATOR: The switch changes `GitHub`+Space from committing `GitHub ` to `ぎてゅb ` (report line `GitHub	GitHub	old English@0	own English@5`), which the unmodifiable D-Bus harness (dbus_harness.py:737) and `log_events.rs` (not in files) assert — how is SC3 ("same preedit and commits as before", harness passes) reconciled with dropping the tables? — readings: (a) owner accepts the listed change and the plan adds `crates/fcitx5/tests/dbus_harness.py` and `crates/input/tests/log_events.rs` to T003's files so their `GitHub` cases change to a word with the same old/own segment (or to the new commit), alongside `english_space.rs`; (b) the own path must keep `GitHub` (and the other `start differs` table spellings) cut at 0, which needs a non-SCOWL word source and contradicts the drop-the-tables scope/E3; (c) owner rules SC3/N3 conflict via define corrections before T003 continues.
- 2026-12-16 — orchestrator: attempt 1 blocked (NEEDS-ORCHESTRATOR above). Owner ruling (verbatim): "変化を受け入れる (推奨) — 「すべて捨て、影響を評価で示す」の決定どおり。成功条件 3 を「同一性の報告に載せた差を除いて同じ」に直し（INTENT の訂正＋ロードマップの小さな差し替え）、ハーネスと log_events.rs の GitHub の確かめを SCOWL にある単語に差し替えて T003 に含める。英単語は M008 以降で自分の表を持つか別途決める". The ruling changes SC3, so the build returns to define corrections (build-recovery). Attempt-1 product diff (17 paths, /home/yuta/.gsd-path/preserve/M007-T003-attempt1.paths) preserved at /home/yuta/.gsd-path/preserve/M007-T003-attempt1.patch (sha256 ea139502…d052c); primary restored to base; task returned to pending with null dispatch metadata.
