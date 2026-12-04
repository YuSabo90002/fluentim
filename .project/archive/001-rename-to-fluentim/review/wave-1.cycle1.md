# Review — wave 1, cycle 1

Reviewed HEAD: 1b7d446fd43a1f6d85a93163a3c2c52129d66f66
Review scope: final

Wave verdict: pass
Cycle: 1
Depth: full
Tasks reviewed: 2

Repo: /home/yuta/Documents/fluentim
Inspection mode: immutable patch — the supplied sidecar is the combined checkout at 1b7d446 (report-write only). Identity: `553c707^` = 4534f72 = T001 `base`; `ae7d73b^` = 1b6a5dc = T002 `base`; the only commits after each landing (`1b6a5dc`, `1b7d446`) touch `.project/` only, so every product blob judged in the sidecar equals its landing-commit blob. `nix eval --raw .#fluentim.outPath` and `.#default.outPath` at 1b7d446 both give `/nix/store/75zgwnpd98fwcswsgm48qi3v6r4gynyb-fluentim-0.1.0`, the exact output T001's recorded Verify built and checked.
Evidence: recorded orchestrator Verify in each task Log plus `.project/build/verify-ledger.jsonl` (T001 exit 0, evidence `.git/gsd-path/dispatch/gsd-path-M001/T001/manual-2026-12-04T110047+0000/verify.json`; T002 exit 0, evidence `.git/gsd-path/dispatch/gsd-path-M001/T002/manual-2026-12-04T110358+0000/verify.json`). No task Verify or project Verify was re-run. Cheap checks run here: SC8/SC10 `git grep`, `nix eval` names/attrs/outPath, file reads.

## T001 — sekkai を fluentim に改名する（コード・ビルド・スクリプト）: pass

- ✅ T001/AC1 — ledger harness output: `ok   current input method: 'fluentim'`, `ok   input method list: fluentim, not the former name: (True, False)`, 209 `ok` lines, no `FAIL` line, final `ALL PASSED`; check at `crates/fcitx5/tests/dbus_harness.py:255-258` (AvailableInputMethods).
- ✅ T001/AC2 — `nix eval --raw .#default.name` and `.#fluentim.name` both print `fluentim-0.1.0` (re-run here and in recorded Verify); `packages.x86_64-linux` attrs `["default","fluentim"]`, `overlays` attrs `["default"]` (overlay defines `fluentim`, `flake.nix:22`); output lists `lib/fcitx5/fluentim.so`, `share/fcitx5/addon/fluentim.conf`, `share/fcitx5/inputmethod/fluentim.conf`, `share/fluentim/{system.dict,licenses,zenz-v3.1-xsmall,zenz-v3.1-small}`; ledger `check-nix-output: ok (/nix/store/75zg…-fluentim-0.1.0)`.
- ✅ T001/AC3 — `crates/engine/src/paths.rs:9` `APP_DIR = "fluentim"`; `crates/engine/tests/paths_fluentim.rs:12` single test (count unchanged) asserts config_dir/data_dir/config_file never contain the former name and passed in the recorded cargo run; harness former-name scene: `ok   former-name config.txt in place before typing`, `ok   no config.txt: one line of the defaults: True` (default line `hold = 3, … stable_k = 1`, not the planted `hold = 1 / stable_k = 5 / log = off`), `ok   former-name config.txt unchanged` (same text and mtime 1000000000), `ok   former-name config folder holds only config.txt`, `ok   no former-name state folder: False`; `git grep -i sekkai` over code is empty (former name only built via `concat!`/string concat in tests and scripts).
- ✅ T001/AC4 — `crates/log/src/paths.rs:10-14` (`XDG_STATE_HOME` absolute → `…/fluentim/log`, else `$HOME/.local/state` + `fluentim/log`, else `None`); held-out E4 test `crates/log/tests/paths.rs:57` `log_dir_follows_xdg_state_home_then_home` pins absolute / relative / empty / unset / no-HOME / neither cases and the recorded `cargo test -p fluentim-log --test paths` printed `test log_dir_follows_xdg_state_home_then_home ... ok` (4 passed); every `eprintln!` in `crates/fcitx5/src/lib.rs:157-394` starts `fluentim:`, C++ log category `"fluentim"` (`crates/fcitx5/cpp/engine.cpp:42`); harness stderr lines all `log: fluentim: …`.
- ✅ T001/AC5 — `crates/{rule,input,log}/Cargo.toml` names `fluentim-rule`/`fluentim-input`/`fluentim-log`; `sweet-cli/dictc/engine/fcitx5/zenz` unchanged; `sweet_ime.h` and `ffi.rs` diffs change only comments and one `use fluentim_log::Cause`; `Cargo.toml:6` `version = "0.1.0"`, `nix/package.nix:83` `version = "0.1.0"`, `crates/fcitx5/CMakeLists.txt:4` `project(fluentim-fcitx5 VERSION 0.1.0 …)`.
- ✅ T001/AC6 — recorded Verify awk sum `passed 313 failed 0 ignored 4`; diff `4534f72..553c707` over `crates/` excluding comments and name tokens shows no changed assertion value; `RECORDED_DEFAULT` in `crates/fcitx5/tests/config_txt.rs:25` rewords text but keeps `stable_k = 1`・`hold = 3`.
- ✅ T001/AC7 — ledger `check-provenance: ok` and `check-privacy: すべて ok`; `scripts/check-provenance.sh:26-28` still requires sweet-ime source and `Version: v0.8.6`; `nix/package.nix:134-139` installs sweet-ime, english-words, sudachidict, dictionary-oss, zenz, zenz-small licenses and the verified output contains all six; script diffs are renames only, no check removed.
- ✅ T001/AC8 — recorded Verify ends `! git grep -i -n -e sekkai -e tacitype -- crates scripts flake.nix nix Cargo.toml` (exit 0); `git grep -i sekkai -- Cargo.lock` empty here.

Warnings (non-blocking):
- The recorded `check-privacy.sh` run used `CHECK_PRIVACY_SCOPE=generated` (tree check scoped to generated paths because the verify sidecar is dirty); the unscoped run belongs to the project Verify at ship.
- `run-dbus-harness.sh` now drops inherited `XDG_DATA_DIRS`/`FCITX_ADDON_DIRS` entries that contain the former product's conf/.so (host `~/.nix-profile` has it installed); this isolates the harness from the host and does not weaken the IM-list check.

Contract violations (blocking):
- none — changed paths are exactly T001 `files` plus its task file; task-file diff touches only `status`, `agent`, `base` and appended Log entries.

## T002 — README・手順書・GitHub のテンプレートを fluentim 用に書き直し、sekkai と tacitype の名を消す: pass

- ✅ T002/AC1 — SC8 `git grep` at 1b7d446 printed exactly `README.md:5:fluentim は以前 sekkai という名前でした。` (re-run here; same as recorded Verify stderr).
- ✅ T002/AC2 — README/walkthrough name fluentim throughout; DOCS-AUDIT rows 1–9 resolved (see SC9); README input-log section keeps folder (`README.md:65-71`), fields with corrected `forced` (`README.md:87`), stop keys (`README.md:129-143`) and delete steps (`README.md:145-154`); PR templates list only fluentim crates/Nix/docs; `grep -i -E 'windows|macos|android|設定画面|sweet ime' .github -r` is empty.
- ✅ T002/AC3 — SC10 `git grep -i -n tacitype …` at 1b7d446 printed nothing (exit 1); recorded Verify also passed.

Warnings (non-blocking):
- none

Contract violations (blocking):
- none — changed paths are T002 `files` plus its task file (`config.yml` unchanged); task-file diff touches only `status`, `agent`, `base` and appended Log entries.

## Intent coverage

### SC1 — After the renamed package is built, the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh`) runs against the addon named `fluentim` and reports ALL PASSED with no FAIL lines, and the fcitx5 input method list it queries contains an entry named `fluentim` and none named `sekkai`.: pass
- ✅ Recorded T001 Verify harness run against `/nix/store/75zg…-fluentim-0.1.0`: `ok   current input method: 'fluentim'`, `ok   input method list: fluentim, not the former name: (True, False)`, no `FAIL` line, `ALL PASSED`. E1 dismissed (harness is sufficient per user ruling); N5 dismissed.
- **Surface**: fcitx5 input method list and typing
- **Check**: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` — reused from T001's recorded isolated Verify (ledger entry for 553c707), walkthrough steps 1–3.
- **Observed**: error state not reached (no `FAIL`, no `fluentim.so not found`); success state: every scene `ok` (209 lines), IM-list check `(True, False)`, current IM `'fluentim'`, run ends `ALL PASSED`.

### SC2 — `nix build .#fluentim` and `nix build .#default` both succeed and produce a package whose name is `fluentim-0.1.0`, containing `lib/fcitx5/fluentim.so`, the addon and input-method `.conf` files named for fluentim, and `share/fluentim/` (system.dict and `licenses/`); `scripts/check-nix-output.sh` passes against it; the flake has no `sekkai` package or overlay attribute.: pass
- ✅ `nix eval --raw .#fluentim.name` / `.#default.name` → `fluentim-0.1.0`; both outPaths identical (`/nix/store/75zg…-fluentim-0.1.0`), so both attributes build the same verified output; recorded `check-nix-output: ok`; attrs `packages` = `["default","fluentim"]`, `overlays` = `["default"]` (no former-name attribute). E2 dismissed; N6 dismissed.
- **Surface**: Nix package (`nix build`)
- **Check**: `nix eval --raw .#default.name`, `nix eval --raw .#fluentim.name`, `nix eval --json .#packages.x86_64-linux --apply builtins.attrNames` run here; `nix build` + `bash scripts/check-nix-output.sh "$out"` reused from T001 recorded Verify; `ls` of the output.
- **Observed**: both names `fluentim-0.1.0`; attrs `["default","fluentim"]`; output has `lib/fcitx5/fluentim.so`, `share/fcitx5/addon/fluentim.conf`, `share/fcitx5/inputmethod/fluentim.conf`, `share/fluentim/system.dict`, `share/fluentim/licenses/` (6 files); `check-nix-output: ok`.

### SC3 — fluentim reads its settings only from `$XDG_CONFIG_HOME/fluentim/config.txt` (default `~/.config/fluentim/config.txt`). When that file is absent it uses built-in defaults, also when `~/.config/sekkai/config.txt` exists; it never opens, writes, moves or deletes anything under a `sekkai` config or state folder.: pass
- ✅ `crates/engine/src/paths.rs:9` uses only `fluentim`; `paths_fluentim.rs` passed in recorded cargo run; E3 (criterion SC3) and N1 (criterion SC3): harness planted a non-default former-name config before any fluentim config, addon logged the default line (`ok   no config.txt: one line of the defaults: True`), file unchanged in text and mtime, folder holds only `config.txt`, no former-name state folder; no code path names the former folder (SC8 grep).
- **Surface**: config file `$XDG_CONFIG_HOME/fluentim/config.txt`
- **Check**: `CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` (includes `paths_fluentim`) and the harness config scenes — reused from T001 recorded Verify.
- **Observed**: empty state: defaults apply with the former-name file present and untouched; error state: `fluentim: config.txt:2: 知らない key "foo" を無視しました` and `fluentim: config.txt:3: key "hold" の値が不正なので既定値 3 にしました…` then a summary with `hold = 3`; success state: values from the fluentim file take effect (`stable_k = 2`, `zenz_model = small` summary lines, `zenz model small loaded`).

### SC4 — The input log is written only under `$XDG_STATE_HOME/fluentim/log` (or `$HOME/.local/state/fluentim/log` when `XDG_STATE_HOME` is not absolute), and every stderr line the addon prints starts with `fluentim:`.: pass
- ✅ E4 (held-out, `crates/log/tests/paths.rs`): recorded `cargo test -p fluentim-log --test paths` → `test log_dir_follows_xdg_state_home_then_home ... ok`, 4 passed; the test pins absolute `XDG_STATE_HOME` → `…/fluentim/log`, relative/empty/unset → `$HOME/.local/state/fluentim/log`, neither → `None` (`crates/log/tests/paths.rs:57-89`). Every addon `eprintln!` begins `fluentim:` (`crates/fcitx5/src/lib.rs:157-394`). N7 dismissed.
- **Surface**: input log folder `$XDG_STATE_HOME/fluentim/log`
- **Check**: `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-log --test paths` and the harness log scenes — reused from T001 recorded Verify.
- **Observed**: empty state: `log_dir()` is `None` and `append` returns `NoDir` with neither variable; success state: `ok   log: the log directory is under the temporary XDG_STATE_HOME: True`, `ok   log: the directory is 0700: 448`, `ok   log: every daily file is 0600: [384]`; all addon stderr lines in the run start `fluentim:`.

### SC5 — The crates `sekkai-rule`, `sekkai-input` and `sekkai-log` are renamed `fluentim-rule`, `fluentim-input` and `fluentim-log`; the upstream `sweet-*` crates, the C ABI (`sweet_ime.h`, `sweet_*` symbols) and `SWEET_*` env vars keep their names. The Cargo workspace, Nix package and CMake project all carry version `0.1.0`.: pass
- ✅ Crate names in `crates/{rule,input,log}/Cargo.toml`; `sweet-*` crate names, `sweet_ime.h` symbols and `SWEET_*` unchanged (only comment edits in `sweet_ime.h`); versions `Cargo.toml:6`, `nix/package.nix:83`, `crates/fcitx5/CMakeLists.txt:4` all `0.1.0`. E5, N8 dismissed.

### SC6 — `cargo test --workspace` (in the devShell) passes with no failures and the same counts as before the rename (313 passed, 4 ignored for needing assets), with no test's expected values for thresholds, defaults or commit behaviour changed.: pass
- ✅ Recorded `passed 313 failed 0 ignored 4`; N3 (criterion SC6): no assertion/expected-value change in the 4534f72..553c707 test diff (only names, comments, the extended `paths_fluentim` body, and `RECORDED_DEFAULT` text with the same `stable_k = 1`・`hold = 3`). E6 dismissed.

### SC7 — `scripts/check-privacy.sh` (inside `nix develop`) and `scripts/check-provenance.sh` pass; provenance still records the derivation from sweet-ime v0.8.6, and the sweet-ime LICENSE plus the bundled dictionary, word-list and model licenses are still installed.: pass
- ✅ Recorded `check-privacy: すべて ok` (devShell) and `check-provenance: ok`; provenance script still checks sweet-ime v0.8.6 (`scripts/check-provenance.sh:26-28,53`); N2 (criterion SC7): the verified output installs `sweet-ime.txt`, `english-words.txt`, `sudachidict.txt`, `dictionary-oss.txt`, `zenz.txt`, `zenz-small.txt` and `check-nix-output: ok`. E7 dismissed. The recorded privacy run was `CHECK_PRIVACY_SCOPE=generated`; the unscoped run is the ship-time project Verify.

### SC8 — Absence of the old name: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` at the reviewed HEAD prints exactly one line, a README.md line stating that fluentim was formerly named sekkai.: pass
- ✅ E8 (criterion SC8, case-insensitive, listed exclusions): run here at 1b7d446 → exactly one line `README.md:5:fluentim は以前 sekkai という名前でした。`; matches recorded T002 Verify. N9 dismissed.
- **Surface**: README and docs/walkthrough.md
- **Check**: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` (walkthrough step 3).
- **Observed**: one line, README.md:5, stating fluentim was formerly named sekkai; README.md:51 refers to the old folders without the name.

### SC9 — README.md and docs/walkthrough.md describe the product as fluentim and resolve all nine DOCS-AUDIT remediation rows: the `forced` field description matches `Trigger::forced`, the English word-list license is listed, the walkthrough scope sentence and the example config log line match the code, references to tacitype (including `import-log` and its measurement records) are removed with the log format documented as fluentim's own interface, both PR templates list only fluentim areas, and the in-app conversion report issue template is rewritten for fluentim (no Sweet IME settings screen, no Windows/macOS/Android).: pass
- ✅ Rows: (4) `README.md:87` `forced` false for `judgment`・`period`・`punct`・`english_space`, true otherwise = `Trigger::forced` (`crates/log/src/lib.rs:103-115`); (5) tacitype `import-log` claim gone, `README.md:63` states the format is fluentim's own interface; (6) `README.md:169-173` lists the SCOWL English word list (Kevin Atkinson) → `share/fluentim/licenses/english-words.txt`; (7) `docs/walkthrough.md:3` scope sentence lists features (install, implicit commit, routes, config.txt, English/Japanese, input log) with no milestone ids; (8) `docs/walkthrough.md:373` example line is byte-identical to the harness's recorded default `fluentim: config: …` line incl. `log`, `log_xim`, `log_unknown_apps`, `log_english`, `log_exclude`; (9) `docs/walkthrough.md:363` says the defaults are measured values, no tacitype citation; (2)(3) PR templates list only fcitx5 addon / engine / rule / input / log / Nix / docs; (1) `.github/ISSUE_TEMPLATE/in_app_conversion_report.md` rewritten as a hand-written fluentim report ("fluentim には報告を送る画面はありません"), no Windows/macOS/Android. N4 (judgment): README still documents the log folder (`README.md:65-71`), JSONL fields (`README.md:73-104`), keys that stop it (`log = off` etc., `README.md:129-143`) and how to delete it (`README.md:145-154`). E9 dismissed.
- **Surface**: README and docs/walkthrough.md
- **Check**: read `README.md` and `docs/walkthrough.md` at 1b7d446 (walkthrough steps 1–2); compared walkthrough line 373 with the recorded harness default config line.
- **Observed**: fluentim named throughout; install `nix build .#default  # = .#fluentim`, IM `fluentim`, config `$XDG_CONFIG_HOME/fluentim/config.txt`, log `$XDG_STATE_HOME/fluentim/log`; all nine rows resolved; N4 content present; example line identical to code output.

### SC10 — Absence of tacitype: `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` at the reviewed HEAD prints nothing.: pass
- ✅ E10 (criterion SC10): run here at 1b7d446 → no output (exit 1); matches recorded T002 Verify. N10 dismissed.
- **Surface**: GitHub issue and PR templates
- **Check**: read `.github/PULL_REQUEST_TEMPLATE/japanese.md`, `.github/pull_request_template.md`, every `.github/ISSUE_TEMPLATE/*`; `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` (walkthrough steps 1–2).
- **Observed**: templates describe fluentim on Linux fcitx5 only (route dropdown v3/v1/IM module/XIM, fluentim version `0.1.0`, `fluentim:` log lines); no Sweet IME settings screen, no Windows/macOS/Android, no tacitype; grep empty.

## Summary for orchestrator

- blocked findings: none
- repeat offenders: none
- warnings worth a human eye: recorded `check-privacy.sh` ran with `CHECK_PRIVACY_SCOPE=generated`; the unscoped run is left to the ship-time project Verify. The harness now filters host profile entries that carry the former product's addon.
