# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-12
Audited HEAD: 0f6c97728c62e70d91096a5afe55593dd27c8a2e
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 88 |
| stale | 2 |
| aspirational | 0 |
| unverifiable | 4 |
| descriptive docs (no testable claims) | 460 |

Worst drift: README.md:199 and docs/evaluation.md:191 say `eval/ud-gsd-reading-sample.tsv` is the only evaluation file in the repository, but the sweet-ime-imported `eval/everyday.tsv` and `eval/newwords.tsv` are still tracked.

Evidence notes: project commands ran only in the supplied sidecar at 0f6c977. `scripts/check-provenance.sh` (exit 0), `scripts/check-privacy.sh` (all code/index lines ok; overall exit 1 only because `cargo tree`/`cargo metadata` need the devShell) and `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml` (exit 0) were run here. Nix build, D-Bus harness and eval claims cite the archived M004 project Verify (`.project/archive/004-evaluation-baseline/build/verify-ledger.jsonl`, commit c1f0af6, exit 0) and `.project/archive/004-evaluation-baseline/review/FINAL.md`; `git diff --stat c1f0af6 0f6c977 -- . ':!.project'` is empty, so that product tree is identical to the audited HEAD.

## Doc: .claude/CLAUDE.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "@../AGENTS.md" / "@../WORKFLOW.md" (imports resolve to root files) | structure | verified | `AGENTS.md` and `WORKFLOW.md` exist at repo root (`ls` in sidecar at 0f6c977); `.claude/CLAUDE.md:1-2` |

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | `scripts/check-privacy.sh` (run in sidecar) → `ok code: crates/ のソースに窓を作る API … はない`, `ok code: … curl・std::net・ソケット・HTTP クライアント … はない` |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | `crates/log/src/paths.rs:6-14` (`$XDG_STATE_HOME/fluentim/log`, else `$HOME/.local/state/fluentim/log`) |
| "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | config | verified | `crates/fcitx5/src/config.rs:51,171` (`zenz_model` key, default `ZenzModel::Xsmall`) |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/zenz・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | verified | `ls crates` → cli dictc engine eval fcitx5 input log rule zenz; `flake.nix`, `nix/` exist (list is non-exhaustive: `crates/eval`, `crates/cli` unnamed, covered by "など") |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "日本語版は PR 作成画面の URL に template=japanese.md を追加すると使えます" | structure | verified | `.github/PULL_REQUEST_TEMPLATE/japanese.md` exists |
| "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/zenz, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | verified | `ls crates` → all named crates exist; `flake.nix`, `nix/` exist. List omits `crates/eval` and `crates/cli`; it is a prompt list, not a completeness claim |

## Doc: AGENTS.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Run the first successful interpreter with `-B .gsd-path/status_runtime.py --repo <absolute-root>`" (launcher present in this repo) | config | verified | `git ls-files .gsd-path` → `.gsd-path/runtime.json`, `.gsd-path/status_runtime.py` |

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Linux の fcitx5 だけを対象にします … IBus・macOS・Windows・Android には対応しません" | structure | verified | `flake.nix:9-12` systems `x86_64-linux`,`aarch64-linux` only; `ls crates` has no android/macos/tsf; `check-privacy.sh` → `ok index: 範囲外のクレート・android/・macos/ … に追跡ファイルはない` |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません" | feature | verified | `bash scripts/check-privacy.sh` (sidecar) → `ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント … はない` |
| "設定とデータは `$XDG_CONFIG_HOME/fluentim` … `$XDG_DATA_HOME/fluentim` … sweet-ime の … 読みも書きもしない" | config | verified | `crates/engine/src/paths.rs:3-28` (`APP_DIR = "fluentim"`, XDG_CONFIG_HOME/.config, XDG_DATA_HOME/.local/share) |
| "入力ログは `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）" | config | verified | `crates/log/src/paths.rs:6-14` (absolute XDG_STATE_HOME, else `$HOME/.local/state`) |
| "addon 名・入力メソッド名とも `fluentim`" | config | verified | `crates/fcitx5/data/fluentim-addon.conf.in` `Name=fluentim`; `crates/fcitx5/data/fluentim.conf` `Name=fluentim`, `Addon=fluentim` |
| "決定の条件を満たさない保留中の文節 … 「〔 〕」で囲み … 色も独自の窓も使わず" | feature | verified | `crates/input/src/lib.rs:29,177,262` (`PENDING_OPEN`/`PENDING_CLOSE` 〔…〕); tests `crates/input/tests/pending_display.rs`; window check ok in `check-privacy.sh` |
| "候補表示中: `Ctrl+J`（変換キーも同じ）で … fcitx5 の候補窓 … 下の欄に範囲の読み" | feature | verified | `crates/fcitx5/src/keysym.rs:26` (`HENKAN_MODE = 0xff23`); `crates/fcitx5/cpp/engine.cpp:312-322` (`CommonCandidateList`, `setGlobalCursorIndex`, `setAuxDown`); tests `crates/input/tests/candidate.rs` |
| "編集モード: … `BackSpace` で、末尾の文節だけを打ったローマ字に戻して直す" | feature | verified | tests `crates/input/tests/edit_mode.rs`; `cargo test` of crates/fcitx5 in sidecar exit 0; M004 project Verify `cargo test --workspace` exit 0 at c1f0af6 (no non-.project diff to 0f6c977) |
| "強制確定: 普段の入力中の `Ctrl+K` で先頭の文節をその場で流す … 確定ログ（左の文脈）を消す" | feature | verified | tests `crates/input/tests/forced.rs`; workspace tests exit 0 in archived ledger `.project/archive/004-evaluation-baseline/build/verify-ledger.jsonl` (c1f0af6) |
| "英日の判別: ローマ字として読み切れない英単語 … 直後の Space で … 半角の空白（U+0020）" | feature | verified | `crates/engine/src/english.rs:16-19` (SCOWL word list); tests `crates/input/tests/english_space.rs`, `english_classify.rs`, `english_hold.rs`, `english_candidates.rs` pass in archived workspace run |
| "入力ログ: … パスワード欄・秘匿欄・端末・除外リストのアプリ・XIM・アプリ名が分からない場面では記録しない" | feature | verified | `crates/fcitx5/src/logging.rs:24-53` (Password/Terminal/Sensitive flags, last-`/` name, case-insensitive exclude); `crates/fcitx5/tests/log_gate.rs` |
| "読点の扱いを `comma = attach\|period` で選べる（既定 `attach`）" | config | verified | `crates/input/src/lib.rs:333-339`; `crates/fcitx5/src/config.rs:168` default `Comma::Attach` |
| "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | integration | unverifiable | Route support is fcitx5's frontends; repo proof would be the author's per-route records, but `docs/walkthrough.md:709-848` 記録欄 holds only blank templates (`grep -n '^### 20' docs/walkthrough.md` → none) and no archived FINAL mentions text-input-v1/Chromium. Needs the author's on-machine walkthrough record |
| "設定画面はありません（作らない）。sweet-ime の設定画面・更新確認・外部通信の変換・学習・打ち間違いの補正は外してあります" | feature | verified | Import tree `git ls-tree e9c02ca crates/` had settings/ui/installer; HEAD `ls crates` has none; `check-privacy.sh` → `ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_history・with_user_dict・correct_with_gain … はない` (learning code remains unwired in `crates/engine/src/learning.rs`) |
| "`nix build .#default        # = .#fluentim`" | command | verified | `flake.nix:23-24` (`default = fluentim`); archived project Verify ran `nix build .#fluentim` exit 0 at c1f0af6 (`git diff --stat c1f0af6 0f6c977 -- . ':!.project'` empty) |
| "出力には … `lib/fcitx5/fluentim.so`、… `share/fluentim/system.dict` … `zenz-v3.1-xsmall/` … `zenz-v3.1-small/` … `licenses/`" | structure | verified | `nix/package.nix:78,131-139,148`; `scripts/check-nix-output.sh:35-40` expected list; archived project Verify `check-nix-output.sh` exit 0 |
| "導入の大きさは約 173M 増えます" | status | unverifiable | Not derivable from repo files; no built `zenz-v3.1-small` store path present (`du -shL /nix/store/*zenz-v3.1-small*` → nothing). Needs `du` of the built output |
| "fcitx5 の addon に `packages.<system>.fluentim`（または `overlays.default` の `fluentim`）" | config | verified | `flake.nix:23,65-67` |
| "key は `threshold_nats`・`strong_nats`・`hold`・… ・`log_exclude` です" | config | verified | `crates/fcitx5/src/config.rs:40-57` (`KEYS`, same 16 keys) |
| "保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません" | feature | verified | `crates/fcitx5/src/lib.rs:22,381-394` (mtime compared per key event); tests `crates/input/tests/reload.rs`, `crates/fcitx5/tests/config_txt.rs` |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 3.0・strong 1.39 …・`zenz_model = xsmall`）" | config | verified | `crates/fcitx5/src/config.rs:34-37,153-171` |
| "知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります" | feature | verified | `crates/fcitx5/src/config.rs:325-350` (`parse_config`: warning per line, `reset(key)`) |
| "fluentim は config.txt を読むだけで、書きません" | feature | verified | `check-privacy.sh` → `ok code: fcitx5 クレート … ファイルへの書き込みの API の参照はない` |
| "`bash scripts/check-nix-output.sh \"$(nix build --no-link --print-out-paths .#default)\"`" | command | verified | archived project Verify (same script on `.#fluentim` output) exit 0 at tree-identical c1f0af6 |
| "出典の記録は `bash scripts/check-provenance.sh` で確かめられます" | command | verified | ran in sidecar at 0f6c977 → `check-provenance: ok`, exit 0 |
| "置き場がなければ … 0700 のディレクトリとして作ります。日ごとのファイルは 0600" | feature | verified | `crates/log/src/writer.rs:112-134` (`.mode(0o700)`, `.mode(0o600)`, mode check) |
| "グループ・他人に読める権限なら、書かずに … `fluentim: 入力ログ:` で始まる警告を 1 回だけ … git のリポジトリの中 … も書きません" | feature | verified | `crates/log/src/writer.rs:87,112`; `crates/log/src/paths.rs:16-33` (`inside_git_repo`) |
| "ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は … 地方時の日付で（`TZ` に従う）" | feature | verified | `crates/log/src/writer.rs:145-169` (`localtime_r`, `{y:04}-{m:02}-{d:02}.jsonl`) |
| "どの行も次のキーを持ちます。`v`・`t`・`ctx`・`kind`" / kind table (`boundary`,`flush`,`reselect`,`edit`,`backspace`, causes, triggers, `forced`) | structure | verified | `crates/log/src/lib.rs:23-122` (`FORMAT_VERSION = 1`, `Record`, `Event`, `Cause`, `Trigger::forced`) |
| "英語の語は既定で文字数だけです … `log_english = on` を書くと、表記と打鍵も残します" | config | verified | `crates/log/src/lib.rs:46-50` (Option fields); `crates/fcitx5/src/config.rs:124-128` (`english: false` default) |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (terminals and password managers list) | config | verified | `crates/fcitx5/src/config.rs:62-106` — same 42 names in same order |
| "`log_exclude` … 既定に足すだけで、既定は消せません" | config | verified | `crates/fcitx5/src/config.rs:131-142` (`exclusion_list` = defaults + added) |
| Input-log key table (`log` on, `log_xim`/`log_unknown_apps`/`log_english` off, `on・off・true・false`) | config | verified | `crates/fcitx5/src/config.rs:124-128,302-308` |
| "オフラインの評価コマンド `nix run .#eval`" | command | verified | `flake.nix:46-52` (`apps.eval`); archived FINAL SC1 (`.project/archive/004-evaluation-baseline/review/FINAL.md`) ran it under `unshare -rn`, exit 0 |
| "コミット: `aff073b69154d25b11965e54181141508e1abb9c`（v0.8.6）… 上流の履歴は取り込んでいません" | status | verified | `scripts/check-provenance.sh:12-30` checks single root e9c02ca + Source/Commit/Version lines; run → ok |
| "<https://wordlist.aspell.net>（SCOWL、size 35、US）から作った `crates/engine/src/english_words.txt`" | integration | verified | `assets/licenses/english-words.txt:1-2`; `crates/engine/src/english.rs:16-19` |
| "Mozc OSS 辞書 … rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`" | config | verified | `nix/package.nix:22` |
| "SudachiDict … raw 版 `20261015`、small・core・notcore の語彙" | config | verified | `nix/package.nix:26-34` (`small_lex`, `core_lex`, `notcore_lex`) |
| "zenz-v3.1-xsmall、rev `a728931c…`" / "zenz-v3.1-small、rev `344612e3…`" | config | verified | `nix/package.nix:59,69` |
| "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | structure | stale | `git ls-files eval` → also `eval/everyday.tsv`, `eval/newwords.tsv` (from sweet-ime import e9c02ca, Mozc-format, used by `sweet-cli eval`) and `eval/baseline/*.txt`. README.md:199 |
| "辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません" | structure | verified | `git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'` → no output (rc 1) |

## Doc: WORKFLOW.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Project installs record the selected runtime in `.gsd-path/runtime.json` and keep a stable launcher at `.gsd-path/status_runtime.py`" | config | verified | `git ls-files .gsd-path` → both files; `.gsd-path/runtime.json` `schema gsd-path/runtime/v1`, `version 1.7.1` |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`nix run .#eval -- --subset reduced`" / "`unshare -rn \"$ev/bin/fluentim-eval\" --subset reduced`" | command | verified | `flake.nix:25-28,46-52`; archived FINAL SC1 ran `nix build .#eval` + `unshare -rn … --subset reduced` exit 0 at c1f0af6 (product tree identical to 0f6c977) |
| "`nix run .#eval-aarch64 -- --subset reduced --latency-passes 0`" … "`bin/fluentim-eval-aarch64`" | command | verified | `flake.nix:33-41,55-61` (x86_64-only `eval-aarch64` app → `bin/fluentim-eval-aarch64`); `nix/eval.nix:10,75` sets `FLUENTIM_EVAL_EMULATION=qemu-aarch64`; baseline `eval/baseline/aarch64-xsmall-reduced-qemu.txt:6` `emulation: qemu-aarch64` |
| "使い方の誤りは終了状態 2、実行時の誤りは 1" | feature | verified | `crates/eval/src/main.rs:14,44,61` |
| Usage line and option defaults (`--model xsmall`, `--subset full`, `--seed 20261211`, `--threads 8`, `--latency-passes 3`) | config | verified | `crates/eval/src/cli.rs:7-11,68-69` (`DEFAULT_SEED`, `USAGE`, `DEFAULT_THREADS = 8`, `DEFAULT_LATENCY_PASSES = 3`) |
| "`-h`・`--help` で使い方を出します" | feature | verified | `crates/eval/src/cli.rs:104` |
| Subset table (`reduced` 15 / 50 / 100; `smoke` ITA recitation 10 / 5 / 10) | config | verified | `crates/eval/src/subset.rs:10-23`; `crates/eval/src/corpus/mod.rs:57-66` (smoke = ITA recitation) |
| Section order `header`,`data`,`typing`,`conversion`,`distributions`,`latency` | structure | verified | `grep -n '^== ' eval/baseline/x86_64-xsmall.txt` → lines 1,12,53,62,90,96 in that order |
| "`commit: <rev>` … `self.rev`、なければ `self.dirtyRev`、なければ `unknown`" | config | verified | `flake.nix:19` |
| "`emulation:` … 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`）" | config | verified | `crates/eval/src/machine.rs:35-37` |
| "`peak resident memory` … `/proc/self/status` の `VmHWM` … この節に出します" | feature | verified | `crates/eval/src/memory.rs:1-10`; `eval/baseline/x86_64-xsmall.txt:106` inside `== latency ==` |
| "同じなら `compare: identical` を出して終了状態 0、違えば … 終了状態 1" | feature | verified | `crates/eval/src/main.rs:31-36` |
| Baseline file table (4 files under `eval/baseline/`) | structure | verified | `git ls-files eval/baseline` → the 4 named files; headers match model/subset/emulation (`head -12` each) |
| "測った環境: … `17a6e12` … `-dirty` … AMD Ryzen 7 9800X3D" | status | verified | baseline headers `commit: 17a6e12f39b3b6f2580d02b694e60377279fd7cb-dirty`, `machine: AMD Ryzen 7 9800X3D 8-Core Processor`; `git log -1 17a6e12` → `build: wave 2 review passed` |
| "x86_64 の `reduced` と aarch64 の `reduced` の違いは … `margin:` の p10 の 1 行（`0.656` と `0.657`）だけ" | status | verified | `diff <(sed 1,11d x86_64-xsmall-reduced.txt) <(sed 1,11d aarch64-xsmall-reduced-qemu.txt)` → only line 77 `p10 0.656`/`0.657` |
| "今のエンジンのままなら `compare: identical` が出ます" | command | verified | archived project Verify (`unshare -rn … --compare eval/baseline/x86_64-xsmall-reduced.txt`) exit 0 at c1f0af6; FINAL SC1 records `compare: identical` |
| Data pins table (UD GSD `33e7310…`, AJIMEE `401666c…`, Mozc `2b9916d…`, ITA `994844b…`) | config | verified | `nix/eval-data.nix:14-46` |
| "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | structure | stale | `git ls-files eval` → also `eval/everyday.tsv`, `eval/newwords.tsv` (import e9c02ca) and `eval/baseline/*.txt` (documented at docs/evaluation.md:144-151). docs/evaluation.md:191 |
| "UD Japanese GSD の test の 50 文 … 手で確かめた読みを足した標本 … 確かめた人を書いています" | status | unverifiable | `eval/ud-gsd-reading-sample.tsv:6` → "Checked by the GSD Path coder agent (build_t001, Claude) on 2026-12-11; the repository owner spot-checks rows before shipping". The checker is named, but "手で確かめた" (docs/evaluation.md:90,191) reads as human-checked while the recorded checker is an AI agent; whether the owner spot-check happened is not recorded in the repo |
| "評価のコード（`crates/eval`）は fluentim が書いたもので、sweet-ime・sweet-cli から写していません。ライセンスは … MIT" | status | verified | `git log --diff-filter=A -- crates/eval/Cargo.toml` → b16a8fb (M004 T001); import tree `git ls-tree e9c02ca crates/` has no eval; `crates/eval/Cargo.toml:5` `license.workspace = true`, `Cargo.toml:8` `license = "MIT"` |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'   # 何も出なければよい`" | command | verified | ran in sidecar → no output |
| "`bash scripts/check-nix-output.sh \"$out\"  # exit 0 ならよい`" / "`bin/` がないこと" | command | verified | `scripts/check-nix-output.sh:8` asserts no `$out/bin`; archived project Verify exit 0 at tree-identical c1f0af6 |
| "取得の後に `sweet-dictc` が `system.dict` を作ります" | feature | verified | `nix/package.nix:121,131` |
| "`inputs.fluentim.url = \"github:YuSabo90002/fluentim\";`" | integration | verified | primary repo `git remote -v` → `https://github.com/YuSabo90002/fluentim.git` |
| "`fluentim: zenz model loaded from <out>/share/fluentim/zenz-v3.1-xsmall (system.dict: <out>/share/fluentim/system.dict)`" | feature | verified | `crates/fcitx5/src/lib.rs:164` |
| Henkan works like Ctrl+J; machine check "`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（keysym 0xFF23）" | feature | verified | `crates/fcitx5/src/keysym.rs:26` `HENKAN_MODE = 0xff23`; `crates/fcitx5/tests/keysym.rs` exists and passes (sidecar `cargo test` exit 0) |
| "候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し" | feature | verified | `crates/fcitx5/cpp/engine.cpp:304,344` (`kReanchorDelayUsec = 100 * 1000`) |
| "上限 4000 バイトの手前なので" | config | verified | `crates/input/src/lib.rs:218` `PREEDIT_MAX_BYTES = 4000` |
| "単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）が固定しています" | structure | verified | both files exist (`ls crates/input/tests`) |
| config.txt syntax (first `=`, trim, `#` comments, later line wins, missing key → default) | config | verified | `crates/fcitx5/src/config.rs:1-13,325-350` |
| Key table ranges/defaults (`hold` 1〜4 default 3, `stable_k` ≥1 default 1, nats finite ≥0, `punct` attach/count, `comma` attach/period, `zenz_model` xsmall/small) | config | verified | `crates/rule/src/values.rs:7-36`; `crates/rule/src/punct.rs:33-39`; `crates/input/src/lib.rs:333-339`; `crates/fcitx5/src/config.rs:153-171,262-268` |
| "`right_context` は key ではありません（書くと知らない key になります）" | config | verified | absent from `KEYS` (`crates/fcitx5/src/config.rs:40-57`); fixed at 3 (`:164`) |
| Summary log line "`fluentim: config: threshold_nats = 3.0, … log_exclude = foot,…,proton-pass`" | feature | verified | `crates/fcitx5/src/lib.rs:394`; `Settings::summary` + `value` (`config.rs:179-219`): order = `KEYS`, `{:?}` of 3.0 → `3.0`, exclusion list joined by `,` |
| Error examples "`config.txt:2: 知らない key \"foo\" を無視しました`", "`key \"hold\" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`", "`… key \"comma\" … attach か period でなければなりません（\"both\"）`" | feature | verified | `crates/fcitx5/src/config.rs:325-350` + `show_key` `:312-321`; `crates/rule/src/values.rs:14`; `crates/input/src/lib.rs:337` |
| "`fluentim: zenz model small loaded from …`" / "`fluentim: zenz model small not found; keeping the current model`" | feature | verified | `crates/fcitx5/src/lib.rs:176-189` |
| "`FLUENTIM_ZENZ` を設定しているときはそのパス" / "`FLUENTIM_DICT`（ファイル）と `FLUENTIM_ZENZ`（ディレクトリか `.swz`）" | config | verified | `crates/fcitx5/src/lib.rs:108-138`; `crates/zenz/src/lib.rs:47` (loads `.swz` or HF dir) |
| "fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけ" | structure | verified | `crates/fcitx5/cpp/engine.cpp:319` |
| "`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API …はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り …` の 2 行が `ok`" | command | verified | ran in sidecar: both lines `ok` (overall script failed only on `cargo tree`/`cargo metadata`, which need the devShell) |
| "`CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml`" | command | verified | ran in sidecar → exit 0, all `test result: ok` (62 passed, 0 failed) |
| "`CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh \"$out\"`" | command | verified | archived project Verify (`nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`) exit 0 at c1f0af6; no product diff to 0f6c977 |
| "`run-dbus-harness.sh` が `fcitx5 did not start` で止まる" | feature | verified | `crates/fcitx5/tests/dbus_harness.py:133` |
| "ログに `fluentim: system.dict not found` か `fluentim: zenz model not found`" | feature | verified | `crates/fcitx5/src/lib.rs:157,161` |
| "置き場が 0700 … `YYYY-MM-DD.jsonl` が 0600"; "`fluentim: 入力ログ:` で始まる警告が 1 回だけ" | feature | verified | `crates/log/src/writer.rs:87,112-134,149-169` |
| "`log = maybe` … `key \"log\" の値が不正なので既定値 on にしました: on・off・true・false のどれかでなければなりません（\"maybe\"）`" | feature | verified | `crates/fcitx5/src/config.rs:302-308,325-350` |
| 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | status | unverifiable | `docs/walkthrough.md:709-848` contains only blank templates; `grep -n '^### 20' docs/walkthrough.md` → none. Whether the manual walkthroughs were run needs the author's records |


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
| 1 | README.md | "リポジトリに入れているのは、UD Japanese GSD から作った標本 `eval/ud-gsd-reading-sample.tsv` … だけです" | stale | fix-code | Remove `eval/everyday.tsv` and `eval/newwords.tsv` as already ruled in `.project/SYNTHESIS.md:131,159` (scheduled in `.project/ROADMAP.md:225`); otherwise reword to list them and `eval/baseline/` |
| 2 | docs/evaluation.md | "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです" | stale | fix-code | Same as #1: drop the two imported TSVs per the program ruling, or name them and `eval/baseline/` here |
| 3 | README.md | "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM" | unverifiable | NEEDS-USER | Owner runs the per-route walkthrough and records results, or rules the claim accepted without a committed record |
| 4 | README.md | "導入の大きさは約 173M 増えます" | unverifiable | fix-doc | Measure `du` of `share/fluentim/zenz-v3.1-small` in a built output and state the measured size, or drop the number |
| 5 | docs/evaluation.md | "UD Japanese GSD の test の 50 文 … 手で確かめた読みを足した標本 … 確かめた人を書いています" | unverifiable | NEEDS-USER | Owner confirms the spot-check, or the doc says the readings were written by an AI agent and owner-spot-checked (as the TSV header does) |
| 6 | docs/walkthrough.md | 記録欄 holds the author's per-route, config.txt, 候補窓, 英日, 入力ログ records ("各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です") | unverifiable | NEEDS-USER | Owner decides whether on-machine records belong in 記録欄 (fill them) or are kept outside the repo (say where) |
