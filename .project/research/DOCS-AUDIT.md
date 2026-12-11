# Docs Audit

<!-- Written by the docs auditor (/gsd-path-inspect, logical task inspect_docs, milestone M004).
     Every verdict carries evidence; a verdict without evidence is a defect. -->

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-05
Audited HEAD: 256218083dbd0e742203af78133dd744c91d9b61
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 80 |
| stale | 0 |
| aspirational | 0 |
| unverifiable | 0 |
| descriptive docs (no testable claims) | 460 |

Worst drift: none found. Every checked product claim, including the M003 〔 〕 preedit display claims in README.md and docs/walkthrough.md, matches `InputMachine::render` and the `pending display:` harness checks at 2562180, and every documented command ran clean in the sidecar. README.md "対象の経路" (no dated on-desktop record) stays suppressed under the M002 accept-drift ruling.

## Doc: .claude/CLAUDE.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "@../AGENTS.md @../WORKFLOW.md" | structure | verified | .claude/CLAUDE.md:1-2; `git ls-files AGENTS.md WORKFLOW.md` in sidecar at 2562180 → both tracked at the repo root |

Scope: .claude/CLAUDE.md has no other content.

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | in_app_conversion_report.md:8; README.md:31 "設定画面はありません"; `nix develop -c bash scripts/check-privacy.sh` in sidecar → "ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない", "すべて ok", exit 0 |
| "zenz のモデル（config.txt の `zenz_model`、既定は xsmall）" | config | verified | in_app_conversion_report.md:12; crates/fcitx5/src/config.rs:51 KEYS has "zenz_model", :171 default `ZenzModel::Xsmall` |
| "入力ログ（~/.local/state/fluentim/log/）" | config | verified | in_app_conversion_report.md:9; crates/log/src/paths.rs:9-15 log_dir = $XDG_STATE_HOME (absolute only) or $HOME/.local/state, joined with fluentim/log |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 の addon（crates/fcitx5）/ エンジン（crates/engine・crates/zenz・crates/dictc）/ 判定（crates/rule）/ 入力（crates/input）/ 入力ログ（crates/log）/ Nix の導入（flake.nix・nix/）" | structure | verified | japanese.md:7; Cargo.toml:3 members = engine, dictc, cli, zenz, fcitx5, rule, input, log; flake.nix and nix/package.nix tracked |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fcitx5 addon (crates/fcitx5) / engine (crates/engine, crates/zenz, crates/dictc) / judgment rule (crates/rule) / input (crates/input) / input log (crates/log) / Nix packaging (flake.nix, nix/)" | structure | verified | pull_request_template.md:9; Cargo.toml:3 workspace members; flake.nix and nix/package.nix tracked |
| "template=japanese.md を追加すると使えます" | structure | verified | pull_request_template.md:1; `git ls-files .github/PULL_REQUEST_TEMPLATE/japanese.md` → tracked |

## Doc: AGENTS.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Run the first successful interpreter with `-B .gsd-path/status_runtime.py --repo <absolute-root>`" | structure | verified | AGENTS.md:89-90; `git ls-files .gsd-path` in sidecar → .gsd-path/runtime.json, .gsd-path/status_runtime.py |

Scope: the rest of AGENTS.md describes the installed GSD Path pipeline's internals and its source distribution layout (its "Distribution layout" section says those paths do not apply to an installing application). Those are claims about an excluded dependency and are not audited here.

## Doc: WORKFLOW.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Project installs record the selected runtime in `.gsd-path/runtime.json` and keep a stable launcher at `.gsd-path/status_runtime.py`" | structure | verified | `git ls-files .gsd-path` in sidecar → .gsd-path/runtime.json and .gsd-path/status_runtime.py both tracked |

Scope: all other WORKFLOW.md content is the installed GSD Path SOP (phase contracts and helpers in the GSD Path source). Those are dependency claims and are not audited here.

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "nix build .#default        # = .#fluentim" | command | verified | README.md:38; `nix build --no-link --print-out-paths .#default` in sidecar → exit 0, /nix/store/qzw4j5h47cpis6sx1abyzfhq5llzdcm3-fluentim-0.1.0; flake.nix:17-18 `default = fluentim` |
| "`lib/fcitx5/fluentim.so`、`share/fcitx5/addon/fluentim.conf`、`share/fcitx5/inputmethod/fluentim.conf`" … "`share/fluentim/system.dict`" … "`zenz-v3.1-xsmall/`" … "`zenz-v3.1-small/`" … "`share/fluentim/licenses/`" | structure | verified | README.md:43-47; `find $out -maxdepth 3` → lib/fcitx5/fluentim.so, share/fcitx5/{addon,inputmethod}, share/fluentim/{system.dict,licenses,zenz-v3.1-xsmall,zenz-v3.1-small}; no bin/ |
| "導入の大きさは約 173M 増えます" | structure | verified | README.md:46; `du -sh $out/share/fluentim/zenz-v3.1-small` → 173M |
| "addon 名・入力メソッド名とも `fluentim`" | config | verified | README.md:19; crates/fcitx5/data/fluentim.conf `Name=fluentim`, `Addon=fluentim`; crates/fcitx5/data/fluentim-addon.conf.in `Name=fluentim`, `Library=fluentim` |
| "`packages.<system>.fluentim`（または `overlays.default` の `fluentim`）" | integration | verified | README.md:49; flake.nix:16-23 define packages.<system>.fluentim and overlays.default.fluentim |
| "設定とデータは `$XDG_CONFIG_HOME/fluentim` … `$XDG_DATA_HOME/fluentim` … sweet-ime の … 読みも書きもしない" | config | verified | README.md:13; crates/engine/src/paths.rs:9 `APP_DIR = "fluentim"`, :17 base.join(APP_DIR); crates/engine/tests/paths_fluentim.rs |
| "以前の名前のフォルダ（設定・データ・入力ログ）は移しも読みもしません" | feature | verified | README.md:51; crates/fcitx5/tests/dbus_harness.py seeds a former-name config.txt with non-default values and checks it stays unread and unchanged; harness run in sidecar passed (see docs/walkthrough.md run-dbus-harness row) |
| "key は `threshold_nats`・…・`log_exclude` です" (16 keys) | config | verified | README.md:55; crates/fcitx5/src/config.rs:40-57 KEYS lists the same 16 keys in the same order |
| "書かない key は測定で決めた既定値（`stable_k = 1`・`hold = 3`、ほかは閾値 3.0・strong 1.39・保留条件すべて有効・`punct = attach`・`comma = attach`・`zenz_model = xsmall`）" | config | verified | README.md:55; crates/fcitx5/src/config.rs:15-18,34-37,154-174 |
| "保存の後の次の打鍵で読み直すので、fcitx5 の再起動は要りません" | feature | verified | README.md:55; crates/fcitx5/src/lib.rs:22,270-286,381-385 compare config.txt mtime on each key event |
| "知らない key と不正な値は、fcitx5 のログに 1 行ずつ出て、その key だけ既定値になります" | feature | verified | README.md:55; crates/fcitx5/src/config.rs:339-346 one warning per line then reset; lib.rs:392 prefix `fluentim: `; `cargo test --release --manifest-path crates/fcitx5/Cargo.toml` → 62 passed, 0 failed (incl. tests/config_txt.rs) |
| "`period` は句点と同じに読点までを決定して次の打鍵で流します（`punct = count` と組み合わせても `period` が優先します）" | feature | verified | README.md:55; crates/input/src/lib.rs:333-339 parse_comma; crates/input/tests/comma.rs passes in `cargo test --release -p fluentim-input -p fluentim-log -p fluentim-rule` → 210 passed, 0 failed |
| 暗黙確定・候補表示中・編集モード・強制確定・英日の判別の操作 (README.md:20-24) | feature | verified | crates/input/tests/{candidate,edit_mode,forced,escape,english_space,english_candidates,english_classify,english_hold,period}.rs pass (210 passed, 0 failed); D-Bus harness candidate/edit/forced/English scenes pass in sidecar (harness: exit 0, 217 ok lines, 0 FAIL, "ALL PASSED") |
| "preedit は全区間に下線がつき、どの部分も今すべて流したときに確定する表記で出る（判定済みの文節は判定の 1 番目の表記、まだ判定されていない読みはひらがな）" | feature | verified | README.md:20; crates/input/src/lib.rs:908-956 `render` pushes each judged segment's `surface` and the uncovered reading as-is; crates/input/tests/pending_display.rs:66 held_segment_shows_its_surface_in_brackets, :78 unjudged_reading_shows_hiragana_in_brackets, :253 preedit_equals_commit_all_with_pairs pass (210 passed, 0 failed); D-Bus harness "pending display: underlined, no highlight" ok |
| "決定の条件を満たさない保留中の文節と、まだ判定されていない読みは「〔 〕」で囲み、続いているものは 1 組の「〔 〕」にまとめる" | feature | verified | README.md:20; crates/input/src/lib.rs:221-223 PENDING_OPEN U+3014 / PENDING_CLOSE U+3015, :930 held = !(decided \|\| end <= forced), :940-955 one open per run and `close_run` at its end; pending_display.rs:89 adjacent_held_and_unjudged_parts_share_one_pair passes; harness "pending display: the pairs are balanced and not nested" ok |
| "決定済みで右の文脈を待っている文節と、句点までの部分は囲まずに出し、打ちかけのローマ字は「〕」の後ろに出す" | feature | verified | README.md:20; crates/input/src/lib.rs:916-921 reading up to `period_end` is not held, :946-949 decided parts close the run; :897-901 `pending.pending()` pushed as Romaji after `render`; pending_display.rs:122,137,155 pass |
| "候補表示中と編集モードでも、選んでいる候補と編集中のローマ字の外側を同じきまりで出す（「〔 〕」がそれらをまたぐことはない）" | feature | verified | README.md:20; crates/input/src/lib.rs:872-904 `preedit` pushes the Selected span / edit Romaji outside separate `render` calls, each of which closes its own runs; pending_display.rs:192 candidate_mode_brackets_the_rest_only, :223 edit_mode_brackets_each_side pass |
| "「〔 〕」は表示だけで、本文にも確定ログ（左の文脈）にも入力ログにも入らない" | feature | verified | README.md:20; crates/input/src/lib.rs:27-30 module doc; pending_display.rs:284 brackets_never_reach_the_text_the_log_or_the_events passes; harness "pending display: Enter commits the preedit without the 〔 〕 pairs" and "no 〔 〕 committed" ok |
| "色も独自の窓も使わず、「〔 〕」のほかの印の文字も使わない。この表示を切り替える設定はない" | feature | verified | README.md:20; crates/fcitx5/src/config.rs:40-57 KEYS (unchanged since 08441d3 per `git diff --stat 08441d3 HEAD -- crates/fcitx5/src`) has no display key; harness "every preedit update: only underline and the leading highlight, no marks" and "pending display: the format check accepts 〔 〕 and still rejects every other mark" ok; check-privacy.sh window lines ok |
| "bash scripts/check-nix-output.sh \"$(nix build --no-link --print-out-paths .#default)\"" | command | verified | README.md:59; ran in sidecar → "check-nix-output: ok (/nix/store/qzw4…-fluentim-0.1.0)", exit 0 |
| "bash scripts/check-provenance.sh" | command | verified | README.md:59; ran in sidecar → "check-provenance: ok", exit 0 |
| "置き場は `$XDG_STATE_HOME/fluentim/log/` … 絶対パスでない … ときは `$HOME/.local/state/fluentim/log/`" | config | verified | README.md:67; crates/log/src/paths.rs:9-15 (filter keeps only an absolute XDG_STATE_HOME via is_absolute) |
| "0700 のディレクトリ … 日ごとのファイルは 0600" | feature | verified | README.md:68; crates/log/src/writer.rs:119 `.mode(0o700)`, :130 `.mode(0o600)` |
| "`fluentim: 入力ログ:` で始まる警告を 1 回だけ出します" | feature | verified | README.md:69; crates/log/src/writer.rs:87 `fluentim: 入力ログ: {place} に書きません: …` |
| "置き場が git のリポジトリの中（祖先に `.git` がある）になるときも書きません" | feature | verified | README.md:69; crates/log/src/paths.rs:21-33 inside_git_repo checks every ancestor for `.git` |
| "ファイルは日ごとに `YYYY-MM-DD.jsonl` です。日付は事象の時刻の地方時の日付で" | structure | verified | README.md:71; crates/log/src/writer.rs:145-169 file_name_for uses localtime_r |
| "どの行も次のキーを持ちます。`v`・`t`・`ctx`・`kind`" ; "`v` 形式の版（いまは `1`）" | structure | verified | README.md:75-82; crates/log/src/lib.rs:24 `FORMAT_VERSION: u32 = 1`; :26-37 Record{v,t,ctx} with flattened Event tagged `kind` |
| kind table: boundary causes (focus・click・ime_off・enter・move・gate), flush triggers (12), edit actions (enter・end・cancel), backspace | structure | verified | README.md:86-90; crates/log/src/lib.rs:40-125 Event/Cause/Trigger/EditAction (snake_case) match exactly |
| "`forced` は強制確定か（`judgment`・`period`・`punct`・`english_space` では `false`、ほかのきっかけでは `true`）" | feature | verified | README.md:87; crates/log/src/lib.rs:101-115 Trigger::forced |
| "英語として流した語は `surface`・`reading`・`keys` が `null` で、`chars` と `"english":true` だけが残ります" | feature | verified | README.md:104; crates/log/src/lib.rs:44-56 Option fields; crates/input/tests/log_events.rs passes (210 passed, 0 failed) |
| "既定の除外リスト（`crates/fcitx5/src/config.rs` の `DEFAULT_LOG_EXCLUDE`）" (30 terminals + 12 password managers) | config | verified | README.md:116-119; crates/fcitx5/src/config.rs:62-107 DEFAULT_LOG_EXCLUDE has the same 42 names in the same order |
| "アプリ名の最後の `/` より後ろが、除外リストの名前のどれかと大文字小文字を区別せずに完全に一致する" ; "既定に足すだけで、既定は消せません" | feature | verified | README.md:114,121; crates/fcitx5/src/logging.rs:49-54 (rsplit('/'), to_lowercase); config.rs:133-142,255-258 |
| 記録しない場面: `Password`・`Sensitive`・`Terminal`・`Disable`、XIM、アプリ名なし | feature | verified | README.md:110-114; crates/fcitx5/src/logging.rs:6,24-32,65; crates/fcitx5/tests/log_gate.rs passes (62 passed, 0 failed) |
| "入力ログの key" table (`log` on, `log_xim`/`log_unknown_apps`/`log_english` off, `log_exclude` empty; values on・off・true・false) | config | verified | README.md:131-137; crates/fcitx5/src/config.rs:124-128 LogSettings::default; :302-308 on_off_flag |
| "推論も記録もすべてローカルで行います。打った内容を外部に送りません" | feature | verified | README.md:12; `nix develop -c bash scripts/check-privacy.sh` in sidecar → "ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない", "ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない", "すべて ok", exit 0 |
| "fluentim 独自の窓は作らない" | feature | verified | README.md:21; check-privacy.sh in sidecar → "ok code: crates/ のソースに窓を作る API … はない" and "ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り…" |
| "辞書（`*.dict`・`*.dic`）もモデル（`*.safetensors`・`*.swz`・`*.gguf`）も、このリポジトリには入れていません" | structure | verified | README.md:195; `git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$' \| wc -l` → 0 |
| "このリポジトリの最初のコミットが、上流 `aff073b` の tree を履歴なしでそのまま持ち、本文に取り込み元の URL・コミット・版を記録しています" | status | verified | README.md:167; `git rev-list --max-parents=0 HEAD` message has Source https://github.com/frost-1256/sweet-ime, Commit aff073b69154…, Version v0.8.6; check-provenance.sh ok |
| "Mozc rev `1527a4cd…`、SudachiDict raw 版 `20261015`、zenz xsmall rev `a728931c…`、small rev `344612e3…`" | config | verified | README.md:177-190; nix/package.nix:22,26,59,69 |
| licenses installed as `english-words.txt`・`dictionary-oss.txt`・`sudachidict.txt`・`zenz.txt`・`zenz-small.txt` under `share/fluentim/licenses/` | structure | verified | README.md:173-191; `ls $out/share/fluentim/licenses` → dictionary-oss.txt english-words.txt sudachidict.txt sweet-ime.txt zenz-small.txt zenz.txt |
| "英単語の表 … SCOWL、size 35、US … `crates/engine/src/english_words.txt` … Kevin Atkinson（Copyright 2000-2026）" | structure | verified | README.md:171-172; crates/engine/src/english_words.txt:1-4 header "SCOWL / ESDB size 35, US" and "Copyright 2000-2026 by Kevin Atkinson" |

Suppressed: README.md:11 and :27 state per-route support ("対象の経路: Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM"). The M002 audit (.project/archive/002-fix-archived-ledger-privacy-check/research/DOCS-AUDIT.md, Queue #1) found it unverifiable from the repository and the user ruled accept-drift ("そのまま認める（推奨）"). Per that ruling it is not re-queued. The fact is unchanged at 2562180: docs/walkthrough.md:709 onward 記録欄 still holds only blank templates with no dated record, and `git diff 08441d3 2562180 -- README.md` changes only line 20 (the preedit display bullet), not lines 11 or 27.

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$'   # 何も出なければよい" | command | verified | walkthrough.md:32; ran in sidecar → no output |
| "bash scripts/check-nix-output.sh \"$out\"                       # exit 0 ならよい" | command | verified | walkthrough.md:34,632; ran with $out from `nix build --no-link --print-out-paths .#default` → exit 0, "check-nix-output: ok" |
| "名前がすべて `fluentim` … `bin/` がないこと" | structure | verified | walkthrough.md:40-42; `find $out -maxdepth 3`: lib/fcitx5/fluentim.so, share/fcitx5/{addon,inputmethod}, share/fluentim/zenz-v3.1-xsmall/; no bin/ |
| "取得の後に `sweet-dictc` が `system.dict` を作ります" | feature | verified | walkthrough.md:44; nix/package.nix:121-127 builds and runs sweet-dictc to write system.dict |
| "inputs.fluentim.url = \"github:YuSabo90002/fluentim\"" | integration | verified | walkthrough.md:53; `git ls-remote https://github.com/YuSabo90002/fluentim HEAD` → 256218083dbd… (the audited HEAD) |
| "fluentim: zenz model loaded from <out>/share/fluentim/zenz-v3.1-xsmall (system.dict: <out>/share/fluentim/system.dict)" | feature | verified | walkthrough.md:115; crates/fcitx5/src/lib.rs:164 eprintln format matches |
| "key・値の範囲・既定値" table (`hold` 1〜4, `stable_k` ≥1, `zenz_model` xsmall/small, …) | config | verified | crates/rule/src/values.rs:7-16 HOLD_MAX = 4; crates/fcitx5/src/config.rs:154-174,223-268 |
| "`right_context` は key ではありません（書くと知らない key になります）" | config | verified | walkthrough.md:365; crates/fcitx5/src/config.rs:40-57 KEYS has no right_context; unknown keys warn and are ignored (config.rs:339-346) |
| "fluentim: config: threshold_nats = 3.0, strong_nats = 1.39, hold = 3, … zenz_model = xsmall, log = on, …, log_exclude = foot,…,proton-pass" | feature | verified | walkthrough.md:375; matches config.rs KEYS/defaults/DEFAULT_LOG_EXCLUDE; harness (harness: exit 0, 217 ok lines, 0 FAIL, "ALL PASSED") asserts this default line in the live fcitx5 log via crates/fcitx5/tests/dbus_harness.py DEFAULT_LINE + LOG_DEFAULTS |
| warning examples: `知らない key "foo" を無視しました`, `hold は 1 以上 4 以下でなければなりません（9）`, `comma` … `attach か period でなければなりません（"both"）`, `log` … `on・off・true・false のどれかでなければなりません（"maybe"）` | feature | verified | crates/fcitx5/src/config.rs:306,341,345; crates/rule/src/values.rs:14; crates/input/src/lib.rs:337; lib.rs:392 `fluentim: ` prefix |
| "`fluentim: zenz model small loaded from …` / `fluentim: zenz model small not found; keeping the current model`" | feature | verified | walkthrough.md:398; crates/fcitx5/src/lib.rs:182,186 |
| "small は … `share/fluentim/zenz-v3.1-small/` から読みます（`FLUENTIM_ZENZ` を設定しているときはそのパス）" | config | verified | crates/fcitx5/src/lib.rs:126-136 |
| "上限 4000 バイトの手前" | config | verified | walkthrough.md:192; crates/input/src/lib.rs:218 `PREEDIT_MAX_BYTES: usize = 4000` |
| "候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し" | feature | verified | walkthrough.md:230; crates/fcitx5/cpp/engine.cpp:344 `kReanchorDelayUsec = 100 * 1000` |
| "D-Bus の確認の Henkan（keysym 0xFF23）" ; "単体テスト `crates/fcitx5/tests/keysym.rs`" | config | verified | walkthrough.md:156,752; crates/fcitx5/src/keysym.rs:26 HENKAN_MODE = 0xff23, :52 → Key::Convert; crates/fcitx5/tests/keysym.rs tracked and passing (62 passed) |
| "単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）" | structure | verified | walkthrough.md:190; both tracked (`git ls-files`) and pass (210 passed, 0 failed) |
| "fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけ" ; "classicui が描く `CommonCandidateList`" | structure | verified | walkthrough.md:431; crates/fcitx5/cpp/engine.cpp:312 CommonCandidateList, :319 setGlobalCursorIndex |
| "CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml" | command | verified | walkthrough.md:633; ran in sidecar → exit 0; test results sum 62 passed, 0 failed |
| "CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh \"$out\"" | command | verified | walkthrough.md:634; ran in sidecar with $out=/nix/store/qzw4…-fluentim-0.1.0 → exit 0, 217 ok lines, 0 FAIL, "ALL PASSED"; log line 6 is the documented `fluentim: zenz model loaded from …` line, and the documented default config line follows |
| "`bash scripts/check-privacy.sh` の出力で、… の 2 行が `ok`" | command | verified | walkthrough.md:435; `nix develop -c bash scripts/check-privacy.sh` in sidecar → both named window lines print "ok"; whole script "すべて ok", exit 0 |
| "`fluentim: system.dict not found` か `fluentim: zenz model not found`" ; "`FLUENTIM_DICT`（ファイル）と `FLUENTIM_ZENZ`（ディレクトリか `.swz`）" | config | verified | walkthrough.md:701; crates/fcitx5/src/lib.rs:110,126-130,157,161 |
| "警告に `fluentim: 入力ログ:` で始まる警告が 1 回だけ出る" | feature | verified | walkthrough.md:566; crates/log/src/writer.rs:87 |
| "保留の表示 \| 構成を頼む \| `kouseiwotanomu`" | config | verified | walkthrough.md:16; crates/fcitx5/tests/dbus_harness.py:401-402 PENDING_SENTENCES includes "kouseiwotanomu" |
| "決定済みで右の文脈を待っている文節は囲みなしの漢字かな交じりで出る。決定の条件を満たさない保留中の文節は、判定の 1 番目の表記（漢字かな交じり）が「〔 〕」で囲まれて出る … 続いている保留中の部分は 1 組の「〔 〕」にまとまる" | feature | verified | walkthrough.md:160; crates/input/src/lib.rs:908-956 render; pending_display.rs:66,89,122 pass (210 passed, 0 failed) |
| "打鍵の直後は、まだ判定されていない読みがひらがなで「〔 〕」の中に出て … 打ちかけのローマ字（例 `k`）は「〕」の後ろの末尾に英字のまま出る" | feature | verified | walkthrough.md:161; pending_display.rs:78 unjudged_reading_shows_hiragana_in_brackets, :155 romaji_goes_after_the_closing_bracket pass; lib.rs:897-901 |
| "`Enter` を押すと、preedit に見えていた表記が「〔」「〕」を除いてそのまま本文に入り、「〔」「〕」は本文に入らない" | feature | verified | walkthrough.md:162; harness "pending display: Enter not eaten", "Enter commits the preedit without the 〔 〕 pairs", "no 〔 〕 committed", "the preedit cleared" all ok (dbus_harness.py:425-429); pending_display.rs:253 passes |
| "句点までが決定済みなので「〔 〕」はなく" (編集モード) | feature | verified | walkthrough.md:178; crates/input/src/lib.rs:916,930 parts ending at or before `period_end` are not held; pending_display.rs:137 period_decides_without_brackets, :223 edit_mode_brackets_each_side pass |
| "保留中のあいだは、どちらも「〔 〕」の中に出ます" (両方に読める語) | feature | verified | walkthrough.md:505; pending_display.rs:175 held_both_way_word_is_bracketed passes |
| "保留の表示の場面（`pending display:` で始まる行）… 「〔 〕」の中に判定の表記（ひらがなでない字）がある preedit が出る。「〔」と「〕」は対になり入れ子にならず、どの区間も下線だけで HighLight がない" ; "書式の検査は「〔 〕」を印として扱わず、ほかの印はこれまでどおり拒む" | feature | verified | walkthrough.md:668-671; dbus_harness.py:386-431 implements exactly these checks (MARKS at :111 excludes 〔〕); harness run in sidecar: every `pending display:` check ok |
| "preedit は（「〔」「〕」を除いて）`made` か英字のない表記で始まり全角の空白で終わる" | feature | verified | walkthrough.md:677; English scene checks in dbus_harness.py pass in sidecar (0 FAIL) |

Note: the walkthrough's 記録欄 rows for the new preedit display (walkthrough.md:741-742,753) are blank templates for the on-desktop check; they are not results and are not audited as claims.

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

Scope: every `.claude/` path above except .claude/CLAUDE.md belongs to the installed third-party GSD toolkit (agents, commands, gsd-core references, templates, workflows, and vendored script READMEs). Its statements describe that toolkit, not fluentim, so they are dependency claims with no testable product claim.

## User rulings

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | accept-drift | "そのまま認める（推奨）" | n/a (accept-drift) |

Carried verbatim from .project/archive/003-pending-display-brackets/research/DOCS-AUDIT.md (originally .project/archive/002-fix-archived-ledger-privacy-check/research/DOCS-AUDIT.md). Queue #1 was README.md "対象の経路: …" (unverifiable); it stays suppressed and its number is retired.

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
