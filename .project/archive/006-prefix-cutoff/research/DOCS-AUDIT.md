# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-14
Audited HEAD: fc458b1f317db7b953cb7d4fac699ce9c2f36f06
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 111 |
| stale | 2 |
| aspirational | 0 |
| unverifiable | 2 |
| descriptive docs (no testable claims) | 460 |

Worst drift: README.md:199 and docs/evaluation.md:398 still say `eval/ud-gsd-reading-sample.tsv` is the only evaluation file in the repository, but the sweet-ime-imported `eval/everyday.tsv` and `eval/newwords.tsv` are still tracked (ruled fix-code, queued for M009).

Evidence notes: delta audit from prior Audited HEAD 0f6c977 (ancestor of fc458b1) over the supplied changed set; no `.claude/` path changed, so the 460 GSD bundle docs stay descriptive. Project commands ran only in the supplied sidecar at fc458b1: `scripts/check-provenance.sh` (exit 0), `scripts/check-privacy.sh` (every code/index line ok; overall exit 1 only because `cargo tree`/`cargo metadata` need the devShell), `git ls-files` checks. Nix builds, workspace tests, the D-Bus harness, eval `--compare`/`--against` and qemu-aarch64 runs were not run here (brief: no nix builds, full suites or emulation); those claims cite the archived M005 project Verify (`.project/archive/005-own-runtime/build/verify-ledger.jsonl`, commit f4ba8d8, exit 0) and task Verifies, plus `.project/archive/005-own-runtime/review/FINAL.md`. `git diff --stat f4ba8d8 fc458b1 -- . ':!.project'` is empty, so that product tree is identical to the audited HEAD.

## Doc: .claude/CLAUDE.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "@../AGENTS.md" / "@../WORKFLOW.md" (imports resolve to root files) | structure | verified | unchanged: `AGENTS.md` and `WORKFLOW.md` exist at repo root (`ls` in sidecar at 0f6c977); `.claude/CLAUDE.md:1-2` |

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at fc458b1) → `ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない`, `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … の語はない` |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | `crates/log/src/paths.rs:6-14` at fc458b1 (`$XDG_STATE_HOME/fluentim/log` when absolute, else `$HOME/.local/state/fluentim/log`) |
| "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | config | verified | `crates/fcitx5/src/config.rs:52` (`"zenz_model"` in `KEYS`), `:173` (default `ZenzModel::Xsmall`) |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/runtime・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | verified | `ls crates` (sidecar at fc458b1) → dictc engine eval fcitx5 input log rule runtime; `flake.nix`, `nix/` exist. Every named path exists; `crates/eval` is covered by "など" |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "日本語版は PR 作成画面の URL に template=japanese.md を追加すると使えます" | structure | verified | `.github/PULL_REQUEST_TEMPLATE/japanese.md` exists (sidecar at fc458b1) |
| "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/runtime, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | verified | `ls crates` → dictc engine eval fcitx5 input log rule runtime (no `crates/zenz`, `crates/cli`); `flake.nix`, `nix/` exist. List omits `crates/eval`; it is a prompt list, not a completeness claim |

## Doc: AGENTS.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Run the first successful interpreter with `-B .gsd-path/status_runtime.py --repo <absolute-root>`" (launcher present in this repo) | config | verified | unchanged: `git ls-files .gsd-path` → `.gsd-path/runtime.json`, `.gsd-path/status_runtime.py` |

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Linux の fcitx5 だけを対象にします … IBus・macOS・Windows・Android には対応しません" | structure | verified | `flake.nix:9-12` systems `x86_64-linux`,`aarch64-linux` only; `ls crates` has no android/macos/tsf; `check-privacy.sh` (sidecar) → `ok index: 範囲外のクレート・android/・macos/ … に追跡ファイルはない`. README.md:11 |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar at fc458b1) → `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … の語はない`. README.md:12 |
| "設定とデータは `$XDG_CONFIG_HOME/fluentim` … `$XDG_DATA_HOME/fluentim` … sweet-ime の … 読みも書きもしない" | config | verified | `crates/engine/src/paths.rs:3-28` (`APP_DIR = "fluentim"`, XDG_CONFIG_HOME/.config, XDG_DATA_HOME/.local/share). README.md:13 |
| "入力ログは `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）" | config | verified | `crates/log/src/paths.rs:6-14` (absolute XDG_STATE_HOME, else `$HOME/.local/state`). README.md:13 |
| "addon 名・入力メソッド名とも `fluentim`" | config | verified | `crates/fcitx5/data/fluentim-addon.conf.in:2` `Name=fluentim`; `crates/fcitx5/data/fluentim.conf:2,6` `Name=fluentim`, `Addon=fluentim` |
| "決定の条件を満たさない保留中の文節 … 「〔 〕」で囲み … 色も独自の窓も使わず" | feature | verified | `crates/input/src/lib.rs:221,223` (`PENDING_OPEN`/`PENDING_CLOSE` 〔…〕); test `crates/input/tests/pending_display.rs`; window check `ok` in `check-privacy.sh`; M005 project Verify `cargo test --workspace --locked` exit 0 at f4ba8d8 (`.project/archive/005-own-runtime/build/verify-ledger.jsonl`; `git diff --stat f4ba8d8 fc458b1 -- . ':!.project'` empty) |
| "候補表示中: `Ctrl+J`（変換キーも同じ）で … fcitx5 の候補窓 … 下の欄に範囲の読み" | feature | verified | `crates/fcitx5/src/keysym.rs:26,52` (`HENKAN_MODE = 0xff23` → `Key::Convert`); `crates/fcitx5/cpp/engine.cpp:312-322` (`CommonCandidateList`, `setGlobalCursorIndex`, `setAuxDown`); test `crates/input/tests/candidate.rs` passes in M005 project Verify (f4ba8d8, tree-identical) |
| "編集モード: … `BackSpace` で、末尾の文節だけを打ったローマ字に戻して直す" | feature | verified | test `crates/input/tests/edit_mode.rs`; M005 project Verify `cargo test --workspace --locked` exit 0 at tree-identical f4ba8d8 |
| "強制確定: 普段の入力中の `Ctrl+K` で先頭の文節をその場で流す … 確定ログ（左の文脈）を消す" | feature | verified | test `crates/input/tests/forced.rs`; workspace tests exit 0 in `.project/archive/005-own-runtime/build/verify-ledger.jsonl` (f4ba8d8, tree-identical to fc458b1) |
| "英日の判別: ローマ字として読み切れない英単語 … 直後の Space で … 半角の空白（U+0020）" | feature | verified | `crates/engine/src/english.rs:19` (`WORD_LIST = include_str!("english_words.txt")`); tests `crates/input/tests/english_space.rs`, `english_classify.rs`, `english_hold.rs`, `english_candidates.rs` pass in M005 project Verify workspace run |
| "入力ログ: … パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM・アプリ名が分からない場面では記録しない" | feature | verified | `crates/fcitx5/src/logging.rs:24-53` (Password/Terminal/Sensitive flags, last-`/` name, case-insensitive exclude); `crates/fcitx5/tests/log_gate.rs` |
| "読点の扱いを `comma = attach\|period` で選べる（既定 `attach`）" | config | verified | `crates/input/src/lib.rs:337` (`attach か period`); `crates/fcitx5/src/config.rs:170` default `Comma::Attach`, `:198-199` labels |
| "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | integration | unverifiable | Route support is fcitx5's frontends; repo proof would be the author's per-route records, but `docs/walkthrough.md:709-848` 記録欄 still holds only blank templates (`grep -n '^### 20' docs/walkthrough.md` → none at fc458b1). Ruled accept-drift (User rulings #3: records live outside the repo) |
| "設定画面はありません（作らない）。sweet-ime の設定画面・更新確認・外部通信の変換・学習・打ち間違いの補正は外してあります" | feature | verified | `ls crates` has no settings/ui/installer; `check-privacy.sh` → `ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit … はない`; `crates/zenz` deleted in M005 (f304178) |
| "`nix build .#default        # = .#fluentim`" | command | verified | `flake.nix:22-23` (`default = fluentim`); M005 project Verify ran `nix build .#fluentim` exit 0 at f4ba8d8 (`git diff --stat f4ba8d8 fc458b1 -- . ':!.project'` empty) |
| "出力には … `lib/fcitx5/fluentim.so`、… `share/fluentim/system.dict` … `zenz-v3.1-xsmall/` … `zenz-v3.1-small/` … `licenses/`" | structure | verified | `nix/package.nix:131-139`; `scripts/check-nix-output.sh:31-38` expected list; M005 project Verify `check-nix-output.sh` exit 0 at tree-identical f4ba8d8 |
| "導入の大きさは 173M 増えます（`nix build .#fluentim` の出力の `share/fluentim/zenz-v3.1-small` を `du -sh` で測った値）" | status | verified | T006 Verify (`.project/archive/005-own-runtime/build/verify-ledger.jsonl`, commit f304178, result pass, exit 0) includes `grep -qF "$(du -sh "$out/share/fluentim/zenz-v3.1-small" \| cut -f1)" README.md`; T006 log records `173M` for `/nix/store/gm9aljhq…-fluentim-0.1.0`; `git diff --stat f304178 fc458b1 -- . ':!.project'` empty. README.md:46 |
| "fcitx5 の addon に `packages.<system>.fluentim`（または `overlays.default` の `fluentim`）" | config | verified | `flake.nix:22,66-67` |
| "key は `threshold_nats`・`strong_nats`・`hold`・… ・`log_exclude` です" | config | verified | `crates/fcitx5/src/config.rs:42-59` (`KEYS`, same 16 keys in the same order) |
| "保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません" | feature | verified | `crates/fcitx5/src/lib.rs:22,297,392-405` (mtime compared per key event, `reload_config`); tests `crates/input/tests/reload.rs`, `crates/fcitx5/tests/config_txt.rs` |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 2.7・strong 1.39（自前のランタイムで測り直して記録した再較正の値）・…・`zenz_model = xsmall`）" | config | verified | `crates/fcitx5/src/config.rs:17-18,158-175` (`threshold_nats: 2.7`, `strong_nats: 1.39`, `Punct::Attach`, `Comma::Attach`, `ZenzModel::Xsmall`); `eval/baseline/own-x86_64-xsmall.txt:13` `args: … --threshold-nats 2.7 --strong-nats 1.39`. README.md:55 |
| "知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります" | feature | verified | `crates/fcitx5/src/config.rs:327-352` (`parse_config`: one warning per line, `settings.reset(key)`) |
| "fluentim は config.txt を読むだけで、書きません" | feature | verified | `check-privacy.sh` (sidecar) → `ok code: fcitx5 クレート・状態機械・規則のクレートに … ファイルへの書き込みの API の参照はない` |
| "`bash scripts/check-nix-output.sh \"$(nix build --no-link --print-out-paths .#default)\"`" | command | verified | M005 project Verify (`bash scripts/check-nix-output.sh "$out"` on `.#fluentim` = `.#default`) exit 0 at tree-identical f4ba8d8 |
| "出典の記録は `bash scripts/check-provenance.sh` で確かめられます" | command | verified | ran in sidecar at fc458b1 → `check-provenance: ok`, exit 0 |
| "置き場がなければ … 0700 のディレクトリとして作ります。日ごとのファイルは 0600" | feature | verified | `crates/log/src/writer.rs:119,130` (`.mode(0o700)`, `.mode(0o600)`) |
| "グループ・他人に読める権限なら、書かずに … `fluentim: 入力ログ:` で始まる警告を 1 回だけ … git のリポジトリの中 … も書きません" | feature | verified | `crates/log/src/writer.rs:87`; `crates/log/src/paths.rs:21` (`inside_git_repo`) |
| "ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は … 地方時の日付で（`TZ` に従う）" | feature | verified | `crates/log/src/writer.rs:145-169` (`localtime_r`, `{y:04}-{m:02}-{d:02}.jsonl`) |
| "どの行も次のキーを持ちます。`v`・`t`・`ctx`・`kind`" / kind table (`boundary`,`flush`,`reselect`,`edit`,`backspace`, causes, triggers, `forced`) | structure | verified | `crates/log/src/lib.rs:24-122` (`FORMAT_VERSION = 1`, `Record`, `Event`, `Cause`, `Trigger::forced`) |
| "英語の語は既定で文字数だけです … `log_english = on` を書くと、表記と打鍵も残します" | config | verified | `crates/log/src/lib.rs:46-50` (Option fields); `crates/fcitx5/src/config.rs:128` (`english: false` default) |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (terminals and password managers list) | config | verified | `diff` of the quoted names in `crates/fcitx5/src/config.rs:64-110` against README.md:118-119 → identical (42 names, same order) |
| "`log_exclude` … 既定に足すだけで、既定は消せません" | config | verified | `crates/fcitx5/src/config.rs:135-145` (`exclusion_list` = defaults + added) |
| Input-log key table (`log` on, `log_xim`/`log_unknown_apps`/`log_english` off, `on・off・true・false`) | config | verified | `crates/fcitx5/src/config.rs:128,303-310` (`LogSettings::default`, `on_off_flag`) |
| "オフラインの評価コマンド `nix run .#eval`" | command | verified | `flake.nix:51-54` (`apps.eval` → `bin/fluentim-eval`); M005 project Verify ran `nix build .#eval` and `unshare -rn "$ev/bin/fluentim-eval" --compare …` exit 0 at tree-identical f4ba8d8 |
| "コミット: `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）… 上流の履歴は取り込んでいません" | status | verified | `scripts/check-provenance.sh` checks single root + Source/Commit/Version lines; run in sidecar → ok |
| "<https://wordlist.aspell.net>（SCOWL、size 35、US）から作った `crates/engine/src/english_words.txt`" | integration | verified | `assets/licenses/english-words.txt:1-2`; `crates/engine/src/english.rs:19` |
| "Mozc OSS 辞書 … rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`" | config | verified | `nix/package.nix:22` |
| "SudachiDict … raw 版 `20261015`、small・core・notcore の語彙" | config | verified | `nix/package.nix:26-34` (`sudachiVersion`, `small_lex`, `core_lex`, `notcore_lex`) |
| "zenz-v3.1-xsmall、rev `a728931c…`" / "zenz-v3.1-small、rev `344612e3…`" | config | verified | `nix/package.nix:59,69` |
| "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | structure | stale | `git ls-files eval` (sidecar at fc458b1) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import) and 21 `eval/baseline/*.txt`. README.md:199. Ruled fix-code, queued for M009 (User rulings #1) |
| "辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません" | structure | verified | `git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'` (sidecar) → no output (rc 1) |

## Doc: WORKFLOW.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Project installs record the selected runtime in `.gsd-path/runtime.json` and keep a stable launcher at `.gsd-path/status_runtime.py`" | config | verified | unchanged: `git ls-files .gsd-path` → both files; `.gsd-path/runtime.json` `schema gsd-path/runtime/v1`, `version 1.7.1` |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "IME と同じ `InputMachine` と今のエンジン（`fluentim_rule::Engine`）に打鍵を 1 つずつ渡し" | feature | verified | `crates/eval/src/replay.rs:14-15,65` (`fluentim_input::InputMachine`, `fluentim_rule::Engine`) |
| "`nix run .#eval -- --subset reduced`" / "`unshare -rn \"$ev/bin/fluentim-eval\" --subset reduced`" | command | verified | `flake.nix:25-28,51-54`; M005 project Verify ran `nix build .#eval` + `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt` (a `--subset reduced` rerun) exit 0 at tree-identical f4ba8d8 |
| "`nix run .#eval-aarch64 -- --subset reduced --latency-passes 0`" … "`bin/fluentim-eval-aarch64`" … "`emulation:` は `qemu-aarch64`" | command | verified | `flake.nix:34-41,57-61` (x86_64-only `eval-aarch64` app → `bin/fluentim-eval-aarch64`); `nix/eval.nix:10` sets `FLUENTIM_EVAL_EMULATION=qemu-aarch64`; `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` header `emulation: qemu-aarch64`. Not run here (qemu excluded by brief); static evidence |
| "使い方の誤りは終了状態 2、実行時の誤りは 1" | feature | verified | `crates/eval/src/main.rs:12-15,41-46` (`ExitCode::from(1)` / `ExitCode::from(2)`) |
| Usage lines (`[--model xsmall\|small] … [--kernel auto\|scalar] [--activations int8\|f32] [--threshold-nats <x>] [--strong-nats <y>] [--typing-split test\|dev] …` and `--against … --latency-against … --report …`) | config | verified | `crates/eval/src/cli.rs:13` (`USAGE`, same options) |
| Option defaults (`--model xsmall`, `--subset full`, `--seed 20261211`, `--threads 8`, `--latency-passes 3`, `--kernel auto`, `--activations int8`, thresholds = IME default `2.7` / `1.39`, `--typing-split test`) | config | verified | `crates/eval/src/cli.rs:9-11,80-83,128-140` (`ime_thresholds()` reads `sweet_fcitx5::Settings::default()`; `crates/fcitx5/src/config.rs:162-163` 2.7 / 1.39) |
| "`dev` は `--subset full` とだけ使える（ほかは使い方の誤り、終了状態 2）" | feature | verified | `crates/eval/src/cli.rs:285` (`--typing-split dev needs --subset full` UsageError) → `main.rs:44` exit 2 |
| "`-h`・`--help` で使い方を出します" / "`--opt=value` … 同じオプションを 2 回書くと後のほうが効きます" | feature | verified | `crates/eval/src/cli.rs:180-191` |
| "旧採点器 sweet-zenz と、それを選ぶ `--runtime`・`--score-delta` は M005 で消したので、今は知らないオプション（使い方の誤り、終了状態 2）" | feature | verified | `crates/eval/src/cli.rs:194-213` (`known` list has neither; else `unknown argument` UsageError → exit 2); `ls crates` has no `zenz`; T006 Verify checked `--runtime own` exits 2 (ledger f304178 pass) |
| Subset table (`reduced` 15 / 50 / 100; `smoke` ITA recitation 10 / 5 / 10) | config | verified | `crates/eval/src/subset.rs:10-23`; `crates/eval/src/corpus/mod.rs:55,69` (smoke = ITA recitation) |
| Section order `header`,`data`,`typing`,`conversion`,`distributions`,`golden`,`latency` | structure | verified | `grep -n '^== ' eval/baseline/own-x86_64-xsmall.txt` → lines 1,13,54,64,92,98,103 in that order |
| "`commit: <rev>` … `self.rev`、なければ `self.dirtyRev`、なければ `unknown`" | config | verified | `flake.nix:19` |
| "`feature path:` … `Kernel::label()`: `avx2` … `neon` … `scalar`" | feature | verified | `crates/runtime/src/kernel.rs:33-39`; baseline headers `feature path: avx2` (own x86_64) and `neon` (own aarch64) |
| "`emulation:` … 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`）" | config | verified | `crates/eval/src/machine.rs:32-37` |
| "`args:` … `--kernel` の後に ` --activations` が続く。閾値が `3.0 / 1.39` でないときは ` --threshold-nats <x> --strong-nats <y>` … `--typing-split dev` のときは最後に" | config | verified | `crates/eval/src/cli.rs:296-314` (`canonical_args`); `eval/baseline/own-x86_64-xsmall-dev.txt` args end `--threshold-nats 2.5 --strong-nats 1.39 --typing-split dev` |
| "`length-bound holds: <n>` … `n_positions`（1024）を超えると … `Scored::TooLong`" | feature | verified | `crates/eval/src/typing.rs:170-174`; `crates/runtime/src/lib.rs:25,68,195,289` |
| golden section: `score calls`, `too-long calls`, `score-dump hash` (FNV-1a offset `0xcbf29ce484222325`, prime `0x100000001b3`, TooLong → `0xFFFFFFFF`), `cold-prefill hash` | structure | verified | `crates/eval/src/golden.rs:12-19,82,133-137`; `crates/eval/src/lib.rs:222` (`set_score_log(true)`) |
| "点数のビットは `crates/eval/tests/golden_bits.rs` が … 確かめています" | structure | verified | `crates/eval/tests/golden_bits.rs` exists; runs in M005 project Verify `cargo test --workspace` exit 0 (f4ba8d8, tree-identical) |
| "`peak resident memory` … `/proc/self/status` の `VmHWM`" | feature | verified | `crates/eval/src/memory.rs:1-21`; `eval/baseline/own-x86_64-xsmall.txt` has it inside `== latency ==` |
| "同じなら `compare: identical` を出して終了状態 0、違えば … 終了状態 1" | feature | verified | `crates/eval/src/main.rs:19-36` (`compare_run`) |
| "`runtime: own` がない報告 … 終了状態 1" / "`--activations` がない報告 … `--activations f32` で実行し直します" / "`--threshold-nats` … がない報告は … `3.0 / 1.39`" | feature | verified | `crates/eval/src/compare.rs:6-10,39-44,55-66` (`ensure_own` bail, `f32_before_int8`, `RECORDED_THRESHOLD_NATS`/`RECORDED_STRONG_NATS` = 3.0/1.39 at `cli.rs:76-77`) |
| `--against` output lines and "`verdict: not worse` なら終了状態 0、`worse` なら 1" | feature | verified | `crates/eval/src/against.rs:7,70,111-120`; `crates/eval/src/main.rs:52-61` |
| "今の既定… `--compare eval/baseline/own-x86_64-xsmall-reduced.txt`" (rerun gives `compare: identical`) | command | verified | M005 project Verify `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt \| grep -qx 'compare: identical'` exit 0 at tree-identical f4ba8d8. aarch64 `--compare` not run (qemu excluded); its hash equality is checked statically below |
| "`nix run .#eval -- --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt`" → `verdict: not worse` | command | verified | M005 project Verify runs exactly this `--against` with `grep -qx 'verdict: not worse'`, exit 0 at tree-identical f4ba8d8 |
| Baseline grouping: sweet-zenz records (`x86_64-xsmall.txt`・`x86_64-small.txt`・`x86_64-xsmall-reduced.txt`・`aarch64-xsmall-reduced-qemu.txt`・`x86_64-xsmall-remeasured.txt`・`x86_64-xsmall-dev.txt`) have no `runtime:` line or `runtime: sweet-zenz`; `own-` files are `runtime: own` | structure | verified | `git ls-files eval/baseline` → 21 files = 6 named sweet-zenz + 15 `own-`/score-delta; header grep: the 6 have no `runtime:` line or `runtime: sweet-zenz`; every `own-*` report has `runtime: own` |
| "測った環境: … `17a6e12` … `-dirty` … AMD Ryzen 7 9800X3D" (M004 sweet-zenz records) | status | verified | headers of `x86_64-xsmall.txt`, `x86_64-small.txt`, `x86_64-xsmall-reduced.txt`, `aarch64-xsmall-reduced-qemu.txt` → `commit: 17a6e12f39b3…`; `git log -1 17a6e12` → `build: wave 2 review passed` |
| "x86_64 の `reduced` と aarch64 の `reduced` の違いは … `margin:` の p10 の 1 行（`0.656` と `0.657`）だけ" | status | verified | `diff <(sed 1,11d eval/baseline/x86_64-xsmall-reduced.txt) <(sed 1,11d eval/baseline/aarch64-xsmall-reduced-qemu.txt)` → only line 77 `p10 0.656`/`0.657` |
| Own hashes: f32 reduced `bfceb4f8fd0daa2f` (x86_64 = qemu-aarch64), f32 smoke `1fcb198368c457a5` (both), int8 reduced `4c396d84eb45a662`, int8 smoke `d5cbd696b3cc708f` (both), score-delta = `own-x86_64-xsmall.txt` `9f1421d1cce4bf95`; cold-prefill equal | status | verified | `grep '^score-dump hash\|^cold-prefill hash' eval/baseline/own-*.txt` → exactly these values, each cold-prefill equal to its score-dump hash |
| `own-x86_64-xsmall.txt`: "6.83 %・72.62 %・34.425・135/184" and "`judgment p95: 60.46 ms`（3 回それぞれ 60.52・60.29・60.63 ms）"; `x86_64-xsmall-remeasured.txt` `66.80 ms`; `own-x86_64-xsmall-f32.txt` `96.09 ms` | status | verified | `grep` in those files → `wrong-commit rate: 6.83%`, `hold rate: 72.62%`, `mean 34.425`, `135/184 (73.37%)`, `judgment p95: 60.46 ms`, pass p95 60.52/60.29/60.63; remeasured `66.80 ms`; f32 `96.09 ms` |
| "`chosen: threshold_nats 2.7 strong_nats 1.39 (selected on the test split)`" | status | verified | `eval/baseline/own-x86_64-xsmall-test-sweep.txt` last line identical |
| score-delta block (`scored candidates: 598461`, `nonzero deltas: 598460`, `min -5.257 … max 4.216`, `abs delta: p50 0.038, p95 0.156, max 5.257`) | status | verified | `eval/baseline/own-xsmall-score-delta.txt` `== score delta ==` section, identical lines |
| "行の中の連続する 8 個ずつの組（`INT8_GROUP = 8`）" / "AVX-512 VNNI … 512 ビットの `vpdpbusd` … AVX-VNNI か AVX2" | feature | verified | `crates/runtime/src/model.rs:192`; `crates/runtime/src/kernel.rs:480,537-538,570,620-657`; `crates/runtime/src/lib.rs:81` |
| "IME の既定の閾値（`sweet_fcitx5::Settings::default()`）を … `2.7 / 1.39` にしました … `fluentim_rule::RuleConfig::default()` は変えていません" | config | verified | `crates/fcitx5/src/config.rs:162-163` (2.7 / 1.39); `crates/rule/src/rule.rs:56` (`RuleConfig` default `threshold_nats: 3.0, strong_nats: 1.39`) |
| "T006 で、旧採点器 sweet-zenz（`crates/zenz`）と `sweet-cli`（`crates/cli`）… を消しました。今の採点器は自前のランタイムだけです" | status | verified | `ls crates` → no `zenz`, `cli`; `grep -rn FLUENTIM_RUNTIME crates docs README.md` → none; FINAL SC4 met (`.project/archive/005-own-runtime/review/FINAL.md:39-41`) |
| Data pins table (UD GSD `33e7310…`, AJIMEE `401666c…`, Mozc `2b9916d…`, ITA `994844b…`) | config | verified | `nix/eval-data.nix:16,21,37,46` |
| "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | structure | stale | `git ls-files eval` (sidecar at fc458b1) → also `eval/everyday.tsv`, `eval/newwords.tsv` (sweet-ime import) and `eval/baseline/*.txt` (documented in this same doc). docs/evaluation.md:398. Ruled fix-code, queued for M009 (User rulings #2) |
| "確かめた読み（`checked`）は、GSD Path のコーダーのエージェント `build_t001`（Claude）が 2026-12-11 に本文だけから書いたもの … リポジトリの持ち主が出荷の前に行を抜き取って確かめます。人がすべての行を手で確かめたものではありません" | status | verified | `eval/ud-gsd-reading-sample.tsv:6` → "Checked by the GSD Path coder agent (build_t001, Claude) on 2026-12-11; the repository owner spot-checks rows before shipping" — doc now states the recorded process (docs/evaluation.md:398); fixed by T006 (User rulings #5) |
| "評価のコード（`crates/eval`）は fluentim が書いたもので、sweet-ime・sweet-cli から写していません。ライセンスは … MIT" | status | verified | `git log --diff-filter=A -- crates/eval/Cargo.toml` → b16a8fb (M004 T001); import tree `git ls-tree e9c02ca crates/` has no eval; `crates/eval/Cargo.toml` `license.workspace = true`, `Cargo.toml` `license = "MIT"` |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'   # 何も出なければよい`" | command | verified | ran in sidecar at fc458b1 → no output |
| "`bash scripts/check-nix-output.sh \"$out\"  # exit 0 ならよい`" / "`bin/` がないこと" | command | verified | `scripts/check-nix-output.sh:8` asserts no `$out/bin`; M005 project Verify `check-nix-output.sh "$out"` exit 0 at tree-identical f4ba8d8 |
| "取得の後に `sweet-dictc` が `system.dict` を作ります" | feature | verified | `nix/package.nix:121,127,131` |
| "`inputs.fluentim.url = \"github:YuSabo90002/fluentim\";`" | integration | verified | primary repo `git remote -v` → `https://github.com/YuSabo90002/fluentim.git` |
| "`fluentim: zenz model loaded from <out>/share/fluentim/zenz-v3.1-xsmall (runtime: own, kernel: avx2; system.dict: <out>/share/fluentim/system.dict)`" | feature | verified | `crates/fcitx5/src/lib.rs:142-144,171` (`runtime_note` → `runtime: own, kernel: <label>`); FINAL SC3 observed this exact line in the D-Bus harness (`.project/archive/005-own-runtime/review/FINAL.md:34`) |
| "`runtime:` は … `own`。ほかの採点器は M005 で消したので、選べません" / "`kernel:` は … （`scalar`・`avx2`・`neon`）" | feature | verified | `crates/fcitx5/src/lib.rs:142-144` (always `own`); `grep -rn FLUENTIM_RUNTIME crates` → none; `crates/runtime/src/kernel.rs:33-39` labels |
| Henkan works like Ctrl+J; machine check "`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（keysym 0xFF23）" | feature | verified | `crates/fcitx5/src/keysym.rs:26,52,98` `HENKAN_MODE = 0xff23` → `Key::Convert`; `crates/fcitx5/tests/keysym.rs` exists; workspace tests exit 0 in M005 project Verify |
| "候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し" | feature | verified | `crates/fcitx5/cpp/engine.cpp:344,348` (`kReanchorDelayUsec = 100 * 1000`) |
| "上限 4000 バイトの手前なので" | config | verified | `crates/input/src/lib.rs:218` `PREEDIT_MAX_BYTES = 4000` |
| "単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）が固定しています" | structure | verified | both files exist (`ls crates/input/tests` at fc458b1) |
| config.txt syntax (first `=`, trim, `#` comments, later line wins, missing key → default) | config | verified | `crates/fcitx5/src/config.rs:327-352` (`split_once('#')`, `split_once('=')`, `trim`, sequential `set`) |
| Key table ranges/defaults (`threshold_nats` default `2.7`, `strong_nats` `1.39`, `hold` 1〜4 default 3, `stable_k` ≥1 default 1, `punct` attach/count, `comma` attach/period, `zenz_model` xsmall/small) | config | verified | `crates/fcitx5/src/config.rs:158-175,263`; `crates/rule/src/values.rs:14,22`; `crates/input/src/lib.rs:337`. docs/walkthrough.md:353 |
| "`right_context` は key ではありません（書くと知らない key になります）" | config | verified | absent from `KEYS` (`crates/fcitx5/src/config.rs:42-59`); fixed at 3 (`:166`) |
| Summary log line "`fluentim: config: threshold_nats = 2.7, strong_nats = 1.39, hold = 3, … log_exclude = foot,…,proton-pass`" | feature | verified | `crates/fcitx5/src/lib.rs:405`; `Settings::summary` + `value` (`config.rs:185-220`): order = `KEYS`, `{:?}` of 2.7 → `2.7`; FINAL SC3 observed `threshold_nats = 2.7, strong_nats = 1.39, hold = 3, …` in the harness (`.project/archive/005-own-runtime/review/FINAL.md:34`) |
| Error examples "`config.txt:2: 知らない key \"foo\" を無視しました`", "`key \"hold\" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`", "`… key \"comma\" … attach か period でなければなりません（\"both\"）`" | feature | verified | `crates/fcitx5/src/config.rs:314-352` (`show_key`, `parse_config`); `crates/rule/src/values.rs:14`; `crates/input/src/lib.rs:337` |
| "`fluentim: zenz model small loaded from <out>/share/fluentim/zenz-v3.1-small (runtime: own, kernel: …)`" / "`fluentim: zenz model small not found; keeping the current model`" | feature | verified | `crates/fcitx5/src/lib.rs:193,197` |
| "`FLUENTIM_ZENZ` を設定しているときはそのパス" / "`FLUENTIM_DICT`（ファイル）と `FLUENTIM_ZENZ`（モデルのディレクトリ）" | config | verified | `crates/fcitx5/src/lib.rs:108-139` (`FLUENTIM_DICT` file path; `FLUENTIM_ZENZ` used for every model); `crates/runtime/src/model.rs:394` (loads `dir.join("model.safetensors")`), `crates/runtime/src/lib.rs:220` (directory with `config.json`, `vocab.json`, `merges.txt`, `model.safetensors`) |
| "fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけ" | structure | verified | `crates/fcitx5/cpp/engine.cpp:319` |
| "`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API …はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り …` の 2 行が `ok`" | command | verified | ran in sidecar at fc458b1: both lines `ok` (overall exit 1 only on `cargo tree`/`cargo metadata`, which need the devShell; M005 project Verify ran `nix develop -c bash scripts/check-privacy.sh` exit 0 at tree-identical f4ba8d8) |
| "`CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml`" | command | verified | not re-run here; M005 project Verify ran `FLUENTIM_TEST_ASSETS=… CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` (covers the fcitx5 crate) exit 0 at tree-identical f4ba8d8; T005 Verify ran `cargo test … -p sweet-fcitx5` pass (ledger a97b66b) |
| "`CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh \"$out\"`" | command | verified | M005 project Verify `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"` exit 0 at tree-identical f4ba8d8; FINAL SC3 `ALL PASSED` |
| "fcitx5 のログに `fluentim: zenz model loaded from $out/share/fluentim/zenz-v3.1-xsmall` がある" (harness check) | feature | verified | `crates/fcitx5/tests/dbus_harness.py` checks the load line (`grep -qF '(runtime: own, kernel: ' crates/fcitx5/tests/dbus_harness.py` in T006 Verify, pass); `crates/fcitx5/src/lib.rs:171` |
| "`run-dbus-harness.sh` が `fcitx5 did not start` で止まる" | feature | verified | `crates/fcitx5/tests/dbus_harness.py:133` |
| "ログに `fluentim: system.dict not found` か `fluentim: zenz model not found`" | feature | verified | `crates/fcitx5/src/lib.rs:163,167` |
| "置き場が 0700 … `YYYY-MM-DD.jsonl` が 0600"; "`fluentim: 入力ログ:` で始まる警告が 1 回だけ" | feature | verified | `crates/log/src/writer.rs:87,119,130,149-169` |
| "`log = maybe` … `key \"log\" の値が不正なので既定値 on にしました: on・off・true・false のどれかでなければなりません（\"maybe\"）`" | feature | verified | `crates/fcitx5/src/config.rs:303-310,346-349` |
| 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | status | unverifiable | `docs/walkthrough.md:709-848` contains only blank templates; `grep -n '^### 20' docs/walkthrough.md` → none at fc458b1. Ruled accept-drift (User rulings #6: records live outside the repo) |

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

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | stale | fix-code | Already ruled fix-code (User rulings #1, planned no): remove `eval/everyday.tsv` and `eval/newwords.tsv` in M009; otherwise reword to list them and `eval/baseline/` |
| 2 | docs/evaluation.md | "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | stale | fix-code | Same as #1 (User rulings #2, planned no); line moved to docs/evaluation.md:398 |
| 3 | README.md | "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #3); no action |
| 6 | docs/walkthrough.md | 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | unverifiable | NEEDS-USER | Already ruled accept-drift (User rulings #6); no action |
