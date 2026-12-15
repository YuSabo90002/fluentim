---
id: T001
title: 自前のローマ字合成器（kana）と SCOWL だけの英単語判別（words・own_english）を fluentim-input に古いものと並べて書き、SCOWL の表を fluentim 側の 1 か所へバイト単位でそのまま移す（sweet-engine もそこを読む）
wave: 1
deps: []
status: done
agent: build_T001
base: 2ab3d3833dc13559160757620e3762394569ebee
worktree: null
task_branch: null
files:
  - crates/input/src/kana.rs
  - crates/input/src/words.rs
  - crates/input/src/own_english.rs
  - crates/input/src/english.rs
  - crates/input/src/lib.rs
  - crates/input/src/english_words.txt
  - crates/input/tests/kana.rs
  - crates/input/tests/words.rs
  - crates/input/tests/old_new_parity.rs
  - crates/engine/src/english_words.txt
  - crates/engine/src/english.rs
  - crates/engine/build.rs
  - README.md
  - assets/licenses/english-words.txt
---

# T001 — 自前のローマ字合成器（kana）と SCOWL だけの英単語判別（words・own_english）を fluentim-input に古いものと並べて書き、SCOWL の表を fluentim 側の 1 か所へバイト単位でそのまま移す（sweet-engine もそこを読む）

## Context

M007 replaces sweet-engine's romaji composer (`sweet_engine::romaji::Composer`) and English word lookup (`sweet_engine::english::{is_known_word, split_words}`) in `fluentim-input` and `fluentim-eval` with fluentim's own (ROADMAP M007; INTENT Scope in). SYNTHESIS settles the order: the replacement enters beside the old one and the switch is gated on equality (diff = 0); this task only adds the own pieces and the SCOWL move, and the input machine keeps using the old composer until T003. Own code is written from the data definition (the default romaji table's rows, the SCOWL list) and the behaviour rules below, never copied or translated from sweet-ime / sweet-engine source (program SC1, provenance). The own word classes read the SCOWL list only: the sweet-authored `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` are dropped from the word-class path (user ruling "すべて捨て、影響を評価で示す（推奨）"); the converter keeps reading them until M008. The SCOWL list moves byte-identical to one fluentim-owned path that sweet-engine's `include_str!` and `build.rs` also read (owner ruling C4 "fluentim 側に 1 つだけ置き、エンジンもそれを読む (推奨)"). Read INTENT.md (SC4, E5, E9, N2, C4) and `.project/research/evidence-codebase.md` (§ The input machine depends on the composer's incremental state; § Dropping english.tsv …; § The SCOWL list …).

## Approach

- Own composer `crates/input/src/kana.rs`. The table is data: fluentim's own table holds the default table's rows — the base rows (vowels, kana rows, yōon, `f`/`v`/`ts`/`th`/`dh`/`tw`/`dw`/`wh`/`q`/`kw`/`gw` rows, `x`/`l` small kana incl. `xtu`/`xtsu`/`ltu`/`ltsu`, `xwa`/`lwa`/`xka`/`xke`, `nn`/`n'`/`xn` → ん, the symbol rows `-`→ー `,`→、 `.`→。 `[`→「 `]`→」 `~`→〜 `/`→・ `!`→！ `?`→？ and the `z` rows `z/`→・ `z.`→… `z,`→‥ `zh`→← `zj`→↓ `zk`→↑ `zl`→→ `z-`→〜 `z[`→『 `z]`→』) as listed in `crates/engine/src/romaji.rs` `BASE`, plus the generated rows `n`→ん, doubled consonants `cc`→っ carrying `c` for the 20 consonants `bcdfghjklmpqrstvwxyz`, and `n`+consonant→ん carrying the consonant for the 19 consonants `bcdfghjklmpqrstvwxz` (no `y`); a later row with the same input wins. Write the composition code from these behaviour rules, not by translating `Composer::resolve` / `push_with` / `number_separator`:
  - every key is lowercased; keys accumulate in `pending`;
  - after a key: while `pending` is non-empty — if it is a proper prefix of some row's input, wait; if it equals a row's input, append the row's output to `kana` and replace `pending` by the row's carried keys; otherwise take the longest leading part of `pending` that is a row's input (`n1` → ん + `1`), emit its output and keep its carry plus the rest; if no leading part matches, emit the first character literally (digits, `'`, letters with no row);
  - `flush` resolves the same way except that a `pending` that is only a proper prefix is emitted literally (`ky` → `ky`), and a lone `n` becomes ん by its row;
  - after a digit key (ASCII or full-width ０–９), when `kana` ends digit, 。 or 、, digit, the separator becomes `.` or `,` (`5.5`, `1,000`); elsewhere 。 and 、 stay (`5。`).
  The own composer should match the old one everywhere; INTENT E5 (owner ruling "コーパスに出る範囲だけ") only requires equality on what the corpora type, and any difference you knowingly keep (digit separator, `z` rows, full-width digits) must be named in `crates/input/tests/kana.rs` and in the T001 Log so T002 lists it in the report's corner-case section.
- Own words `crates/input/src/words.rs`: `is_known_word` = the lowercase word is one of the SCOWL list's word lines (the list is sorted, 12 `#` header lines then 38135 lowercase 4+-letter words; a binary search or a set is the coder's choice). The own reading index maps the reading typing a SCOWL word gives when its keys are not romaji (and the variant with the final consonant doubled by the next word's first key, `ぢscおrっで`-style, as `crates/engine/src/word_keys.rs` `readings_of` describes) to the word, first word in list order wins; it is built **without** sweet-engine's bundled-reading exclusion (`word_keys::build_index`'s `bundled` set) and the module doc says so. `split_words(raw, reading)` follows the contract of `sweet_engine::english::split_words` (letter runs joined across at most two kana; a span already known — here: in the own index — is skipped; keys found with `kana::to_hiragana` on prefixes of `raw`), with the known test using only the own index. Build the index once per process (a `OnceLock` at first use or a `build.rs`; if built at first use it must not run inside a judge call).
- Own classes `crates/input/src/own_english.rs`: `classify` and `english_word` with exactly the contracts documented in `crates/input/src/english.rs` (`SHORT_KANA` = 2, cuts whose left part reads without letters, last known tail, then a `split_words` word, then the smallest tail), on `kana` and `words` only. You may move the shared logic into a private core used by both `english.rs` (old backend: sweet-engine) and `own_english.rs` (own backend); `fluentim_input::{classify, english_word}` must keep their current behaviour and stay what `InputMachine` calls.
- `crates/input/src/lib.rs`: add `pub mod kana; pub mod words; pub mod own_english;` only; `InputMachine` keeps `sweet_engine::romaji::Composer` in this task.
- SCOWL move (N2: do not drop, alter or curate the data or its attribution): `git mv crates/engine/src/english_words.txt crates/input/src/english_words.txt` with no byte changed (its header lines, including the sweet-written first two, stay). `crates/engine/src/english.rs` `WORD_LIST` becomes `include_str!("../../input/src/english_words.txt")`; `crates/engine/build.rs` reads `<CARGO_MANIFEST_DIR>/../input/src/english_words.txt` and prints `cargo:rerun-if-changed=../input/src/english_words.txt`; the engine's other tables stay where they are. Both Nix filesets include `../crates`, so no Nix change is needed (`nix/package.nix` keeps installing `assets/licenses/english-words.txt` unchanged).
- `README.md` (§ 英単語の表, line 175) and the first line of `assets/licenses/english-words.txt` name `crates/input/src/english_words.txt` instead of the engine path; nothing else in the notice changes. No other repository file names the old path (checked at plan time).
- E9 (owner ruling "足さない"): do not add a SCOWL check to `scripts/check-nix-output.sh` or `scripts/check-provenance.sh`; the final reviewer proves the installed notice.
- Tests: `crates/input/tests/kana.rs` pins the own composer with expected values only (no `sweet_engine`): `konnnichiha`, `kannji`, `gakkou`, `kon'ya`, `ky` + flush → `ky`, `n1`, `hello` → へっぉ, `xtu`, `qu` incremental, `kyouha` per-key `kana()`/`pending()` states, a `Clone` taken mid-stream and flushed, symbols and `z` rows, `5.5`/`1,000`/`5。`. `crates/input/tests/words.rs` pins `is_known_word` (made, kite, test, time, hello yes; `ime`, `ubuntu`, `api` no — they came only from the dropped tables), the index (`てst` → test) and `split_words` on `kyouhasystemctl`-style input. `crates/input/tests/old_new_parity.rs` (temporary; it imports `sweet_engine` and T003 deletes it) compares the own composer with `sweet_engine::romaji::Composer` (`kana()` and `pending()` after every key, and after `flush`, on clones too) exhaustively over every key string up to a bound you choose (at least all strings of length ≤ 3 over the letters, digits and `-',.[]/~!?` plus longer strings over a smaller alphabet), and `own_english::{classify, english_word}` with `fluentim_input::{classify, english_word}` over every SCOWL word and a set of mixed runs, allowing a difference only when a spelling of `english.tsv`, `tech_terms.tsv` or `vrchat.tsv` explains it (read those three files with `include_str!` from `crates/engine/src/`), and asserting the parity on everything else.

## Interface contract

- `fluentim_input::kana` (file `crates/input/src/kana.rs`, `pub mod kana` in `crates/input/src/lib.rs`): `#[derive(Clone, Debug, Default)] pub struct Composer` with `pub fn new() -> Composer`, `pub fn push(&mut self, key: char)`, `pub fn push_str(&mut self, keys: &str)`, `pub fn flush(&mut self)`, `pub fn kana(&self) -> &str`, `pub fn pending(&self) -> &str`; every key is lowercased before composition; and `pub fn to_hiragana(keys: &str) -> String` (`Composer::new()`, `push` of every key, `flush`, `kana()`). On every key sequence the four corpora type it gives the same `kana()` and `pending()` after every key and after `flush` as `sweet_engine::romaji::Composer` with the default table.
- `fluentim_input::words` (file `crates/input/src/words.rs`, `pub mod words`): `pub fn is_known_word(word: &str) -> bool` (the lowercased word is a word line of the SCOWL list; nothing else) and `pub fn split_words(raw: &str, reading: &str) -> Vec<(String, String)>` ((reading span, keys) pairs as `sweet_engine::english::split_words` defines them, with the known-span test using only the own SCOWL reading index, built without sweet-engine's bundled-reading exclusion).
- `fluentim_input::own_english` (file `crates/input/src/own_english.rs`, `pub mod own_english`): `pub fn classify(keys: &str) -> WordClass` and `pub fn english_word(run: &str) -> Option<(usize, WordClass)>`, with the same contracts and the same `fluentim_input::WordClass` type as `fluentim_input::{classify, english_word}`, built on `kana` and `words` only (no `sweet_engine`). Until T003, `fluentim_input::{classify, english_word}` stay the old sweet-engine path; T003 makes them the own path and deletes `own_english`.
- SCOWL path: the list lives only at `crates/input/src/english_words.txt`, byte-identical to `crates/engine/src/english_words.txt` at 85b2180 (`git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt`); `crates/engine/src/english_words.txt` does not exist; `crates/engine/src/english.rs` reads it with `include_str!("../../input/src/english_words.txt")`, `crates/engine/build.rs` from `<CARGO_MANIFEST_DIR>/../input/src/english_words.txt`, and `crates/input/src/words.rs` with `include_str!("english_words.txt")`.

## Intent coverage

- SC4

## Acceptance criteria

1. (SC4, N2, E9) The SCOWL list exists only at `crates/input/src/english_words.txt`, byte-identical to the 85b2180 engine copy; sweet-engine (`include_str!`, `build.rs`) and `fluentim_input::words` read that one file; README.md § 英単語の表 and the first line of `assets/licenses/english-words.txt` name the new path and keep Kevin Atkinson's copyright and permission text unchanged; `nix/package.nix` still installs the notice as `share/fluentim/licenses/english-words.txt`; `nix build .#fluentim`, `scripts/check-nix-output.sh`, the offline workspace tests, `CHECK_PRIVACY_SCOPE=generated` privacy and `scripts/check-provenance.sh` pass.
2. (E5) `fluentim_input::kana::Composer` and `to_hiragana` exist with the contract's signatures, contain no `sweet_engine` reference, and `crates/input/tests/kana.rs` (expected values only) passes; `crates/input/tests/old_new_parity.rs` shows `kana()`/`pending()` equal to the old composer after every key and after `flush` over its exhaustive bound, except differences named in `kana.rs` and the Log.
3. `fluentim_input::words` and `fluentim_input::own_english` exist with the contract's signatures, read only the SCOWL list (no `english.tsv`/`tech_terms.tsv`/`vrchat.tsv`, no `sweet_engine`), document that the index has no bundled-reading exclusion, and `crates/input/tests/words.rs` passes (`ime`, `ubuntu`, `api` are not known words; `made`, `test` are); the parity test shows own and old classes equal on every SCOWL word and mixed run except where a dropped-table spelling explains the difference.
4. `InputMachine` and `fluentim_input::{classify, english_word}` behave exactly as before (every existing `crates/input/tests/*.rs` passes unchanged); no IME default changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && test -f crates/input/tests/kana.rs && test -f crates/input/tests/words.rs && test -f crates/input/tests/old_new_parity.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt && ! test -e crates/engine/src/english_words.txt && ! grep -n 'sweet_engine' crates/input/src/kana.rs crates/input/src/words.rs crates/input/src/own_english.rs && grep -qF 'crates/input/src/english_words.txt' README.md && head -n 1 assets/licenses/english-words.txt | grep -qF 'crates/input/src/english_words.txt' && grep -qF 'Copyright 2000-2026 by Kevin Atkinson' assets/licenses/english-words.txt && ! grep -rnF 'crates/engine/src/english_words.txt' README.md assets docs scripts nix crates && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — build_T001 (coder): implemented. SCOWL list moved byte-identical (plain file move, no Git operation; `cmp` against 85b2180 passes) to `crates/input/src/english_words.txt`; `crates/engine/src/english.rs` `WORD_LIST` = `include_str!("../../input/src/english_words.txt")`; `crates/engine/build.rs` reads `<CARGO_MANIFEST_DIR>/../input/src/english_words.txt` with `cargo:rerun-if-changed=../input/src/english_words.txt`; README.md § 英単語の表 and line 1 of `assets/licenses/english-words.txt` name the new path (notice text otherwise unchanged). New `kana.rs` (own composer: table data + BTreeMap prefix lookup, written from the behaviour rules), `words.rs` (SCOWL-only `is_known_word` by binary search, own reading index in a `OnceLock` built at first use with no bundled-reading exclusion, `split_words`, plus extra `pub fn index_word(reading)` used by tests), `own_english.rs`; `english.rs` now holds a private core (`Words` backend + `classify_with`/`english_word_with`) used by the old sweet-engine path (`fluentim_input::{classify, english_word}`, unchanged behaviour) and by `own_english`. `lib.rs` adds only `pub mod kana; pub mod words; pub mod own_english;`; `InputMachine` still uses `sweet_engine::romaji::Composer`.
  Known composer differences (E5): none. `old_new_parity.rs` checks kana()/pending() after every key and flush on clones for all 99,499 strings of length ≤3 over 46 keys (a–z, 0–9, `-',.[]/~!?`), length ≤5 over `kntsyhaiuo'1.,z-` and `nxltwvcqjdfgu`, length ≤4 over `KNtYA0１５,.` (uppercase, full-width digits), and every SCOWL word: all equal, including digit separator, `z` rows and full-width digits.
  Class parity: 1909 SCOWL words and 360 of 5947 mixed runs differ; every one is explained by a dropped-table spelling that is the whole run or the English segment the old/own path cuts (mostly english.tsv `NG`/`LE`-style tails: old `aging` → segment `ng` at 3, own → 0 via SCOWL `aging`). T002 should expect this volume in the report's dropped-table section.
  Note: the own reading index is built at first use (OnceLock), not in build.rs; T003 must warm it outside a judge call if `own_english` becomes the IME path.
  Verify (dispatch_driver.py verify --task-id T001): status pass, exit 0 (not evidence; landing reruns).
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
     Doc-tests fluentim_runtime
     Doc-tests sweet_engine
     Doc-tests sweet_fcitx5
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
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
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  ```
