---
id: T002
title: 評価コマンドに古い合成器・判別と自前のものを並べて比べる等価の報告（--equality）を足し、4 つのコーパスの全打鍵列と 3 表の綴りで測った報告を古い import を外す前にコミットする（DOCS-AUDIT #7・#8 の文書も直す）
wave: 1
deps: [T001]
status: done
agent: build_T002
base: e96851b186a99057626750a9c10e4c31553d55e3
worktree: null
task_branch: null
files:
  - crates/eval/src/equality.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/main.rs
  - crates/eval/tests/equality.rs
  - eval/baseline/composer-equality.txt
  - docs/evaluation.md
---

# T002 — 評価コマンドに古い合成器・判別と自前のものを並べて比べる等価の報告（--equality）を足し、4 つのコーパスの全打鍵列と 3 表の綴りで測った報告を古い import を外す前にコミットする（DOCS-AUDIT #7・#8 の文書も直す）

## Context

SC1: the committed equality report from the evaluation command shows the own composer's readings identical to the old composer's over every keystroke stream of the four corpora (UD Japanese GSD, ITA, AJIMEE-Bench, Mozc), and English/Japanese classes identical except the listed words that came only from the dropped `english.tsv`, `tech_terms.tsv` and `vrchat.tsv`, with the count per table. The owner's rulings fix its scope: E1 "行の最後だけ確かめる" (a reading is the kana of each typed line after its last key and a flush), E2 "切れ目も入れる (推奨)" (classes compared together with the English segment start `english_word` returns), E3 "3 表の綴りを打鍵列として足す (推奨)" (a separate section types every ASCII spelling of the three tables), E4 (both composers side by side in one process, the old composer still deciding the corpus line set, round-trip differences counted, report committed before the old imports go), E5 "コーパスに出る範囲だけ" (corner rows the corpora never type may differ; every known difference is listed). N1: offline from Nix-pinned data, never the user's input log. This report is the wave-1 gate: T003 switches only after it shows zero reading and round-trip differences. Also absorb DOCS-AUDIT #7 and #8 (owner ruling C8 "fix-doc（M007 で文書を直す）(推奨)") in `docs/evaluation.md`.

## Approach

- New mode `fluentim-eval --equality` (`crates/eval/src/equality.rs`; `cli.rs` known option, USAGE alternative `| fluentim-eval --equality [--data <dir>]`, `main.rs` dispatch like `--versus`). It loads no model, no assets and no Mitsume bundle, fetches nothing, reads only the pinned evaluation data directory, and writes the report to stdout (progress on stderr only).
- Old side: `sweet_engine::romaji::Composer` (the composer `keys::round_trip` uses today) and `fluentim_input::{classify, english_word}` (the IME's current class path over sweet-engine). Own side: `fluentim_input::kana::Composer` and `fluentim_input::own_english::{classify, english_word}` (T001). Both run in this one process.
- Corpus keystroke streams = exactly the typed lines the report's `== data ==` section counts (`data_section` in `crates/eval/src/lib.rs`): every non-excluded UD GSD line of the splits in `ud_gsd::SPLITS` order (train, dev, test), every typable ITA line (both files), every AJIMEE item reading built with `corpus::build_line`, plus every Mozc row reading `judge_mozc` would check (`keys::normalize` of rows with a judged command, built the same way). For each line: round-trip old = `keys::round_trip(keys, reading)` (old composer, unchanged — it still decides the corpus line set), round-trip own = the same with the own composer; count lines whose outcome differs. For lines in the old line set, compare the readings line-final (E1: `kana()` after pushing every key one by one and `flush`).
- Class units (E2): for every line in the old line set and every keystroke prefix of it, the trailing run that `InputMachine::english_tail` would pass (the longest suffix of the prefix made of ASCII letters, digits and `-`, advanced to its first letter; skip when empty — the decided-segment cut of `english_tail` needs a judge and is not modelled), compared as `english_word(run)` old vs own (`None` or `(start, class)`). Per-prefix, not line-final, because a canonical corpus line never ends in leftover letters, so line-final runs would never reach the English path (evidence-codebase.md § The eval keystroke generator …). A unit differs in class when presence or class differs, in start when only the start differs.
- Explanation: a differing unit is explained by a dropped-table spelling when that spelling (matched case-insensitively with ` `, `.`, `-`, `_` optional, as sweet-engine's `is_known_word` matched it) equals the run's tail at the old or the own start, or when the reading typing it (letters as keys, through the old composer) occurs in the old reading of the run; list every explaining `<table>:<spelling>`. A unit no spelling explains is `unexplained` (SC1 needs 0). Read the three tables' spellings by table from the engine data (`sweet_engine::dict::{TECH_TERMS, VRCHAT_TERMS}` column 2, `sweet_engine::english::ENGLISH_WORDS` column 1; `#` lines skipped).
- Table spellings section (E3): for each table, every ASCII spelling typed as keys (its ASCII letters, digits and `-` in order; spaces, `.` and `_` dropped), compared as `english_word(keys)` old vs own; list every difference with its table and count per table; a spelling in two tables appears under both.
- Corner cases section (E5): a fixed list of key strings the corpora never type — at least `5.5`, `1,000`, `5。` (typed `5.`), full-width `５．５` style digits, every `z` row (`z/ z. z, zh zj zk zl z- z[ z]`) and `zz`/`zzh` mixes — with old and own `kana()|pending()` after the keys and after `flush`, and `same` or `differs`; include every difference T001's Log names.
- Cost (owner "測り直しは最小限で"): the mode composes every prefix through both composers; parallelise over lines with deterministic output order if needed; log the wall time. Expected a few minutes; if a full run exceeds 30 minutes stop with NEEDS-ORCHESTRATOR (do not narrow the units).
- If the report shows any round-trip or reading difference, or any `unexplained` unit, do not commit it as passing: stop with NEEDS-ORCHESTRATOR naming the first keys — the fix belongs to T001's composer or own classes (outside this task's files).
- Committed report: build `.#eval` from this task's tree and save the unedited stdout of `unshare -rn "$ev/bin/fluentim-eval" --equality` as `eval/baseline/composer-equality.txt` (no tracked `.tsv`, so no privacy allowlist row).
- `crates/eval/tests/equality.rs`: the report format on small inputs (a stub line set and spellings: a reading difference, a round-trip difference, an explained and an unexplained class difference, a start-only difference, counts per table), the usage errors (`--equality` with any option other than `--data` → exit 2), determinism (two renders equal).
- `docs/evaluation.md`: document `--equality` (what is compared, the units, the sections, that it is temporary — it needs sweet-engine's composer and goes with it in T003 — and the committed file). DOCS-AUDIT #7: § 基準との比べ方 says reports with `runtime: own` or `runtime: mitsume` can be rerun (a Mitsume report reruns its recorded args with `--mitsume-assets` from the command line) and only reports with neither line are refused. DOCS-AUDIT #8: § 基準（baseline） lists a third group `mitsume-v1-nano-*` (`runtime: mitsume`, rerunnable with `--compare`) and says the header-less `*-sweep.txt` / `*-versus.txt` summaries (and now `composer-equality.txt`) are not reports and cannot be `--compare`d.
- Do not change `keys::round_trip`, the corpus line set, any report section, any IME default or any committed baseline: `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` stays identical.

## Interface contract

- `fluentim_input::kana` (file `crates/input/src/kana.rs`, `pub mod kana` in `crates/input/src/lib.rs`): `#[derive(Clone, Debug, Default)] pub struct Composer` with `pub fn new() -> Composer`, `pub fn push(&mut self, key: char)`, `pub fn push_str(&mut self, keys: &str)`, `pub fn flush(&mut self)`, `pub fn kana(&self) -> &str`, `pub fn pending(&self) -> &str`; every key is lowercased before composition; and `pub fn to_hiragana(keys: &str) -> String` (`Composer::new()`, `push` of every key, `flush`, `kana()`). On every key sequence the four corpora type it gives the same `kana()` and `pending()` after every key and after `flush` as `sweet_engine::romaji::Composer` with the default table.
- `fluentim_input::own_english` (file `crates/input/src/own_english.rs`, `pub mod own_english`): `pub fn classify(keys: &str) -> WordClass` and `pub fn english_word(run: &str) -> Option<(usize, WordClass)>`, with the same contracts and the same `fluentim_input::WordClass` type as `fluentim_input::{classify, english_word}`, built on `kana` and `words` only (no `sweet_engine`). Until T003, `fluentim_input::{classify, english_word}` stay the old sweet-engine path; T003 makes them the own path and deletes `own_english`.
- Equality report: `fluentim-eval --equality` (only `--data <dir>` may accompany it; any other option is a usage error, exit 2) loads no model and no assets, runs offline, exits 0 when the report is written (whatever it shows) and 1 on a runtime error, and prints to stdout, deterministic byte for byte (no commit, machine or timing line), the sections `== composer equality ==`, `== corpora ==`, `== corpus differences ==`, `== table spellings ==`, `== composer corner cases ==` in this order. `== corpora ==` has one line per corpus in the order `ud-gsd train`, `ud-gsd dev`, `ud-gsd test`, `ita`, `ajimee`, `mozc`: `<corpus>: lines <n>, round-trip old <a>, round-trip own <b>, round-trip differs <d>, reading differs <r>, runs <k>, class differs <x>, start differs <y>`, then exactly one line `total: round-trip differs <d>, reading differs <r>, class differs <x>, start differs <y>, unexplained <z>`. `== corpus differences ==` has one line `by table: english.tsv <a>, tech_terms.tsv <b>, vrchat.tsv <c>, unexplained <z>` and then one tab-separated line per distinct difference `<corpus>\t<run>\told <none|Class@start>\town <none|Class@start>\t<table:spelling,…|unexplained>\t<count>`. `== table spellings ==` has, for `english.tsv`, `tech_terms.tsv`, `vrchat.tsv` in this order, the line `<table>: spellings <n>, class differs <x>, start differs <y>` followed by its tab-separated differences `<spelling>\t<keys>\told <none|Class@start>\town <none|Class@start>`. `== composer corner cases ==` has one tab-separated line per probe `<keys>\told <kana>|<pending>\town <kana>|<pending>\t<same|differs>`. The committed copy is `eval/baseline/composer-equality.txt`, the unedited stdout of `unshare -rn "$ev/bin/fluentim-eval" --equality`; T003 deletes the mode and keeps the file unchanged.

## Intent coverage

- SC1

## Acceptance criteria

1. (SC1, E1, E2, E4, N1) `eval/baseline/composer-equality.txt` is the unedited output of `unshare -rn fluentim-eval --equality` from this task's tree, reproduces byte for byte from the landed tree, and its `total:` line reads `round-trip differs 0, reading differs 0, class differs <x>, start differs <y>, unexplained 0`; every corpus class or start difference is listed with its explaining table spelling and counted per table; the old composer decided the corpus line set (`keys::round_trip` unchanged) and the file is committed while `fluentim-input` / `fluentim-eval` still import sweet-engine.
2. (E3) The `== table spellings ==` section types every ASCII spelling of `english.tsv`, `tech_terms.tsv` and `vrchat.tsv` and lists each class/segment-start difference under its table with a per-table count, reported apart from the corpus results.
3. (E5) The `== composer corner cases ==` section lists the digit-separator, full-width digit and `z`-row probes with old/own results and marks every difference; every difference named in T001's Log appears there.
4. `crates/eval/tests/equality.rs` passes (format, counts, explanation, usage errors exit 2, determinism); `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` stays `compare: identical`.
5. `docs/evaluation.md` documents `--equality` and its committed file, says `runtime: own` and `runtime: mitsume` reports can be rerun by `--compare` (DOCS-AUDIT #7), and lists the `mitsume-v1-nano-*` group and the header-less summaries in § 基準 (DOCS-AUDIT #8).

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test -f crates/eval/tests/equality.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test equality --test keystrokes && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --equality > "$t/eq.txt" && cmp "$t/eq.txt" eval/baseline/composer-equality.txt && grep -Eqx 'total: round-trip differs 0, reading differs 0, class differs [0-9]+, start differs [0-9]+, unexplained 0' eval/baseline/composer-equality.txt && grep -Eqx 'english.tsv: spellings [1-9][0-9]*, class differs [0-9]+, start differs [0-9]+' eval/baseline/composer-equality.txt && grep -Eqx 'tech_terms.tsv: spellings [1-9][0-9]*, class differs [0-9]+, start differs [0-9]+' eval/baseline/composer-equality.txt && grep -Eqx 'vrchat.tsv: spellings [1-9][0-9]*, class differs [0-9]+, start differs [0-9]+' eval/baseline/composer-equality.txt && grep -qx '== composer corner cases ==' eval/baseline/composer-equality.txt && { "$ev/bin/fluentim-eval" --equality --subset full >/dev/null 2>&1; test $? -eq 2; } && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && grep -qF -- '--equality' docs/evaluation.md && grep -qF 'composer-equality.txt' docs/evaluation.md && ! grep -qF '実行し直せるのは `runtime: own` の行がある報告だけです' docs/evaluation.md && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — build_T002 (coder): implemented. New `crates/eval/src/equality.rs` (`fluentim-eval --equality`: old = `sweet_engine::romaji::Composer` + `fluentim_input::{english_word}`, own = `fluentim_input::kana::Composer` + `own_english::english_word`, one process; corpus lines = `data_section`'s lines + Mozc rows `judge_mozc` checks; old round trip decides the line set; line-final readings (E1); per-prefix `english_tail` runs (E2) deduplicated and classified on all CPUs, output order independent of threads; explanation exactly as Approach (tail at old/own start, or the old reading of the spelling's letters inside the run's old reading), every `<table>:<spelling>` listed; table spellings (E3); corner probes `5.5 1,000 5. 5, ５．５ …`, every `z` row, `zz/zzh/zzz`, `n'`, `n1`, each after keys and with a ` flush` line (E5)). `cli.rs`: flag `--equality`, only `--data` may accompany it (else exit 2), USAGE alternative added; `lib.rs` `pub mod equality`; `main.rs` dispatch (exit 0 when written). `crates/eval/tests/equality.rs`: stub sides/lines/tables (reading + round-trip difference, explained and unexplained class difference, start-only difference, per-table counts), run extraction, spelling match, usage errors exit 2, determinism (1 vs 4 threads). `docs/evaluation.md`: usage line, new § M007 equality report, DOCS-AUDIT #7 (§ 基準との比べ方: `runtime: own`/`runtime: mitsume` rerunnable, Mitsume with `--mitsume-assets`), #8 (§ 基準: 3 groups incl. `mitsume-v1-nano-*`, header-less `*-sweep.txt`/`*-versus.txt`/`composer-equality.txt` are not reports).
  Committed report: `.#eval` built from a copy of this task's tree (`nix build path:<copy>#eval`; untracked files are invisible to the git flake, Git index untouched), stdout of `unshare -rn "$ev/bin/fluentim-eval" --equality` saved unedited as `eval/baseline/composer-equality.txt`. Wall time 6.5 s (16 CPUs). Totals: `total: round-trip differs 0, reading differs 0, class differs 5, start differs 1280, unexplained 0`; `by table: english.tsv 1236, tech_terms.tsv 381, vrchat.tsv 0, unexplained 0`; table spellings english.tsv 287 (class 25, start 18), tech_terms.tsv 189 (18, 17), vrchat.tsv 34 (2, 5); corner cases: all `same` (T001 named no difference). Class differences: gui, ide, ime, moe (UD train), debian (Mozc): old Both, own none. Note: the reading rule also lists weak single-letter readings (`tech_terms.tsv:M.2` → m, `C#`/`C++` → c) beside a stronger spelling; no difference is explained by those alone.
  Verify (dispatch_driver.py verify --task-id T002): status pass, exit 0 (not evidence; landing reruns).
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t002-verify' is dirty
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
