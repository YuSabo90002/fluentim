# Docs Audit

<!-- Written by the docs auditor (/gsd-path-docs-audit or /gsd-path-inspect).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-17
Audited HEAD: f83a39452e25563cef27906045c810b0e4f30728
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 59 |
| stale | 4 |
| aspirational | 0 |
| unverifiable | 4 |
| descriptive docs (no testable claims) | 463 |

Worst drift: docs/evaluation.md's `== header ==` table says `runtime:` is "今はいつも `own`" and `feature path:` comes from the runtime's `Kernel::label()` (`avx2`/`scalar`), but the evaluation command now emits only `runtime: mitsume` and the joined ggml CPU features (crates/eval/src/lib.rs:77-78), and no `Kernel` type exists any more.

Evidence note: `git diff --stat d14c39e f83a394 -- . ':!.project'` prints nothing, so the product tree at the audited HEAD equals the M009 project Verify commit d14c39e. Rows citing "M009 ledger" rely on the M009 project Verify (`.project/archive/009-frontend-licence-flip/plan/PLAN.md:5`, run at d14c39e with exit 0 per `.project/archive/009-frontend-licence-flip/review/FINAL.md:22,32,42,51`), which ran `nix build .#fluentim`, `check-nix-output.sh`, `check-inference-libs.sh`, `cargo test --workspace`, the D-Bus harness, `check-privacy.sh`, `check-provenance.sh`, `--default-check`, `--compare eval/baseline/m008-mitsume-reduced.txt` and the dev-sweep reproduction. No heavy command was re-run for this audit; eval/baseline/ was only read.

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`fluentim` の名前で Nix flake から fcitx5 addon として入れられる（addon 名・入力メソッド名とも `fluentim`）" | feature | verified | flake.nix:36 `default = fluentim`; crates/fcitx5/data/fluentim.conf; M009 FINAL.md:32 harness `ok current input method: 'fluentim'` (M009 ledger d14c39e) |
| "`nix build .#default        # = .#fluentim`" | command | verified | flake.nix:36; M009 project Verify ran `nix build .#fluentim` exit 0 (PLAN.md:5, FINAL.md:51) |
| "出力には次が入ります。`lib/fcitx5/fluentim.so`、`share/fcitx5/addon/fluentim.conf`、`share/fcitx5/inputmethod/fluentim.conf`" | structure | verified | M009 FINAL.md:32 `ls` of /nix/store/l570…-fluentim-0.1.0 shows all three; README.md:44 |
| "`share/fluentim/mitsume-v1-nano/`（…`config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors`…`english.dat`…）" | structure | verified | scripts/check-nix-output.sh:50-54 requires the five files; nix/package.nix:73 installs english.dat; check-nix-output passed in M009 ledger |
| "`share/fluentim/licenses/`（使用許諾の表示 `mitsume-engine.txt`・`mitsume-v1-nano.txt`・`mitsume-single-kanji.txt`・`mitsume-signs.txt`・`ggml.txt`・`dictionary-oss.txt`・`sudachidict.txt`・`english-words.txt`）" | structure | verified | nix/package.nix:69-78 install lines; M009 FINAL.md:42 lists exactly these eight |
| "AVX2・FMA・F16C のある x86_64 の CPU が要ります" | config | verified | nix/mitsume.nix:94 `cflags = "-mavx -mavx2 -mfma -mf16c"`; nix/package.nix:123-125 |
| "`bash scripts/check-inference-libs.sh "$(nix build .#fluentim --no-link --print-out-paths)"` で確かめられます" | command | verified | scripts/check-inference-libs.sh:1-30 (search space Cargo.lock + closure + nm); `check-inference-libs: ok` in M009 ledger (FINAL.md:51) |
| "key は `threshold_nats`・`strong_nats`・`hold`・`homophones`・`reselected`・`disagreement`・`unknown_word`・`punct`・`comma`・`stable_k`・`log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude` です" | config | verified | crates/fcitx5/src/config.rs:94-108 key list |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 1.0・strong 3.0 …・保留条件すべて有効・`punct = attach`・`comma = attach`）で動きます" | config | verified | crates/fcitx5/src/config.rs:41-54 (`DEFAULT_STABLE_K`, `DEFAULT_HOLD = 3`, `MITSUME_THRESHOLD_NATS = 1.0`, `MITSUME_STRONG_NATS = 3.0`), :219-228 (all conditions true, `Comma::Attach`) |
| "前の版の `converter` と `zenz_model` は書いてあっても何も変えず、key ごとに fcitx5 のログに 1 行…出ます" | feature | verified | crates/fcitx5/src/config.rs:116 `REMOVED_KEYS`, :401 message text; M009 FINAL.md:32 harness `removed keys: one line naming converter: 1` |
| "Mitsume をスレッド数 `min(CPU 数, 8)` で開き…`fluentim: mitsume-v1-nano loaded from <ディレクトリ> (threads: <数>; english.dat: yes\|no)`（見つからなければ `fluentim: mitsume-v1-nano not found`…）" | feature | verified | crates/mitsume/src/lib.rs:39-45 (`clamp(1, IME_THREADS_MAX=8)`); crates/fcitx5/src/lib.rs:136, :143 |
| "置き場がなければ…0700 のディレクトリとして作ります。日ごとのファイルは 0600 で作ります" / "`fluentim: 入力ログ:` で始まる警告" / "置き場が git のリポジトリの中…も書きません" | feature | verified | crates/log/src/writer.rs:87, :119 `mode(0o700)`, :130 `mode(0o600)`; crates/log/src/paths.rs:18-32 `.git` ancestor check |
| "欄の種類（fcitx5 の capability flags）に `Password`・`Sensitive`・`Terminal`・`Disable` のどれか 1 つでも立っている" | feature | verified | crates/fcitx5/src/logging.rs:24-32 (`testAny` of the four flags) |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (30 terminals, 12 password managers) | config | verified | crates/fcitx5/src/config.rs:120-165, entries identical to README.md:123-124 |
| "`log` … 既定 `on`" / "`log_xim`・`log_unknown_apps`・`log_english` … `off`" / "`log_exclude` … 空" | config | verified | crates/fcitx5/src/config.rs:31 module doc; crates/fcitx5/tests/dbus_harness.py:340 `LOG_DEFAULTS = ", log = on, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,"` |
| "オフラインの評価コマンド `nix run .#eval`" | command | verified | flake.nix:54-63 `apps.eval` → `fluentim-eval` |
| "エンジン: …rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`" / "モデル: …rev `439969321d08f1a198bb0ce77cb933d98b35bd3f`" / "ggml: …`4b326040f9303c302abf1ab9703261be2286b167`" / Mozc "rev `1527a4cd1217cec4611cd4bc8d46f8c66ea79e6a`" | integration | verified | nix/mitsume.nix:27, :30, :35; nix/package.nix:57 |
| "どの語にも同じ固定の頻度 `englishCount`（`nix/mitsume.nix`、今は 50）を付けます" | config | verified | nix/mitsume.nix:101 `englishCount = 50`, :134 |
| "`nix build .#mitsume-english-dat --rebuild` で作り直し" | command | verified | flake.nix:45-46 `mitsume-english-dat = mitsume.englishDat` (attribute exists; rebuild not run) |
| "fluentim 自体のライセンスは fluentim 自身の MIT です（…Copyright (c) 2026 YuSabo90002）" | status | verified | LICENSE:3; nix/package.nix:154 `license = lib.licenses.mit`; M009 FINAL.md:42 |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません。" | feature | verified | no `std::net`/`TcpStream`/`UdpSocket` under crates/ and no reqwest/hyper/ureq/curl/tokio in Cargo.lock (grep empty); `check-privacy: ok` in M009 ledger (FINAL.md:42) |
| "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM。" | feature | unverifiable | Needs the owner's per-route walkthrough on a real desktop; docs/walkthrough.md:677-815 記録欄 holds only blank templates, and the D-Bus harness does not traverse Wayland/IM-module/XIM (docs/walkthrough.md:654, crates/fcitx5/tests/dbus_harness.py:71) |
| "出力の配置は `bash scripts/check-nix-output.sh …` で確かめられます。出典の記録は `bash scripts/check-provenance.sh` で確かめられます。" | command | verified | scripts/check-nix-output.sh, scripts/check-provenance.sh exist; `check-nix-output: ok` and `check-provenance: ok` in M009 ledger (FINAL.md:42) |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`nix run .#eval -- --subset reduced`" / "`ev=$(nix build .#eval --no-link --print-out-paths)`" | command | verified | flake.nix:47, :54-63 (`packages.eval`, `apps.eval` program `fluentim-eval`) |
| Option synopsis (`--engine`…`--compare`, `--against`, `--versus`, `--composer-check`, `--default-check`, `--sweep --reference`) | command | verified | `grep -o '"--[a-z-]*"' crates/eval/src/cli.rs` lists exactly ablation adapter against baseline compare composer-check curves data default-check engine help hold latency-against latency-old latency-passes mitsume-assets quality-threads reference report seed slices strong-nats subset sweep threads threshold-nats typing-split versus |
| "`--seed` … `20261211`" / "`--threads` … `8`" | config | verified | crates/eval/src/cli.rs:7-8 |
| "`reduced` … 15 文 … 50 項目 … 100 行"; "`smoke` … 先頭 10 文 … 5 項目 … 10 行" | config | verified | crates/eval/src/subset.rs:10-23 |
| "`--engine zenz` も使い方の誤り（終了状態 2）です" | feature | verified | crates/eval/src/cli.rs:336 → `UsageError(ZENZ_REMOVED)` |
| "`-h`・`--help` で使い方を出します" | feature | verified | crates/eval/src/cli.rs:279 |
| "`feature path: <経路>` 読み込んだランタイムが選んだ経路（`Kernel::label()`）: `avx2`（AVX2 があり `--kernel auto`）、`scalar`（`--kernel scalar`、または SIMD の経路がないとき）" | structure | stale | crates/eval/src/lib.rs:77 emits `mitsume::cpu_features().join("+")`; `grep -rn 'Kernel\b' crates` is empty and `--kernel` was removed (docs/evaluation.md:64); the separate `runtime: mitsume` row (docs/evaluation.md:98) is the only current meaning |
| "`runtime: own` 採点に使ったもの。`emulation:` のすぐ後で、今はいつも `own`" | structure | stale | crates/eval/src/lib.rs:78 always writes `runtime: mitsume`; contradicts docs/evaluation.md:78 "M008 の T011 の後に作る報告はすべて Mitsume の報告（`runtime: mitsume`）" |
| "ランタイムは、スレッドの数・`--kernel`・キャッシュの状態によらず同じ点数のビットを返すように作ってあります（`crates/runtime/src/lib.rs`）" | structure | stale | crates/runtime/ absent at HEAD (`test -e crates/runtime/src/lib.rs` fails); docs/m008-mitsume.md:152 records the crate deleted in M008 |
| "今の `== slices ==` は `context-bearing exact match:` の行と、`numbers`・`english-spellings`・`long-vowels`・`katakana`・`width` の 5 行です" | feature | verified | crates/eval/src/slices.rs:40 `SLICES: [&str; 5]`, :55-59 predicates; slices.rs:28 notes removed slices |
| "`cutoff::GAP_GRID` の 20 個" / "`sweep::STRONG_GRID` の 11 個 `0.25, 0.5, 0.75, 1.0, 1.25, 1.39, 1.5, 1.75, 2.0, 2.5, 3.0`" | config | verified | crates/eval/src/cutoff.rs:45-47; crates/eval/src/sweep.rs:37 |
| Data pins UD GSD `33e7310b…`, AJIMEE-Bench `401666cd…`, Mozc `2b9916de…`, ITA `994844bc…` | integration | verified | nix/eval-data.nix:16, :21, :37, :46 |
| "リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです。UD Japanese GSD の test の 50 文" | structure | verified | eval/ud-gsd-reading-sample.tsv: 8 `#` lines + header (line 9) + 50 data rows |
| "評価は x86_64-linux だけで動かします" | config | verified | flake.nix:11 `systems = [ "x86_64-linux" ]` |
| "今も再現するもの": `--compare eval/baseline/m008-mitsume-reduced.txt # compare: identical`, `--default-check … # = eval/baseline/m008-default-check.txt`, dev-sweep command `# = eval/baseline/m008-mitsume-dev-sweep.txt` | command | verified | M009 project Verify (PLAN.md:5) runs all three and ended exit 0 at d14c39e (FINAL.md:22); product tree unchanged since |
| "`unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt  # compare: identical（M006 の判定）`" | command | unverifiable | Not part of the M009 project Verify; re-running needs a `.#eval` build plus a reduced Mitsume run (heavy, not run per owner cost constraint). Would need one `--compare` run in a sidecar |
| "表とリストはビルド時に固定したファイルを `include_str!` で読んでいました。…M008 の T011 で古い変換器の経路と一緒に消しました" | structure | verified | the table paths (crates/engine/src/*.tsv, crates/dictc/src/*.tsv, crates/engine/src/converter/*.rs) are all absent at HEAD; crates/eval/src/slices.rs:28 comment |

## Doc: docs/m006-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`--versus` の最後の行は `mitsume-v1-nano not worse on every metric: yes` です" | status | verified | eval/baseline/mitsume-v1-nano-versus.txt:12 |
| Mitsume `ajimee exact match` 90.76 %（167/184）, `wrong-commit rate` 1.81 %, `judgment p95` 16.55 ms (per pass 16.66 / 16.49 / 16.53), `peak resident memory` 308 MiB | status | verified | eval/baseline/mitsume-v1-nano-x86_64.txt:61, :68, :111-115 (read only) |
| "`chosen: threshold-nats 2.0 (dev hold rate 63.82% <= zenz dev hold rate 69.39%)`" | status | verified | eval/baseline/mitsume-v1-nano-dev-sweep.txt:22 |
| "格子（コードに固定、`crates/eval/src/cutoff.rs` の `GAP_GRID`…）: `0.0, 0.25, … 10.0`" | config | verified | crates/eval/src/cutoff.rs:45-47 |
| "出典はオーナーのメモ `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` の § 2 です" | integration | unverifiable | Absolute path outside the repository; the published author figures cannot be checked from the repo. Would need the memo or the upstream publication link committed or cited |

## Doc: docs/m008-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "移した後も `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` と `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です" | status | stale | crates/eval/src/compare.rs:54-78 refuses `runtime: own` reports with exit 1 since M008 T011; docs/evaluation.md:640 and :787 say the own-x86_64 compare is now refused |
| "1 スレッド: `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` の `result hash: 0dfff88400b45175`" | status | verified | eval/baseline/mitsume-v1-nano-x86_64-reduced.txt:100 |
| "`crates/mitsume/src/ime.rs` の `CARRY_UNKNOWN_WORD` は `false`" | config | verified | crates/mitsume/src/ime.rs:74 |
| "選んだ値（報告の最後の行）: `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)`" | status | verified | eval/baseline/m008-mitsume-dev-sweep.txt last line; crates/fcitx5/src/config.rs:47, :54 |
| Named tests `mitsume_defaults_are_the_dev_sweep_choice`, `trailing_spelling_is_held`, `length_bound_at_the_boundary`, `english_dat_is_unused`, `unknown_word_signal` | structure | verified | crates/fcitx5/tests/config_txt.rs:508; crates/mitsume/tests/ime.rs:406, :475, :558; crates/mitsume/tests/engine.rs:143; `cargo test --workspace` passed in M009 ledger |
| "`open_keys`・`convert_live`・`record_input`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`commit` は呼びません" | feature | verified | non-comment grep for these names in crates/mitsume/src returns nothing |
| "`std::thread::available_parallelism()` を `1..=8` に収めたもの（わからないときは 1）" | feature | verified | crates/mitsume/src/lib.rs:39-45 |
| "`GgmlRuntime::open`（lib.rs:843）、`GgmlRuntime::convert(context, reading, limit)`（lib.rs:1029…）、…`GgmlRuntime.engine`（lib.rs:834）の `Engine::segment_candidates`（engine.rs:2262）と `Engine::user_lattice`（engine.rs:1296）" | integration | verified | pinned source /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023: crates/mitsume-ggml/src/lib.rs:834 `pub engine`, :843 `pub fn open`, :1029 `pub fn convert(&mut self, context, reading, limit)`, :913 english.dat; crates/mitsume-core/src/engine.rs:1296 `user_lattice`, :2262 `segment_candidates` |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "`out="$(nix build --no-link --print-out-paths .#default)"` / `bash scripts/check-nix-output.sh "$out"`" and the expected `lib/fcitx5/fluentim.so`, `share/fcitx5/addon/fluentim.conf`, `share/fcitx5/inputmethod/fluentim.conf`, mitsume-v1-nano five files, no `system.dict` | command | verified | M009 ledger (`check-nix-output: ok`, FINAL.md:32, :42); scripts/check-nix-output.sh:47-57 |
| "`threads:` は Mitsume を開いたスレッド数（`min(CPU 数, 8)`）" | feature | verified | crates/mitsume/src/lib.rs:39-45; crates/fcitx5/src/lib.rs:136 |
| "`nix profile install github:YuSabo90002/fluentim`" with `FCITX_ADDON_DIRS`/`XDG_DATA_DIRS` exported so fcitx5 reads the profile's addon | command | unverifiable | Needs a real install into the owner's profile and a fcitx5 restart; not performed (would touch the owner's running fcitx5 and ~/.config, M009 FINAL.md:31-32 walkthrough 4 likewise not performed) |
| config.txt key table: `hold` "1〜4 の整数" default 3, `threshold_nats`/`strong_nats` defaults 1.0/3.0, `comma` `attach`・`period` | config | verified | crates/rule/src/lib.rs:19, :45 (`check_hold`, hold `1..=4`); crates/fcitx5/src/config.rs:41-54, :254-256 |
| "例 `fluentim: config.txt:2: 知らない key "foo" を無視しました`" / "`key "hold" の値が不正なので既定値 3 にしました: …`" | feature | verified | crates/fcitx5/src/config.rs:408, :412 |
| "読み直すたびに、fcitx5 のログ…に、効いている値の 1 行が出ます" (`fluentim: config: threshold_nats = 1.0, …`) | feature | verified | crates/fcitx5/src/lib.rs:346 `eprintln!("fluentim: config: {}", settings.summary())`; crates/fcitx5/src/config.rs:242-256 |
| "`CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`" and "私的な D-Bus の設定ファイルは、devShell が環境変数 `FLUENTIM_TEST_DBUS_CONFIG` に入れ" | command | verified | flake.nix:104; crates/fcitx5/tests/run-dbus-harness.sh:91-92; harness `ALL PASSED` in M009 ledger (FINAL.md:32) |
| "`FLUENTIM_MITSUME`（ディレクトリ）で指定できます" | config | verified | crates/fcitx5/src/lib.rs:97 |
| "`run-dbus-harness.sh` が `fcitx5 did not start` で止まる" | feature | verified | crates/fcitx5/tests/dbus_harness.py:142 |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "日本語版は PR 作成画面の URL に template=japanese.md を追加すると使えます" | structure | verified | .github/PULL_REQUEST_TEMPLATE/japanese.md exists |
| "fcitx5 addon (crates/fcitx5) / conversion (crates/mitsume) / per-user paths (crates/paths) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | verified | `ls crates` → eval fcitx5 input log mitsume paths rule; flake.nix and nix/ present |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ 変換（crates/mitsume）/ 設定とデータの置き場（crates/paths）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | verified | `ls crates` → eval fcitx5 input log mitsume paths rule; flake.nix and nix/ present |

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | crates/fcitx5/src has only config.rs, ffi.rs, keysym.rs, lib.rs, logging.rs, worker.rs and no UI/network code; README.md:32 "設定画面はありません" |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | crates/log/src/paths.rs; M009 FINAL.md:32 `per_user_paths.rs` pins `HOME/.local/state/fluentim/log` |

## Descriptive docs

AGENTS.md, WORKFLOW.md, .claude/CLAUDE.md (two `@` includes of those files) and every `.claude/` file below are the installed GSD Path / GSD tooling documentation. In this application they describe the installed dependency's pipeline and tool internals, not fluentim's product, so they are out of audit scope under the dependency-scope rule and carry no product claims. Their instructions are still followed by the pipeline.

- .claude/CLAUDE.md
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
- AGENTS.md
- WORKFLOW.md

## Alignment (alignment mode only)

- **INTENT success criteria**: n/a (alignment mode: no)
- **Done tasks**: n/a
- **SYNTHESIS decisions**: n/a
- **STATE vs frontmatter**: n/a

## User rulings

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | accept-drift | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | n/a (accept-drift) |
| 2 | fix-doc | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | T002 |
| 3 | fix-doc | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | T002 |
| 4 | fix-doc | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | T002 |
| 5 | accept-drift | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | n/a (accept-drift) |
| 6 | fix-doc | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | T003 |
| 7 | fix-doc | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | T003 |
| 8 | accept-drift | 古い 4 件とメモのパスを直す (推奨) — 古い 4 件と、公開している文書にある自分用メモのパスを fix-doc として M010 で直します。M010 ではどのみち evaluation.md を触ります。残る 3 件（入力の道、compare、nix profile）は、確かめるのに実機や重い実行が要るので accept-drift にします。 | n/a (accept-drift) |

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM。" | unverifiable | NEEDS-USER | Owner performs and records the per-route walkthrough (docs/walkthrough.md 記録欄), or accepts the drift |
| 2 | docs/evaluation.md | "`feature path: <経路>` 読み込んだランタイムが選んだ経路（`Kernel::label()`）: `avx2`（AVX2 があり `--kernel auto`）、`scalar`（`--kernel scalar`、または SIMD の経路がないとき）" | stale | fix-doc | Describe the row as the joined ggml CPU features for new reports; label the Kernel::label() meaning as zenz read-only records only |
| 3 | docs/evaluation.md | "`runtime: own` 採点に使ったもの。`emulation:` のすぐ後で、今はいつも `own`" | stale | fix-doc | Drop "今はいつも `own`"; state new reports always write `runtime: mitsume` and `own` marks zenz read-only records |
| 4 | docs/evaluation.md | "ランタイムは、スレッドの数・`--kernel`・キャッシュの状態によらず同じ点数のビットを返すように作ってあります（`crates/runtime/src/lib.rs`）" | stale | fix-doc | Rewrite in past tense and note crates/runtime was deleted in M008 |
| 5 | docs/evaluation.md | "`unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt  # compare: identical（M006 の判定）`" | unverifiable | NEEDS-USER | Owner decides whether to add this compare to a future project Verify or keep it unproven |
| 6 | docs/m006-mitsume.md | "出典はオーナーのメモ `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` の § 2 です" | unverifiable | NEEDS-USER | Owner decides whether to replace the private absolute path with a public source link or keep it |
| 7 | docs/m008-mitsume.md | "移した後も `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` と `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です" | stale | fix-doc | Mark it as the result at T001 and note that the own-x86_64 compare is refused (exit 1) since T011 |
| 8 | docs/walkthrough.md | "`nix profile install github:YuSabo90002/fluentim`" with `FCITX_ADDON_DIRS`/`XDG_DATA_DIRS` exported so fcitx5 reads the profile's addon | unverifiable | NEEDS-USER | Owner runs the nix-profile install path once and records it, or accepts it as unproven |
