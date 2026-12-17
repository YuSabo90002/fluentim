# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-17
Audited HEAD: 40de13406a9d282a6f954d3af846cf8882450ea2
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 189 |
| stale | 13 |
| aspirational | 0 |
| unverifiable | 2 |
| descriptive docs (no testable claims) | 460 |

Worst drift: docs/evaluation.md:816-828 still says Mitsume is used only inside `.#eval` and never enters the installed `.#fluentim` package, but M008 embedded mitsume-engine with ggml into `fluentim.so` and installs mitsume-v1-nano with `english.dat` (`crates/fcitx5/Cargo.toml:16-18`, `nix/package.nix:133-139`), as README.md:27,45 state; the same doc also still tells readers to `--compare` zenz `runtime: own` reports (:269,:312-316,:640), which now exits 1.

Evidence notes: delta audit from prior Audited HEAD 10d82a9 (ancestor of 40de134) over the supplied changed set (149 paths: M008 added `crates/mitsume` and `docs/m008-mitsume.md`, embedded Mitsume in the addon, deleted `crates/dictc` and `crates/runtime`, removed the `converter`/zenz-model keys, `system.dict` and the zenz models, removed `--engine zenz`/`--model`/`--kernel`/`--activations`/`--assets` and the golden section from `fluentim-eval`, added `--adapter ime`/`--slices`/`--ablation`/`--sweep`/`--default-check`, and changed README.md, docs/evaluation.md and docs/walkthrough.md). Every row of the four changed docs (README.md, docs/evaluation.md, docs/m008-mitsume.md, docs/walkthrough.md), every command row and every row whose evidence names a changed path was re-verified at 40de134; only rows outside those conditions carry exactly one `unchanged: ` prefix (already-carried rows copied verbatim). Cheap checks ran only in the supplied sidecar at 40de134: `bash scripts/check-provenance.sh` (exit 0), `bash scripts/check-privacy.sh` (tree, index and every code line `ok`; overall exit 1 only because `cargo tree`/`cargo metadata` need the devShell), `git ls-files`/`git diff`/`grep`/`awk`/`python3` comparisons (e.g. the `DEFAULT_LOG_EXCLUDE` list vs README.md and the walkthrough summary line, the `== default check ==` block vs `eval/baseline/m008-default-check.txt`). Nix builds, workspace tests, the D-Bus harness and eval runs were not run here (owner: 測り直しは最小限で); those claims cite the M008 project Verify (`.project/archive/008-mitsume-conversion/build/verify-ledger.jsonl`, last entry, commit 772fef448f9f4ea3c30355103f6b695066390c55, result pass, exit 0; command list in `.project/archive/008-mitsume-conversion/review/final-gap-1.md`: `nix build .#fluentim`, `check-nix-output.sh`, `nix develop -c bash scripts/check-inference-libs.sh`, `nix build .#mitsume-english-dat --rebuild` + `cmp`, `cargo test --workspace --locked`, `run-dbus-harness.sh`, `check-privacy-test.sh`, `check-privacy.sh`, `check-provenance.sh`, absence greps for dictc/runtime/tables, `--default-check` `cmp`, `--compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical`, the dev-sweep rerun `cmp`, the 23-item carried/dropped loop) and `.project/archive/008-mitsume-conversion/review/FINAL.md` (Overall verdict: pass). `git diff --stat 772fef4 40de134 -- . ':!.project'` is empty (checked), so that product tree is identical to the audited HEAD. Queue items #9, #10 and #11 (fixed by M008 T012: README.md and docs/walkthrough.md now use `KeyBoard`) re-verify as `verified` and leave the remediation queue; their User rulings rows stay verbatim. #1 and #2 persist (both files remain tracked, deferred to M009).

## Doc: .claude/CLAUDE.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "@../AGENTS.md" / "@../WORKFLOW.md" (imports resolve to root files) | structure | verified | unchanged: `AGENTS.md` and `WORKFLOW.md` exist at repo root (`ls` in sidecar at 0f6c977); `.claude/CLAUDE.md:1-2` |

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at 40de134) → `ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない`, `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない` (overall exit 1 only on `cargo tree`/`cargo metadata`, which need the devShell) |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | `crates/log/src/paths.rs:6-14` (`git diff 10d82a9 40de134 -- crates/log` empty, sidecar at 40de134): `$XDG_STATE_HOME/fluentim/log` when absolute, else `$HOME/.local/state/fluentim/log` |
| "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | config | stale | M008 T012 removed the key: `crates/fcitx5/src/config.rs:92-108` (`KEYS` has no zenz key), `:115` (`REMOVED_KEYS = ["converter", concat!("zenz", "_model")]`), `:398-403` (a removed key is ignored with one warning "変換は Mitsume だけです"); README.md:60 and docs/walkthrough.md:363 say the key no longer changes anything. `.github/ISSUE_TEMPLATE/in_app_conversion_report.md:12` |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/runtime・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | stale | `ls crates` (sidecar at 40de134) → engine eval fcitx5 input log mitsume rule; `crates/runtime` and `crates/dictc` were deleted in M008 T012 (M008 project Verify `! test -e crates/dictc && ! test -e crates/runtime` passed); the converter crate `crates/mitsume` is not named. `.github/PULL_REQUEST_TEMPLATE/japanese.md:7` |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "日本語版は PR 作成画面の URL に template=japanese.md を追加すると使えます" | structure | verified | unchanged: `.github/PULL_REQUEST_TEMPLATE/japanese.md` exists (sidecar at 383113d) |
| "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/runtime, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | stale | `ls crates` (sidecar at 40de134) → engine eval fcitx5 input log mitsume rule; `crates/runtime` and `crates/dictc` no longer exist (deleted in M008 T012; M008 project Verify `! test -e crates/dictc && ! test -e crates/runtime` passed). `.github/pull_request_template.md:9` |

## Doc: AGENTS.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Run the first successful interpreter with `-B .gsd-path/status_runtime.py --repo <absolute-root>`" (launcher present in this repo) | config | verified | unchanged: `git ls-files .gsd-path` → `.gsd-path/runtime.json`, `.gsd-path/status_runtime.py` |

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Linux の fcitx5 だけを対象にします … IBus・macOS・Windows・Android には対応しません" | structure | verified | `flake.nix:11` `systems = [ "x86_64-linux" ]`; `ls crates` (40de134) has no android/macos/tsf; `check-privacy.sh` (sidecar at 40de134) → `ok index: 範囲外のクレート・android/・macos/ … に追跡ファイルはない`. README.md:11 |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at 40de134) → `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … の語はない`; Mitsume runs in-process (`crates/fcitx5/src/lib.rs:117-123`, `fluentim_mitsume::ImeJudge::open`). README.md:12 |
| "設定とデータは `$XDG_CONFIG_HOME/fluentim` … `$XDG_DATA_HOME/fluentim` … sweet-ime の … 読みも書きもしない" | config | verified | `crates/engine/src/paths.rs:3-28` (`git diff 10d82a9 40de134 -- crates/engine` empty; `APP_DIR = "fluentim"`); `crates/fcitx5/src/lib.rs:94-109` (`mitsume_paths` uses `paths::data_dir()` + `fluentim/mitsume-v1-nano`). README.md:13 |
| "入力ログは `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）" | config | verified | `crates/log/src/paths.rs:6-14` (`git diff 10d82a9 40de134 -- crates/log` empty). README.md:13 |
| "addon 名・入力メソッド名とも `fluentim`" | config | verified | `crates/fcitx5/data/fluentim-addon.conf.in:2` `Name=fluentim`; `crates/fcitx5/data/fluentim.conf:2,6` (`git diff 10d82a9 40de134 -- crates/fcitx5/data` empty); `scripts/check-nix-output.sh` header names the addon and input method `fluentim`, run in M008 project Verify exit 0 |
| "決定の条件を満たさない保留中の文節 … 「〔 〕」で囲み … 色も独自の窓も使わず" | feature | verified | `crates/input/src/lib.rs:224,226` (`PENDING_OPEN`/`PENDING_CLOSE`); test `crates/input/tests/pending_display.rs`; window check `ok` in `check-privacy.sh` (sidecar at 40de134); M008 project Verify `cargo test --workspace --locked` exit 0 |
| "候補表示中: `Ctrl+J`（変換キーも同じ）で … その範囲の候補（同じ範囲の別表記）が並ぶ。区切りは左右の矢印で変える（巡回では範囲は変わらない。既定の Mitsume の候補はどれも文節と同じ範囲）" | feature | verified | `crates/fcitx5/src/keysym.rs:26` (`HENKAN_MODE = 0xff23`); `crates/fcitx5/cpp/engine.cpp:312-322` (`CommonCandidateList`, `setGlobalCursorIndex`, `setAuxDown`); `crates/mitsume/src/ime.rs:221-224` (every candidate `SpanCandidate { start: sp.start, end: sp.end, … }`), `crates/mitsume/src/judge.rs:225`; harness `candidate range: Right`/`Left` checks (`crates/fcitx5/tests/dbus_harness.py:549-562`) passed in M008 project Verify `run-dbus-harness.sh`. README.md:21 |
| "編集モード: … `BackSpace` で、末尾の文節だけを打ったローマ字に戻して直す" | feature | verified | test `crates/input/tests/edit_mode.rs`; M008 project Verify `cargo test --workspace --locked` exit 0 at 772fef4 (`git diff --stat 772fef4 40de134 -- . ':!.project'` empty) |
| "強制確定: 普段の入力中の `Ctrl+K` で先頭の文節をその場で流す … 確定ログ（左の文脈）を消す" | feature | verified | test `crates/input/tests/forced.rs`; M008 project Verify workspace tests exit 0 at 772fef4 (product tree identical to 40de134) |
| "英日の判別: ローマ字として読み切れない英単語（`test`・`KeyBoard`・`is` など）の直後の Space で … 英単語を打鍵のとおりの大文字小文字で、後ろに半角の空白（U+0020）" | feature | verified | `crates/input/src/words.rs:22` (`include_str!("english_words.txt")`); `grep -xc keyboard crates/input/src/english_words.txt` → 1, `grep -ixc github` → 0 (sidecar at 40de134); tests `crates/input/tests/english_space.rs`, `english_classify.rs`, `english_decided_boundary.rs`; harness check `English + Space (KeyBoard): the commit ends with 'KeyBoard '` (`crates/fcitx5/tests/dbus_harness.py:781-783`); all pass in M008 project Verify. Fixed by M008 T012 (User rulings #9). README.md:24 |
| "入力ログ: … パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM・アプリ名が分からない場面では記録しない" | feature | verified | `crates/fcitx5/src/logging.rs:24-53` and `crates/fcitx5/tests/log_gate.rs` (neither changed since 10d82a9: `git diff --stat 10d82a9 40de134` lists neither); passes in M008 project Verify workspace tests |
| "読点の扱いを `comma = attach\|period` で選べる（既定 `attach`）" | config | verified | `crates/input/src/lib.rs:340` (`attach か period`); `crates/fcitx5/src/config.rs:226` default `Comma::Attach`, `:253-254` labels, `:306` `parse_comma` |
| "組み込みの Mitsume: … 固定した mitsume-engine（mitsume-core と mitsume-ggml、その ggml）を fcitx5 addon に静的に組み込み、mitsume-v1-nano を一緒に入れている。変換器は Mitsume だけ … `sweet-dictc`・`system.dict`・zenz のモデルを消した。固定版のほかの推論ライブラリは入れない（`scripts/check-inference-libs.sh`）" | feature | verified | `crates/fcitx5/Cargo.toml:16-18` (`fluentim-mitsume`); `nix/package.nix:21-26,101,122,126` (mitsume-ggml built and linked); `nix/package.nix:133-134` installs the bundle; `ls crates` → no dictc/runtime; `eval/baseline/m008-default-check.txt` ends `verdict: pass`; M008 project Verify ran `nix develop -c bash scripts/check-inference-libs.sh "$out"` and `check-nix-output.sh` (rejects `system.dict`/`zenz-v3.1-*`, `scripts/check-nix-output.sh:68-73`) exit 0. README.md:27 |
| "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | integration | unverifiable | Route support is fcitx5's frontends; repo proof would be the author's per-route records, but `docs/walkthrough.md` 記録欄 still holds only blank templates (`grep -n '^### 20' docs/walkthrough.md` → none at 40de134). Ruled accept-drift (User rulings #3: records live outside the repo) |
| "設定画面はありません（作らない）。sweet-ime の設定画面・更新確認・外部通信の変換・学習・打ち間違いの補正は外してあります" | feature | verified | `ls crates` (40de134) has no settings/ui/installer; `check-privacy.sh` (sidecar at 40de134) → `ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit … はない` |
| "`nix build .#default        # = .#fluentim`" | command | verified | `flake.nix:35-36` (`fluentim = …package.nix`, `default = fluentim`); M008 project Verify ran `nix build .#fluentim --no-link --print-out-paths` exit 0 at 772fef4 (product tree identical to 40de134) |
| "出力には … `lib/fcitx5/fluentim.so` … `share/fluentim/mitsume-v1-nano/`（… `config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors` … `english.dat` …）… `share/fluentim/licenses/`（… `mitsume-engine.txt`・`mitsume-v1-nano.txt`・`mitsume-single-kanji.txt`・`mitsume-signs.txt`・`ggml.txt`・`dictionary-oss.txt`・`sudachidict.txt`・`english-words.txt`・`sweet-ime.txt`）" | structure | verified | `nix/package.nix:129-139` (nine notices + `installMitsume` + `english.dat`); `scripts/check-nix-output.sh:45-63` required list (same 17 files); M008 project Verify `bash scripts/check-nix-output.sh "$out"` exit 0. README.md:44-46 |
| "辞書は Mitsume の `lexicon.dict` だけです。fluentim は辞書を作りません（`system.dict` と … `sweet-dictc` は M008 で消しました）。zenz のモデルも入れていません" | structure | verified | `nix/package.nix` has no dictc build (`grep -n dictc nix/package.nix` → none); `scripts/check-nix-output.sh:68-73` fails on `system.dict`/`zenz-v3.1-*`/`zenz*.txt`, passed in M008 project Verify; M008 project Verify `! git grep -nE 'sweet[-_]dictc\|crates/dictc' -- crates Cargo.toml nix flake.nix ':!crates/engine'`. README.md:48 |
| "CPU の条件: `fluentim.so` に組み込んだ ggml は、ビルドする機械によらず AVX2・FMA・F16C の命令で作ります（`nix/mitsume.nix` の `ggmlBuild.cflags`）" | config | verified | `nix/mitsume.nix:82-94` (`cflags = "-mavx -mavx2 -mfma -mf16c"`, comment: independent of the build host); `nix/package.nix:126` `env.NIX_CFLAGS_COMPILE = mitsume.ggmlBuild.cflags`. README.md:50 |
| "devShell の中で `bash scripts/check-inference-libs.sh \"$(nix build .#fluentim --no-link --print-out-paths)\"` で確かめられます（`Cargo.lock` と `.#fluentim` の閉包に candle・onnxruntime・llama・tract がなく …）" | command | verified | `scripts/check-inference-libs.sh:1-30` (search space and checks as described); M008 project Verify ran `nix develop -c bash scripts/check-inference-libs.sh "$out"` exit 0 at 772fef4 (product tree identical to 40de134). README.md:52 |
| "fcitx5 の addon に `packages.<system>.fluentim`（または `overlays.default` の `fluentim`）" | config | verified | `flake.nix:35,68-69` (`packages.<system>.fluentim`, `overlays.default`) |
| "key は `threshold_nats`・`strong_nats`・`hold`・… ・`stable_k`・`log`・…・`log_exclude` です" | config | verified | `crates/fcitx5/src/config.rs:92-108` (`KEYS`, same 15 keys in the same order) |
| "保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません" | feature | verified | `crates/fcitx5/src/lib.rs:332-359` (mtime compared per key event, `reload_config`); tests `crates/input/tests/reload.rs`, `crates/fcitx5/tests/config_txt.rs` pass in M008 project Verify |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 1.0・strong 3.0（Mitsume で dev の分割の格子探索 `eval/baseline/m008-mitsume-dev-sweep.txt` が選んだ値）・保留条件すべて有効・`punct = attach`・`comma = attach`）" | config | verified | `crates/fcitx5/src/config.rs:42-55` (`DEFAULT_STABLE_K`, `DEFAULT_HOLD = 3`, `MITSUME_THRESHOLD_NATS = 1.0`, `MITSUME_STRONG_NATS = 3.0`), `:218-227`; `eval/baseline/m008-mitsume-dev-sweep.txt:224` `chosen: threshold-nats 1.0 strong-nats 3.0`; `crates/fcitx5/tests/config_txt.rs:508` `mitsume_defaults_are_the_dev_sweep_choice`. README.md:60 |
| "前の版の `converter` と `zenz_model` は書いてあっても何も変えず、key ごとに fcitx5 のログに 1 行（`config.txt:<行>: key \"<key>\" はもう使われないので無視しました（変換は Mitsume だけです）`）" | feature | verified | `crates/fcitx5/src/config.rs:115` (`REMOVED_KEYS`), `:398-403` (warning text, `continue` without setting); `crates/fcitx5/tests/config_txt.rs:430` `removed_converter_and_zenz_keys_are_ignored_with_one_warning`; harness `removed keys:` checks (`dbus_harness.py:1030-1034`) passed in M008 project Verify |
| "fcitx5 が addon を読み込むときに Mitsume をスレッド数 `min(CPU 数, 8)` で開き … `fluentim: mitsume-v1-nano loaded from <ディレクトリ> (threads: <数>; english.dat: yes\|no)`（見つからなければ `fluentim: mitsume-v1-nano not found` …）" | feature | verified | `crates/mitsume/src/lib.rs:39-45` (`IME_THREADS_MAX = 8`, `available_parallelism().clamp(1, 8)`); `crates/fcitx5/src/lib.rs:117-145` (load line and not-found line); `crates/fcitx5/cpp/engine.cpp:103` (pass keys through when not opened); harness load-line check `dbus_harness.py:319` passed in M008 project Verify |
| "Mitsume には入力の履歴もユーザー辞書も渡さず、打った内容を変換のために保存しません" | feature | verified | `grep -rn 'open_keys\|convert_live\|record_input\|set_history_items\|set_user_lexicon\|add_extra_dict' crates/mitsume/src` (non-comment lines) → none (sidecar at 40de134); `crates/mitsume/tests/ime.rs:577` `repeat_identity` passes in M008 project Verify |
| "知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります" | feature | verified | `crates/fcitx5/src/config.rs:384-416` (`parse_config`: one warning per line, `settings.reset(key)`); `crates/fcitx5/src/lib.rs:342-344` prints each warning |
| "fluentim は config.txt を読むだけで、書きません" | feature | verified | `check-privacy.sh` (sidecar at 40de134) → `ok code: fcitx5 クレート・状態機械・規則のクレートに … ファイルへの書き込みの API の参照はない` |
| "`bash scripts/check-nix-output.sh \"$(nix build --no-link --print-out-paths .#default)\"`" | command | verified | M008 project Verify `bash scripts/check-nix-output.sh "$out"` on `.#fluentim` (= `.#default`, `flake.nix:36`) exit 0 at 772fef4 (product tree identical to 40de134) |
| "出典の記録は `bash scripts/check-provenance.sh` で確かめられます" | command | verified | ran in sidecar at 40de134 → `check-provenance: ok`, exit 0 |
| "置き場がなければ … 0700 のディレクトリとして作ります。日ごとのファイルは 0600" | feature | verified | `crates/log/src/writer.rs:119,130` (`.mode(0o700)`, `.mode(0o600)`; crates/log unchanged since 10d82a9) |
| "グループ・他人に読める権限なら、書かずに … `fluentim: 入力ログ:` で始まる警告を 1 回だけ … git のリポジトリの中 … も書きません" | feature | verified | `crates/log/src/writer.rs:87`; `crates/log/src/paths.rs:21` (`inside_git_repo`); crates/log unchanged since 10d82a9 |
| "ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は … 地方時の日付で（`TZ` に従う）" | feature | verified | `crates/log/src/writer.rs:145-169` (`localtime_r`, `{y:04}-{m:02}-{d:02}.jsonl`; crates/log unchanged since 10d82a9) |
| "どの行も次のキーを持ちます。`v`・`t`・`ctx`・`kind`" / kind table (`boundary`,`flush`,`reselect`,`edit`,`backspace`, causes, triggers, `forced`) | structure | verified | `crates/log/src/lib.rs:24-122` (`FORMAT_VERSION = 1`, `Record`, `Event`, `Cause`, `Trigger::forced`; crates/log unchanged since 10d82a9) |
| "英語の語は既定で文字数だけです … `log_english = on` を書くと、表記と打鍵も残します" | config | verified | `crates/log/src/lib.rs:46-50` (Option fields); `crates/fcitx5/src/config.rs:184` (`LogSettings` default `english: false`) |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (terminals and password managers list) | config | verified | `crates/fcitx5/src/config.rs:120-165`; script comparison of the quoted names at README.md:123-124 with the array → 42 names, identical in order (sidecar at 40de134) |
| "`log_exclude` … 既定に足すだけで、既定は消せません" | config | verified | `crates/fcitx5/src/config.rs:191-200` (`exclusion_list` = defaults + added names not already present) |
| Input-log key table (`log` on, `log_xim`/`log_unknown_apps`/`log_english` off, `on・off・true・false`) | config | verified | `crates/fcitx5/src/config.rs:182-185` (`LogSettings::default`), `:351` (`on_off_flag`) |
| "オフラインの評価コマンド `nix run .#eval`" | command | verified | `flake.nix:60-62` (`apps.eval` → `bin/fluentim-eval`); M008 project Verify ran `nix build .#eval` and `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt` → `compare: identical`, exit 0 at 772fef4 |
| "コミット: `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）… 上流の履歴は取り込んでいません" | status | verified | `scripts/check-provenance.sh` checks single root + Source/Commit/Version lines; run in sidecar at 40de134 → ok |
| "<https://wordlist.aspell.net>（SCOWL、size 35、US）から作った `crates/input/src/english_words.txt`（英日の判別に使います）" | integration | verified | `assets/licenses/english-words.txt:1-2` (file and SCOWL source); `crates/input/src/words.rs:22` (`include_str!("english_words.txt")`). README.md:180 |
| Mitsume pins: engine `2eb502377e1b4fcb04fdd3fa20f801dca2b86772` (Apache-2.0), model `439969321d08f1a198bb0ce77cb933d98b35bd3f` (Apache-2.0, four files unmodified), single-kanji BSD-3-Clause, signs Unicode License v3, ggml `4b326040f9303c302abf1ab9703261be2286b167` (MIT), each notice under `share/fluentim/licenses/` | config | verified | `nix/mitsume.nix:27,30,32,34-35` (revs, URLs); `nix/package.nix:28-48` (`mitsume-v1-nano.txt` notice text), `:135-139` (installs `mitsume-engine.txt` from the engine `LICENSE`, `mitsume-single-kanji.txt`, `mitsume-signs.txt`, `ggml.txt`); `scripts/check-nix-output.sh` checks the notices carry licence texts, passed in M008 project Verify. README.md:184-192 |
| english.dat: built by the pinned `mitsume-english` in the Nix build from the SCOWL list minus comments/blank lines with one count `englishCount` (50), not used by the IME (C9); `nix build .#mitsume-english-dat --rebuild` and the `cmp` against the installed file | feature | verified | `nix/mitsume.nix:101` (`englishCount = 50`), `:128-136` (`grep -v -e '^#' -e '^$' … \| sed 's/$/\t50/'`, `mitsume-english --dictionary lexicon.dict`); `flake.nix:45-46` (`mitsume-english-dat`); `crates/mitsume/tests/ime.rs:558` `english_dat_is_unused`; M008 project Verify ran `nix build .#mitsume-english-dat --rebuild --no-link` and `cmp "$ed/english.dat" "$out/share/fluentim/mitsume-v1-nano/english.dat"` exit 0. README.md:194-198 |
| Mozc OSS 辞書: `lexicon.dict` built by the mitsume-v1-nano authors; `README.txt` of mozc rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a` installed with a Mitsume note as `dictionary-oss.txt` | config | verified | `nix/package.nix:55-75` (`mozcRev = "1527a4cd…"`, `mozcNotice` text "fluentim ships Mitsume's lexicon … builds no" dictionary), `:132` install |
| SudachiDict: Apache-2.0, `sudachidict.txt` with a Mitsume note, fluentim builds no dictionary | config | verified | `assets/licenses/sudachidict.txt` (in changed set; head describes Mitsume's lexicon), `nix/package.nix:131` install; `scripts/check-nix-output.sh` requires the SudachiDict notice to describe Mitsume's lexicon, passed in M008 project Verify |
| "zenz（入れていません）… M008 でパッケージから外しました。`eval/baseline/` の zenz の報告は、読むだけの記録として残しています" | status | verified | `scripts/check-nix-output.sh:68-73` (no zenz model or notice), passed in M008 project Verify; `git ls-files eval/baseline \| grep -c '^eval/baseline/own-'` > 0 (zenz `runtime: own` reports kept); `crates/eval/src/compare.rs:55-56,83` (`ZENZ_REMOVED`: read-only record). README.md:210-212 |
| "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | structure | stale | `git ls-files eval` (sidecar at 40de134) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import; docs/m008-mitsume.md:215-216 says they stay until M009) and 40 `eval/baseline/*.txt`. README.md:216. Ruled fix-code, queued (User rulings #1) |
| "辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません" | structure | verified | `git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'` (sidecar at 40de134) → no output (rc 1); the Mitsume `lexicon.dict`/`model.safetensors` come from `nix/mitsume.nix:36-57` fixed-output fetches |

## Doc: WORKFLOW.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Project installs record the selected runtime in `.gsd-path/runtime.json` and keep a stable launcher at `.gsd-path/status_runtime.py`" | config | verified | unchanged: `git ls-files .gsd-path` → both files; `.gsd-path/runtime.json` `schema gsd-path/runtime/v1`, `version 1.7.1` |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "IME と同じ `InputMachine` と IME の変換器 Mitsume（`fluentim_mitsume::ImeJudge`。`--engine mitsume` を `--adapter` なしで付けたときは M006 の判定）に打鍵を 1 つずつ渡し" | feature | verified | `crates/eval/src/replay.rs:12,61` (`InputMachine`); `crates/eval/src/cli.rs:41-54` (`Adapter::M006` = `MitsumeJudge`, default `Adapter::Ime` = `fluentim_mitsume::ImeJudge`). docs/evaluation.md:3 |
| "前の既定（… `--engine zenz`）は M008 の T011 で評価から消しました。zenz の報告は読むだけの記録です" | feature | verified | `crates/eval/src/cli.rs:20-31,34` (`EngineChoice` has only `Mitsume`; `ZENZ_REMOVED` usage error); `crates/eval/src/compare.rs:55-56,83` (zenz report refused as read-only record); `git diff --stat 10d82a9 40de134 -- crates/eval` shows `crates/eval/src/golden.rs` removed (`ls crates/eval/src` has none). docs/evaluation.md:5 |
| "`nix run .#eval -- --subset reduced`" / "`unshare -rn \"$ev/bin/fluentim-eval\" --subset reduced`" | command | verified | `flake.nix:47-51,60-62`; M008 project Verify ran `nix build .#eval` + `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt` (a rerun of the default `--subset reduced --latency-passes 0` args) → `compare: identical`, exit 0 at 772fef4 (product tree identical to 40de134). docs/evaluation.md:12,20 |
| "評価は x86_64-linux だけで動かします … その対象は M006 で外しました（コマンドも基準のファイルもありません）" | structure | verified | `flake.nix:11` `systems = [ "x86_64-linux" ]`; `nix/eval.nix:77` `platforms = [ "x86_64-linux" ]`, no `FLUENTIM_EVAL_EMULATION`; `git ls-files eval/baseline \| grep -ciE 'aarch64\|qemu'` → 0 (sidecar at 40de134). docs/evaluation.md:23 |
| "使い方の誤りは終了状態 2、実行時の誤りは 1" | feature | verified | `crates/eval/src/main.rs:14` (`error` → `ExitCode::from(1)`), `:39-45` (`cli::parse` error → `ExitCode::from(2)`). docs/evaluation.md:25 |
| Usage lines (`[--engine mitsume] [--adapter ime] … [--quality-threads <n>] … [--curves] [--slices] [--ablation] [--compare <file>]`, the `--sweep --reference` line, `--against …`, `--versus …`, `--composer-check …`, `--default-check …`) | config | verified | `crates/eval/src/cli.rs:11` (`USAGE`: the same six forms, options in the same order; the doc adds the accepted `[--data <dir>]` to the read-only forms). docs/evaluation.md:29-36 |
| `--engine` row: default `mitsume` (= `--adapter ime`), only value `mitsume`, `--engine mitsume` without `--adapter` = M006 adapter, `--engine zenz` usage error exit 2, new `args:` always start `--engine mitsume` | config | verified | `crates/eval/src/cli.rs:13-34` (`EngineChoice::Mitsume` default, `ZENZ_REMOVED`), `:41-54` (`Adapter`); `eval/baseline/m008-mitsume-reduced.txt` `args: --engine mitsume --adapter ime --subset reduced …`. docs/evaluation.md:40 |
| `--quality-threads <n>` (default 1, ≥1 else exit 2, in `args:` after `--threshold-nats` only when not 1, `--compare` reruns reports without it at 1) | config | verified | `crates/eval/src/cli.rs:56-59` (`RECORDED_QUALITY_THREADS = 1`); `crates/eval/tests/mitsume_judge.rs` `quality_threads_is_mitsume_only_and_in_args_unless_one` passes in M008 project Verify; docs/m008-mitsume.md:36 run with `--quality-threads 8`. docs/evaluation.md:44 |
| Threshold defaults: `--adapter ime` → `MITSUME_THRESHOLD_NATS` `1.0` / `MITSUME_STRONG_NATS` `3.0`; M006 adapter → `SWEET_THRESHOLD_NATS` `2.7`; `--strong-nats` with the M006 adapter is a usage error | config | verified | `crates/fcitx5/src/config.rs:48,55,60,64` (1.0, 3.0, 2.7, 1.39), `:372-377` (`converter_thresholds`); `crates/eval/src/cli.rs:62` (`IME_ONLY = ["--strong-nats"]`), `:83-86`. docs/evaluation.md:46-47 |
| "`--hold <h>` … `1` から `4`（`fluentim_rule::check_hold` …）でなければ使い方の誤り（終了状態 2）"; default `Settings::default()` `hold` `3` | config | verified | `crates/eval/src/cli.rs:108-112` (`ime_hold` = `sweet_fcitx5::Settings::default().input.rule.hold`); `crates/rule/src/values.rs:7-14` (`HOLD_MAX = 4`, `check_hold`). docs/evaluation.md:48 |
| "`dev` は `--subset full` とだけ使える（ほかは使い方の誤り、終了状態 2）" | feature | verified | `grep -n 'typing-split dev needs --subset full' crates/eval/src/cli.rs` → present (UsageError → `main.rs:44` exit 2); `crates/eval/tests/sweep.rs` exercises dev runs in M008 project Verify. docs/evaluation.md:49 |
| "`--mitsume-assets <dir>` … `default_bundle_dir()` … `--adapter ime` のときは … `FLUENTIM_EVAL_MITSUME_IME_DIR` … `args:` には入らない" | config | verified | `nix/eval.nix:64,66` (`FLUENTIM_EVAL_MITSUME_DIR = "${mitsume.bundle}"`, `FLUENTIM_EVAL_MITSUME_IME_DIR = "${fluentim}/share/fluentim/mitsume-v1-nano"`); `crates/eval/src/mitsume.rs` `default_bundle_dir`/`default_ime_bundle_dir`. docs/evaluation.md:51 |
| `--adapter ime` row (`ImeJudge` judges quality, slices, ablation and latency; M006 adapter reproduces earlier reports without `--adapter` in `args:`) | feature | verified | `crates/eval/src/cli.rs:41-54`; `crates/eval/src/compare.rs:80-96` (`rerun_options` keeps a report's adapter); M008 wave-5 review `.project/archive/008-mitsume-conversion/review/wave-5.cycle1.md:24` observed `compare: identical` for `m008-mitsume-reduced.txt` (ime) and `mitsume-v1-nano-x86_64-reduced.txt` (M006). docs/evaluation.md:52 |
| "`--curves` … M006 の判定だけ（`--adapter ime` とは使えない）… `args:` の最後に ` --curves` が付く" | feature | verified | `crates/eval/tests/cutoff_curves.rs` (in M008 project Verify workspace tests); baseline `eval/baseline/mitsume-v1-nano-curves.txt:15` args end ` --curves`; docs/m008-mitsume.md:120 (`--curves` with no `--engine` is a usage error). docs/evaluation.md:53 |
| `--slices` / `--ablation` flags (append ` --slices`, ` --ablation` to `args:`; report unchanged without them) | feature | verified | `eval/baseline/m008-mitsume.txt:15` args end `--slices --ablation`; `crates/eval/tests/slices.rs` `slices_and_ablation_flags_end_the_args`, `crates/eval/tests/ablation.rs` pass in M008 project Verify. docs/evaluation.md:54-55 |
| `--sweep`・`--reference` row (both together, needs `--typing-split dev`, refuses `--compare`/`--curves`/`--slices`/`--ablation`/nonzero `--latency-passes`, exit 1 on `chosen: none`) | feature | verified | `crates/eval/src/sweep.rs:16-37,95-98`; `crates/eval/tests/sweep.rs` `sweep_arguments_and_usage_errors` passes in M008 project Verify; the sweep rerun in M008 project Verify `cmp` equal to `eval/baseline/m008-mitsume-dev-sweep.txt`. docs/evaluation.md:56 |
| "`--against`… 3 つのどれかが欠けるか、`--data` 以外のオプションと一緒に使うと使い方の誤り" / "`--versus`… `--report` が欠けるか … 使い方の誤り … M008 の T011 の後も使える" / "`--composer-check` … ほかのオプション（`--data` も）と一緒に使うと使い方の誤り" | feature | verified | `crates/eval/src/cli.rs` read-only forms (`USAGE` at `:11` lists them without data-path options); `crates/eval/tests/against.rs`, `versus.rs`, `composer_check.rs` pass in M008 project Verify; `--versus` reads only report files (`crates/eval/src/versus.rs`). docs/evaluation.md:58-60 |
| "`-h`・`--help` で使い方を出します" / "`--opt=value` … 同じオプションを 2 回書くと後のほうが効きます" | feature | verified | `crates/eval/src/main.rs:47-49` (prints `USAGE` on `Command::Help`); `crates/eval/src/cli.rs` `split_once('=')` in the argument loop; tests in `crates/eval/tests/mitsume_judge.rs` pass in M008 project Verify. docs/evaluation.md:62 |
| "`--runtime`・`--score-delta` は M005 で消し、… `--model`・`--kernel`・`--activations`・`--assets` … は M008 の T011 で消したので、今は知らないオプション（使い方の誤り、終了状態 2）です。`--engine zenz` も使い方の誤り" | feature | verified | `crates/eval/src/cli.rs:11` `USAGE` has none of them; `:34` `ZENZ_REMOVED`; `grep -n '"--model"\|"--kernel"\|"--activations"\|"--assets"' crates/eval/src/cli.rs` → no accepted option (sidecar at 40de134). docs/evaluation.md:64 |
| Subset table (`reduced` 15 / 50 / 100; `smoke` ITA recitation 10 / 5 / 10) | config | verified | `crates/eval/src/subset.rs:10-23` (`REDUCED_UD_GSD_TEST = 15`, `REDUCED_AJIMEE = 50`, `REDUCED_MOZC = 100`, `SMOKE_* = 10/5/10`, `SMOKE_ITA = 10`). docs/evaluation.md:68-74 |
| Section order (`header`,`data`,`typing`,`conversion`,`distributions`,`slices`,`ablation`,`curves`,`golden`/`mitsume`,`latency`); reports made after T011 are all `runtime: mitsume` without `golden` | structure | verified | `grep -n '^== ' eval/baseline/m008-mitsume.txt` → header,data,typing,conversion,distributions,slices,ablation,mitsume,latency; `eval/baseline/own-x86_64-xsmall-curves.txt` → …,distributions,curves,golden; `crates/eval/src/lib.rs:335-378`. docs/evaluation.md:78 |
| "`commit: <rev>` … `self.rev`、なければ `self.dirtyRev`、なければ `unknown`" | config | verified | `flake.nix:31`; `nix/eval.nix:62` (`FLUENTIM_EVAL_COMMIT = rev`). docs/evaluation.md:89 |
| "`emulation: none` … 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`）。M006 でエミュレーションの実行を外したので、今はいつも `none`" | config | verified | `crates/eval/src/machine.rs:22-24`; `nix/eval.nix` sets no `FLUENTIM_EVAL_EMULATION`. docs/evaluation.md:93 |
| `header` zenz rows (`feature path:` = `Kernel::label()` `avx2`/`scalar`; `runtime: own`; `model: zenz-v3.1-xsmall` / `small (uncalibrated)`) read as the format of the read-only zenz records (docs/evaluation.md:78 "下の `golden`・`header` の zenz の行の説明は、読むだけの記録の zenz の報告を読むためのもの") | structure | verified | `eval/baseline/own-x86_64-xsmall.txt:6-9` (`feature path: avx2`, `runtime: own`, `model: zenz-v3.1-xsmall`); `eval/baseline/own-x86_64-small.txt` `model: zenz-v3.1-small (uncalibrated)`; `git show 10d82a9:crates/runtime/src/kernel.rs` labels. docs/evaluation.md:92-95 |
| "`runtime: mitsume`・`model: mitsume-v1-nano` … `mitsume engine:`・`mitsume model revision:`・`mitsume backend:` が続き" | structure | verified | `crates/eval/src/lib.rs:79-83`; `eval/baseline/m008-mitsume.txt` header lines. docs/evaluation.md:97 |
| `args:` row (`--kernel` then ` --activations`; threshold suffix when not `3.0 / 1.39`; ` --hold <h>` when not 3; ` --typing-split dev` last) as the format of recorded zenz `args:` | config | verified | `eval/baseline/own-x86_64-xsmall.txt:12` `args: --model xsmall … --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39`; `eval/baseline/own-x86_64-xsmall-hold1.txt` args end `--hold 1`; `crates/eval/src/compare.rs:1-20` reads these as read-only records. docs/evaluation.md:98 |
| "`keystroke lines: <n>, round-trip failures: <n>` … IME の composer（M007 の T003 からは自前の `fluentim_input::kana::Composer`）" | feature | verified | `crates/eval/src/keys.rs:11-13` (`use fluentim_input::kana::Composer`). docs/evaluation.md:107 |
| "`length-bound holds: <n>`（自前のランタイムの報告だけ。節の最後の行）… `n_positions`（1024）… `Scored::TooLong`" | feature | stale | Contradicted by docs/evaluation.md:166 (`--adapter ime` reports end `== typing ==` with `length-bound holds:`) and by `eval/baseline/m008-mitsume.txt:66`, `m008-mitsume-reduced.txt:66` (`length-bound holds: 0` in `runtime: mitsume` reports); `crates/eval/src/typing.rs:170-174`, `crates/eval/src/lib.rs:378`; the own runtime (`crates/runtime`) was deleted in M008 T012. docs/evaluation.md:122 |
| golden section (`score calls`, `too-long calls`, `score-dump hash` FNV-1a, `cold-prefill hash`) and "そのテストと `== golden ==` を出すコードは … M008 の T011 で消しました" | structure | verified | `git show 10d82a9:crates/eval/src/golden.rs` (FNV-1a offset `0xcbf29ce484222325`, prime `0x100000001b3`); `crates/eval/src/golden.rs` and `crates/eval/tests/golden_bits.rs` absent at 40de134 (`ls`); `eval/baseline/own-x86_64-xsmall.txt` keeps its `== golden ==` section. docs/evaluation.md:144-153 |
| `### mitsume` lines (`adapter: ime` first for `--adapter ime`, `convert calls`, `english.dat: not used` / `english.dat: sha256 …\|none`, `quality threads: <n>`, `result hash`) | structure | verified | `crates/eval/src/lib.rs:280-288` (M006 section), `:360` (`--adapter ime` section starting `adapter: ime`); `eval/baseline/m008-mitsume.txt` `== mitsume ==` lines. docs/evaluation.md:157-166 |
| "`peak resident memory` … `/proc/self/status` の `VmHWM`" | feature | verified | `crates/eval/src/memory.rs:1-21`; `eval/baseline/m008-mitsume.txt` has it inside `== latency ==`. docs/evaluation.md:179 |
| latency: "自前のランタイムは `--threads` 個のスレッドで計算します（`threads:` の行はその数）" | feature | stale | The own runtime was deleted in M008 T012 (`ls crates` → no `runtime`); latency passes now run Mitsume at `--threads` (docs/evaluation.md:43 "遅延の回の Mitsume のスレッドの数にもなる"; `eval/baseline/m008-mitsume.txt` `== latency ==` `threads: 8`). docs/evaluation.md:174 |
| "同じなら `compare: identical` を出して終了状態 0、違えば … 終了状態 1"; "実行し直せるのは `runtime: mitsume` の行がある報告だけ … `runtime: own` の報告 … 終了状態 1" | feature | verified | `crates/eval/src/main.rs:19-37`; `crates/eval/src/compare.rs:55-56,61-66,80-83` (`ZENZ_REMOVED`, `ensure_own`, `is_mitsume`). docs/evaluation.md:187 |
| `--against` output lines and "`verdict: not worse` なら終了状態 0、`worse` なら 1" | feature | verified | `crates/eval/src/against.rs:7-13,111-120`; `crates/eval/src/main.rs` `--against` arm returns 1 unless pass. docs/evaluation.md:195-207 |
| `--versus` output lines (10 metrics, `mitsume-v1-nano not worse on every metric`, `source:` line), E4 rule, exit 0 even on `no` | feature | verified | `crates/eval/src/versus.rs`; `eval/baseline/mitsume-v1-nano-versus.txt` has the same 12 lines; `crates/eval/tests/versus.rs` passes in M008 project Verify. docs/evaluation.md:215-233 |
| "`--composer-check` … 3 つの報告のファイルに出ている行を読んで比べるだけです。何も実行せず、モデルも読みません" and output lines / rules | feature | verified | `crates/eval/src/composer_check.rs`; `crates/eval/tests/composer_check.rs` passes in M008 project Verify; `eval/baseline/own-x86_64-xsmall-m007-check.txt` has the documented 10-line layout. docs/evaluation.md:242-262 |
| "`\"$ev/bin/fluentim-eval\" --composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt`" | command | verified | Reads files only (`crates/eval/src/composer_check.rs`, still built at 40de134); M007 project Verify `cmp` of this output with `eval/baseline/own-x86_64-xsmall-m007-check.txt` passed at c0e6108; the three files are unchanged since (`git diff --stat 10d82a9 40de134 -- eval/baseline/own-x86_64-xsmall.txt eval/baseline/own-x86_64-xsmall-m007-old.txt eval/baseline/own-x86_64-xsmall-m007.txt` empty) and `crates/eval/tests/composer_check.rs` passes in M008 project Verify. docs/evaluation.md:239 |
| "`nix run .#eval -- --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt`" | command | verified | Reads files only (`crates/eval/src/versus.rs`); both files and `eval/baseline/mitsume-v1-nano-versus.txt` unchanged since 10d82a9; M007 project Verify `cmp` of this output passed at c0e6108; `crates/eval/tests/versus.rs` passes in M008 project Verify. docs/evaluation.md:212 |
| "`eval/baseline/` の報告は … 採点器で 3 つに分かれます" — "**自前のランタイムの基準**（`runtime: own`）… `--compare` で実行し直して比べられます" (also :312-316 "自前のランタイムの報告と比べるときは `--compare` を使います" with `--compare eval/baseline/own-x86_64-xsmall-reduced.txt`) | feature | stale | `crates/eval/src/compare.rs:55-56,80-83`: a `runtime: own` report fails `--compare` with `ZENZ_REMOVED` (exit 1, `main.rs:34`); docs/evaluation.md:187 and :230 say the same. docs/evaluation.md:269,312-316 |
| "測った環境: … `17a6e12` … `-dirty` … AMD Ryzen 7 9800X3D" (M004 sweet-zenz records) | status | verified | headers of `eval/baseline/x86_64-xsmall.txt`, `x86_64-small.txt`, `x86_64-xsmall-reduced.txt` → `commit: 17a6e12f39b3…-dirty`, `machine: AMD Ryzen 7 9800X3D 8-Core Processor` (files unchanged since 10d82a9). docs/evaluation.md:282 |
| Own hashes: f32 reduced `bfceb4f8fd0daa2f`, f32 smoke `1fcb198368c457a5`, int8 reduced `4c396d84eb45a662`, int8 smoke `d5cbd696b3cc708f`; cold-prefill equal | status | verified | `grep '^score-dump hash\|^cold-prefill hash' eval/baseline/own-x86_64-xsmall-reduced.txt eval/baseline/own-x86_64-xsmall-smoke-f32.txt eval/baseline/own-x86_64-xsmall-reduced-int8.txt eval/baseline/own-x86_64-xsmall-smoke.txt` → the four values, each pair equal (files unchanged since 10d82a9). docs/evaluation.md:318-330 |
| `own-x86_64-xsmall.txt`: "6.83 %・72.62 %・34.425・135/184" and "`judgment p95: 60.46 ms`"; `x86_64-xsmall-remeasured.txt` `66.80 ms`; `own-x86_64-xsmall-f32.txt` `96.09 ms` | status | verified | `grep` in `eval/baseline/own-x86_64-xsmall.txt` (`wrong-commit rate: 6.83%`, `hold rate: 72.62%`, `mean 34.425`, `135/184`, `judgment p95: 60.46 ms`), `x86_64-xsmall-remeasured.txt` (`66.80 ms`), `own-x86_64-xsmall-f32.txt` (`96.09 ms`); files unchanged since 10d82a9. docs/evaluation.md:327-335 |
| "`chosen: threshold_nats 2.7 strong_nats 1.39 (selected on the test split)`" and the test-split sweep table | status | verified | `eval/baseline/own-x86_64-xsmall-test-sweep.txt` rows 3.0 … 2.7 and last line identical to docs/evaluation.md:412-420,331 (file unchanged since 10d82a9) |
| score-delta block (`scored candidates: 598461`, `nonzero deltas: 598460`, `min -5.257 … max 4.216`, `abs delta: p50 0.038, p95 0.156, max 5.257`) | status | verified | `eval/baseline/own-xsmall-score-delta.txt` `== score delta ==` section, identical lines. docs/evaluation.md:629-634 |
| int8 description ("`INT8_GROUP = 8`", AVX-512 VNNI `vpdpbusd`, AVX-VNNI/AVX2) as the record of M005 T004 | feature | verified | `git show 10d82a9:crates/runtime/src/model.rs` (`INT8_GROUP: usize = 8`), `git show 10d82a9:crates/runtime/src/kernel.rs` (`vpdpbusd` / AVX-VNNI / AVX2 paths); the section is framed as what M005 T004 did (docs/evaluation.md:351). docs/evaluation.md:355-359 |
| "M005 の T005 で、自前のランタイムを既定にしました … IME の既定の閾値（`sweet_fcitx5::Settings::default()`）を … `2.7 / 1.39` にしました" (record) | status | verified | `.project/archive/005-own-runtime/review/FINAL.md` (SC met); `crates/fcitx5/src/config.rs:60,64` keep those as `SWEET_THRESHOLD_NATS`/`SWEET_STRONG_NATS` ("the own runtime's recorded re-calibration"). docs/evaluation.md:613 |
| hold sweep files (`own-x86_64-xsmall-hold1.txt`/`-hold2.txt` args end `--hold 1`/`2`; `-hold-sweep.txt` one row per `hold`) | structure | verified | `eval/baseline/own-x86_64-xsmall-hold1.txt:12`, `-hold2.txt:12`; `-hold-sweep.txt` rows for hold 1, 2, 3 (files unchanged since 10d82a9). docs/evaluation.md:427-441 |
| curves line formats and fixed grids (`margin` 14 points incl. `2.7`, `gap` 20 points, `marginal` 14 points `0.05`…`1.0`) in `crates/eval/src/cutoff.rs` | config | verified | `crates/eval/src/cutoff.rs:45-47` (`GAP_GRID`, 20 values), `:51` (`MARGINAL_GRID`, 14 values); `margin` grid now only in the zenz records (`eval/baseline/own-x86_64-xsmall-curves.txt` has 14 `margin` lines incl. `margin 2.7`). docs/evaluation.md:454-456 |
| "`attn_marginal` … `fluentim_eval::cutoff::match_marginals` … 合う辺がない文節の確信度は 0 … `unmatched` に数えます" | feature | verified | `crates/eval/src/cutoff.rs:14-16` (module docs: unmatched confidence 0, always held), `match_marginals`; tests `crates/eval/tests/cutoff_marginal.rs` pass in M008 project Verify. docs/evaluation.md:459 |
| inference reuse (`JudgeCache` keyed on all call inputs, per-line table, bit-identical to fresh replay `crates/eval/tests/cutoff_curves.rs`, stderr `fluentim-eval: curves: <n> inference calls, <h> reused`) | feature | verified | `crates/eval/src/cutoff.rs` (`JudgeCache`, `replay_configs`); `crates/eval/tests/cutoff_curves.rs` and `crates/eval/tests/ablation.rs` pass in M008 project Verify. docs/evaluation.md:461-468 |
| Curves and versus baseline files (`mitsume-v1-nano-dev-curves.txt`, `-dev-sweep.txt` `chosen:` 2.0, `-dev.txt`, `-curves.txt`, `own-x86_64-xsmall-curves.txt`, `-curves-reduced.txt`, `mitsume-v1-nano-x86_64.txt` with `--threshold-nats 2.0`) | structure | verified | `git ls-files eval/baseline` (sidecar at 40de134) lists all; `eval/baseline/mitsume-v1-nano-x86_64.txt:15` args `--engine mitsume --subset full … --threshold-nats 2.0`; `mitsume-v1-nano-dev-sweep.txt` `chosen:` 2.0 (files unchanged since 10d82a9). docs/evaluation.md:470-510 |
| "`unshare -rn \"$ev/bin/fluentim-eval\" --compare eval/baseline/mitsume-v1-nano-x86_64.txt`" | command | verified | M006-adapter rerun path kept (`crates/eval/src/compare.rs:80-96`; `crates/eval/src/cli.rs:41-46`); M008 wave-5 review `.project/archive/008-mitsume-conversion/review/wave-5.cycle1.md:24` observed `compare: identical` for the same-adapter `mitsume-v1-nano-x86_64-reduced.txt` after T011/T012; full rerun not repeated here (cost constraint). docs/evaluation.md:507 |
| "`--equality` のモードは、M007 の T003 で … 消しました … 知らないオプションとして使い方の誤り（終了状態 2）"; `composer-equality.txt` kept as a record | feature | verified | `grep -n -- '--equality' crates/eval/src/cli.rs` → none (sidecar at 40de134); `eval/baseline/composer-equality.txt` tracked and unchanged since 10d82a9. docs/evaluation.md:514-534 |
| `GitHub` table-spellings line (`GitHub	GitHub	old English@0	own English@5`) and the test/harness swap `GitHub` → `KeyBoard` | structure | verified | `grep -n 'GitHub' eval/baseline/composer-equality.txt` → the quoted line; `crates/fcitx5/tests/dbus_harness.py:781-783` (`KeyBoard`); `crates/input/tests/english_space.rs` uses `KeyBoard`. docs/evaluation.md:538-544 |
| M007 files table, back-to-back times and check output block (4 differing lines, `9f1421d1cce4bf95` → `69fabefe03c6c067`, `+0.16%`, `verdict: pass`) | status | verified | `eval/baseline/own-x86_64-xsmall-m007-check.txt` identical to docs/evaluation.md:582-592; `.project/archive/007-own-composer-english/tasks/` T004 Log times (files unchanged since 10d82a9). docs/evaluation.md:555-597 |
| Dropped-table effect totals (`class differs 5`, `start differs 1280`, `unexplained 0`, `english.tsv 1236`, `tech_terms.tsv 381`, `vrchat.tsv 0`) | status | verified | `eval/baseline/composer-equality.txt` `== corpora ==` totals (file unchanged since 10d82a9). docs/evaluation.md:601-609 |
| "`nix run .#eval -- --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt`" → `verdict: not worse` | command | verified | Reads files only (`crates/eval/src/against.rs`, still built); M005 project Verify ran this `--against` with exit 0; the three files unchanged since 10d82a9 and the printed block at docs/evaluation.md:617-625 matches their lines (`6.83%` vs `6.88%`, `72.62%` vs `73.42%`, `34.425` vs `34.800`, `73.37%`, `60.46 ms` vs `66.80 ms`). docs/evaluation.md:615 |
| "M008 の T006 で足しました。… 付けないときの報告は前とバイト単位で同じです（`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` と … は `compare: identical` のまま）" | command | stale | Since M008 T011 `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` (a `runtime: own` zenz report) exits 1 with `ZENZ_REMOVED` (`crates/eval/src/compare.rs:55-56,83`; docs/evaluation.md:187,230 say so). The `mitsume-v1-nano-x86_64-reduced.txt` half still holds (wave-5 review :24). docs/evaluation.md:640 |
| `--slices` definitions: `context-bearing exact match`, `slice <名前>` lines, now only five (`numbers`・`english-spellings`・`long-vowels`・`katakana`・`width`), the ten sweet-engine-data rows kept only in the T009 reports | feature | verified | `crates/eval/src/slices.rs:40` (`SLICES` = the five), `:55-59` (rules: ASCII/full-width/kanji digits, Latin, ー, U+30A1–U+30FA, full-width alnum); `grep -n include_str crates/eval/src` → none; `eval/baseline/m008-mitsume.txt:103-117` has all 15 names. docs/evaluation.md:646-673 |
| `--ablation` (four rows `homophones`・`reselected`・`disagreement`・`unknown_word` `off: wrong-commit rate …`; reuse bit-identical, `crates/eval/tests/ablation.rs`) | feature | verified | `eval/baseline/m008-mitsume.txt:119-122` (four lines in that order and format); `crates/eval/tests/ablation.rs` passes in M008 project Verify. docs/evaluation.md:675-679 |
| `--sweep` grid (`GAP_GRID` 20 × `STRONG_GRID` 11 `0.25 … 3.0`), output lines (`command:`, `rule:`, `reference …`, per point, `chosen:`), byte-identical rerun | feature | verified | `crates/eval/src/sweep.rs:37` (`STRONG_GRID` values as quoted), `:95-98`; `eval/baseline/m008-mitsume-dev-sweep.txt:1-2,224` (`command:`, `rule:` text identical, `chosen:`); M008 project Verify reran the `command:` args and `cmp` equal. docs/evaluation.md:681-698 |
| "`a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && unshare -rn \"$ev/bin/fluentim-eval\" $a \| cmp - eval/baseline/m008-mitsume-dev-sweep.txt`" | command | verified | M008 project Verify ran the same (`a=$(sed …)`, `unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt`) exit 0 at 772fef4 (product tree identical to 40de134). docs/evaluation.md:710-711 |
| "`\"$ev/bin/fluentim-eval\" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > eval/baseline/m008-default-check.txt`" | command | verified | M008 project Verify ran this `--default-check` and `cmp` equal to `eval/baseline/m008-default-check.txt`, `grep -qx 'verdict: pass'`, exit 0 at 772fef4. docs/evaluation.md:718 |
| `--default-check` output lines, zero-tolerance rules, `n/a`, integer hundredths, exit 0/1, error on mismatched `seed:`/`subset:`/split, reads `x86_64-xsmall.txt` | feature | verified | `crates/eval/src/default_check.rs:42,61,141,214`; `eval/baseline/m008-default-check.txt` has the 13 lines in the documented order; `crates/eval/tests/default_check.rs` passes in M008 project Verify. docs/evaluation.md:714-746 |
| M008 T008/T009/T010 file tables (`m008-previous-dev.txt`, `m008-mitsume-dev-sweep.txt`, `m008-previous.txt`, `m008-mitsume.txt`, `m008-default-check.txt`, `m008-mitsume-reduced.txt` with `args: --engine mitsume --adapter ime --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0`) | structure | verified | `git ls-files eval/baseline/m008-*` → the seven files; `eval/baseline/m008-previous.txt:12`, `m008-mitsume.txt:15` args as documented; `eval/baseline/m008-mitsume-reduced.txt` args line identical to the quote. docs/evaluation.md:700-775 |
| "`unshare -rn \"$ev/bin/fluentim-eval\" --compare eval/baseline/m008-mitsume-reduced.txt    # compare: identical`" | command | verified | M008 project Verify `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt \| grep -qx 'compare: identical'` exit 0 at 772fef4. docs/evaluation.md:772,795 |
| "IME: `config.txt` に何も書かないときは `converter = mitsume` … `converter = sweet` は前の既定（sweet-engine と zenz、閾値 2.7・1.39）で、その経路を消すまでの一時的なものです" (also :46 "IME の `converter = sweet` の既定") | config | stale | `converter` is no longer a key: `crates/fcitx5/src/config.rs:92-108` (`KEYS`), `:115` (`REMOVED_KEYS`), `:398-403` (ignored with a warning); `SWEET_THRESHOLD_NATS` is "Not used by the IME since M008 T012" (`config.rs:57-64`). docs/evaluation.md:762 and :46 |
| T011 removal list (`--engine zenz`, `--model`/`--kernel`/`--activations`/`--assets`, golden, own-runtime dependency, `FLUENTIM_EVAL_ASSETS_DIR`, ten slice rows) and read-only record list | feature | verified | `crates/eval/src/cli.rs:11,34`; `nix/eval.nix` has no `FLUENTIM_EVAL_ASSETS_DIR` (`grep -c FLUENTIM_EVAL_ASSETS nix/eval.nix` → 0), keeps `FLUENTIM_EVAL_MITSUME_IME_DIR` (`:66`); `grep -n fluentim-runtime crates/eval/Cargo.toml` → none; `crates/eval/src/slices.rs:40`. docs/evaluation.md:777-800 |
| Data pins table (UD GSD `33e7310…`, AJIMEE `401666c…`, Mozc `2b9916d…`, ITA `994844b…`) | config | verified | `nix/eval-data.nix:16,21,37,46` (`git diff 10d82a9 40de134 -- nix/eval-data.nix` empty). docs/evaluation.md:809-812 |
| "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | structure | stale | `git ls-files eval` (sidecar at 40de134) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import) and `eval/baseline/*.txt` (documented in this same doc). docs/evaluation.md:814. Ruled fix-code, queued (User rulings #2) |
| "確かめた読み（`checked`）は、GSD Path のコーダーのエージェント `build_t001`（Claude）が 2026-12-11 に本文だけから書いたもの … 人がすべての行を手で確かめたものではありません" | status | verified | `eval/ud-gsd-reading-sample.tsv:6` → "Checked by the GSD Path coder agent (build_t001, Claude …)" (file unchanged since 10d82a9). docs/evaluation.md:814 |
| "Mitsume（評価だけ）… どれも評価のコマンド（`.#eval`）の中だけで使い、IME・C ABI・インストールするパッケージには入りません（`.#fluentim` には入らない）"; `english.dat` "取得も使用もしない" | integration | stale | M008 embedded Mitsume in the IME: `crates/fcitx5/Cargo.toml:16-18` (`fluentim-mitsume`), `nix/package.nix:133-139` installs the bundle, `english.dat` and the Mitsume notices into `.#fluentim`; `nix/eval.nix:66` `FLUENTIM_EVAL_MITSUME_IME_DIR` uses `${fluentim}/share/fluentim/mitsume-v1-nano` (with `english.dat`); contradicts README.md:27,45 and docs/evaluation.md:162. docs/evaluation.md:816-828 |
| Mitsume pins table (engine `2eb50237…`, ggml `4b326040…`, weights revision `43996932…` with per-file SHA-256; licences Apache-2.0 / BSD-3-Clause / Unicode License v3 / MIT) | config | verified | `nix/mitsume.nix:27-57` (`engineRev`, ggml comment, `modelRev`, `modelHashes`, `fetchurl` per file); licence files installed from the engine source (`nix/package.nix:135-139`). docs/evaluation.md:820-827 |
| "重みは F16 のまま（固定したコミットの既定）で動かします。Mitsume の作者は、学習データから AJIMEE-Bench の項目を … 除いたと書いています" | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:12` backend `direct-cpu(avx2-f16c,f16)`; `crates/eval/src/conversion.rs:42` `AJIMEE_CAVEAT_MITSUME` (author reports removing AJIMEE items by 12-character match). docs/evaluation.md:830 |
| "評価のコード（`crates/eval`）は fluentim が書いたもので、sweet-ime・sweet-cli から写していません。ライセンスは … MIT" | status | verified | `git log --diff-filter=A --format=%h -- crates/eval/Cargo.toml` → b16a8fb (M004 T001); import tree `git ls-tree e9c02ca crates/` has no eval; `crates/eval/Cargo.toml` license MIT (workspace). docs/evaluation.md:832 |

## Doc: docs/m006-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "この milestone では IME の既定（変換器・採点器・閾値・`hold`）を何も変えていません" | status | verified | `git diff --quiet fc458b1 383113d -- crates/fcitx5 crates/input crates/rule crates/runtime crates/engine` → exit 0 (sidecar at 40de134); `nix/package.nix` diff over the same range only adds the Mitsume `cargoOutputHashes` import. docs/m006-mitsume.md:3,161 |
| Comparison conditions: same `machine: AMD Ryzen 7 9800X3D 8-Core Processor`, `full`, seed `20261211`, UD GSD test 328 lines; verdict file `eval/baseline/mitsume-v1-nano-versus.txt` | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-x86_64.txt:4,13-14,58` and `eval/baseline/own-x86_64-xsmall.txt:4` same machine line, seed, subset, `corpus: ud-gsd test, lines: 328`; versus file present and reproduced by M007 project Verify `cmp`. docs/m006-mitsume.md:9 |
| "このファイルは M005 の T004（コミット `0f58828`、2026-12-13）で … 測ったもので、この milestone の実行ではありません" | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `git log --format='%h %ad' -- eval/baseline/own-x86_64-xsmall.txt` → only `0f58828 2026-12-13 T004: …`. docs/m006-mitsume.md:11 |
| "zenz の経路は M006 で変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です" (and "zenz-v3.1-xsmall（今の IME の変換器）") | command | stale | Since M008 T011/T012 the zenz path is gone: `--compare` on that `runtime: own` report exits 1 with `ZENZ_REMOVED` (`crates/eval/src/compare.rs:55-56,83`), and the IME converter is Mitsume (`crates/fcitx5/src/lib.rs:117-145`). True when written (M007 project Verify passed it at c0e6108). docs/m006-mitsume.md:9,11,78 |
| Mitsume run args `--engine mitsume --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 2.0`, `quality threads: 1`, latency measured 2026-12-16 after the owner confirmed a quiet machine | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-x86_64.txt:15,103`; `git log` → 2d4bc4b 2026-12-16; `.project/archive/006-prefix-cutoff/tasks/T006-versus-latency-outcome.md` Log (2026-12-16 quiet-host answer quoted verbatim, run 05:11:25–05:17:08 JST). docs/m006-mitsume.md:12-13 |
| Result table: ajimee 90.76 % (167/184) vs 73.37 % (135/184); mozc oss 88.89 % (272/306) vs 77.45 % (237/306); regression 78.16 % (68/87) vs 72.41 % (63/87); total 86.51 % (340/393) vs 76.34 % (300/393); wrong 1.81 % vs 6.83 %; hold 71.64 % vs 72.62 %; keystrokes 16.040 vs 34.425; p50 3.25 vs 12.94 ms; p95 16.55 vs 60.46 ms; RSS 308 vs 865 MiB; all `not worse: yes` | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-versus.txt` lines 2-11 identical values and verdicts; counts from `mitsume-v1-nano-x86_64.txt:68,85,89,93` and `own-x86_64-xsmall.txt:66,83,87,91,108`; FINAL SC2/SC5 met. docs/m006-mitsume.md:20-30 |
| "`--versus` の最後の行は `mitsume-v1-nano not worse on every metric: yes`" | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-versus.txt:12`. docs/m006-mitsume.md:32 |
| "Mitsume は文節を細かく切り（`segments: 120570`、zenz は `60852`）… `implicit flushes: 1495`、zenz は `732`" | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-x86_64.txt:60,95`; `eval/baseline/own-x86_64-xsmall.txt:57,93`. docs/m006-mitsume.md:37 |
| Per-pass p95 16.66 / 16.49 / 16.53 ms vs 60.52 / 60.29 / 60.63 ms; `judgments` 45213 vs 42885; `cpus: 0-7` | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-x86_64.txt:108-114`; `eval/baseline/own-x86_64-xsmall.txt:106-107,110-112`. docs/m006-mitsume.md:40 |
| Conditions: feature paths `avx+avx2+f16c+fma` / `avx2`; AJIMEE 184 judged; Mozc 393 judged; engine/model pins; backend string `pruner(ggml-cpu(1t)+direct(avx2)) \| lm.shared(bidir=false, direct-cpu(avx2-f16c,f16))`; `english.dat: not used` | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/mitsume-v1-nano-x86_64.txt:6,10-12,67,71,102`; `eval/baseline/own-x86_64-xsmall.txt:6`. docs/m006-mitsume.md:44-47 |
| "Mitsume の報告は `--compare` でもう一度実行し、比べる部分 … がバイト単位で同じでした（`compare: identical`）" | command | verified | M006 record: `.project/archive/006-prefix-cutoff/review/FINAL.md` SC1 (second run byte-identical) met; M007 project Verify reran `--compare eval/baseline/mitsume-v1-nano-x86_64.txt` → `compare: identical` at c0e6108; M006-adapter rerun still supported (`crates/eval/src/compare.rs:80-96`), wave-5 review of M008 (`.project/archive/008-mitsume-conversion/review/wave-5.cycle1.md:24`) observed `compare: identical` for `mitsume-v1-nano-x86_64-reduced.txt`. docs/m006-mitsume.md:48,175 |
| Author-published values (nano AJIMEE 90.0 %, AJIMEE v2 628 items 76.43 %, Intel p50 8.1 ms), source owner memo § 2 | integration | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md:21-33` (§ 2: 90.0 %, Intel p50 8.1 ms, v2 628 問 76.43 %); Hugging Face model card at revision 4399693 lines 26,70 state 90.0 %, Intel p50 8.1 ms, 76.43 % on 628-item AJIMEE v2. docs/m006-mitsume.md:52-58 |
| hold rule description (`fluentim_rule::flush_count`, IME `hold` 3) and M005 test sweep 73.44 % → 71.31 % for 3.0 → 2.5 | feature | verified | `crates/rule/src/rule.rs:146` (`flush_count(ready, right_done, hold)`, sidecar at 40de134); `crates/fcitx5/src/config.rs:44` `DEFAULT_HOLD = 3`; `eval/baseline/own-x86_64-xsmall-test-sweep.txt` rows 3.0 (73.44 %) and 2.5 (71.31 %). docs/m006-mitsume.md:66 |
| hold table (hold 1: 7.02 %, 67/328 (20.43 %), 61.76 %, 16.911/14.000/35.000, 955; hold 2: 7.24 %, 61/328 (18.60 %), 67.91 %, 25.565/23.000/43.000, 842; hold 3: 6.83 %, 50/328 (15.24 %), 72.62 %, 34.425/32.000/52.000, 732) | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) `eval/baseline/own-x86_64-xsmall-hold1.txt:57-62`, `-hold2.txt:57-62`, `own-x86_64-xsmall.txt:57-62`; same values in `own-x86_64-xsmall-hold-sweep.txt`; all three `ajimee exact match: 135/184`. docs/m006-mitsume.md:72-78 |
| Derived hold figures (8.6〜8.9 keystrokes per step; 0.192 for 3.0→2.5; 45〜46×; 10.86 pt vs 2.13 pt, about 5×) | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) arithmetic on the files above: 34.425−25.565 = 8.860, 25.565−16.911 = 8.654; 34.711−34.519 = 0.192 (test-sweep); 8.654/0.192 = 45.1, 8.860/0.192 = 46.1; 72.62−61.76 = 10.86; 73.44−71.31 = 2.13; 10.86/2.13 = 5.1. docs/m006-mitsume.md:82-84 |
| Operating point: `GAP_GRID` (20 points), zenz dev 69.39 % / 6.19 % / 35.747, chosen `2.0` (dev 63.82 %), next point `2.25` = 70.41 %, dev report 2.84 % / 63.82 % = `gap 2.0:` | status | verified | `crates/eval/src/cutoff.rs:45-47` (20 values incl. 2.0, 2.25; sidecar at 40de134); `eval/baseline/own-x86_64-xsmall-dev-m006.txt:58,60,62`; `eval/baseline/mitsume-v1-nano-dev-sweep.txt` (2.0 feasible yes 63.82 %, 2.25 feasible no 70.41 %, `chosen:` line verbatim); `mitsume-v1-nano-dev.txt:61,63`; `mitsume-v1-nano-dev-curves.txt:109`. docs/m006-mitsume.md:92-98 |
| Curves inputs: `margin` from `own-x86_64-xsmall-curves.txt`, `gap`/`marginal` from `mitsume-v1-nano-curves.txt` (`--threshold-nats 2.0 --curves`); run-threshold lines equal `== typing ==` (71.64 % / 1.81 %, 72.62 % / 6.83 %) | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) args `mitsume-v1-nano-curves.txt:15`, `own-x86_64-xsmall-curves.txt:12`; `gap 2.0: hold rate 71.64%, wrong-commit rate 1.81%` and `margin 2.7: hold rate 72.62%, wrong-commit rate 6.83%` in the curves sections; T005 Verify checked these equalities (ledger 2d43bac). docs/m006-mitsume.md:108-114 |
| Curves result table (14 rows of `margin` / `gap` / `marginal` hold / wrong values) | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) script comparison of every cell of docs/m006-mitsume.md:120-133 against the `margin`/`gap`/`marginal` lines of `eval/baseline/own-x86_64-xsmall-curves.txt` and `eval/baseline/mitsume-v1-nano-curves.txt` → 0 mismatches (42 cells) |
| "`marginal` の `unmatched` はすべての点で 0 でした（たとえば `marginal 0.5` で `unmatched 0/112306`）" | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) every `marginal` line of `eval/baseline/mitsume-v1-nano-curves.txt` ends `unmatched 0/…`; `marginal 0.5: … unmatched 0/112306`. docs/m006-mitsume.md:137 |
| W(H) table (70 %: 6.78 / 1.85 / 2.84; 72.62 %: 6.78 / 1.81 / 2.72; 80 %: 6.20 / 1.67 / 2.53; 90 %: 6.20 / 1.14 / 1.47) and conclusion that `gap` separates best, `marginal` worse than `gap` | status | verified | (files unchanged since 10d82a9: `git diff --stat 10d82a9 40de134` over them is empty) recomputed W(H) = min wrong-commit rate over points with hold ≤ H from both curves files → identical 12 values; `gap` lowest at every H. docs/m006-mitsume.md:147-158 |
| Mitsume API facts: `attn_marginal` (`PrunedDag.attn_marginals`), `Conversion::fused_marginals()`, `Conversion::pruned_dag()`, C API `mitsume_conversion_pruned_dag`; eval does not read `last_timing` or `fused_marginals` | integration | verified | pinned store path `…-mitsume-engine-2eb5023/crates/mitsume-core/src/engine.rs:370,375` (`pruned_dag`, `fused_marginals`), `lm_plan.rs:1108` (`attn_marginals`), `crates/mitsume-ffi/include/mitsume.h:268` (engine rev unchanged, `nix/mitsume.nix:30`); `grep -rn 'last_timing\|fused_marginals' crates/eval/src crates/mitsume/src` (non-comment) → none (sidecar at 40de134). docs/m006-mitsume.md:165,173,176 |
| Determinism: `result hash: 6e2b304ff2bdd10d`; two Mitsume engines converting at the same time in one process do not repeat, so tests run them in turn | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:104`; `crates/mitsume/tests/judge.rs:26` doc comment ("at the same time in one process do not give repeatable bits"; moved from `crates/eval/tests/mitsume_judge.rs` in M008 T004). docs/m006-mitsume.md:175 |

## Doc: docs/m008-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| Crate `fluentim-mitsume` (`crates/mitsume`) wraps the pinned mitsume-engine (`2eb502377e1b4fcb04fdd3fa20f801dca2b86772`); `Mitsume`, `Converted`, `MitsumeSegment`, judge in `fluentim_mitsume::judge`; eval re-exports `fluentim_eval::mitsume` / `mitsume_judge` | structure | verified | `ls crates/mitsume/src` → `ime.rs judge.rs lib.rs`; `Cargo.toml:3` workspace member `crates/mitsume`; `nix/mitsume.nix:30` `engineRev`; `crates/eval/src/mitsume.rs`, `crates/eval/src/mitsume_judge.rs` exist. docs/m008-mitsume.md:7 |
| "このクレートが呼ぶのは `GgmlRuntime::open` と … `GgmlRuntime::convert` だけです。`open_keys`・`convert_live`・`record_input`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`commit` は呼びません" | feature | verified | `grep -rn 'open_keys\|convert_live\|record_input\|set_history_items\|set_user_lexicon\|add_extra_dict' crates/mitsume/src` (non-comment lines) → none (sidecar at 40de134). docs/m008-mitsume.md:9,22,56 |
| English path verified by `crates/mitsume/tests/stretch.rs` (`kyouhatest`, `KeyBoard` between kana stretches, leading `GitHub`) | feature | verified | `crates/mitsume/tests/stretch.rs` exists (in changed set) and passes in M008 project Verify `cargo test --workspace --locked` exit 0 at 772fef4. docs/m008-mitsume.md:15-20 |
| "IME の Mitsume のスレッドの数は `fluentim_mitsume::ime_threads()`: `std::thread::available_parallelism()` を `1..=8` に収めたもの（わからないときは 1）"; repeat test `crates/mitsume/tests/repeat.rs` | feature | verified | `crates/mitsume/src/lib.rs:39-45`; `crates/mitsume/tests/repeat.rs` passes in M008 project Verify. docs/m008-mitsume.md:26-29 |
| quality threads 1 vs 8 equal: `result hash: 0dfff88400b45175` in `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` | status | verified | `grep -n 'result hash' eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` → `0dfff88400b45175`; M008 wave-5 review `.project/archive/008-mitsume-conversion/review/wave-5.cycle1.md:35` (quality-threads-8 hash equals the file's hash). docs/m008-mitsume.md:33-36 |
| unknown-word signal: `MitsumeSegment.unknown`; test `unknown_word_signal`; `unknown` not in `result hash` | feature | verified | `crates/mitsume/tests/engine.rs:143` (`fn unknown_word_signal`), passes in M008 project Verify. docs/m008-mitsume.md:41-45 |
| "今の `MitsumeJudge` の `SegmentView.unknown` は M006 のまま `false` です" | feature | verified | `crates/mitsume/src/judge.rs:220-225` (`unknown: false`). docs/m008-mitsume.md:46 |
| "`converter = mitsume` の IME は `fluentim_mitsume::ImeJudge` … で判定します。既定の変換器は `sweet` のままです" (T005 section; also :98 "既定の変換器（`sweet`）の場面はどれも変えていません") | status | stale | Present-tense T005 status superseded later in the same doc (:105, :128): the IME has no `converter` key (`crates/fcitx5/src/config.rs:92-108,115`) and converts only with Mitsume (`crates/fcitx5/src/lib.rs:117-145`). docs/m008-mitsume.md:50,98 |
| Fixed spans, English spellings, hold conditions, length bound (`pruner.max_tokens` 256 → 253; `length_bound_at_the_boundary`), `repeat_identity`, `take_calls`/`hasher` | feature | verified | `crates/mitsume/src/ime.rs:45,99-108` (pruner `max_tokens`), `:74` `CARRY_UNKNOWN_WORD`; `crates/mitsume/tests/ime.rs:475` `length_bound_at_the_boundary`, `:577` `repeat_identity`; pass in M008 project Verify. docs/m008-mitsume.md:52-57 |
| unknown_word dropped: ablation report args and `wrong-commit rate: 3.06%` vs `unknown_word off: … 3.05%, hold rate 64.83%, … 17.298`; `homophones off` line; `CARRY_UNKNOWN_WORD` is `false` | status | verified | `eval/baseline/m008-mitsume-dev-ablation.txt:15` (args identical), `:61` (`wrong-commit rate: 3.06%`), `:102` (`homophones off: … 3.06%, … 64.85%, … 17.297`), `:105` (`unknown_word off: … 3.05%, … 64.83%, … 17.298`); `crates/mitsume/src/ime.rs:74` `CARRY_UNKNOWN_WORD: bool = false`. docs/m008-mitsume.md:61-68 |
| Threshold re-fit: reference `m008-previous-dev.txt` (6.19 % / 69.39 % / 35.747); sweep command, `rule:` line, 220 grid points, `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)`, point lines for 1.0/3.0 and 2.0/1.39 | status | verified | `eval/baseline/m008-previous-dev.txt:58,60,62`; `eval/baseline/m008-mitsume-dev-sweep.txt:1` (`command:` with the documented args), `:2` (`rule:` verbatim), `:58`, `:97`, `:224` (lines verbatim); `crates/eval/src/sweep.rs:37` (11 strong values) × `cutoff.rs:45` (20). docs/m008-mitsume.md:72-84 |
| "`crates/fcitx5/src/config.rs` の `MITSUME_THRESHOLD_NATS` を 1.0、`MITSUME_STRONG_NATS` を 3.0 にしました … `mitsume_defaults_are_the_dev_sweep_choice`" | config | verified | `crates/fcitx5/src/config.rs:48,55`; `crates/fcitx5/tests/config_txt.rs:508`. docs/m008-mitsume.md:85 |
| "動かし直し方: `a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && unshare -rn \"$ev/bin/fluentim-eval\" $a \| cmp - eval/baseline/m008-mitsume-dev-sweep.txt`" | command | verified | M008 project Verify ran the same rerun and `cmp` equal, exit 0 at 772fef4 (product tree identical to 40de134). docs/m008-mitsume.md:86 |
| "english.dat in the IME: unused" (`ImeJudge` never reads it; test `english_dat_is_unused`) | feature | verified | `crates/mitsume/tests/ime.rs:558` `english_dat_is_unused` passes in M008 project Verify; M008 project Verify `grep -qx 'english.dat in the IME: unused' docs/m008-mitsume.md`. docs/m008-mitsume.md:90-94 |
| N5 tables: harness and test changes (load line `fluentim: mitsume-v1-nano loaded from … (threads: <n>; english.dat: yes)`, (1a) no zenz/system.dict lines, `DEFAULT_SUMMARY` without the removed keys, (10) `removed keys:`, (18) `candidate range: Right`/`Left`, (28)/(L7) `kyouhatest`; `config_txt.rs` renamed tests; deleted `crates/rule/tests/engine_model.rs` etc., `crates/runtime/tests/*`, `crates/dictc`) | structure | verified | `crates/fcitx5/tests/dbus_harness.py:319,326-329,549-562,1030-1034`; `crates/fcitx5/tests/config_txt.rs:334` (`m008_log_keys_follow_stable_k_in_order`), `:430`, `:508`; `crates/fcitx5/tests/worker.rs:534` (`the_judge_is_mitsume`); `ls crates/rule/tests` → logic.rs punct.rs rule_core.rs stable.rs values.rs (no engine_model/english_model/length_hold/scorer_seam); `crates/runtime`, `crates/dictc` absent (sidecar at 40de134). docs/m008-mitsume.md:96-152 |
| "Mitsume の候補はどれも文節と同じ範囲（`crates/mitsume/src/judge.rs:225`）" | feature | verified | `crates/mitsume/src/judge.rs:225` (`SpanCandidate { start, end, surface }` for every alternative); `crates/mitsume/src/ime.rs:224`. docs/m008-mitsume.md:125 |
| T009 measurement table (commands, JST times `22:17:26–22:47:31`, `22:47:31–22:54:34`) and owner confirmation | status | verified | `eval/baseline/m008-previous.txt:12` and `eval/baseline/m008-mitsume.txt:15` `args:` match the documented commands; `.project/archive/008-mitsume-conversion/review/FINAL.md` SC1 observed the same times and owner quote. docs/m008-mitsume.md:154-164 |
| `== default check ==` block (13 lines, `verdict: pass`) | status | verified | `diff` of docs/m008-mitsume.md:171-183 with the `== default check ==` block of `eval/baseline/m008-default-check.txt` → identical (sidecar at 40de134). docs/m008-mitsume.md:170-184 |
| Per-pass p95 (60.05 / 59.92 / 59.74 ms; 13.97 / 13.96 / 14.01 ms), `lines with a wrong commit` 72/328 (21.95 %) vs 50/328 (15.24 %), `implicit flushes` 2579 vs 732, `judgments` 16157 vs 14295, RSS 1513 vs 757 MiB | status | verified | `eval/baseline/m008-mitsume.txt:59,60,62,136-138`; `eval/baseline/m008-previous.txt:56,57,59,132-134`; `eval/baseline/m008-default-check.txt` peak memory line. docs/m008-mitsume.md:186-188 |
| Carried/dropped list (23 items with their effects: homophones +0.04 pt / −0.21 pt / +0.007; disagreement +0.17 / −8.15 / +0.911; unknown_word and reselected +0.00; 15 slice lines with ajimee/mozc counts) | status | verified | `eval/baseline/m008-mitsume.txt:103-122` and `eval/baseline/m008-previous.txt:100-119` (every quoted slice and ablation value matches; differences recomputed); M008 project Verify's loop found a `carried —`/`dropped —` line for all 23 names. docs/m008-mitsume.md:194-216 |
| "eval/everyday.tsv … eval/newwords.tsv: dropped — … no reader in the evaluation or the IME (… the file itself stays until M009 …)" | status | verified | `git ls-files eval/everyday.tsv eval/newwords.tsv` → both tracked; M008 project Verify `! git grep -nE '… eval/(everyday\|newwords)\.tsv' -- crates nix flake.nix ':!crates/engine'` (non-comment) passed. docs/m008-mitsume.md:215-216 |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'   # 何も出なければよい`" | command | verified | ran in sidecar at 40de134 → no output (rc 1) |
| "`bash scripts/check-nix-output.sh \"$out\"  # exit 0 ならよい`" / "`bin/` がないこと" / "`share/fluentim/mitsume-v1-nano/` に `config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors`・`english.dat` … `system.dict` と `zenz-v3.1-*` がないこと" | command | verified | `scripts/check-nix-output.sh:45-73` (required bundle files, no `$out/bin`, no `system.dict`/`zenz-v3.1-*`); M008 project Verify `bash scripts/check-nix-output.sh "$out"` exit 0 at 772fef4 (product tree identical to 40de134). docs/walkthrough.md:41 |
| "取得するのは mitsume-engine（ggml を含む）、mitsume-v1-nano、Mozc OSS の使用許諾の表示、crate です。辞書は Mitsume の `lexicon.dict` をそのまま入れ、fluentim は辞書を作りません" | feature | verified | `nix/mitsume.nix:43-57` (engine `fetchgit`, model `fetchurl`); `nix/package.nix:55-75` (Mozc `README.txt` fetch for the notice), `:101` (`cargoOutputHashes`), no dictc build. docs/walkthrough.md:44 |
| "`inputs.fluentim.url = \"github:YuSabo90002/fluentim\";`" | integration | verified | `git remote -v` (sidecar at 40de134, shared repository config) → `origin https://github.com/YuSabo90002/fluentim.git`. docs/walkthrough.md:53 |
| "`fluentim: mitsume-v1-nano loaded from <out>/share/fluentim/mitsume-v1-nano (threads: <数>; english.dat: yes)`" and "`threads:` は Mitsume を開いたスレッド数（`min(CPU 数, 8)`）… zenz のモデルや `system.dict` の行は出ません" | feature | verified | `crates/fcitx5/src/lib.rs:117-145`; `crates/mitsume/src/lib.rs:39-45`; harness (1)/(1a) checks `dbus_harness.py:319,326-329` passed in M008 project Verify. docs/walkthrough.md:115-118 |
| Henkan works like Ctrl+J; machine check "`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（keysym 0xFF23）" | feature | verified | `crates/fcitx5/src/keysym.rs:26` `HENKAN_MODE = 0xff23`; `crates/fcitx5/tests/keysym.rs` exists; workspace tests and D-Bus harness exit 0 in M008 project Verify |
| "巡回しても下の欄の範囲は変わらない（既定の Mitsume の候補はどれも文節と同じ範囲）。区切りは … 左右の矢印で変える" | feature | verified | `crates/mitsume/src/ime.rs:221-224`, `crates/mitsume/src/judge.rs:225`; harness `candidate range: Right`/`Left` (`dbus_harness.py:549-562`) passed in M008 project Verify. docs/walkthrough.md:166,418 |
| "候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し" | feature | verified | `crates/fcitx5/cpp/engine.cpp:344,348` (`kReanchorDelayUsec = 100 * 1000`) |
| "ローマ字の変換の後に英字が残る綴り（`test`・`KeyBoard`・`is` など）は英語" and the manual scene "大文字を含む英単語 \| `KeyBoard` の後に Space \| 本文に打鍵のとおりの `KeyBoard ` が入る" (step 4, 記録欄 rows) | feature | verified | `grep -xc keyboard crates/input/src/english_words.txt` → 1 (SCOWL word, typed with capitals); `crates/input/tests/english_space.rs` (`KeyBoard`) passes in M008 project Verify. Fixed by M008 T012 (User rulings #10). docs/walkthrough.md:435,443,475,799,809 |
| D-Bus harness English scene "`KeyBoard` ＋Space で、確定文字列が `KeyBoard ` で終わり、preedit が空" | feature | verified | `crates/fcitx5/tests/dbus_harness.py:781-783` (types `KeyBoard`, expects a commit ending `KeyBoard `); harness passed in M008 project Verify. Fixed by M008 T012 (User rulings #11). docs/walkthrough.md:663 |
| "上限 4000 バイトの手前なので" | config | verified | `crates/input/src/lib.rs:221` `PREEDIT_MAX_BYTES = 4000` |
| "単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）が固定しています" | structure | verified | both files exist (`ls crates/input/tests` at 40de134) |
| config.txt syntax (first `=`, trim, `#` comments, later line wins, missing key → default) | config | verified | `crates/fcitx5/src/config.rs:384-416` (`split_once('#')`, `split_once('=')`, `trim`, sequential `set`) |
| Key table ranges/defaults (`threshold_nats` default `1.0`, `strong_nats` `3.0`, `hold` 1〜4 default 3, `stable_k` ≥1 default 1, `punct` attach/count, `comma` attach/period) | config | verified | `crates/fcitx5/src/config.rs:42-55,218-227`; `crates/rule/src/values.rs:7-14` (`HOLD_MAX = 4`). docs/walkthrough.md:350-362 |
| "`right_context` は key ではありません"; "前の版の `converter` と `zenz_model` は M008 で消しました。… key ごとにログに 1 行出ます（例 `fluentim: config.txt:1: key \"converter\" はもう使われないので無視しました（変換は Mitsume だけです）`）" | config | verified | absent from `KEYS` (`crates/fcitx5/src/config.rs:92-108`); `:115` `REMOVED_KEYS`, `:398-403` warning text, `:361-364` `show_key` quotes the key; `crates/fcitx5/src/lib.rs:342-344` prefixes `fluentim: `. docs/walkthrough.md:363 |
| Summary log line "`fluentim: config: threshold_nats = 1.0, strong_nats = 3.0, hold = 3, … stable_k = 1, log = on, … log_exclude = foot,…`" | feature | verified | `crates/fcitx5/src/lib.rs:345`; `Settings::summary` (`crates/fcitx5/src/config.rs:271`, keys in `KEYS` order); script check: the quoted `log_exclude` list equals `DEFAULT_LOG_EXCLUDE` (42 names, same order; sidecar at 40de134); `config_txt.rs` `DEFAULT_SUMMARY` test passes in M008 project Verify. docs/walkthrough.md:373 |
| Error examples "`config.txt:2: 知らない key \"foo\" を無視しました`", "`key \"hold\" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`", "`… key \"comma\" … attach か period でなければなりません（\"both\"）`" | feature | verified | `crates/fcitx5/src/config.rs:405-412` (`知らない key`, `の値が不正なので既定値 {d} にしました: {e}`); `crates/rule/src/values.rs:14`; `crates/input/src/lib.rs:340` |
| Step 7: "前の版の `converter = sweet` を書いて保存し、次の打鍵でログに `converter` を無視した 1 行が出て、何も読み込まず" | feature | verified | `crates/fcitx5/src/config.rs:398-403` (ignored, no setting changed); harness (10) `removed keys:` checks (`dbus_harness.py:1030-1034`) passed in M008 project Verify. docs/walkthrough.md:400 |
| "`FLUENTIM_MITSUME`（ディレクトリ）で指定できます"; "ログに `fluentim: mitsume-v1-nano not found`" | config | verified | `crates/fcitx5/src/lib.rs:91-97` (`FLUENTIM_MITSUME` first in `mitsume_paths`), `:142` (`not found` line). docs/walkthrough.md:689 |
| "fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけ" | structure | verified | `crates/fcitx5/cpp/engine.cpp:319` |
| "`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API …はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り …` の 2 行が `ok`" | command | verified | ran in sidecar at 40de134: both lines `ok` (overall exit 1 only on `cargo tree`/`cargo metadata`, which need the devShell); M008 project Verify ran `nix develop -c bash scripts/check-privacy.sh` exit 0 |
| "`CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml`" | command | verified | not re-run here (cost constraint); M008 project Verify ran `FLUENTIM_TEST_ASSETS=… FLUENTIM_TEST_MITSUME=… FLUENTIM_TEST_MITSUME_IME=… CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` (covers the fcitx5 crate) exit 0 at 772fef4 (product tree identical to 40de134) |
| "`CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh \"$out\"`" | command | verified | M008 project Verify `.project/archive/008-mitsume-conversion/build/verify-ledger.jsonl` (last entry, commit 772fef4, result pass, exit 0; `git diff --stat 772fef4 40de134 -- . ':!.project'` empty) ran `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` |
| Harness checks: load line exactly once with no zenz/`system.dict` line; `removed keys:`; `candidate range: Left`/`Right` | feature | verified | `crates/fcitx5/tests/dbus_harness.py:319,326-329,549-562,1030-1034`; harness passed in M008 project Verify. docs/walkthrough.md:627,638,645 |
| "`run-dbus-harness.sh` が `fcitx5 did not start` で止まる" | feature | verified | `crates/fcitx5/tests/dbus_harness.py:142` `sys.exit("fcitx5 did not start")` (sidecar at 40de134) |
| "置き場が 0700 … `YYYY-MM-DD.jsonl` が 0600"; "`fluentim: 入力ログ:` で始まる警告が 1 回だけ" | feature | verified | `crates/log/src/writer.rs:87,119,130,149-169` (crates/log unchanged since 10d82a9) |
| "`log = maybe` … `key \"log\" の値が不正なので既定値 on にしました: on・off・true・false のどれかでなければなりません（\"maybe\"）`" | feature | verified | `crates/fcitx5/src/config.rs:351` (`on_off_flag`), `:408-411` (reset + warning text) |
| 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | status | unverifiable | `docs/walkthrough.md:697-836` 記録欄 contains only blank templates; `grep -n '^### 20' docs/walkthrough.md` → none at 40de134. Ruled accept-drift (User rulings #6: records live outside the repo) |

## Descriptive docs

- .claude/agents/gsd-advisor-researcher.md
- .claude/agents/gsd-ai-researcher.md
- .claude/agents/gsd-assumptions-analyzer.md
- .claude/agents/gsd-behavior-verifier.md
- .claude/agents/gsd-code-fixer.md
- .claude/agents/gsd-code-reviewer.md
- .claude/agents/gsd-codebase-mapper.md
- .claude/agents/gsd-debug-session-manager.md
- .claude/agents/gsd-debugger.md
- .claude/agents/gsd-doc-classifier.md
- .claude/agents/gsd-doc-synthesizer.md
- .claude/agents/gsd-doc-verifier.md
- .claude/agents/gsd-doc-writer.md
- .claude/agents/gsd-dom-verifier.md
- .claude/agents/gsd-domain-researcher.md
- .claude/agents/gsd-eval-auditor.md
- .claude/agents/gsd-eval-planner.md
- .claude/agents/gsd-executor.md
- .claude/agents/gsd-framework-selector.md
- .claude/agents/gsd-integration-checker.md
- .claude/agents/gsd-intel-updater.md
- .claude/agents/gsd-mempalace-curator.md
- .claude/agents/gsd-nyquist-auditor.md
- .claude/agents/gsd-pattern-mapper.md
- .claude/agents/gsd-phase-researcher.md
- .claude/agents/gsd-plan-checker.md
- .claude/agents/gsd-planner.md
- .claude/agents/gsd-project-researcher.md
- .claude/agents/gsd-research-synthesizer.md
- .claude/agents/gsd-roadmapper.md
- .claude/agents/gsd-security-auditor.md
- .claude/agents/gsd-ui-auditor.md
- .claude/agents/gsd-ui-checker.md
- .claude/agents/gsd-ui-researcher.md
- .claude/agents/gsd-user-profiler.md
- .claude/agents/gsd-verifier.md
- .claude/commands/gsd-add-tests.md
- .claude/commands/gsd-ai-integration-phase.md
- .claude/commands/gsd-audit-fix.md
- .claude/commands/gsd-audit-milestone.md
- .claude/commands/gsd-audit-uat.md
- .claude/commands/gsd-autonomous.md
- .claude/commands/gsd-capture.md
- .claude/commands/gsd-cleanup.md
- .claude/commands/gsd-code-review.md
- .claude/commands/gsd-complete-milestone.md
- .claude/commands/gsd-config.md
- .claude/commands/gsd-debug.md
- .claude/commands/gsd-discuss-phase.md
- .claude/commands/gsd-docs-update.md
- .claude/commands/gsd-eval-review.md
- .claude/commands/gsd-execute-phase.md
- .claude/commands/gsd-explore.md
- .claude/commands/gsd-extract-learnings.md
- .claude/commands/gsd-fast.md
- .claude/commands/gsd-forensics.md
- .claude/commands/gsd-graphify.md
- .claude/commands/gsd-health.md
- .claude/commands/gsd-help.md
- .claude/commands/gsd-import.md
- .claude/commands/gsd-inbox.md
- .claude/commands/gsd-ingest-docs.md
- .claude/commands/gsd-manager.md
- .claude/commands/gsd-map-codebase.md
- .claude/commands/gsd-mempalace-capture.md
- .claude/commands/gsd-mempalace-recall.md
- .claude/commands/gsd-milestone-summary.md
- .claude/commands/gsd-mvp-phase.md
- .claude/commands/gsd-new-milestone.md
- .claude/commands/gsd-new-project.md
- .claude/commands/gsd-next.md
- .claude/commands/gsd-ns-context.md
- .claude/commands/gsd-ns-ideate.md
- .claude/commands/gsd-ns-manage.md
- .claude/commands/gsd-ns-project.md
- .claude/commands/gsd-ns-review.md
- .claude/commands/gsd-ns-workflow.md
- .claude/commands/gsd-onboard.md
- .claude/commands/gsd-pause-work.md
- .claude/commands/gsd-phase.md
- .claude/commands/gsd-plan-phase.md
- .claude/commands/gsd-plan-review-convergence.md
- .claude/commands/gsd-pr-branch.md
- .claude/commands/gsd-profile-user.md
- .claude/commands/gsd-progress.md
- .claude/commands/gsd-quick-batch.md
- .claude/commands/gsd-quick.md
- .claude/commands/gsd-resume-work.md
- .claude/commands/gsd-review-backlog.md
- .claude/commands/gsd-review.md
- .claude/commands/gsd-secure-phase.md
- .claude/commands/gsd-settings.md
- .claude/commands/gsd-ship.md
- .claude/commands/gsd-sketch.md
- .claude/commands/gsd-spec-phase.md
- .claude/commands/gsd-spike.md
- .claude/commands/gsd-stats.md
- .claude/commands/gsd-surface.md
- .claude/commands/gsd-thread.md
- .claude/commands/gsd-ui-phase.md
- .claude/commands/gsd-ui-review.md
- .claude/commands/gsd-ultraplan-phase.md
- .claude/commands/gsd-undo.md
- .claude/commands/gsd-update.md
- .claude/commands/gsd-validate-phase.md
- .claude/commands/gsd-verify-work.md
- .claude/commands/gsd-workspace.md
- .claude/commands/gsd-workstreams.md
- .claude/gsd-core/bin/lib/vendor/README.md
- .claude/gsd-core/contexts/dev.md
- .claude/gsd-core/contexts/research.md
- .claude/gsd-core/contexts/review.md
- .claude/gsd-core/references/agent-contracts.md
- .claude/gsd-core/references/agent-skills-bootstrap.md
- .claude/gsd-core/references/ai-evals.md
- .claude/gsd-core/references/ai-frameworks.md
- .claude/gsd-core/references/api-coverage.md
- .claude/gsd-core/references/artifact-types.md
- .claude/gsd-core/references/autonomous-smart-discuss.md
- .claude/gsd-core/references/autonomous-ui-design-contract.md
- .claude/gsd-core/references/checkpoints.md
- .claude/gsd-core/references/cicd-review-patterns.md
- .claude/gsd-core/references/common-bug-patterns.md
- .claude/gsd-core/references/compact-content-gate.md
- .claude/gsd-core/references/context-budget.md
- .claude/gsd-core/references/continuation-format.md
- .claude/gsd-core/references/debugger-bug-taxonomy.md
- .claude/gsd-core/references/debugger-fix-acceptance.md
- .claude/gsd-core/references/debugger-philosophy.md
- .claude/gsd-core/references/debugger-prevention.md
- .claude/gsd-core/references/debugger-rca-branching.md
- .claude/gsd-core/references/debugger-repro-hardening.md
- .claude/gsd-core/references/debugger-sbfl.md
- .claude/gsd-core/references/debugger-semantic-recall.md
- .claude/gsd-core/references/debugger-techniques.md
- .claude/gsd-core/references/decimal-phase-calculation.md
- .claude/gsd-core/references/dispatch-isolation-gate.md
- .claude/gsd-core/references/doc-conflict-engine.md
- .claude/gsd-core/references/domain-probes.md
- .claude/gsd-core/references/edge-probe.md
- .claude/gsd-core/references/execute-mvp-tdd.md
- .claude/gsd-core/references/execute-phase-between-wave-reset.md
- .claude/gsd-core/references/execute-phase-context-guard.md
- .claude/gsd-core/references/execute-phase-quota-recovery.md
- .claude/gsd-core/references/execute-phase-requirement-revert.md
- .claude/gsd-core/references/execute-phase-response-language.md
- .claude/gsd-core/references/execute-phase-wave-guard.md
- .claude/gsd-core/references/executor-examples.md
- .claude/gsd-core/references/failing-direction.md
- .claude/gsd-core/references/few-shot-examples/plan-checker.md
- .claude/gsd-core/references/few-shot-examples/verifier.md
- .claude/gsd-core/references/gate-prompts.md
- .claude/gsd-core/references/gates.md
- .claude/gsd-core/references/git-integration.md
- .claude/gsd-core/references/git-planning-commit.md
- .claude/gsd-core/references/gsd-run-resolver.md
- .claude/gsd-core/references/honest-verifier.md
- .claude/gsd-core/references/ios-scaffold.md
- .claude/gsd-core/references/loop-hook-dispatch.md
- .claude/gsd-core/references/mandatory-initial-read.md
- .claude/gsd-core/references/model-profile-resolution.md
- .claude/gsd-core/references/model-profiles.md
- .claude/gsd-core/references/mvp-concepts.md
- .claude/gsd-core/references/necessity-review.md
- .claude/gsd-core/references/nyquist-compliance.md
- .claude/gsd-core/references/offer-next.md
- .claude/gsd-core/references/phase-argument-parsing.md
- .claude/gsd-core/references/phase-id-convention.md
- .claude/gsd-core/references/plan-checker-examples.md
- .claude/gsd-core/references/planner-antipatterns.md
- .claude/gsd-core/references/planner-chunked.md
- .claude/gsd-core/references/planner-coupling.md
- .claude/gsd-core/references/planner-failing-direction.md
- .claude/gsd-core/references/planner-gap-closure.md
- .claude/gsd-core/references/planner-graphify-auto-update.md
- .claude/gsd-core/references/planner-guidance.md
- .claude/gsd-core/references/planner-human-verify-mode.md
- .claude/gsd-core/references/planner-interface-context.md
- .claude/gsd-core/references/planner-load-graph-context.md
- .claude/gsd-core/references/planner-mvp-mode.md
- .claude/gsd-core/references/planner-preconditions.md
- .claude/gsd-core/references/planner-quick-batch.md
- .claude/gsd-core/references/planner-reversibility.md
- .claude/gsd-core/references/planner-reviews.md
- .claude/gsd-core/references/planner-revision.md
- .claude/gsd-core/references/planner-source-audit.md
- .claude/gsd-core/references/planner-verify-command-grounding.md
- .claude/gsd-core/references/planner-verify-command-validation.md
- .claude/gsd-core/references/planning-config.md
- .claude/gsd-core/references/prohibition-probe.md
- .claude/gsd-core/references/project-skills-discovery.md
- .claude/gsd-core/references/questioning.md
- .claude/gsd-core/references/research-documentation-lookup.md
- .claude/gsd-core/references/research-philosophy.md
- .claude/gsd-core/references/research-verification-protocol.md
- .claude/gsd-core/references/response-language-directive.md
- .claude/gsd-core/references/reviewer-instances.md
- .claude/gsd-core/references/revision-loop.md
- .claude/gsd-core/references/runtime-aware-dispatch.md
- .claude/gsd-core/references/scout-codebase.md
- .claude/gsd-core/references/security-asvs-levels.md
- .claude/gsd-core/references/skeleton-template.md
- .claude/gsd-core/references/sketch-interactivity.md
- .claude/gsd-core/references/sketch-theme-system.md
- .claude/gsd-core/references/sketch-tooling.md
- .claude/gsd-core/references/sketch-variant-patterns.md
- .claude/gsd-core/references/specless-probe-fallback.md
- .claude/gsd-core/references/spidr-splitting.md
- .claude/gsd-core/references/tdd-gate-dispatch.md
- .claude/gsd-core/references/tdd.md
- .claude/gsd-core/references/thinking-models-debug.md
- .claude/gsd-core/references/thinking-models-execution.md
- .claude/gsd-core/references/thinking-models-planning.md
- .claude/gsd-core/references/thinking-models-research.md
- .claude/gsd-core/references/thinking-models-verification.md
- .claude/gsd-core/references/thinking-partner.md
- .claude/gsd-core/references/ui-brand.md
- .claude/gsd-core/references/ui-consideration-probe.md
- .claude/gsd-core/references/universal-anti-patterns.md
- .claude/gsd-core/references/untrusted-input-boundary.md
- .claude/gsd-core/references/user-profiling.md
- .claude/gsd-core/references/user-story-template.md
- .claude/gsd-core/references/verification-overrides.md
- .claude/gsd-core/references/verification-patterns.md
- .claude/gsd-core/references/verifier-evidence-gate.md
- .claude/gsd-core/references/verifier-phase-gates.md
- .claude/gsd-core/references/verifier-wiring-patterns.md
- .claude/gsd-core/references/verify-command-path-resolvability.md
- .claude/gsd-core/references/verify-mvp-mode.md
- .claude/gsd-core/references/workstream-flag.md
- .claude/gsd-core/references/worktree-branch-check.md
- .claude/gsd-core/references/worktree-path-safety.md
- .claude/gsd-core/templates/AI-SPEC.md
- .claude/gsd-core/templates/DEBUG.md
- .claude/gsd-core/templates/README.md
- .claude/gsd-core/templates/SECURITY.md
- .claude/gsd-core/templates/UAT.md
- .claude/gsd-core/templates/UI-SPEC.md
- .claude/gsd-core/templates/VALIDATION.md
- .claude/gsd-core/templates/codebase/architecture.md
- .claude/gsd-core/templates/codebase/stack.md
- .claude/gsd-core/templates/context.md
- .claude/gsd-core/templates/continue-here.md
- .claude/gsd-core/templates/copilot-instructions.md
- .claude/gsd-core/templates/dev-preferences.md
- .claude/gsd-core/templates/discussion-log.md
- .claude/gsd-core/templates/milestone-archive.md
- .claude/gsd-core/templates/milestone.md
- .claude/gsd-core/templates/phase-prompt.md
- .claude/gsd-core/templates/planner-subagent-prompt.md
- .claude/gsd-core/templates/project.md
- .claude/gsd-core/templates/requirements.md
- .claude/gsd-core/templates/research-project/ARCHITECTURE.md
- .claude/gsd-core/templates/research-project/FEATURES.md
- .claude/gsd-core/templates/research-project/PITFALLS.md
- .claude/gsd-core/templates/research-project/STACK.md
- .claude/gsd-core/templates/research-project/SUMMARY.md
- .claude/gsd-core/templates/research.md
- .claude/gsd-core/templates/retrospective.md
- .claude/gsd-core/templates/roadmap.md
- .claude/gsd-core/templates/spec.md
- .claude/gsd-core/templates/state.md
- .claude/gsd-core/templates/summary-complex.md
- .claude/gsd-core/templates/summary-minimal.md
- .claude/gsd-core/templates/summary-standard.md
- .claude/gsd-core/templates/summary.compact.md
- .claude/gsd-core/templates/summary.md
- .claude/gsd-core/templates/user-profile.md
- .claude/gsd-core/templates/user-setup.compact.md
- .claude/gsd-core/templates/user-setup.md
- .claude/gsd-core/templates/verification-report.md
- .claude/gsd-core/workflows/add-backlog.md
- .claude/gsd-core/workflows/add-phase.md
- .claude/gsd-core/workflows/add-tests.md
- .claude/gsd-core/workflows/add-todo.md
- .claude/gsd-core/workflows/ai-integration-phase.md
- .claude/gsd-core/workflows/analyze-dependencies.md
- .claude/gsd-core/workflows/audit-fix.md
- .claude/gsd-core/workflows/audit-milestone.md
- .claude/gsd-core/workflows/audit-uat.md
- .claude/gsd-core/workflows/autonomous.md
- .claude/gsd-core/workflows/autonomous/steps/converge-banner.md
- .claude/gsd-core/workflows/autonomous/steps/converge-dispatch-bg.md
- .claude/gsd-core/workflows/autonomous/steps/converge-dispatch-inline.md
- .claude/gsd-core/workflows/autonomous/steps/converge-fail-fast.md
- .claude/gsd-core/workflows/autonomous/steps/converge-loop.md
- .claude/gsd-core/workflows/autonomous/templates/minimal-context.md
- .claude/gsd-core/workflows/check-todos.md
- .claude/gsd-core/workflows/cleanup.md
- .claude/gsd-core/workflows/code-review-fix.md
- .claude/gsd-core/workflows/code-review.md
- .claude/gsd-core/workflows/code-review/steps/dispatch-fix.md
- .claude/gsd-core/workflows/code-review/steps/structural-pre-pass.md
- .claude/gsd-core/workflows/complete-milestone.md
- .claude/gsd-core/workflows/complete-milestone/detail/elaboration.md
- .claude/gsd-core/workflows/complete-milestone/steps/git-tag.md
- .claude/gsd-core/workflows/complete-milestone/steps/project-md-evolution-review.md
- .claude/gsd-core/workflows/complete-milestone/steps/release-map.md
- .claude/gsd-core/workflows/debug.md
- .claude/gsd-core/workflows/diagnose-issues.md
- .claude/gsd-core/workflows/discuss-phase-assumptions.md
- .claude/gsd-core/workflows/discuss-phase-assumptions/steps/auto-advance-dispatch.md
- .claude/gsd-core/workflows/discuss-phase-power.md
- .claude/gsd-core/workflows/discuss-phase.md
- .claude/gsd-core/workflows/discuss-phase/modes/advisor.md
- .claude/gsd-core/workflows/discuss-phase/modes/all.md
- .claude/gsd-core/workflows/discuss-phase/modes/analyze.md
- .claude/gsd-core/workflows/discuss-phase/modes/auto.md
- .claude/gsd-core/workflows/discuss-phase/modes/batch.md
- .claude/gsd-core/workflows/discuss-phase/modes/chain.md
- .claude/gsd-core/workflows/discuss-phase/modes/default.md
- .claude/gsd-core/workflows/discuss-phase/modes/power.md
- .claude/gsd-core/workflows/discuss-phase/modes/text.md
- .claude/gsd-core/workflows/discuss-phase/templates/context.md
- .claude/gsd-core/workflows/discuss-phase/templates/discussion-log.md
- .claude/gsd-core/workflows/do.md
- .claude/gsd-core/workflows/docs-update.md
- .claude/gsd-core/workflows/docs-update/detail/elaboration.md
- .claude/gsd-core/workflows/docs-update/steps/dispatch-monorepo-packages.md
- .claude/gsd-core/workflows/edit-phase.md
- .claude/gsd-core/workflows/eval-review.md
- .claude/gsd-core/workflows/execute-phase.md
- .claude/gsd-core/workflows/execute-phase/detail/elaboration.md
- .claude/gsd-core/workflows/execute-phase/steps/code-review-disposition.md
- .claude/gsd-core/workflows/execute-phase/steps/codebase-drift-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/completion-reconciliation.md
- .claude/gsd-core/workflows/execute-phase/steps/cross-runtime-executor-dispatch.md
- .claude/gsd-core/workflows/execute-phase/steps/executor-isolation-dispatch.md
- .claude/gsd-core/workflows/execute-phase/steps/executor-progress-policy.md
- .claude/gsd-core/workflows/execute-phase/steps/gap-closure-artifacts.md
- .claude/gsd-core/workflows/execute-phase/steps/partial-wave.md
- .claude/gsd-core/workflows/execute-phase/steps/per-plan-executor-routing.md
- .claude/gsd-core/workflows/execute-phase/steps/per-plan-worktree-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/post-merge-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/post-wave-requirements.md
- .claude/gsd-core/workflows/execute-phase/steps/pre-execute-gate-hooks.md
- .claude/gsd-core/workflows/execute-phase/steps/protected-branch.md
- .claude/gsd-core/workflows/execute-phase/steps/ready-wave-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/regression-gate-run.md
- .claude/gsd-core/workflows/execute-phase/steps/regression-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/sequential-root-pin.md
- .claude/gsd-core/workflows/execute-phase/steps/tdd-applicability-resolution.md
- .claude/gsd-core/workflows/execute-phase/steps/tdd-gate-split-dispatch.md
- .claude/gsd-core/workflows/execute-phase/steps/threat-id-gate.md
- .claude/gsd-core/workflows/execute-phase/steps/verify-phase-goal.md
- .claude/gsd-core/workflows/execute-phase/steps/wave-post-gate-hooks.md
- .claude/gsd-core/workflows/execute-phase/steps/worktree-base-check.md
- .claude/gsd-core/workflows/execute-phase/steps/worktree-recovery-policy.md
- .claude/gsd-core/workflows/execute-plan.md
- .claude/gsd-core/workflows/explore.md
- .claude/gsd-core/workflows/extract-learnings.md
- .claude/gsd-core/workflows/fast.md
- .claude/gsd-core/workflows/forensics.md
- .claude/gsd-core/workflows/graduation.md
- .claude/gsd-core/workflows/health.md
- .claude/gsd-core/workflows/help.md
- .claude/gsd-core/workflows/help/modes/brief.md
- .claude/gsd-core/workflows/help/modes/default.md
- .claude/gsd-core/workflows/help/modes/full.compact.md
- .claude/gsd-core/workflows/help/modes/full.md
- .claude/gsd-core/workflows/help/modes/topic.md
- .claude/gsd-core/workflows/import.md
- .claude/gsd-core/workflows/inbox.md
- .claude/gsd-core/workflows/ingest-docs.md
- .claude/gsd-core/workflows/insert-phase.md
- .claude/gsd-core/workflows/list-phase-assumptions.md
- .claude/gsd-core/workflows/list-seeds.md
- .claude/gsd-core/workflows/list-workspaces.md
- .claude/gsd-core/workflows/manager.md
- .claude/gsd-core/workflows/map-codebase.md
- .claude/gsd-core/workflows/milestone-summary.md
- .claude/gsd-core/workflows/mvp-phase.md
- .claude/gsd-core/workflows/new-milestone.md
- .claude/gsd-core/workflows/new-milestone/steps/project-md-milestone-write.md
- .claude/gsd-core/workflows/new-milestone/steps/reset-phase-safety.md
- .claude/gsd-core/workflows/new-project.md
- .claude/gsd-core/workflows/new-project/detail/elaboration.md
- .claude/gsd-core/workflows/new-project/steps/auto-mode-config.md
- .claude/gsd-core/workflows/new-project/steps/auto-mode-detection.md
- .claude/gsd-core/workflows/new-project/steps/codebase-map-offer.md
- .claude/gsd-core/workflows/new-workspace.md
- .claude/gsd-core/workflows/next.md
- .claude/gsd-core/workflows/node-repair.md
- .claude/gsd-core/workflows/note.md
- .claude/gsd-core/workflows/onboard.md
- .claude/gsd-core/workflows/pause-work.md
- .claude/gsd-core/workflows/plan-phase.md
- .claude/gsd-core/workflows/plan-phase/detail/elaboration.md
- .claude/gsd-core/workflows/plan-phase/steps/adr-ingest-express-path.md
- .claude/gsd-core/workflows/plan-phase/steps/auto-advance-check.md
- .claude/gsd-core/workflows/plan-phase/steps/chunked-planning-mode.md
- .claude/gsd-core/workflows/plan-phase/steps/closed-phase-gate.md
- .claude/gsd-core/workflows/plan-phase/steps/plan-pre-dispatch.md
- .claude/gsd-core/workflows/plan-phase/steps/prd-express-gate.md
- .claude/gsd-core/workflows/plan-phase/steps/prd-express-path.md
- .claude/gsd-core/workflows/plan-phase/steps/research-only-early-exit.md
- .claude/gsd-core/workflows/plan-phase/steps/research-only-modifiers.md
- .claude/gsd-core/workflows/plan-phase/steps/reviews-prerequisite.md
- .claude/gsd-core/workflows/plan-phase/steps/stall-detection-helpers.md
- .claude/gsd-core/workflows/plan-phase/steps/windows-troubleshooting.md
- .claude/gsd-core/workflows/plan-review-convergence.md
- .claude/gsd-core/workflows/plant-seed.md
- .claude/gsd-core/workflows/pr-branch.md
- .claude/gsd-core/workflows/profile-user.md
- .claude/gsd-core/workflows/progress.md
- .claude/gsd-core/workflows/progress/steps/forensic-audit.md
- .claude/gsd-core/workflows/progress/steps/mvp-display.md
- .claude/gsd-core/workflows/quick-batch.md
- .claude/gsd-core/workflows/quick-batch/steps/batch-init.md
- .claude/gsd-core/workflows/quick-batch/steps/completion.md
- .claude/gsd-core/workflows/quick-batch/steps/merge-wave.md
- .claude/gsd-core/workflows/quick-batch/steps/plan-checker-loop.md
- .claude/gsd-core/workflows/quick-batch/steps/planner-wave.md
- .claude/gsd-core/workflows/quick-batch/steps/research-phase.md
- .claude/gsd-core/workflows/quick-batch/steps/resume-mode.md
- .claude/gsd-core/workflows/quick-batch/steps/verification-wave.md
- .claude/gsd-core/workflows/quick-batch/steps/worktree-dispatch.md
- .claude/gsd-core/workflows/quick.md
- .claude/gsd-core/workflows/quick/steps/discussion-phase.md
- .claude/gsd-core/workflows/quick/steps/plan-checker-loop.md
- .claude/gsd-core/workflows/quick/steps/quick-verification.md
- .claude/gsd-core/workflows/quick/steps/research-phase.md
- .claude/gsd-core/workflows/quick/steps/worktree-pre-dispatch-commit.md
- .claude/gsd-core/workflows/reapply-patches.md
- .claude/gsd-core/workflows/remove-phase.md
- .claude/gsd-core/workflows/remove-workspace.md
- .claude/gsd-core/workflows/resume-project.md
- .claude/gsd-core/workflows/review.md
- .claude/gsd-core/workflows/review/steps/reviewer-instances-note-1.md
- .claude/gsd-core/workflows/review/steps/reviewer-instances-note-2.md
- .claude/gsd-core/workflows/scan.md
- .claude/gsd-core/workflows/secure-phase.md
- .claude/gsd-core/workflows/session-report.md
- .claude/gsd-core/workflows/settings-advanced.md
- .claude/gsd-core/workflows/settings-integrations.md
- .claude/gsd-core/workflows/settings.md
- .claude/gsd-core/workflows/ship.md
- .claude/gsd-core/workflows/sketch-wrap-up.md
- .claude/gsd-core/workflows/sketch.md
- .claude/gsd-core/workflows/smart-entry.md
- .claude/gsd-core/workflows/spec-phase.md
- .claude/gsd-core/workflows/spike-wrap-up.md
- .claude/gsd-core/workflows/spike.md
- .claude/gsd-core/workflows/stats.md
- .claude/gsd-core/workflows/sync-skills.md
- .claude/gsd-core/workflows/thread.md
- .claude/gsd-core/workflows/transition.md
- .claude/gsd-core/workflows/transition/steps/workstream-collision-check.md
- .claude/gsd-core/workflows/ui-phase.md
- .claude/gsd-core/workflows/ui-review.md
- .claude/gsd-core/workflows/ultraplan-phase.md
- .claude/gsd-core/workflows/undo.md
- .claude/gsd-core/workflows/update.md
- .claude/gsd-core/workflows/update/steps/channel-banner.md
- .claude/gsd-core/workflows/validate-phase.md
- .claude/gsd-core/workflows/verify-work.md
- .claude/gsd-core/workflows/verify-work/detail/elaboration.md
- .claude/gsd-core/workflows/verify-work/steps/automated-ui-verification.md
- .claude/gsd-core/workflows/verify-work/steps/mvp-uat-framing.md
- .claude/scripts/changeset/README.md

Scope reason: every `.claude/` path above except `.claude/CLAUDE.md` belongs to the installed GSD (`gsd-core`, agents, commands, changeset tooling) bundle added in 8ba564e. Its statements describe that dependency's own workflow and source distribution, not fluentim, so they are a scope boundary and get no findings.

## User rulings

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | fix-code | fix-code（M009 で消すまで待ち行列）（推奨） | T001 |
| 2 | fix-code | fix-code（M009 で消すまで待ち行列）（推奨） | T001 |
| 3 | accept-drift | accept-drift（記録はリポジトリ外）（推奨） | n/a (accept-drift) |
| 4 | fix-doc | fix-doc（測った値に直す）（推奨） | T005 |
| 5 | fix-doc | fix-doc（実際のやり方を書く）（推奨） | T005 |
| 6 | accept-drift | accept-drift（記録はリポジトリ外）（推奨） | n/a (accept-drift) |
| 7 | fix-doc | fix-doc（M007 で文書を直す）(推奨) | T002 |
| 8 | fix-doc | fix-doc（M007 で文書を直す）(推奨) | T002 |
| 9 | fix-doc | fix-doc（M008 で文書を直す）(推奨) | T012 |
| 10 | fix-doc | fix-doc（M008 で文書を直す）(推奨) | T012 |
| 11 | fix-doc | fix-doc（M008 で文書を直す）(推奨) | T012 |
| 12 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 13 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 14 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 15 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 16 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 17 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 18 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 19 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 20 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 21 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |
| 22 | fix-doc | 比べる手順は消し、11 件は fix-doc で M009 に含める (推奨) — sweet-ime と並べる手順は、並べる相手がもうないので消します。11 件は文書の方を直します。ROADMAP の「README と docs を直す」の範囲内です。 | T002 |

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | stale | fix-code | Already ruled fix-code (User rulings #1, planned no): remove `eval/everyday.tsv` and `eval/newwords.tsv` in M009 (docs/m008-mitsume.md:215-216 defers them to M009); otherwise reword to list them and `eval/baseline/` |
| 2 | docs/evaluation.md | "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | stale | fix-code | Same as #1 (User rulings #2, planned no); line moved to docs/evaluation.md:814 |
| 3 | README.md | "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #3); no action |
| 6 | docs/walkthrough.md | 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #6); no action |
| 12 | .github/ISSUE_TEMPLATE/in_app_conversion_report.md | "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | stale | fix-doc | Drop the zenz model line (or replace it with the Mitsume bundle, which has no setting) |
| 13 | .github/PULL_REQUEST_TEMPLATE/japanese.md | "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/runtime・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | stale | fix-doc | Remove crates/runtime and crates/dictc from the engine list and add crates/mitsume |
| 14 | .github/pull_request_template.md | "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/runtime, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | stale | fix-doc | Same as the Japanese template: drop crates/runtime, crates/dictc; add crates/mitsume |
| 15 | docs/evaluation.md | "`length-bound holds: <n>`（自前のランタイムの報告だけ。節の最後の行）… `n_positions`（1024）… `Scored::TooLong`" | stale | fix-doc | Say `length-bound holds:` is in zenz (own runtime) and `--adapter ime` reports, matching docs/evaluation.md:166 |
| 16 | docs/evaluation.md | latency: "自前のランタイムは `--threads` 個のスレッドで計算します（`threads:` の行はその数）" | stale | fix-doc | Say latency passes run Mitsume at `--threads` threads (zenz records used the own runtime) |
| 17 | docs/evaluation.md | "`eval/baseline/` の報告は … 採点器で 3 つに分かれます" — "**自前のランタイムの基準**（`runtime: own`）… `--compare` で実行し直して比べられます" (also :312-316 "自前のランタイムの報告と比べるときは `--compare` を使います" with `--compare eval/baseline/own-x86_64-xsmall-reduced.txt`) | stale | fix-doc | Mark `runtime: own` reports as read-only records that `--compare` refuses (exit 1); drop or annotate the :315 command |
| 18 | docs/evaluation.md | "M008 の T006 で足しました。… 付けないときの報告は前とバイト単位で同じです（`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` と … は `compare: identical` のまま）" | stale | fix-doc | Note that after T011 the `own-x86_64-xsmall-reduced.txt` compare no longer runs (read-only record) |
| 19 | docs/evaluation.md | "IME: `config.txt` に何も書かないときは `converter = mitsume` … `converter = sweet` は前の既定（sweet-engine と zenz、閾値 2.7・1.39）で、その経路を消すまでの一時的なものです" (also :46 "IME の `converter = sweet` の既定") | stale | fix-doc | Rewrite the T010 IME bullet (and :46) in the past tense: `converter` was removed in T012; the IME has no converter key |
| 20 | docs/evaluation.md | "Mitsume（評価だけ）… どれも評価のコマンド（`.#eval`）の中だけで使い、IME・C ABI・インストールするパッケージには入りません（`.#fluentim` には入らない）"; `english.dat` "取得も使用もしない" | stale | fix-doc | Retitle the section and say Mitsume and english.dat are installed in `.#fluentim` since M008 (as README.md:27,45 say) |
| 21 | docs/m006-mitsume.md | "zenz の経路は M006 で変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です" (and "zenz-v3.1-xsmall（今の IME の変換器）") | stale | fix-doc | Add a note that M008 removed the zenz path, so this compare is a historical result (or accept as an M006 record) |
| 22 | docs/m008-mitsume.md | "`converter = mitsume` の IME は `fluentim_mitsume::ImeJudge` … で判定します。既定の変換器は `sweet` のままです" (T005 section; also :98 "既定の変換器（`sweet`）の場面はどれも変えていません") | stale | fix-doc | Mark the T005 statements as the state at T005 (superseded by T010/T012 sections) |
