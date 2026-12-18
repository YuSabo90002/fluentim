# Docs Audit

Repo root: /home/yuta/Documents/fluentim
Audited: 2026-12-18
Audited HEAD: 27e83534d532a5ed3a963da5ff8430bd7e6653af
Alignment mode: no

## Summary

| Verdict | Count |
|---------|-------|
| verified | 82 |
| stale | 6 |
| aspirational | 0 |
| unverifiable | 8 |
| descriptive docs (no testable claims) | 463 |

Worst drift: docs/input-log.md:3 says fluentim does no history learning ("履歴の学習をしません"), while local learning is on by default (crates/mitsume/src/learn.rs, config.rs:267) and docs/learning.md and README.md describe it.

## Doc: .github/ISSUE_TEMPLATE/in_app_conversion_report.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "fluentim には報告を送る画面はありません" | feature | verified | scripts/check-nix-output.sh /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 → ok ("$out/bin must not exist" check, no UI binary); find /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 -type f lists only the addon .so, two .conf files, licences and the model bundle |

## Doc: .github/PULL_REQUEST_TEMPLATE/japanese.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| affected-area map: crates/fcitx5, crates/mitsume, crates/paths, crates/rule, crates/input, crates/log, flake.nix, nix/ | structure | verified | git ls-files crates flake.nix nix → all named paths exist (crates/fcitx5/src/lib.rs, crates/mitsume/src/lib.rs, crates/paths/src/lib.rs, crates/rule/src/lib.rs, crates/input/src/lib.rs, crates/log/src/lib.rs, nix/package.nix) |

## Doc: .github/pull_request_template.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| affected-area map: crates/fcitx5, crates/mitsume, crates/paths, crates/rule, crates/input, crates/log, flake.nix, nix/ | structure | verified | git ls-files crates flake.nix nix → all named paths exist (crates/fcitx5/src/lib.rs, crates/mitsume/src/lib.rs, crates/paths/src/lib.rs, crates/rule/src/lib.rs, crates/input/src/lib.rs, crates/log/src/lib.rs, nix/package.nix) |

## Doc: README.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "Linux の fcitx5 の addon として動きます" | structure | verified | nix eval .#packages.x86_64-linux.default.outPath → /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0; bash scripts/check-nix-output.sh <that path> → "check-nix-output: ok" (lib/fcitx5/fluentim.so, share/fcitx5/addon/fluentim.conf) |
| "Mitsume（mitsume-v1-nano と ggml）を fluentim.so に組み込んで使います" | integration | verified | nix/package.nix:21-24,125,131-132 (mitsume-ggml built by the addon cargo build; bundle installed); readelf -d fluentim.so NEEDED = libFcitx5Core, libFcitx5Utils, libstdc++, libm, libgcc_s, libc, ld-linux only (ggml static) |
| "推論も記録もすべて手元で行い、打った内容を外部に送りません" | feature | verified | nix-store -q --references /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 → glibc, gcc-lib, self only; check-nix-output.sh (curl-not-in-closure check) → ok; README line 12 |
| "手元で学習する … 既定で有効、learn = off で止まります" | feature | verified | crates/fcitx5/src/config.rs:267 (learn: true default), :355 (learn key), crates/mitsume/src/learn.rs:1-15, crates/fcitx5/src/lib.rs:160-170 (load_learned) |
| "英単語を混ぜて打てる: ローマ字として読めない英単語は、切り替えなしで英語のまま入ります" | feature | verified | crates/input/src/english.rs, crates/input/src/english_words.txt; tests crates/input/tests/english_space.rs (english_word_of_a_run, word_after_japanese_without_a_space); not run (cargo needs devShell) |
| "設定はテキスト 1 枚: ~/.config/fluentim/config.txt … 設定画面はありません" | config | verified | crates/paths/src/lib.rs config_dir/config_file (XDG_CONFIG_HOME/fluentim/config.txt, default ~/.config); no settings UI in output (check-nix-output: no $out/bin) |
| "Linux の fcitx5（Wayland の text-input-v3・text-input-v1、X11 の IM モジュール・XIM）" | integration | unverifiable | frontends are fcitx5's; only manual desktop walkthrough can show it. docs/walkthrough.md:678-816 record sections are blank YYYY-MM-DD templates, so no recorded evidence in repo. Needs owner desktop walkthrough record |
| "IBus・macOS・Windows・Android には対応しません" | status | verified | flake.nix:11 systems = [ "x86_64-linux" ]; only artifact is an fcitx5 addon (nix/package.nix:146). Note: a planned Windows program will make this line change |
| "AVX2・FMA・F16C のある x86_64 の CPU" | config | verified | nix/mitsume.nix:94 cflags = "-mavx -mavx2 -mfma -mf16c"; flake.nix:11 |
| NixOS snippet fluentim.packages.${system}.fluentim | command | verified | flake.nix:35 packages.<system>.fluentim, :36 default = fluentim (evaluated: nix eval .#packages.x86_64-linux.default.outPath succeeded) |
| "ライセンスは fluentim 自身の MIT（Copyright (c) 2026 YuSabo90002）" | status | verified | LICENSE:1-3; nix/package.nix:154 license = lib.licenses.mit |
| sweet-ime 取り込み元 aff073b…（v0.8.6）、最初のコミットが上流 tree を履歴なしで持つ | status | verified | git log --reverse → first commit e9c02ca "sweet-ime v0.8.6 のソースを履歴なしで取り込む", body: Commit aff073b69154d25b11965e54181141508e1abb9c, Version v0.8.6; scripts/check-provenance.sh → "check-provenance: ok" |
| pinned revs: engine 2eb50237…, model 43996932…, ggml 4b326040…, Mozc 1527a4cd… | config | verified | nix/mitsume.nix:27,30,35; nix/package.nix:57 |
| licence notices installed under share/fluentim/licenses/ (english-words, mitsume-engine, mitsume-v1-nano, mitsume-single-kanji, mitsume-signs, ggml, dictionary-oss, sudachidict) | structure | verified | find /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 -type f → all eight files present; nix/package.nix:128-137 |
| english.dat built in Nix from SCOWL with fixed englishCount (今は 50); IME does not use it | config | verified | nix/mitsume.nix:101 englishCount = 50, :128-134; crates/fcitx5/src/lib.rs:124-131 (judge never uses english.dat); english.dat present in output |
| "nix build .#mitsume-english-dat --rebuild で作り直し、前の出力とバイト単位で同じことを Nix が確かめます" | command | unverifiable | flake.nix:46 attribute exists; the --rebuild check was not run (build skipped per brief). Needs one nix build .#mitsume-english-dat --rebuild in a clean sidecar |
| "辞書（*.dict・*.dic）もモデル（*.safetensors・*.swz・*.gguf）も、このリポジトリには入れていません" | structure | verified | git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$' → no output (exit 1) |
| "リポジトリに入れているのは … eval/ud-gsd-reading-sample.tsv だけ"（評価データ） | structure | verified | git ls-files eval → ud-gsd-reading-sample.tsv plus eval/baseline/*, eval/calibration/* (command outputs, not corpus data); nix/eval-data.nix fetches all corpora |

## Doc: docs/configuration.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| single file $XDG_CONFIG_HOME/fluentim/config.txt; read only; absent → all defaults | config | verified | crates/paths/src/lib.rs config_file; crates/fcitx5/src/config.rs:7-8 (parse only, never writes); config.rs:451-482 parse_config starts from Settings::default() |
| syntax: first "=", trim, "#" comment, blank skip, later key wins | config | verified | crates/fcitx5/src/config.rs:1-5, :451-460 |
| reload on the next keystroke after save (mtime), per input context; no fcitx5 restart; preedit not flushed | feature | verified | crates/fcitx5/src/lib.rs:396-420 reload_config (per-context config_stamp, mtime compare, "Nothing flushes") |
| key table: judgment margin\|marginal (margin), threshold_nats ≥0 (1.0), strong_nats (3.0), hold 1–4 (3), four hold conditions true, punct attach\|count, comma attach\|period, stable_k ≥1 (1) | config | verified | crates/fcitx5/src/config.rs:51-79,243-270,339-354; crates/rule/src/values.rs:11-34 (hold 1..=HOLD_MAX, finite ≥0 nats) |
| defaults measured: eval/baseline/m008-mitsume-dev-sweep.txt; judgment per M010 | config | verified | tail -1 eval/baseline/m008-mitsume-dev-sweep.txt → "chosen: threshold-nats 1.0 strong-nats 3.0 …"; config.rs:72 DEFAULT_JUDGMENT = Margin |
| learn key on\|off\|true\|false, default on | config | verified | crates/fcitx5/src/config.rs:267,355,419-425 |
| log keys log/log_xim/log_unknown_apps/log_english default off, log_exclude additive | config | verified | crates/fcitx5/src/config.rs:209-229,356-366 |
| summary log line "fluentim: config: judgment = margin, … stable_k = 1, learn = on, log = off, …" | config | verified | crates/fcitx5/src/lib.rs:409; config.rs:117-135 (KEYS order), :317-322 summary; crates/fcitx5/tests/config_txt.rs:235 |
| warning texts for unknown key, invalid value, missing "=", removed converter/zenz_model | config | verified | crates/fcitx5/src/config.rs:142 REMOVED_KEYS, :451-482 exact message formats |

## Doc: docs/evaluation.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| usage synopsis (7 forms) | command | verified | python compare of crates/eval/src/cli.rs:11 USAGE vs doc block → 5/7 identical; forms 4-5 add "[--data <dir>]", which cli.rs and the doc table allow |
| defaults --seed 20261211, --threads 8, --latency-passes 3 | config | verified | crates/eval/src/cli.rs:7-9 |
| subsets reduced 15/50/100, smoke 10/5/10 | config | verified | crates/eval/src/subset.rs:10-23 |
| --engine zenz removed → usage error, exit 2; usage errors 2, runtime 1 | command | verified | crates/eval/src/cli.rs:36,412; crates/eval/src/main.rs:14,44 |
| data pins UD GSD 33e7310b…, AJIMEE 401666cd…, Mozc 2b9916de…, ITA 994844bc… | config | verified | nix/eval-data.nix:16,21,37,46 |
| eval runs on x86_64-linux only | status | verified | flake.nix:11; apps.eval at flake.nix:60-64 |
| reading sample = 50 UD GSD test sentences with header | structure | verified | grep -vc '^#' eval/ud-gsd-reading-sample.tsv → 51 (header row + 50) |
| "nix run .#eval -- --subset reduced" and the reproduce/--compare commands | command | unverifiable | apps.eval exists (flake.nix:60-64) but the HEAD eval package is not realised (nix eval outPath /nix/store/1ysgpd5x…-fluentim-eval-0.1.0 has no bin); heavy build skipped per brief |
| removed paths (crates/runtime, crates/zenz, crates/cli, crates/engine tables) described as deleted history | structure | verified | test -e on each → absent, matching the doc's own "M008 で消しました" statements (evaluation.md:158,618,677) |

## Doc: docs/input-log.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "既定では記録しません" | config | verified | crates/fcitx5/src/config.rs:211 log: false |
| "fluentim 自身はログを読み戻さず、変換や判定に使いません（履歴の学習をしません）" | feature | stale | The log is indeed never read back, but "（履歴の学習をしません）" contradicts current code and docs: local history learning is on by default (crates/mitsume/src/learn.rs:1-15, crates/fcitx5/src/config.rs:267, commit 638e4aa) and docs/learning.md:3-5 / README.md:13 describe it. input-log.md:3 |
| location $XDG_STATE_HOME/fluentim/log/ with absolute-path fallback to ~/.local/state | config | verified | crates/log/src/paths.rs state_dir() (is_absolute filter, HOME/.local/state fallback) |
| dir 0700, daily file 0600, loose perms → no write + one warning "fluentim: 入力ログ:"; git repo → no write | feature | verified | crates/log/src/writer.rs:88,101,111,142; crates/log/src/paths.rs inside_git_repo |
| daily file YYYY-MM-DD.jsonl by local date of the event | structure | verified | crates/log/src/writer.rs:260-280 |
| line schema v/t/ctx/kind; kinds boundary/flush/reselect/edit/backspace; causes; triggers; forced=false only for judgment/period/punct/english_space | structure | verified | crates/log/src/lib.rs:30-110 (Record, Event, Cause, Trigger, Trigger::forced) |
| skip rules: Password/Sensitive/Terminal/Disable, XIM, unknown program, exclusion by last "/" segment case-insensitive | feature | verified | crates/fcitx5/src/logging.rs:6,24-48 |
| default exclusion list (30 terminals, 12 password managers) in DEFAULT_LOG_EXCLUDE | config | verified | crates/fcitx5/src/config.rs:147-190 — same names, same order |
| log_exclude adds to defaults, cannot remove them | config | verified | crates/fcitx5/src/config.rs:218-229 exclusion_list() |

## Doc: docs/install.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "nix build .#default        # = .#fluentim" | command | verified | flake.nix:35-36; nix eval .#packages.x86_64-linux.default.outPath → /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 (realised in store) |
| output contains lib/fcitx5/fluentim.so, two fluentim.conf, share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}, share/fluentim/licenses/ | structure | verified | find /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 -type f → exactly these 16 files; bash scripts/check-nix-output.sh /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 → ok (rc 0) |
| "overlays.default の fluentim を使ってもかまいません" | config | verified | flake.nix:68-70 |
| nix profile needs FCITX_ADDON_DIRS/XDG_DATA_DIRS, else fcitx5 logs "Could not locate library fluentim.so" | integration | unverifiable | fcitx5 runtime behaviour; nix/package.nix:140-150 strips the addon to load inside a running fcitx5; needs a live nix-profile install to observe |
| log line "fluentim: mitsume-v1-nano loaded from <出力>/share/fluentim/mitsume-v1-nano (threads: <数>; english.dat: yes)" | integration | verified | crates/fcitx5/src/lib.rs:144-147; crates/fcitx5/tests/dbus_harness.py:320 asserts the same line |
| "fluentim: mitsume-v1-nano not found" → keys pass through; FLUENTIM_MITSUME overrides | config | verified | crates/fcitx5/src/lib.rs:105-106 (FLUENTIM_MITSUME first), :152 (not found line), :184-186 (worker None → keys pass through) |
| "~/.config/fcitx5/profile の [Groups/0/Items/N] に Name=fluentim" | config | verified | crates/fcitx5/data/fluentim.conf:2 Name=fluentim (input method name) |
| "以前の名前のフォルダ（設定・データ・入力ログ）は移しも読みもしません" | feature | verified | grep -rl sekkai crates nix flake.nix → no match; crates/paths/src/lib.rs:5 NAME = "fluentim" |
| File locations table lists 設定・データ・入力ログ as fluentim's files | structure | stale | crates/log/src/paths.rs learn_dir() = $XDG_STATE_HOME/fluentim/learn (history.tsv, input-history.tsv), written by default (config.rs:267 learn: true) since commit 638e4aa, but install.md:101-107 table omits it; データ dir is only a Mitsume bundle lookup (crates/fcitx5/src/lib.rs:111-113) |
| "bash scripts/check-nix-output.sh …" verifies the output layout | command | verified | bash scripts/check-nix-output.sh /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 → "check-nix-output: ok", rc 0 |
| "bash scripts/check-provenance.sh" checks provenance | command | verified | bash scripts/check-provenance.sh (in sidecar) → "check-provenance: ok", rc 0 |
| "bash scripts/check-inference-libs.sh …" (inside devShell) proves no other inference libs | command | unverifiable | Outside devShell → "cargo: command not found", rc 1 (doc requires nix develop; devShell hook writes target/ so it was not entered). Script content matches the claim statically (scripts/check-inference-libs.sh header) |

## Doc: docs/learning.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "既定で有効です" / learn = off stops learning and use | feature | verified | crates/fcitx5/src/config.rs:267; crates/fcitx5/src/lib.rs:420 w.set_learning(settings.learn); crates/mitsume/src/learn.rs:13-15 (off → empty histories, learned ones kept in memory) |
| two histories history.tsv and input-history.tsv | feature | verified | crates/mitsume/src/learn.rs:26-28, :155-161 |
| "30 日ごとに半分ずつ弱まる" | feature | verified | pinned engine /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/crates/mitsume-core/src/history.rs:296 half_life_days: 30.0, :334-336 decay |
| user-chosen picks learned strongly, auto commits weakly; English words and punctuation/space-only not learned | feature | verified | crates/mitsume/src/learn.rs:5-7 (chosen weighs more), :55-63 usable() (kana reading only, whitespace rejected); crates/mitsume/src/learn.rs:190-191 tests |
| not learned where the input log would not record (same gate) | feature | verified | crates/fcitx5/src/config.rs:276 learn_gate(); crates/fcitx5/tests/learning.rs:111 |
| store $XDG_STATE_HOME/fluentim/learn/, dir 0700 / files 0600, refuses loose perms or git repo, warns once with "fluentim: 学習:" | config | verified | crates/log/src/paths.rs learn_dir, inside_git_repo; crates/log/src/writer.rs:101,142,214,240 |
| read once at load, count-only log line "fluentim: 学習: 確定の履歴 12 件、入力履歴 30 件" | feature | verified | crates/fcitx5/src/lib.rs:136-170 (load_mitsume → load_learned inside the one-time worker init), :169 format |
| saves after 3 s idle and every 1 min, whole-file replace | feature | verified | crates/fcitx5/src/worker.rs:40-42 SAVE_IDLE 3 s, SAVE_EVERY 60 s; crates/log/src/writer.rs:240-246 temp file + rename |
| caps 1 万件 / 2 万件, oldest dropped | feature | verified | /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/crates/mitsume-core/src/history.rs:50 CAPACITY 10_000; input_history.rs:57 CAPACITY 20_000 |

## Doc: docs/m006-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| Mitsume vs zenz table (ajimee 167/184 90.76%, wrong-commit 1.81%, p50 3.25 ms, p95 16.55 ms, 308 MiB) | status | verified | eval/baseline/mitsume-v1-nano-x86_64.txt lines (ajimee exact match: 167/184 (90.76%), wrong-commit rate: 1.81%, judgment p50 3.25 ms, p95 16.55 ms, peak 308 MiB); versus file last result line "mitsume-v1-nano not worse on every metric: yes" |
| chosen dev threshold 2.0 | status | verified | tail -1 eval/baseline/mitsume-v1-nano-dev-sweep.txt → "chosen: threshold-nats 2.0 (dev hold rate 63.82% <= zenz dev hold rate 69.39%)" |
| GAP_GRID fixed in crates/eval/src/cutoff.rs | structure | verified | crates/eval/src/cutoff.rs:14 GAP_GRID |

## Doc: docs/m008-mitsume.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| "このクレートが呼ぶのは GgmlRuntime::open と … convert だけです。open_keys・convert_live・record_input・set_history_items・…・commit は呼びません" | feature | stale | m008-mitsume.md:9 and :56 (ImeJudge "commit は呼ばず、打った内容は要求の間で何も残しません"); current crates/mitsume/src/learn.rs:95 engine.commit(...), :97 engine.record_input(...), :107-113 history swap (local learning, commit 638e4aa) |
| dev sweep chosen threshold 1.0 / strong 3.0, copied into config.rs | status | verified | tail -1 eval/baseline/m008-mitsume-dev-sweep.txt; crates/fcitx5/src/config.rs:60,79 |
| english.dat in the IME: unused | feature | verified | crates/fcitx5/src/lib.rs:124-131 (has_english only reported); README.md:83 agrees |

## Doc: docs/m010-marginal.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| calibration file first line command and chosen rho line | status | verified | head -1 / tail -1 eval/calibration/m010-marginal-params.txt → identical to m010-marginal.md:13,26 |
| test curve lines (margin 1.0 2.79%/52.73%, marginal chosen 2.60%/85.24%, + gap, source, unmatched, better: margin) | status | verified | grep in eval/calibration/m010-marginal-curves.txt → each quoted line present verbatim |
| MARGINAL_RHO = chosen rho; default judgment margin | config | verified | crates/fcitx5/src/config.rs:66,72 |
| "eval/calibration/m010-ime-marginal.txt と m010-default-check.txt は作っていない" | structure | verified | ls eval/calibration → only m010-marginal-curves.txt, m010-marginal-params.txt |

## Doc: docs/manual.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| IME on/off and 半角/全角 toggle; off → keys pass to app | feature | verified | crates/fcitx5/src/keysym.rs (0xff21/0xff28/0xff29/0xff2a → Toggle(None), Muhenkan → off) |
| Ctrl+J and 変換 show candidates; Ctrl+K flushes head segment | feature | verified | crates/fcitx5/src/keysym.rs (Ctrl+J/K → Convert/Approve, HENKAN_MODE → Convert); crates/input/tests/candidate.rs convert_selects_the_first_segment |
| arrows/Home/End/Tab/Esc flush all then pass the key; Enter flushes all + newline | feature | verified | crates/fcitx5/src/keysym.rs Key::Move table; crates/input/tests/escape.rs normal_input_escape_flushes_everything; crates/input/tests/keys.rs enter_flushes_everything |
| period decides up to "。" and next key flushes | feature | verified | crates/input/tests/period.rs period_decides_and_the_next_char_flushes |
| BackSpace on a decided tail enters edit mode; edit-mode keys table | feature | verified | crates/input/tests/edit_mode.rs backspace_on_a_decided_end_opens_edit_mode, moving_across_segments, left_past_the_start_flushes_everything; crates/input/tests/escape.rs e4_edit_from_candidate_returns_to_candidate |
| candidate mode keys: cycling wraps, Left/Right resize, Esc restores | feature | verified | crates/input/tests/candidate.rs e2_cycling_wraps_at_both_ends, e3_resize_rebuilds_the_list; crates/input/tests/escape.rs candidate_mode_after_cycling_and_resizing |
| English words: Space flushes word + half-width space; kyouhatest; no space before 。/Enter; ambiguous words held | feature | verified | crates/input/tests/english_space.rs (word_after_japanese_without_a_space, period_and_enter_flush_the_word_without_a_space); crates/input/tests/english_hold.rs |
| pending segments shown in 〔 〕, display only | feature | verified | crates/input/src/lib.rs:32,924-950 (PENDING_OPEN/CLOSE) |
| learning in ~/.local/state/fluentim/learn/, default on; log in ~/.local/state/fluentim/log/, default off | config | verified | crates/log/src/paths.rs learn_dir/log_dir; crates/fcitx5/src/config.rs:211,267 |
| troubleshooting: Chromium flags, XMODIFIERS, Hyprland input-method-v2 underline | integration | unverifiable | Desktop/app behaviour outside the repo; no recorded walkthrough entry (docs/walkthrough.md record sections are blank templates) |

## Doc: docs/walkthrough.md

| Claim | Type | Verdict | Evidence |
|-------|------|---------|----------|
| clean checkout has no dict/model files (git ls-files … grep → nothing) | command | verified | git ls-files \| grep -E '\.(dict\|dic\|safetensors\|swz\|gguf)$' → no output |
| check-nix-output.sh exit 0 on nix build .#default output | command | verified | bash scripts/check-nix-output.sh /nix/store/jxjqwswfv5rjv5in21qabbzz4crk55c8-fluentim-0.1.0 → ok, rc 0 |
| config.txt key table (judgment … stable_k) as the full key list | config | stale | walkthrough.md:326-341 lists 11 keys and no `learn`; crates/fcitx5/src/config.rs:117-135 KEYS includes learn (default on) and the log keys |
| summary line example "… stable_k = 1, log = off, log_xim = off, …" | config | stale | walkthrough.md:350 lacks "learn = on" between stable_k and log; real line includes it: crates/fcitx5/src/config.rs:304, crates/fcitx5/tests/config_txt.rs:235, crates/fcitx5/tests/dbus_harness.py:341 |
| walkthrough covers install, routes, config.txt, candidates, English, input log (no learning procedure) | feature | stale | grep -n "learn\\|学習" docs/walkthrough.md → no match, while learning is on by default and the D-Bus harness has learning scenes (crates/fcitx5/tests/dbus_harness.py:355-368) |
| D-Bus harness checks (loaded line, candidate range Left/Right, removed keys, fcitx5 did not start …) | command | unverifiable | Harness labels exist: crates/fcitx5/tests/dbus_harness.py:143,320,574-588,1025; devShell sets FLUENTIM_TEST_DBUS_CONFIG (flake.nix:104). Harness not run (excluded by brief) |
| per-route manual checks (text-input-v3/v1, IM module, XIM, candidate window, English, input log) | integration | unverifiable | Manual-only by the doc's own rule; record sections (walkthrough.md:678-816) contain only YYYY-MM-DD templates, no dated records |

## Descriptive docs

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

Scope: AGENTS.md, WORKFLOW.md and the .claude/ tree (agents, commands, gsd-core references/templates/workflows, CLAUDE.md) describe installed pipeline tooling (GSD Path and GSD), not the fluentim product; per the brief's exclusion rule their pipeline-internal claims are dependency scope, so they are listed here without findings.

## Alignment (alignment mode only)

- **INTENT success criteria**: n/a (alignment mode: no)
- **Done tasks**: n/a
- **SYNTHESIS decisions**: n/a
- **STATE vs frontmatter**: n/a

## User rulings

| Queue # | Ruling | User's words | Planned |
|---------|--------|--------------|---------|
| 1 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 2 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 3 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 4 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 5 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 6 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 7 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 8 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 9 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 10 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 11 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 12 | fix-doc | 全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。 | T005 |
| 13 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |
| 14 | accept-drift | 未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。 | n/a (accept-drift) |

## Remediation queue

| # | Doc | Claim | Verdict | Class | Suggested action |
|---|-----|-------|---------|-------|------------------|
| 1 | README.md | "Linux の fcitx5（Wayland の text-input-v3・text-input-v1、X11 の IM モジュール・XIM）" | unverifiable | NEEDS-USER | Owner records a dated walkthrough per frontend in docs/walkthrough.md, or accepts the claim as untested |
| 2 | README.md | "nix build .#mitsume-english-dat --rebuild で作り直し、前の出力とバイト単位で同じことを Nix が確かめます" | unverifiable | NEEDS-USER | Run the rebuild check once and record the result, or accept as untested |
| 3 | docs/evaluation.md | "nix run .#eval -- --subset reduced" and the reproduce/--compare commands | unverifiable | NEEDS-USER | Run nix run .#eval -- --compare eval/baseline/m008-mitsume-reduced.txt in a sidecar and record the result |
| 4 | docs/input-log.md | "fluentim 自身はログを読み戻さず、変換や判定に使いません（履歴の学習をしません）" | stale | fix-doc | Drop the parenthetical or say the log is separate from the learning store (docs/learning.md) |
| 5 | docs/install.md | nix profile needs FCITX_ADDON_DIRS/XDG_DATA_DIRS, else fcitx5 logs "Could not locate library fluentim.so" | unverifiable | NEEDS-USER | Owner confirms on a nix profile install, or accepts as untested |
| 6 | docs/install.md | File locations table lists 設定・データ・入力ログ as fluentim's files | stale | fix-doc | Add the learning store row ($XDG_STATE_HOME/fluentim/learn) and link docs/learning.md |
| 7 | docs/install.md | "bash scripts/check-inference-libs.sh …" (inside devShell) proves no other inference libs | unverifiable | NEEDS-USER | Run inside nix develop once and record the result |
| 8 | docs/m008-mitsume.md | "このクレートが呼ぶのは GgmlRuntime::open と … convert だけです。open_keys・convert_live・record_input・set_history_items・…・commit は呼びません" | stale | NEEDS-USER | Owner decides: annotate this milestone record as superseded by local learning, or leave the M008 record frozen |
| 9 | docs/manual.md | troubleshooting: Chromium flags, XMODIFIERS, Hyprland input-method-v2 underline | unverifiable | NEEDS-USER | Owner confirms on the desktop or accepts as untested |
| 10 | docs/walkthrough.md | config.txt key table (judgment … stable_k) as the full key list | stale | fix-doc | Add the learn key row (and point to the log keys) to the walkthrough config table |
| 11 | docs/walkthrough.md | summary line example "… stable_k = 1, log = off, log_xim = off, …" | stale | fix-doc | Insert `learn = on, ` into the example line as in docs/configuration.md:70 |
| 12 | docs/walkthrough.md | walkthrough covers install, routes, config.txt, candidates, English, input log (no learning procedure) | stale | NEEDS-USER | Owner decides whether learning needs a manual walkthrough section and record fields |
| 13 | docs/walkthrough.md | D-Bus harness checks (loaded line, candidate range Left/Right, removed keys, fcitx5 did not start …) | unverifiable | NEEDS-USER | Run nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh <out> in a sidecar and record the result |
| 14 | docs/walkthrough.md | per-route manual checks (text-input-v3/v1, IM module, XIM, candidate window, English, input log) | unverifiable | NEEDS-USER | Owner performs and records the walkthrough, or accepts the routes as unrecorded |
