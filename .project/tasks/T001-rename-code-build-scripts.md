---
id: T001
title: sekkai を fluentim に改名する（コード・ビルド・スクリプト）
wave: 1
deps: []
status: done
agent: build_T001
base: 4534f72fdc69f28dc2cb275437ee5f6b90bd4778
worktree: null
task_branch: null
files:
  - Cargo.lock
  - Cargo.toml
  - crates/engine/src/paths.rs
  - crates/engine/tests/paths_fluentim.rs
  - crates/engine/tests/paths_sekkai.rs
  - crates/fcitx5/CMakeLists.txt
  - crates/fcitx5/Cargo.toml
  - crates/fcitx5/cpp/engine.cpp
  - crates/fcitx5/cpp/sweet_ime.h
  - crates/fcitx5/data/fluentim-addon.conf.in
  - crates/fcitx5/data/fluentim.conf
  - crates/fcitx5/data/sekkai-addon.conf.in
  - crates/fcitx5/data/sekkai.conf
  - crates/fcitx5/src/config.rs
  - crates/fcitx5/src/ffi.rs
  - crates/fcitx5/src/keysym.rs
  - crates/fcitx5/src/lib.rs
  - crates/fcitx5/src/logging.rs
  - crates/fcitx5/src/worker.rs
  - crates/fcitx5/tests/config_txt.rs
  - crates/fcitx5/tests/dbus_harness.py
  - crates/fcitx5/tests/keysym.rs
  - crates/fcitx5/tests/log_gate.rs
  - crates/fcitx5/tests/log_recorder.rs
  - crates/fcitx5/tests/run-dbus-harness.sh
  - crates/fcitx5/tests/worker.rs
  - crates/input/Cargo.toml
  - crates/input/src/english.rs
  - crates/input/src/lib.rs
  - crates/input/src/log.rs
  - crates/input/tests/candidate.rs
  - crates/input/tests/comma.rs
  - crates/input/tests/counting.rs
  - crates/input/tests/edit_mode.rs
  - crates/input/tests/english_candidates.rs
  - crates/input/tests/english_classify.rs
  - crates/input/tests/english_edit.rs
  - crates/input/tests/english_hold.rs
  - crates/input/tests/english_space.rs
  - crates/input/tests/escape.rs
  - crates/input/tests/flush_rule.rs
  - crates/input/tests/forced.rs
  - crates/input/tests/keys.rs
  - crates/input/tests/log_events.rs
  - crates/input/tests/pending_romaji.rs
  - crates/input/tests/period.rs
  - crates/input/tests/preedit_limit.rs
  - crates/input/tests/punct.rs
  - crates/input/tests/reload.rs
  - crates/input/tests/reselected.rs
  - crates/input/tests/short_sentence.rs
  - crates/input/tests/stable_k.rs
  - crates/input/tests/stale.rs
  - crates/input/tests/support/mod.rs
  - crates/log/Cargo.toml
  - crates/log/src/lib.rs
  - crates/log/src/paths.rs
  - crates/log/src/writer.rs
  - crates/log/tests/paths.rs
  - crates/log/tests/record.rs
  - crates/log/tests/writer.rs
  - crates/rule/Cargo.toml
  - crates/rule/src/engine.rs
  - crates/rule/src/lib.rs
  - crates/rule/src/punct.rs
  - crates/rule/src/rule.rs
  - crates/rule/src/stable.rs
  - crates/rule/src/values.rs
  - crates/rule/tests/engine_model.rs
  - crates/rule/tests/english_model.rs
  - crates/rule/tests/logic.rs
  - crates/rule/tests/punct.rs
  - crates/rule/tests/rule_core.rs
  - crates/rule/tests/stable.rs
  - crates/rule/tests/values.rs
  - flake.nix
  - nix/package.nix
  - scripts/check-nix-output.sh
  - scripts/check-privacy.sh
  - scripts/check-provenance.sh
  - scripts/tests/check-privacy-test.sh
---

# T001 — sekkai を fluentim に改名する（コード・ビルド・スクリプト）

## Context

The repository is sekkai, an implicit-commit Japanese input method for fcitx5 (Rust workspace with upstream `sweet-*` crates and own `sekkai-rule`, `sekkai-input`, `sekkai-log` crates, plus a C++20 addon in `crates/fcitx5/`), built only through the Nix flake (`flake.nix`, `nix/package.nix`). It now lives at github.com/YuSabo90002/fluentim and must call itself fluentim everywhere a user or packager meets it, carry version 0.1.0, and stand alone from the external "tacitype" project. Inspection evidence: evidence-codebase.md in the project's research folder (Map: stack, entry points, conventions). Baseline at 8ba564e: `cargo test --workspace` = 313 passed, 0 failed, 4 ignored ("needs assets"); `nix build .#default`, `check-nix-output.sh`, `check-provenance.sh`, `check-privacy.sh` (in devShell) and `run-dbus-harness.sh` (204 ok, ALL PASSED) all pass. Read `.project/intent/INTENT.md` fully: SC1–SC7, E3, E4, N1–N3 and Scope: out are binding.

## Approach

- Rename every user/packager-facing name: addon/IM conf (`Name=`, `Name[ja]=`, `Library=`, `Addon=`) and the conf files themselves (`git mv crates/fcitx5/data/sekkai-addon.conf.in crates/fcitx5/data/fluentim-addon.conf.in`, `sekkai.conf` → `fluentim.conf`), the addon shared-object name (fluentim.so), CMake project (`fluentim-fcitx5`, VERSION 0.1.0) and its `*_DATADIR` define (rename `SEKKAI_DATADIR` → `FLUENTIM_DATADIR` in CMake, `option_env!` in `crates/fcitx5/src/lib.rs`, and `nix/package.nix`), flake package/overlay attribute `fluentim` (`default = fluentim`), devShell `inputsFrom`, flake and meta descriptions, `pname = "fluentim"`, `share/fluentim/`, the XDG folder constant in `crates/engine/src/paths.rs` and `crates/log/src/paths.rs`, and the stderr prefix `fluentim:` (fcitx5 crate and C++).
- Rename crates `sekkai-rule`/`sekkai-input`/`sekkai-log` → `fluentim-rule`/`fluentim-input`/`fluentim-log` (package names and every `use sekkai_*`/dependency entry); keep directory names `crates/rule`, `crates/input`, `crates/log`. Regenerate `Cargo.lock` offline (`nix develop -c cargo metadata --offline` or `cargo update -w --offline`); no dependency version may change. Set workspace `version = "0.1.0"`.
- Do NOT rename `sweet-*` crates, `sweet_ime.h`, `sweet_*` C symbols, or `SWEET_*` env vars (INTENT Scope: out). `crates/fcitx5/cpp/sweet_ime.h` is in files only for comment text.
- Reword or drop every comment citing "sekkai M00N …" or tacitype records (≈312 sites) so they cite nothing outside this repository, e.g. drop the citation or describe the behaviour. Rename `crates/engine/tests/paths_sekkai.rs` → `paths_fluentim.rs`. Update scripts' messages and their own former-name rules (`check-privacy.sh`, its test `scripts/tests/check-privacy-test.sh`, `check-provenance.sh`, `check-nix-output.sh` — which must now require the fluentim.so addon library, the fluentim conf files and the licenses under the fluentim data folder). Rename/rewrite, never weaken a check (N2).
- After this task, `git grep -i -e sekkai -e tacitype` over every file in `files` must print nothing. Where a test or check must name the former folder (N1 test, harness IM-list check), build the string without the literal, e.g. `concat!("sek", "kai")` in Rust or `"sek" + "kai"` in Python, with a comment "former product name".
- N1 / E3, keeping SC6's count (no new `#[test]` functions): (a) extend the single existing test in `crates/engine/tests/paths_fluentim.rs` to assert `config_dir`, `data_dir` and `config_file` are under `fluentim` and never under the former-name folder; (b) add a scene to `crates/fcitx5/tests/dbus_harness.py` (with `run-dbus-harness.sh` setup) that, before any fluentim config exists, places `<tmp XDG_CONFIG_HOME>/<former name>/config.txt` with non-default values and checks that the addon logs the default config summary and behaves with defaults, and that the former-name file is unchanged afterwards. No code path may construct a path under a former-name folder.
- SC1: in `crates/fcitx5/tests/dbus_harness.py` switch `SetCurrentIM`/current-IM checks to `fluentim` and add one check that the controller's available input method list contains `fluentim` and not the former name; update `run-dbus-harness.sh` (`.so` path, `DefaultIM`, temp config/state folder names).
- N3 / SC6: no change to thresholds, defaults, config keys, or any test's expected values; the test count stays 313 passed / 4 ignored.
- Do not touch README.md, docs/, .github/ (T002), `.claude/`, `.gsd-path/`, AGENTS.md, WORKFLOW.md, or `.project/`.

## Interface contract

- None

## Intent coverage

- SC1
- SC2
- SC3
- SC4
- SC5
- SC6
- SC7

## Acceptance criteria

1. (SC1) `run-dbus-harness.sh` against the built package ends with `ALL PASSED` and no `FAIL` line; it includes a check that the fcitx5 IM list contains `fluentim` and not the former name, and the current-IM check reads `fluentim`.
2. (SC2) `nix eval --raw .#default.name` and `nix eval --raw .#fluentim.name` print `fluentim-0.1.0`; the flake exposes no former-name package or overlay attribute; the output contains `lib/fcitx5/fluentim.so`, fluentim addon and IM conf files and `share/fluentim/`; `check-nix-output.sh` passes.
3. (SC3, E3, N1) Settings come only from `$XDG_CONFIG_HOME/fluentim/config.txt`; with only a former-name config present, defaults apply and the former-name file is untouched (harness former-name scene and the extended `paths_fluentim.rs` test pass); no code builds a former-name path.
4. (SC4, E4) Log path is `$XDG_STATE_HOME/fluentim/log` when `XDG_STATE_HOME` is absolute, else `$HOME/.local/state/fluentim/log`, else no path — E4 ruling: "`XDG_STATE_HOME` unset or relative → `$HOME/.local/state/fluentim/log`; `XDG_STATE_HOME` absolute → `$XDG_STATE_HOME/fluentim/log`; neither `HOME` nor an absolute `XDG_STATE_HOME` → no log path", pinned by `crates/log/tests/paths.rs`; every addon stderr line starts with `fluentim:`.
5. (SC5) Crates are `fluentim-rule`, `fluentim-input`, `fluentim-log`; `sweet-*` crates, C ABI and `SWEET_*` unchanged; Cargo workspace, Nix and CMake versions are `0.1.0`.
6. (SC6, N3) `cargo test --workspace --locked` reports 313 passed, 0 failed, 4 ignored; no test expected value for thresholds, defaults or commit behaviour changed.
7. (SC7, N2) `check-privacy.sh` (devShell) and `check-provenance.sh` pass; provenance still records sweet-ime v0.8.6 and every license file is still installed.
8. `git grep -i -n -e sekkai -e tacitype -- <this task's files>` prints nothing.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && test "$(nix eval --raw .#default.name)" = fluentim-0.1.0 && test "$(nix eval --raw .#fluentim.name)" = fluentim-0.1.0 && ! nix eval --json .#packages.x86_64-linux --apply builtins.attrNames | grep -qi sekkai && test -f "$out/lib/fcitx5/fluentim.so" && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked 2>&1 | tee /dev/stderr | awk '/^test result:/{p+=$4;f+=$6;i+=$8} END{print "passed",p,"failed",f,"ignored",i; exit !(p==313 && f==0 && i==4)}' && test -f crates/log/tests/paths.rs && CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-log --test paths && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" 2>&1 | tee /dev/stderr | grep -q 'ALL PASSED' && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! git grep -i -n -e sekkai -e tacitype -- crates scripts flake.nix nix Cargo.toml
```

Heavy: yes

## Log

- 2026-12-04 — created by orchestrator (quick lane)
- 2026-12-04 — build_T001 (coder): renamed sekkai → fluentim across the declared files: addon/IM conf files (renamed to fluentim-addon.conf.in / fluentim.conf; Name/Library/Addon), fluentim.so, CMake project fluentim-fcitx5 0.1.0 and FLUENTIM_DATADIR (CMake, option_env!, package.nix), flake package/overlay `fluentim` (default = fluentim), devShell inputsFrom, descriptions, pname, share/fluentim, XDG folder constants, stderr prefix `fluentim:`, env vars SEKKAI_* → FLUENTIM_* (DICT, ZENZ, TEST_PKG, HARNESS_TMP; SWEET_* unchanged), crates fluentim-rule/-input/-log and every use; workspace version 0.1.0; Cargo.lock regenerated offline (only workspace names/versions changed). Dropped or reworded every sekkai M00N / bare M00N / tacitype citation (rule crate provenance header, check-privacy.sh header, asset-hash comments, RECORDED_DEFAULT text without changing its values, test fn defaults_match_tacitype → defaults_match_measured_values; test count unchanged). paths_sekkai.rs → paths_fluentim.rs, its single test extended (config_dir/data_dir/config_file under fluentim, never under the former-name folder; former name built with concat!). Harness: SetCurrentIM/current-IM `fluentim`; new checks that AvailableInputMethods contains fluentim and not the former name, and that a non-default former-name config.txt placed by run-dbus-harness.sh (fixed content, mtime 1000000000) is ignored (default config line check) and unchanged, its folder holds only config.txt, and no former-name state folder exists. run-dbus-harness.sh leaves out inherited XDG_DATA_DIRS / FCITX_ADDON_DIRS entries that hold the former product's conf/.so (the host ~/.nix-profile has sekkai installed and leaked into the IM list on the first run). check-nix-output.sh also fails on any installed path containing the former name.
- 2026-12-04 — build_T001 Verify (dispatch_driver verify, not evidence): first run fail (IM list contained the former name from ~/.nix-profile/share); after the harness fix: pass — check-nix-output ok, cargo test 313 passed / 0 failed / 4 ignored, fluentim-log paths ok, harness ALL PASSED, check-privacy すべて ok, check-provenance ok, git grep empty.
- 2026-12-04 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
  ok   no former-name state folder: False
  ok   every preedit update: only underline and the leading highlight, no marks: []
  ALL PASSED
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない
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
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
