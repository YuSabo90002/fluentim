# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-16
Audited HEAD: 383113d98543dc7050a73a52ee01f2f42142a2e1
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 149 |
| stale | 4 |
| aspirational | 0 |
| unverifiable | 2 |
| descriptive docs (no testable claims) | 460 |

Worst drift: docs/evaluation.md:176 says only reports with a `runtime: own` line can be rerun by `--compare`, but `crates/eval/src/compare.rs:48-53` also reruns `runtime: mitsume` reports, and the same doc (lines 155, 464) and docs/m006-mitsume.md:48 tell the reader to `--compare` the Mitsume baseline.

Evidence notes: delta audit from prior Audited HEAD fc458b1 (ancestor of 383113d) over the supplied changed set (73 paths: M006 added Mitsume evaluation, curves, hold sweep, removed aarch64/qemu outputs and baselines, changed docs/evaluation.md, added docs/m006-mitsume.md). No `.claude/`, `.github/`, README.md, docs/walkthrough.md, AGENTS.md or WORKFLOW.md path changed, so the 460 GSD bundle docs stay descriptive. Product paths outside the changed set were re-checked as byte-identical: `git diff --quiet fc458b1 383113d -- crates/fcitx5 crates/input crates/log crates/engine crates/rule crates/runtime crates/dictc nix/eval-data.nix scripts/check-nix-output.sh scripts/check-privacy.sh scripts/check-provenance.sh assets LICENSE .gsd-path .github README.md docs/walkthrough.md AGENTS.md WORKFLOW.md .claude` → exit 0, so file:line references into those paths below were re-confirmed at 383113d with the same line numbers ("unchanged since fc458b1"). Cheap commands ran only in the supplied sidecar at 383113d: `scripts/check-provenance.sh` (exit 0), `scripts/check-privacy.sh` (every tree/index/code line `ok`; overall exit 1 only because `cargo tree`/`cargo metadata` need the devShell), `git ls-files`/`grep` checks. Nix builds, workspace tests, the D-Bus harness and eval runs were not run here (brief); those claims cite the M006 project Verify (`.project/archive/006-prefix-cutoff/build/verify-ledger.jsonl`, last entry, commit 2d3e4ae, result pass, exit 0: `nix build .#fluentim`, `nix build .#mitsume-v1-nano`, `check-nix-output.sh`, `cargo test --workspace --locked`, `run-dbus-harness.sh`, `check-ime-free.sh`, `check-privacy-test.sh`, `nix develop -c bash scripts/check-privacy.sh`, `check-provenance.sh`, `nix flake show` with no aarch64/qemu, `nix build .#eval`, offline `--compare` of `own-x86_64-xsmall-reduced.txt` and `mitsume-v1-nano-x86_64.txt` → `compare: identical`, `--versus` output `cmp` equal to `mitsume-v1-nano-versus.txt`), M006 task Verifies in the same ledger, and `.project/archive/006-prefix-cutoff/review/FINAL.md` (overall pass). `git diff --stat 2d3e4ae 383113d -- . ':!.project'` is empty, so that product tree is identical to the audited HEAD. Mitsume upstream licence claims were checked read-only against the pinned fixed-output store path `/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023` and the public Hugging Face API/model card at revision 4399693.

## Doc: .claude/CLAUDE.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "@../AGENTS.md" / "@../WORKFLOW.md" (imports resolve to root files) | structure | verified | unchanged: `AGENTS.md` and `WORKFLOW.md` exist at repo root (`ls` in sidecar at 0f6c977); `.claude/CLAUDE.md:1-2` |

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at 383113d) → `ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない`, `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … の語はない` |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | `crates/log/src/paths.rs:6-14` (unchanged since fc458b1): `$XDG_STATE_HOME/fluentim/log` when absolute, else `$HOME/.local/state/fluentim/log` |
| "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | config | verified | `crates/fcitx5/src/config.rs:52` (`"zenz_model"` in `KEYS`), `:173` (default `ZenzModel::Xsmall`); unchanged since fc458b1 |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/runtime・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | verified | `ls crates` (sidecar at 383113d) → dictc engine eval fcitx5 input log rule runtime; `flake.nix`, `nix/` exist. Every named path exists; `crates/eval` is covered by "など" |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "日本語版は PR 作成画面の URL に template=japanese.md を追加すると使えます" | structure | verified | `.github/PULL_REQUEST_TEMPLATE/japanese.md` exists (sidecar at 383113d) |
| "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/runtime, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | verified | `ls crates` (sidecar at 383113d) → dictc engine eval fcitx5 input log rule runtime; `flake.nix`, `nix/` exist. List omits `crates/eval`; it is a prompt list, not a completeness claim |

## Doc: AGENTS.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Run the first successful interpreter with `-B .gsd-path/status_runtime.py --repo <absolute-root>`" (launcher present in this repo) | config | verified | unchanged: `git ls-files .gsd-path` → `.gsd-path/runtime.json`, `.gsd-path/status_runtime.py` |

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Linux の fcitx5 だけを対象にします … IBus・macOS・Windows・Android には対応しません" | structure | verified | `flake.nix:11` `systems = [ "x86_64-linux" ]` (M006 dropped aarch64-linux; still Linux only); `ls crates` has no android/macos/tsf; `check-privacy.sh` (sidecar at 383113d) → `ok index: 範囲外のクレート・android/・macos/ … に追跡ファイルはない`. README.md:11 |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at 383113d) → `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … の語はない`; M006 project Verify `check-ime-free.sh "$out"` exit 0 (no mitsume/ggml in the installed package). README.md:12 |
| "設定とデータは `$XDG_CONFIG_HOME/fluentim` … `$XDG_DATA_HOME/fluentim` … sweet-ime の … 読みも書きもしない" | config | verified | `crates/engine/src/paths.rs:3-28` (unchanged since fc458b1; `APP_DIR = "fluentim"`, XDG_CONFIG_HOME/.config, XDG_DATA_HOME/.local/share). README.md:13 |
| "入力ログは `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）" | config | verified | `crates/log/src/paths.rs:6-14` (unchanged since fc458b1). README.md:13 |
| "addon 名・入力メソッド名とも `fluentim`" | config | verified | `crates/fcitx5/data/fluentim-addon.conf.in:2` `Name=fluentim`; `crates/fcitx5/data/fluentim.conf:2,6` `Name=fluentim`, `Addon=fluentim` (unchanged since fc458b1) |
| "決定の条件を満たさない保留中の文節 … 「〔 〕」で囲み … 色も独自の窓も使わず" | feature | verified | `crates/input/src/lib.rs:221,223` (`PENDING_OPEN`/`PENDING_CLOSE`; unchanged since fc458b1); test `crates/input/tests/pending_display.rs`; window check `ok` in `check-privacy.sh` (sidecar); M006 project Verify `cargo test --workspace --locked` exit 0 at tree-identical 2d3e4ae |
| "候補表示中: `Ctrl+J`（変換キーも同じ）で … fcitx5 の候補窓 … 下の欄に範囲の読み" | feature | verified | `crates/fcitx5/src/keysym.rs:26,52` (`HENKAN_MODE = 0xff23` → `Key::Convert`); `crates/fcitx5/cpp/engine.cpp:312-322` (`CommonCandidateList`, `setGlobalCursorIndex`, `setAuxDown`); unchanged since fc458b1; `crates/input/tests/candidate.rs` passes in M006 project Verify workspace run; FINAL SC6 harness `ALL PASSED` incl. candidates and Ctrl+J |
| "編集モード: … `BackSpace` で、末尾の文節だけを打ったローマ字に戻して直す" | feature | verified | test `crates/input/tests/edit_mode.rs` (unchanged since fc458b1); M006 project Verify `cargo test --workspace --locked` exit 0 at tree-identical 2d3e4ae |
| "強制確定: 普段の入力中の `Ctrl+K` で先頭の文節をその場で流す … 確定ログ（左の文脈）を消す" | feature | verified | test `crates/input/tests/forced.rs` (unchanged since fc458b1); workspace tests exit 0 in M006 project Verify (2d3e4ae, tree-identical to 383113d) |
| "英日の判別: ローマ字として読み切れない英単語 … 直後の Space で … 半角の空白（U+0020）" | feature | verified | `crates/engine/src/english.rs:19` (`WORD_LIST = include_str!("english_words.txt")`); tests `crates/input/tests/english_space.rs`, `english_classify.rs`, `english_hold.rs`, `english_candidates.rs` (unchanged since fc458b1) pass in M006 project Verify workspace run |
| "入力ログ: … パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM・アプリ名が分からない場面では記録しない" | feature | verified | `crates/fcitx5/src/logging.rs:24-53` (Password/Terminal/Sensitive flags, last-`/` name, case-insensitive exclude); `crates/fcitx5/tests/log_gate.rs`; unchanged since fc458b1; passes in M006 workspace tests |
| "読点の扱いを `comma = attach\|period` で選べる（既定 `attach`）" | config | verified | `crates/input/src/lib.rs:337` (`attach か period`); `crates/fcitx5/src/config.rs:170` default `Comma::Attach`, `:198-199` labels (unchanged since fc458b1) |
| "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | integration | unverifiable | Route support is fcitx5's frontends; repo proof would be the author's per-route records, but `docs/walkthrough.md:709-848` 記録欄 still holds only blank templates (`grep -n '^### 20' docs/walkthrough.md` → none at 383113d). Ruled accept-drift (User rulings #3: records live outside the repo) |
| "設定画面はありません（作らない）。sweet-ime の設定画面・更新確認・外部通信の変換・学習・打ち間違いの補正は外してあります" | feature | verified | `ls crates` (383113d) has no settings/ui/installer; `check-privacy.sh` (sidecar) → `ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit … はない` |
| "`nix build .#default        # = .#fluentim`" | command | verified | `flake.nix:24-25` (`fluentim = …package.nix`, `default = fluentim`); M006 project Verify ran `nix build .#fluentim` exit 0 at tree-identical 2d3e4ae |
| "出力には … `lib/fcitx5/fluentim.so`、… `share/fluentim/system.dict` … `zenz-v3.1-xsmall/` … `zenz-v3.1-small/` … `licenses/`" | structure | verified | `nix/package.nix:141-149,158` (install lines; shifted +7/+10 by M006's mitsume import, content unchanged); `scripts/check-nix-output.sh:31-38` expected list; M006 project Verify `check-nix-output.sh "$out"` exit 0 at tree-identical 2d3e4ae |
| "導入の大きさは 173M 増えます（`nix build .#fluentim` の出力の `share/fluentim/zenz-v3.1-small` を `du -sh` で測った値）" | status | verified | `nix/package.nix:76` zenz-v3.1-small rev `344612e3…` and `installZenz` unchanged in M006 (`git diff fc458b1 383113d -- nix/package.nix` only adds the mitsume import and `outputHashes`); M005 T006 Verify (`.project/archive/005-own-runtime/build/verify-ledger.jsonl`, commit f304178, pass) grep'd `du -sh` of that dir in README.md (log: `173M`). README.md:46 |
| "fcitx5 の addon に `packages.<system>.fluentim`（または `overlays.default` の `fluentim`）" | config | verified | `flake.nix:24,51-52` |
| "key は `threshold_nats`・`strong_nats`・`hold`・… ・`log_exclude` です" | config | verified | `crates/fcitx5/src/config.rs:42-59` (`KEYS`, same 16 keys in the same order; unchanged since fc458b1) |
| "保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません" | feature | verified | `crates/fcitx5/src/lib.rs:22,297,392-405` (mtime compared per key event, `reload_config`); tests `crates/input/tests/reload.rs`, `crates/fcitx5/tests/config_txt.rs`; unchanged since fc458b1 |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 2.7・strong 1.39（自前のランタイムで測り直して記録した再較正の値）・…・`zenz_model = xsmall`）" | config | verified | `crates/fcitx5/src/config.rs:17-18,158-175` (unchanged since fc458b1: `threshold_nats: 2.7`, `strong_nats: 1.39`, `Punct::Attach`, `Comma::Attach`, `ZenzModel::Xsmall`); `eval/baseline/own-x86_64-xsmall.txt:12` `args: … --threshold-nats 2.7 --strong-nats 1.39`. README.md:55 |
| "知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります" | feature | verified | `crates/fcitx5/src/config.rs:327-352` (`parse_config`: one warning per line, `settings.reset(key)`; unchanged since fc458b1) |
| "fluentim は config.txt を読むだけで、書きません" | feature | verified | `check-privacy.sh` (sidecar at 383113d) → `ok code: fcitx5 クレート・状態機械・規則のクレートに … ファイルへの書き込みの API の参照はない` |
| "`bash scripts/check-nix-output.sh \"$(nix build --no-link --print-out-paths .#default)\"`" | command | verified | M006 project Verify `bash scripts/check-nix-output.sh "$out"` on `.#fluentim` (= `.#default`, `flake.nix:25`) exit 0 at tree-identical 2d3e4ae |
| "出典の記録は `bash scripts/check-provenance.sh` で確かめられます" | command | verified | ran in sidecar at 383113d → `check-provenance: ok`, exit 0 |
| "置き場がなければ … 0700 のディレクトリとして作ります。日ごとのファイルは 0600" | feature | verified | `crates/log/src/writer.rs:119,130` (`.mode(0o700)`, `.mode(0o600)`; unchanged since fc458b1) |
| "グループ・他人に読める権限なら、書かずに … `fluentim: 入力ログ:` で始まる警告を 1 回だけ … git のリポジトリの中 … も書きません" | feature | verified | `crates/log/src/writer.rs:87`; `crates/log/src/paths.rs:21` (`inside_git_repo`); unchanged since fc458b1 |
| "ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は … 地方時の日付で（`TZ` に従う）" | feature | verified | `crates/log/src/writer.rs:145-169` (`localtime_r`, `{y:04}-{m:02}-{d:02}.jsonl`; unchanged since fc458b1) |
| "どの行も次のキーを持ちます。`v`・`t`・`ctx`・`kind`" / kind table (`boundary`,`flush`,`reselect`,`edit`,`backspace`, causes, triggers, `forced`) | structure | verified | `crates/log/src/lib.rs:24-122` (`FORMAT_VERSION = 1`, `Record`, `Event`, `Cause`, `Trigger::forced`; unchanged since fc458b1) |
| "英語の語は既定で文字数だけです … `log_english = on` を書くと、表記と打鍵も残します" | config | verified | `crates/log/src/lib.rs:46-50` (Option fields); `crates/fcitx5/src/config.rs:128` (`english: false` default); unchanged since fc458b1 |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (terminals and password managers list) | config | verified | `crates/fcitx5/src/config.rs:64-110` and README.md:118-119 both unchanged since fc458b1, where their 42 names were identical in order |
| "`log_exclude` … 既定に足すだけで、既定は消せません" | config | verified | `crates/fcitx5/src/config.rs:135-145` (`exclusion_list` = defaults + added; unchanged since fc458b1) |
| Input-log key table (`log` on, `log_xim`/`log_unknown_apps`/`log_english` off, `on・off・true・false`) | config | verified | `crates/fcitx5/src/config.rs:128,303-310` (`LogSettings::default`, `on_off_flag`; unchanged since fc458b1) |
| "オフラインの評価コマンド `nix run .#eval`" | command | verified | `flake.nix:43-46` (`apps.eval` → `bin/fluentim-eval`); M006 project Verify ran `nix build .#eval` and `unshare -rn "$ev/bin/fluentim-eval" --compare …` exit 0 at tree-identical 2d3e4ae |
| "コミット: `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）… 上流の履歴は取り込んでいません" | status | verified | `scripts/check-provenance.sh` checks single root + Source/Commit/Version lines; run in sidecar at 383113d → ok |
| "<https://wordlist.aspell.net>（SCOWL、size 35、US）から作った `crates/engine/src/english_words.txt`" | integration | verified | `assets/licenses/english-words.txt:1-2`; `crates/engine/src/english.rs:19` (both unchanged since fc458b1) |
| "Mozc OSS 辞書 … rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`" | config | verified | `nix/package.nix:29` |
| "SudachiDict … raw 版 `20261015`、small・core・notcore の語彙" | config | verified | `nix/package.nix:33-40` (`sudachiVersion`, `small_lex`, `core_lex`, `notcore_lex`) |
| "zenz-v3.1-xsmall、rev `a728931c…`" / "zenz-v3.1-small、rev `344612e3…`" | config | verified | `nix/package.nix:66,76` |
| "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | structure | stale | `git ls-files eval` (sidecar at 383113d) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import) and 29 `eval/baseline/*.txt`. README.md:199. Ruled fix-code, queued (User rulings #1) |
| "辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません" | structure | verified | `git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'` (sidecar at 383113d) → no output (rc 1); the Mitsume `lexicon.dict`/`model.safetensors` come from `nix/mitsume.nix:29-49` fixed-output fetches |

## Doc: WORKFLOW.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Project installs record the selected runtime in `.gsd-path/runtime.json` and keep a stable launcher at `.gsd-path/status_runtime.py`" | config | verified | unchanged: `git ls-files .gsd-path` → both files; `.gsd-path/runtime.json` `schema gsd-path/runtime/v1`, `version 1.7.1` |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "IME と同じ `InputMachine` と今のエンジン（`fluentim_rule::Engine`）に打鍵を 1 つずつ渡し" | feature | verified | `crates/eval/src/replay.rs:14-15,65` (`fluentim_input::InputMachine`, `fluentim_rule::Engine`; replay.rs not in the changed set). docs/evaluation.md:3 |
| "`nix run .#eval -- --subset reduced`" / "`unshare -rn \"$ev/bin/fluentim-eval\" --subset reduced`" | command | verified | `flake.nix:30-33,43-46`; M006 project Verify ran `nix build .#eval` + `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt` (a `--subset reduced` rerun) → `compare: identical`, exit 0 at tree-identical 2d3e4ae. docs/evaluation.md:10,18 |
| "評価は x86_64-linux だけで動かします … その対象は M006 で外しました（コマンドも基準のファイルもありません）" | structure | verified | `flake.nix:11` `systems = [ "x86_64-linux" ]`, no `eval-aarch64`; `nix/eval.nix:80` `platforms = [ "x86_64-linux" ]`, no `FLUENTIM_EVAL_EMULATION`; `git ls-files eval/baseline \| grep -ciE 'aarch64\|qemu'` → 0 (sidecar); FINAL SC7 met (`nix flake show` 0 matches). docs/evaluation.md:21 |
| "使い方の誤りは終了状態 2、実行時の誤りは 1" | feature | verified | `crates/eval/src/main.rs:12-15,40-45` (`ExitCode::from(1)` in `error`, `ExitCode::from(2)` on `cli::parse` error). docs/evaluation.md:23 |
| Usage lines (`[--engine zenz\|mitsume] … [--hold <h>] … [--mitsume-assets <dir>] [--curves] [--compare <file>]`, `--against …`, `--versus <zenz report> --report <mitsume report>`) | config | verified | `crates/eval/src/cli.rs:13` (`USAGE`: same options in the same order; the doc's lines 29-30 add the accepted `[--data] [--assets]`, `cli.rs:363,372`). docs/evaluation.md:28-30 |
| "`--engine` … `mitsume` のとき `--kernel`・`--activations`・`--model`・`--strong-nats` は使い方の誤り（終了状態 2）… `zenz` の `args:` と報告は `--engine` を入れる前と同じ" | feature | verified | `crates/eval/src/cli.rs:37` (`ZENZ_ONLY`), `:381-385` (`cannot be used with --engine mitsume` UsageError → exit 2), `:406-436` (`canonical_args`: only the Mitsume branch writes `--engine`). docs/evaluation.md:35 |
| Option defaults (`--engine zenz`, `--model xsmall`, `--subset full`, `--seed 20261211`, `--threads 8`, `--latency-passes 3`, `--kernel auto`, `--activations int8`, thresholds = IME default `2.7` / `1.39`, `--hold` = IME `3`, `--typing-split test`) | config | verified | `crates/eval/src/cli.rs:9-11` (seed/threads/passes), `:17-20` (`#[default] Zenz`), `:104-117` (`ime_thresholds()`/`ime_hold()` read `sweet_fcitx5::Settings::default()`); `crates/fcitx5/src/config.rs:162-163` 2.7 / 1.39 (unchanged since fc458b1); IME `hold` 3 per `eval/baseline/own-x86_64-xsmall.txt` args (no `--hold`). docs/evaluation.md:35-46 |
| "`--hold <h>` … `1` から `4`（`fluentim_rule::check_hold` …）でなければ使い方の誤り（終了状態 2）" | config | verified | `crates/eval/src/cli.rs:317-320` (`check_hold` → UsageError); `crates/rule/src/values.rs:7-14` (`HOLD_MAX = 4`, `1..=HOLD_MAX`). docs/evaluation.md:45 |
| "`dev` は `--subset full` とだけ使える（ほかは使い方の誤り、終了状態 2）" | feature | verified | `crates/eval/src/cli.rs:386-388` (`--typing-split dev needs --subset full` UsageError) → `main.rs:44` exit 2. docs/evaluation.md:46 |
| "`--mitsume-assets <dir>` … `fluentim_eval::mitsume::default_bundle_dir()` … `args:` には入らない" | config | verified | `crates/eval/src/mitsume.rs:25-26` (`option_env!("FLUENTIM_EVAL_MITSUME_DIR")`); `nix/eval.nix:67` (`FLUENTIM_EVAL_MITSUME_DIR = "${mitsume.bundle}"`); `crates/eval/src/cli.rs:131-133` ("Not part of `args:`"), absent from `canonical_args`. docs/evaluation.md:49 |
| "`--curves` … 値をとらないフラグ … `args:` の最後に ` --curves` が付く" | feature | verified | `crates/eval/src/cli.rs:250-254,281-283` (flag; `--curves=…` is a usage error), `:440-444` (`push_curves`, appended last); baseline `eval/baseline/mitsume-v1-nano-curves.txt:15` and `own-x86_64-xsmall-curves.txt:12` args end ` --curves`. docs/evaluation.md:50 |
| "`--against`… 3 つのどれかが欠けるか、`--data`・`--assets` 以外のオプションと一緒に使うと使い方の誤り" / "`--versus`… `--report` が欠けるか … 使い方の誤り" | feature | verified | `crates/eval/src/cli.rs:359-380` (`--versus needs --report`, allowed lists `--versus/--report/--data/--assets` and `--against/--latency-against/--report/--data/--assets`). docs/evaluation.md:52-53 |
| "`-h`・`--help` で使い方を出します" / "`--opt=value` … 同じオプションを 2 回書くと後のほうが効きます" | feature | verified | `crates/eval/src/cli.rs:246-248` (Help), `:255-258,288-291` (`split_once('=')`, later assignment wins). docs/evaluation.md:55 |
| "旧採点器 sweet-zenz と、それを選ぶ `--runtime`・`--score-delta` は M005 で消したので、今は知らないオプション（使い方の誤り、終了状態 2）" | feature | verified | `crates/eval/src/cli.rs:259-286` (`known` list has neither; else `unknown argument` UsageError → exit 2); `ls crates` has no `zenz`. docs/evaluation.md:57 |
| Subset table (`reduced` 15 / 50 / 100; `smoke` ITA recitation 10 / 5 / 10) | config | verified | `crates/eval/src/subset.rs:10-23`; `crates/eval/src/corpus/mod.rs:55,69` (smoke = ITA recitation; not in changed set); M006 T004 Verify `cargo test -p fluentim-eval --test subset` pass (ledger a6957ca). docs/evaluation.md:61-67 |
| Section order `header`,`data`,`typing`,`conversion`,`distributions`,(`curves`),`golden`/`mitsume`,`latency` | structure | verified | `grep -n '^== '` → `eval/baseline/own-x86_64-xsmall-curves.txt` header,data,typing,conversion,distributions,curves,golden; `mitsume-v1-nano-curves.txt` …,distributions,curves,mitsume; `mitsume-v1-nano-x86_64.txt` …,distributions,mitsume,latency. docs/evaluation.md:71,139,150,404 |
| "`commit: <rev>` … `self.rev`、なければ `self.dirtyRev`、なければ `unknown`" | config | verified | `flake.nix:20`; `nix/eval.nix:66` (`FLUENTIM_EVAL_COMMIT = rev`). docs/evaluation.md:82 |
| "`isa: x86_64`" / "`feature path:` … `Kernel::label()`: `avx2` … `scalar`" | feature | verified | `crates/eval/src/machine.rs:18`; `crates/runtime/src/kernel.rs:33-39` (unchanged since fc458b1); own baseline headers `feature path: avx2` (e.g. `eval/baseline/own-x86_64-xsmall.txt:6`). docs/evaluation.md:84-85 |
| "`emulation: none` … 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`）。M006 でエミュレーションの実行を外したので、今はいつも `none`" | config | verified | `crates/eval/src/machine.rs:32-37`; `nix/eval.nix:62-75` env sets no `FLUENTIM_EVAL_EMULATION` (M006 removed it). docs/evaluation.md:86 |
| "`runtime: mitsume`・`model: mitsume-v1-nano` … `mitsume engine:`・`mitsume model revision:`・`mitsume backend:` が続き" | structure | verified | `crates/eval/src/lib.rs:103-107`; `eval/baseline/mitsume-v1-nano-x86_64.txt:6-15` (`feature path: avx+avx2+f16c+fma`, then runtime, model, engine, revision, backend, seed, subset, args). docs/evaluation.md:90 |
| "`args:` … `--kernel` の後に ` --activations` が続く。閾値が `3.0 / 1.39` でないときは … `hold` が `3` でないときは … ` --hold <h>` … `--typing-split dev` のときは最後に" | config | verified | `crates/eval/src/cli.rs:406-456` (`canonical_args`, `push_hold_and_split`, `RECORDED_HOLD = 3` at `:111`); `eval/baseline/own-x86_64-xsmall-hold1.txt:12` args end `--threshold-nats 2.7 --strong-nats 1.39 --hold 1`; `own-x86_64-xsmall-dev-m006.txt:12` ends `--typing-split dev`. docs/evaluation.md:91 |
| "`length-bound holds: <n>` … `n_positions`（1024）を超えると … `Scored::TooLong`" | feature | verified | `crates/eval/src/typing.rs:170-174` (not in changed set); `crates/runtime/src/lib.rs:25,68,195,289` (unchanged since fc458b1); Mitsume report has no such line (`grep -c 'length-bound' eval/baseline/mitsume-v1-nano-x86_64.txt` → 0). docs/evaluation.md:115,150 |
| golden section: `score calls`, `too-long calls`, `score-dump hash` (FNV-1a offset `0xcbf29ce484222325`, prime `0x100000001b3`, TooLong → `0xFFFFFFFF`), `cold-prefill hash` | structure | verified | `crates/eval/src/golden.rs:12-19,82,133-137` (golden.rs not in changed set). docs/evaluation.md:139-144 |
| "点数のビットは `crates/eval/tests/golden_bits.rs` が … 確かめています" | structure | verified | `crates/eval/tests/golden_bits.rs` exists; runs in M006 project Verify `cargo test --workspace --locked` exit 0 (2d3e4ae, tree-identical). docs/evaluation.md:146 |
| `### mitsume` lines (`convert calls`, `english.dat: not used`, `quality threads: 1`, `result hash: <16 hex>`; no `== golden ==`; `margin` is `gap`) | structure | verified | `crates/eval/src/lib.rs:320-327`; `eval/baseline/mitsume-v1-nano-x86_64.txt:100-104` (`convert calls: 15648`, `english.dat: not used`, `quality threads: 1`, `result hash: 6e2b304ff2bdd10d`); no `== golden ==` section in any `mitsume-v1-nano-*.txt`. docs/evaluation.md:150-155 |
| "`peak resident memory` … `/proc/self/status` の `VmHWM`" | feature | verified | `crates/eval/src/memory.rs:1-21` (not in changed set); `eval/baseline/own-x86_64-xsmall.txt` and `mitsume-v1-nano-x86_64.txt:115` have it inside `== latency ==`. docs/evaluation.md:168 |
| "同じなら `compare: identical` を出して終了状態 0、違えば … 終了状態 1" | feature | verified | `crates/eval/src/main.rs:19-37` (`compare_run`). docs/evaluation.md:176 |
| "実行し直せるのは `runtime: own` の行がある報告だけです。`runtime: own` がない報告（M004 の基準すべてと、ほかの sweet-zenz で記録した報告）は … 終了状態 1" | feature | stale | `crates/eval/src/compare.rs:45-53` (`ensure_own` accepts `runtime: own` or `runtime: mitsume`), `:68-79` (Mitsume rerun path); M006 project Verify `--compare eval/baseline/mitsume-v1-nano-x86_64.txt` → `compare: identical`; the same doc tells readers to `--compare` Mitsume reports (docs/evaluation.md:155,435,464). docs/evaluation.md:176 |
| "`--activations` がない報告 … `--activations f32` で実行し直します" / "`--threshold-nats` … がない報告は … `3.0 / 1.39`" / "`--hold` がない報告は … `hold` `3` で実行し直します" | feature | verified | `crates/eval/src/compare.rs:80-96` (`f32_before_int8`, prepended `--threshold-nats 3.0 --strong-nats 1.39 --hold 3 --typing-split test`); `crates/eval/src/cli.rs:100-101,111`. docs/evaluation.md:176 |
| `--against` output lines and "`verdict: not worse` なら終了状態 0、`worse` なら 1" | feature | verified | `crates/eval/src/against.rs:7,70,111-120` (not in changed set); `crates/eval/src/main.rs:54-65`. docs/evaluation.md:184-196 |
| `--versus` output lines (10 metrics, `mitsume-v1-nano not worse on every metric`, `source: measured by fluentim-eval (…) vs (…)`), E4 rule (`>=` AJIMEE/Mozc, `<=` others), exit 0 even on `no`, exit 1 on missing line/runtime/subset/seed/split mismatch | feature | verified | `crates/eval/src/versus.rs:128-184` (`compare`, `render`, `run`); `crates/eval/src/main.rs:66-78` (always `SUCCESS` on Ok, `error` → 1); `eval/baseline/mitsume-v1-nano-versus.txt` has exactly the documented 12 lines; M006 T006 Verify `cargo test --test versus` pass (ledger 2d4bc4b). docs/evaluation.md:198-222 |
| "`nix run .#eval -- --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt`" | command | verified | M006 project Verify ran `"$ev/bin/fluentim-eval" --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt > "$t/v.txt" && cmp "$t/v.txt" eval/baseline/mitsume-v1-nano-versus.txt` exit 0 at tree-identical 2d3e4ae. docs/evaluation.md:201,463 |
| "`eval/baseline/` の報告は … 採点器で 2 つに分かれます" (sweet-zenz records vs `own-` files) | structure | stale | `git ls-files eval/baseline` (sidecar at 383113d) → 29 files: the 5 named sweet-zenz records (no `runtime:` or `runtime: sweet-zenz`), 15 `own-*` files, and 8 `mitsume-v1-nano-*` files (6 with `runtime: mitsume`, plus `-dev-sweep`/`-versus` summaries) that fit neither group; three `own-*-sweep.txt` summaries have no header and cannot be `--compare`d either. docs/evaluation.md:226-229 |
| "測った環境: … `17a6e12` … `-dirty` … AMD Ryzen 7 9800X3D" (M004 sweet-zenz records) | status | verified | headers of `eval/baseline/x86_64-xsmall.txt`, `x86_64-small.txt`, `x86_64-xsmall-reduced.txt` → `commit: 17a6e12f39b3…`; `git log -1 17a6e12` → `build: wave 2 review passed`. docs/evaluation.md:239 |
| Own hashes: f32 reduced `bfceb4f8fd0daa2f`, f32 smoke `1fcb198368c457a5`, int8 reduced `4c396d84eb45a662`, int8 smoke `d5cbd696b3cc708f`, score-delta = `own-x86_64-xsmall.txt` `9f1421d1cce4bf95`; cold-prefill equal | status | verified | `grep '^score-dump hash\|^cold-prefill hash' eval/baseline/own-*.txt` (sidecar at 383113d) → exactly these values, each cold-prefill equal to its score-dump hash. docs/evaluation.md:275,283-293 |
| `own-x86_64-xsmall.txt`: "6.83 %・72.62 %・34.425・135/184" and "`judgment p95: 60.46 ms`（3 回それぞれ 60.52・60.29・60.63 ms）"; `x86_64-xsmall-remeasured.txt` `66.80 ms`; `own-x86_64-xsmall-f32.txt` `96.09 ms` | status | verified | `grep` in `eval/baseline/own-x86_64-xsmall.txt` → `wrong-commit rate: 6.83%`, `hold rate: 72.62%`, `mean 34.425`, `135/184 (73.37%)`, `judgment p95: 60.46 ms`, pass p95 60.52/60.29/60.63; remeasured `66.80 ms`; f32 `96.09 ms`. docs/evaluation.md:284-292 |
| "`chosen: threshold_nats 2.7 strong_nats 1.39 (selected on the test split)`" and the test-split sweep table | status | verified | `eval/baseline/own-x86_64-xsmall-test-sweep.txt` 8 rows (3.0 … 2.7, 2.5) and last line identical to docs/evaluation.md:369-378,288 |
| score-delta block (`scored candidates: 598461`, `nonzero deltas: 598460`, `min -5.257 … max 4.216`, `abs delta: p50 0.038, p95 0.156, max 5.257`) | status | verified | `eval/baseline/own-xsmall-score-delta.txt` `== score delta ==` section, identical lines. docs/evaluation.md:487-492 |
| "行の中の連続する 8 個ずつの組（`INT8_GROUP = 8`）" / "AVX-512 VNNI … 512 ビットの `vpdpbusd` … AVX-VNNI か AVX2" | feature | verified | `crates/runtime/src/model.rs:192`; `crates/runtime/src/kernel.rs:480,537-538,570,620-657`; `crates/runtime/src/lib.rs:81` (all unchanged since fc458b1). docs/evaluation.md:312-316 |
| "IME の既定の閾値（`sweet_fcitx5::Settings::default()`）を … `2.7 / 1.39` にしました … `fluentim_rule::RuleConfig::default()` は変えていません" | config | verified | `crates/fcitx5/src/config.rs:162-163` (2.7 / 1.39); `crates/rule/src/rule.rs:56` (`RuleConfig` default `threshold_nats: 3.0, strong_nats: 1.39`); both unchanged since fc458b1. docs/evaluation.md:471 |
| "T006 で、旧採点器 sweet-zenz（`crates/zenz`）と `sweet-cli`（`crates/cli`）… を消しました。今の採点器は自前のランタイムだけです" | status | verified | `ls crates` (383113d) → no `zenz`, `cli`; `.project/archive/005-own-runtime/review/FINAL.md:39-41` SC4 met. docs/evaluation.md:471 |
| hold sweep files (`own-x86_64-xsmall-hold1.txt`/`-hold2.txt` args end `--threshold-nats 2.7 --strong-nats 1.39 --hold 1`/`2`; `-hold-sweep.txt` one row per `hold`, `hold 3` copied from `own-x86_64-xsmall.txt`) | structure | verified | `eval/baseline/own-x86_64-xsmall-hold1.txt:12`, `-hold2.txt:12`; `eval/baseline/own-x86_64-xsmall-hold-sweep.txt` rows hold 1/2/3 with `source …` and the `note: hold 3 is not re-measured` line; M006 T002 Verify pass (ledger 061694a). docs/evaluation.md:388-392 |
| curves line formats and fixed grids (`margin` 14 points incl. `2.7`, `gap` 20 points, `marginal` 14 points `0.05`…`1.0`) in `crates/eval/src/cutoff.rs` | config | verified | `crates/eval/src/cutoff.rs:44,48-50,54` (`MARGIN_GRID`, `GAP_GRID`, `MARGINAL_GRID` equal to the doc); line formats in `eval/baseline/mitsume-v1-nano-curves.txt:100-134` and `own-x86_64-xsmall-curves.txt:98-112`. docs/evaluation.md:406-414 |
| "`attn_marginal` … `fluentim_eval::cutoff::match_marginals` … 合う辺がない文節の確信度は 0 … `unmatched` に数えます" | feature | verified | `crates/eval/src/cutoff.rs:56-61` (`match_marginals`; doc comment: start, end and surface compared as char indices); held-out tests `cutoff_marginal.rs::e5_unmatched_segment_gets_zero_and_is_counted`, `e6_spans_are_char_indices` pass (M006 T005 Verify ledger 2d43bac; FINAL SC3). docs/evaluation.md:416 |
| inference reuse: `JudgeCache`/`ConvertCache` keyed on all call inputs, per-line table, point values bit-identical to fresh replay (`crates/eval/tests/cutoff_curves.rs`), stderr `fluentim-eval: curves: <n> inference calls, <h> reused` | feature | verified | `crates/eval/src/cutoff.rs:21,200,257,449-451`; T005 Verify greps `reuse_equals_fresh_replays_*`, `reuse_key_covers_every_input`, `curves_leave_other_sections_unchanged`, `latency_pass_never_reuses` in `crates/eval/tests/cutoff_curves.rs` and runs them, pass (ledger 2d43bac). docs/evaluation.md:418-425 |
| Curves baseline table args (`own-x86_64-xsmall-dev-m006.txt` dev 2.7/1.39; `mitsume-v1-nano-dev-curves.txt`; `-dev-sweep.txt` format and `chosen:`; `-dev.txt` equal to `gap <x>:`; `-curves.txt`; `own-x86_64-xsmall-curves.txt`; `-curves-reduced.txt`) | structure | verified | args lines: `own-x86_64-xsmall-dev-m006.txt:12`, `mitsume-v1-nano-dev-curves.txt:15`, `mitsume-v1-nano-dev.txt:15`, `mitsume-v1-nano-curves.txt:15`, `own-x86_64-xsmall-curves.txt:12`, `mitsume-v1-nano-curves-reduced.txt:15`; `mitsume-v1-nano-dev.txt:61,63` 2.84%/63.82% = `mitsume-v1-nano-dev-curves.txt:109` `gap 2.0:`; T005 Verify pass (ledger 2d43bac). docs/evaluation.md:427-447 |
| Versus files: `mitsume-v1-nano-x86_64.txt` (`--engine mitsume --subset full --threads 8 --latency-passes 3 --threshold-nats <x>`, `quality threads: 1`), `<x>` = `chosen:` (`2.0`) | structure | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:15,103`; `eval/baseline/mitsume-v1-nano-dev-sweep.txt` last line `chosen: threshold-nats 2.0 …`. docs/evaluation.md:455-467 |
| "`unshare -rn \"$ev/bin/fluentim-eval\" --compare eval/baseline/mitsume-v1-nano-x86_64.txt`" | command | verified | M006 project Verify ran exactly this with `grep -qx 'compare: identical'`, exit 0 at tree-identical 2d3e4ae. docs/evaluation.md:464 |
| "`nix run .#eval -- --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt`" → `verdict: not worse` | command | verified | M005 project Verify ran this `--against` with `grep -qx 'verdict: not worse'` (`.project/archive/005-own-runtime/build/verify-ledger.jsonl`); `--against` reads only the three files, all unchanged since then (`git log fc458b1..383113d -- eval/baseline/x86_64-xsmall.txt eval/baseline/x86_64-xsmall-remeasured.txt eval/baseline/own-x86_64-xsmall.txt` empty) and `crates/eval/src/against.rs` is not in the changed set. docs/evaluation.md:181,473 |
| Data pins table (UD GSD `33e7310…`, AJIMEE `401666c…`, Mozc `2b9916d…`, ITA `994844b…`) | config | verified | `nix/eval-data.nix:16,21,37,46` (unchanged since fc458b1). docs/evaluation.md:502-505 |
| "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | structure | stale | `git ls-files eval` (sidecar at 383113d) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import) and `eval/baseline/*.txt` (documented in this same doc). docs/evaluation.md:507. Ruled fix-code, queued (User rulings #2) |
| "確かめた読み（`checked`）は、GSD Path のコーダーのエージェント `build_t001`（Claude）が 2026-12-11 に本文だけから書いたもの … リポジトリの持ち主が出荷の前に行を抜き取って確かめます。人がすべての行を手で確かめたものではありません" | status | verified | `eval/ud-gsd-reading-sample.tsv:6` → "Checked by the GSD Path coder agent (build_t001, Claude) on 2026-12-11; the repository owner spot-checks rows before shipping" (file not in changed set). docs/evaluation.md:507 |
| Mitsume pins (`nix/mitsume.nix`: engine `fetchgit` commit `2eb50237…`, ggml `4b326040…`, weights revision `43996932…` with per-file SHA-256 `fetchurl`; only in `.#eval`, not in `.#fluentim`) | config | verified | `nix/mitsume.nix:18-49`; `nix/eval.nix:7-8,67-69`; `nix/package.nix:21-25` (only `cargoOutputHashes`); FINAL SC6 / M006 project Verify `check-ime-free.sh "$out"` → `check-ime-free: ok` (no mitsume/ggml in closure, deps or symbols). docs/evaluation.md:511-519 |
| Mitsume licences (engine Apache-2.0; `single_kanji.tsv` BSD-3-Clause (Mozc); `signs.tsv`・`emoji_versions.tsv` Unicode License v3; ggml MIT; weights Apache-2.0; `english.dat` not fetched) | integration | verified | pinned store path `/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023`: `LICENSE` = Apache License 2.0, `README.md:121-127` (single_kanji BSD 3-Clause from Mozc; signs/emoji_versions Unicode License v3), `third_party/ggml/LICENSE` = MIT License; Hugging Face API `models/sizumita/mitsume-v1-nano/revision/4399693…` → `license: apache-2.0`; `nix/mitsume.nix:8-9,29-34` fetches no `english.dat`. docs/evaluation.md:513-521 |
| "重みは F16 のまま（固定したコミットの既定）で動かします。Mitsume の作者は、学習データから AJIMEE-Bench の項目を正解表記の 12 文字の一致で除いたと書いています" | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:12` backend `direct-cpu(avx2-f16c,f16)`; dataset card `huggingface.co/datasets/sizumita/mitsume-v1-dataset` README (main) lines 249-263,283: "Output 12-gram benchmark contamination … 0", 12-character decontamination on `output`; owner memo `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md:33`. docs/evaluation.md:523 |
| "評価のコード（`crates/eval`）は fluentim が書いたもので、sweet-ime・sweet-cli から写していません。ライセンスは … MIT" | status | verified | `git log --diff-filter=A -- crates/eval/Cargo.toml` → b16a8fb (M004 T001); import tree `git ls-tree e9c02ca crates/` has no eval; `crates/eval/Cargo.toml` `license.workspace = true`, `Cargo.toml` `license = "MIT"`. docs/evaluation.md:525 |

## Doc: docs/m006-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "この milestone では IME の既定（変換器・採点器・閾値・`hold`）を何も変えていません" | status | verified | `git diff --quiet fc458b1 383113d -- crates/fcitx5 crates/input crates/rule crates/runtime crates/engine` → exit 0; `nix/package.nix` diff only adds the Mitsume `cargoOutputHashes` import. docs/m006-mitsume.md:3,161 |
| Comparison conditions: same `machine: AMD Ryzen 7 9800X3D 8-Core Processor`, `full`, seed `20261211`, UD GSD test 328 lines; verdict file `eval/baseline/mitsume-v1-nano-versus.txt` | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:4,13-14,58` and `eval/baseline/own-x86_64-xsmall.txt:4` same machine line, seed, subset, `corpus: ud-gsd test, lines: 328`; versus file present and reproduced by M006 project Verify `cmp`. docs/m006-mitsume.md:9 |
| "このファイルは M005 の T004（コミット `0f58828`、2026-12-13）で … 測ったもので、この milestone の実行ではありません" | status | verified | `git log --format='%h %ad' -- eval/baseline/own-x86_64-xsmall.txt` → only `0f58828 2026-12-13 T004: …`. docs/m006-mitsume.md:11 |
| "zenz の経路は M006 で変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です" | command | verified | M006 project Verify ran `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt \| grep -qx 'compare: identical'` exit 0 at tree-identical 2d3e4ae. docs/m006-mitsume.md:11,78 |
| Mitsume run args `--engine mitsume --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 2.0`, `quality threads: 1`, latency measured 2026-12-16 after the owner confirmed a quiet machine | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:15,103`; `git log` → 2d4bc4b 2026-12-16; `.project/archive/006-prefix-cutoff/tasks/T006-versus-latency-outcome.md` Log (2026-12-16 quiet-host answer quoted verbatim, run 05:11:25–05:17:08 JST). docs/m006-mitsume.md:12-13 |
| Result table: ajimee 90.76 % (167/184) vs 73.37 % (135/184); mozc oss 88.89 % (272/306) vs 77.45 % (237/306); regression 78.16 % (68/87) vs 72.41 % (63/87); total 86.51 % (340/393) vs 76.34 % (300/393); wrong 1.81 % vs 6.83 %; hold 71.64 % vs 72.62 %; keystrokes 16.040 vs 34.425; p50 3.25 vs 12.94 ms; p95 16.55 vs 60.46 ms; RSS 308 vs 865 MiB; all `not worse: yes` | status | verified | `eval/baseline/mitsume-v1-nano-versus.txt` lines 2-11 identical values and verdicts; counts from `mitsume-v1-nano-x86_64.txt:68,85,89,93` and `own-x86_64-xsmall.txt:66,83,87,91,108`; FINAL SC2/SC5 met. docs/m006-mitsume.md:19-30 |
| "`--versus` の最後の行は `mitsume-v1-nano not worse on every metric: yes`" | status | verified | `eval/baseline/mitsume-v1-nano-versus.txt:12`. docs/m006-mitsume.md:32 |
| "Mitsume は文節を細かく切り（`segments: 120570`、zenz は `60852`）… `implicit flushes: 1495`、zenz は `732`" | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:60,95`; `eval/baseline/own-x86_64-xsmall.txt:57,93`. docs/m006-mitsume.md:37 |
| Per-pass p95 16.66 / 16.49 / 16.53 ms vs 60.52 / 60.29 / 60.63 ms; `judgments` 45213 vs 42885; `cpus: 0-7` | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:108-114`; `eval/baseline/own-x86_64-xsmall.txt:106-107,110-112`. docs/m006-mitsume.md:40 |
| Conditions: feature paths `avx+avx2+f16c+fma` / `avx2`; AJIMEE 184 judged; Mozc 393 judged; engine/model pins; backend string `pruner(ggml-cpu(1t)+direct(avx2)) \| lm.shared(bidir=false, direct-cpu(avx2-f16c,f16))`; `english.dat: not used` | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:6,10-12,67,71,102`; `eval/baseline/own-x86_64-xsmall.txt:6`. docs/m006-mitsume.md:44-47 |
| "Mitsume の報告は `--compare` でもう一度実行し、比べる部分 … がバイト単位で同じでした（`compare: identical`）" | command | verified | M006 project Verify `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt \| grep -qx 'compare: identical'` exit 0 at tree-identical 2d3e4ae; FINAL SC1 observed the same. docs/m006-mitsume.md:48 |
| Author-published values (nano AJIMEE 90.0 %, AJIMEE v2 628 items 76.43 %, Intel p50 8.1 ms), source owner memo § 2 | integration | verified | `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md:21-33` (§ 2: 90.0 %, Intel p50 8.1 ms, v2 628 問 76.43 %); Hugging Face model card at revision 4399693 lines 26,70 state 90.0 %, Intel p50 8.1 ms, 76.43 % on 628-item AJIMEE v2. docs/m006-mitsume.md:52-58 |
| hold rule description (`fluentim_rule::flush_count`, IME `hold` 3) and M005 test sweep 73.44 % → 71.31 % for 3.0 → 2.5 | feature | verified | `crates/rule/src/rule.rs:146` (`flush_count(ready, right_done, hold)`); `eval/baseline/own-x86_64-xsmall-test-sweep.txt` rows 3.0 (73.44 %) and 2.5 (71.31 %). docs/m006-mitsume.md:66 |
| hold table (hold 1: 7.02 %, 67/328 (20.43 %), 61.76 %, 16.911/14.000/35.000, 955; hold 2: 7.24 %, 61/328 (18.60 %), 67.91 %, 25.565/23.000/43.000, 842; hold 3: 6.83 %, 50/328 (15.24 %), 72.62 %, 34.425/32.000/52.000, 732) | status | verified | `eval/baseline/own-x86_64-xsmall-hold1.txt:57-62`, `-hold2.txt:57-62`, `own-x86_64-xsmall.txt:57-62`; same values in `own-x86_64-xsmall-hold-sweep.txt`; all three `ajimee exact match: 135/184`. docs/m006-mitsume.md:72-78 |
| Derived hold figures (8.6〜8.9 keystrokes per step; 0.192 for 3.0→2.5; 45〜46×; 10.86 pt vs 2.13 pt, about 5×) | status | verified | arithmetic on the files above: 34.425−25.565 = 8.860, 25.565−16.911 = 8.654; 34.711−34.519 = 0.192 (test-sweep); 8.654/0.192 = 45.1, 8.860/0.192 = 46.1; 72.62−61.76 = 10.86; 73.44−71.31 = 2.13; 10.86/2.13 = 5.1. docs/m006-mitsume.md:82-84 |
| Operating point: `GAP_GRID` (20 points), zenz dev 69.39 % / 6.19 % / 35.747, chosen `2.0` (dev 63.82 %), next point `2.25` = 70.41 %, dev report 2.84 % / 63.82 % = `gap 2.0:` | status | verified | `crates/eval/src/cutoff.rs:48-50`; `eval/baseline/own-x86_64-xsmall-dev-m006.txt:58,60,62`; `eval/baseline/mitsume-v1-nano-dev-sweep.txt` (2.0 feasible yes 63.82 %, 2.25 feasible no 70.41 %, `chosen:` line verbatim); `mitsume-v1-nano-dev.txt:61,63`; `mitsume-v1-nano-dev-curves.txt:109`. docs/m006-mitsume.md:92-98 |
| Curves inputs: `margin` from `own-x86_64-xsmall-curves.txt`, `gap`/`marginal` from `mitsume-v1-nano-curves.txt` (`--threshold-nats 2.0 --curves`); run-threshold lines equal `== typing ==` (71.64 % / 1.81 %, 72.62 % / 6.83 %) | status | verified | args `mitsume-v1-nano-curves.txt:15`, `own-x86_64-xsmall-curves.txt:12`; `gap 2.0: hold rate 71.64%, wrong-commit rate 1.81%` and `margin 2.7: hold rate 72.62%, wrong-commit rate 6.83%` in the curves sections; T005 Verify checked these equalities (ledger 2d43bac). docs/m006-mitsume.md:108-114 |
| Curves result table (14 rows of `margin` / `gap` / `marginal` hold / wrong values) | status | verified | script comparison of every cell of docs/m006-mitsume.md:120-133 against the `margin`/`gap`/`marginal` lines of `eval/baseline/own-x86_64-xsmall-curves.txt` and `eval/baseline/mitsume-v1-nano-curves.txt` → 0 mismatches (42 cells) |
| "`marginal` の `unmatched` はすべての点で 0 でした（たとえば `marginal 0.5` で `unmatched 0/112306`）" | status | verified | every `marginal` line of `eval/baseline/mitsume-v1-nano-curves.txt` ends `unmatched 0/…`; `marginal 0.5: … unmatched 0/112306`. docs/m006-mitsume.md:137 |
| W(H) table (70 %: 6.78 / 1.85 / 2.84; 72.62 %: 6.78 / 1.81 / 2.72; 80 %: 6.20 / 1.67 / 2.53; 90 %: 6.20 / 1.14 / 1.47) and conclusion that `gap` separates best, `marginal` worse than `gap` | status | verified | recomputed W(H) = min wrong-commit rate over points with hold ≤ H from both curves files → identical 12 values; `gap` lowest at every H. docs/m006-mitsume.md:147-158 |
| Mitsume API facts: `attn_marginal` (`PrunedDag.attn_marginals`), `Conversion::fused_marginals()`, `Conversion::pruned_dag()`, C API `mitsume_conversion_pruned_dag`; eval does not read `last_timing` or `fused_marginals` | integration | verified | pinned store path `…-mitsume-engine-2eb5023/crates/mitsume-core/src/engine.rs:370,375` (`pruned_dag`, `fused_marginals`), `lm_plan.rs:1108` (`attn_marginals`), `crates/mitsume-ffi/include/mitsume.h:268`; `grep -rn 'last_timing\|fused_marginals' crates/eval/src` → none. docs/m006-mitsume.md:165,173,176 |
| Determinism: `result hash: 6e2b304ff2bdd10d`; two Mitsume engines converting at the same time in one process do not repeat, so tests run them in turn | status | verified | `eval/baseline/mitsume-v1-nano-x86_64.txt:104`; `crates/eval/tests/mitsume_judge.rs:29` doc comment ("at the same time in one process do not give repeatable bits"). docs/m006-mitsume.md:175 |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'   # 何も出なければよい`" | command | verified | ran in sidecar at 383113d → no output (rc 1) |
| "`bash scripts/check-nix-output.sh \"$out\"  # exit 0 ならよい`" / "`bin/` がないこと" | command | verified | `scripts/check-nix-output.sh:53` asserts no `$out/bin` (unchanged since fc458b1); M006 project Verify `bash scripts/check-nix-output.sh "$out"` exit 0 at tree-identical 2d3e4ae |
| "取得の後に `sweet-dictc` が `system.dict` を作ります" | feature | verified | `nix/package.nix:131,137,141` (`cargo build … --bin sweet-dictc`, run, install `system.dict`) |
| "`inputs.fluentim.url = \"github:YuSabo90002/fluentim\";`" | integration | verified | primary repo `git remote -v` → `https://github.com/YuSabo90002/fluentim.git` |
| "`fluentim: zenz model loaded from <out>/share/fluentim/zenz-v3.1-xsmall (runtime: own, kernel: avx2; system.dict: <out>/share/fluentim/system.dict)`" | feature | verified | `crates/fcitx5/src/lib.rs:142-144,171` (`runtime_note` → `runtime: own, kernel: <label>`; unchanged since fc458b1); M006 project Verify D-Bus harness (checks this load line) exit 0 at tree-identical 2d3e4ae |
| "`runtime:` は … `own`。ほかの採点器は M005 で消したので、選べません" / "`kernel:` は … （`scalar`・`avx2`・`neon`）" | feature | verified | `crates/fcitx5/src/lib.rs:142-144` (always `own`); `grep -rn FLUENTIM_RUNTIME crates` → none (sidecar at 383113d); `crates/runtime/src/kernel.rs:32-39` labels incl. `neon` (unchanged since fc458b1) |
| Henkan works like Ctrl+J; machine check "`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（keysym 0xFF23）" | feature | verified | `crates/fcitx5/src/keysym.rs:26,52,98` `HENKAN_MODE = 0xff23` → `Key::Convert`; `crates/fcitx5/tests/keysym.rs` exists; workspace tests and D-Bus harness exit 0 in M006 project Verify |
| "候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し" | feature | verified | `crates/fcitx5/cpp/engine.cpp:344,348` (`kReanchorDelayUsec = 100 * 1000`; unchanged since fc458b1) |
| "上限 4000 バイトの手前なので" | config | verified | `crates/input/src/lib.rs:218` `PREEDIT_MAX_BYTES = 4000` (unchanged since fc458b1) |
| "単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）が固定しています" | structure | verified | both files exist (`ls crates/input/tests` at 383113d) |
| config.txt syntax (first `=`, trim, `#` comments, later line wins, missing key → default) | config | verified | `crates/fcitx5/src/config.rs:327-352` (`split_once('#')`, `split_once('=')`, `trim`, sequential `set`; unchanged since fc458b1) |
| Key table ranges/defaults (`threshold_nats` default `2.7`, `strong_nats` `1.39`, `hold` 1〜4 default 3, `stable_k` ≥1 default 1, `punct` attach/count, `comma` attach/period, `zenz_model` xsmall/small) | config | verified | `crates/fcitx5/src/config.rs:158-175,263`; `crates/rule/src/values.rs:7-14,22`; `crates/input/src/lib.rs:337` (all unchanged since fc458b1). docs/walkthrough.md:353 |
| "`right_context` は key ではありません（書くと知らない key になります）" | config | verified | absent from `KEYS` (`crates/fcitx5/src/config.rs:42-59`); fixed at 3 (`:166`); unchanged since fc458b1 |
| Summary log line "`fluentim: config: threshold_nats = 2.7, strong_nats = 1.39, hold = 3, … log_exclude = foot,…,proton-pass`" | feature | verified | `crates/fcitx5/src/lib.rs:405`; `Settings::summary` + `value` (`crates/fcitx5/src/config.rs:185-220`), unchanged since fc458b1; M005 FINAL SC3 observed this line in the harness (`.project/archive/005-own-runtime/review/FINAL.md:34`) |
| Error examples "`config.txt:2: 知らない key \"foo\" を無視しました`", "`key \"hold\" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`", "`… key \"comma\" … attach か period でなければなりません（\"both\"）`" | feature | verified | `crates/fcitx5/src/config.rs:314-352` (`show_key`, `parse_config`); `crates/rule/src/values.rs:14`; `crates/input/src/lib.rs:337`; unchanged since fc458b1 |
| "`fluentim: zenz model small loaded from <out>/share/fluentim/zenz-v3.1-small (runtime: own, kernel: …)`" / "`fluentim: zenz model small not found; keeping the current model`" | feature | verified | `crates/fcitx5/src/lib.rs:193,197` (unchanged since fc458b1) |
| "`FLUENTIM_ZENZ` を設定しているときはそのパス" / "`FLUENTIM_DICT`（ファイル）と `FLUENTIM_ZENZ`（モデルのディレクトリ）" | config | verified | `crates/fcitx5/src/lib.rs:108-139`; `crates/runtime/src/model.rs:394`, `crates/runtime/src/lib.rs:220` (all unchanged since fc458b1) |
| "fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけ" | structure | verified | `crates/fcitx5/cpp/engine.cpp:319` (unchanged since fc458b1) |
| "`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API …はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り …` の 2 行が `ok`" | command | verified | ran in sidecar at 383113d: both lines `ok` (overall exit 1 only on `cargo tree`/`cargo metadata`, which need the devShell); M006 project Verify ran `nix develop -c bash scripts/check-privacy.sh` exit 0 at tree-identical 2d3e4ae |
| "`CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml`" | command | verified | not re-run here; M006 project Verify ran `FLUENTIM_TEST_ASSETS=… FLUENTIM_TEST_MITSUME=… CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` (covers the fcitx5 crate) exit 0 at tree-identical 2d3e4ae |
| "`CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh \"$out\"`" | command | verified | M006 project Verify `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` exit 0 at tree-identical 2d3e4ae; FINAL SC6 re-run `ALL PASSED`, 218 ok checks (`.project/archive/006-prefix-cutoff/review/FINAL.md`) |
| "fcitx5 のログに `fluentim: zenz model loaded from $out/share/fluentim/zenz-v3.1-xsmall` がある" (harness check) | feature | verified | `crates/fcitx5/tests/dbus_harness.py` checks the load line (`grep -n '(runtime: own, kernel: ' crates/fcitx5/tests/dbus_harness.py` matches; unchanged since fc458b1); `crates/fcitx5/src/lib.rs:171` |
| "`run-dbus-harness.sh` が `fcitx5 did not start` で止まる" | feature | verified | `crates/fcitx5/tests/dbus_harness.py:133` (unchanged since fc458b1) |
| "ログに `fluentim: system.dict not found` か `fluentim: zenz model not found`" | feature | verified | `crates/fcitx5/src/lib.rs:163,167` (unchanged since fc458b1) |
| "置き場が 0700 … `YYYY-MM-DD.jsonl` が 0600"; "`fluentim: 入力ログ:` で始まる警告が 1 回だけ" | feature | verified | `crates/log/src/writer.rs:87,119,130,149-169` (unchanged since fc458b1) |
| "`log = maybe` … `key \"log\" の値が不正なので既定値 on にしました: on・off・true・false のどれかでなければなりません（\"maybe\"）`" | feature | verified | `crates/fcitx5/src/config.rs:303-310,346-349` (unchanged since fc458b1) |
| 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | status | unverifiable | `docs/walkthrough.md:709-848` contains only blank templates; `grep -n '^### 20' docs/walkthrough.md` → none at 383113d. Ruled accept-drift (User rulings #6: records live outside the repo) |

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
| 1 | fix-code | fix-code（M009 で消すまで待ち行列）（推奨） | no |
| 2 | fix-code | fix-code（M009 で消すまで待ち行列）（推奨） | no |
| 3 | accept-drift | accept-drift（記録はリポジトリ外）（推奨） | n/a (accept-drift) |
| 4 | fix-doc | fix-doc（測った値に直す）（推奨） | T005 |
| 5 | fix-doc | fix-doc（実際のやり方を書く）（推奨） | T005 |
| 6 | accept-drift | accept-drift（記録はリポジトリ外）（推奨） | n/a (accept-drift) |
| 7 | fix-doc | fix-doc（M007 で文書を直す）(推奨) | T002 |
| 8 | fix-doc | fix-doc（M007 で文書を直す）(推奨) | T002 |

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | stale | fix-code | Already ruled fix-code (User rulings #1, planned no): remove `eval/everyday.tsv` and `eval/newwords.tsv` in the queued milestone; otherwise reword to list them and `eval/baseline/` |
| 2 | docs/evaluation.md | "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | stale | fix-code | Same as #1 (User rulings #2, planned no); line moved to docs/evaluation.md:507 |
| 3 | README.md | "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #3); no action |
| 6 | docs/walkthrough.md | 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #6); no action |
| 7 | docs/evaluation.md | "実行し直せるのは `runtime: own` の行がある報告だけです。`runtime: own` がない報告（M004 の基準すべてと、ほかの sweet-zenz で記録した報告）は … 終了状態 1" | stale | fix-doc | Say `runtime: own` and `runtime: mitsume` reports can be rerun (Mitsume reruns its recorded args with `--mitsume-assets` from the command line); refuse only reports without either line |
| 8 | docs/evaluation.md | "`eval/baseline/` の報告は … 採点器で 2 つに分かれます" (sweet-zenz records vs `own-` files) | stale | fix-doc | Add the third group (`mitsume-v1-nano-*`, `runtime: mitsume`, rerunnable with `--compare`) and note the header-less `*-sweep.txt`/`-versus.txt` summaries are not reports |
