# Final Review — fluentim

Repo root: /home/yuta/Documents/fluentim
Reviewed HEAD: b99e5458dd2a8eeed61823cb51dadc12e190b48c
Overall verdict: pass

<!-- Project Verify evidence: orchestrator's single run of PLAN.md project Verify at
     b99e5458dd2a8eeed61823cb51dadc12e190b48c in a clean sidecar, exit 0, result pass —
     ledger entry for that commit in .project/build/verify-ledger.jsonl and generated
     gap view .project/review/final-gap-1.md (Gap verdict: pass). Not re-run here.
     Cheap checks (nix eval, git grep, file reads) ran in the review sidecar at the
     reviewed HEAD. -->

## Success criteria

### SC1 — After the renamed package is built, the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh`) runs against the addon named `fluentim` and reports ALL PASSED with no FAIL lines, and the fcitx5 input method list it queries contains an entry named `fluentim` and none named `sekkai`.

- **Verdict**: met
- **Surface**: fcitx5 input method list and typing
- **Check**: Walkthrough steps 1–3 via the recorded project Verify: `nix build .#fluentim --no-link --print-out-paths` then `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`; read the IM-list and current-IM checks and the final line (recorded output, not re-run)
- **Observed**: Build output `/nix/store/75zgwnpd98fwcswsgm48qi3v6r4gynyb-fluentim-0.1.0`; harness printed `ok   current input method: 'fluentim'`, `ok   input method list: fluentim, not the former name: (True, False)`, 209 `ok` lines, 0 `FAIL` lines in stdout+stderr, final line `ALL PASSED`; overall command exit 0.
- **Reference**: /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (entry for b99e5458…, result pass); .project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC2 — `nix build .#fluentim` and `nix build .#default` both succeed and produce a package whose name is `fluentim-0.1.0`, containing `lib/fcitx5/fluentim.so`, the addon and input-method `.conf` files named for fluentim, and `share/fluentim/` (system.dict and `licenses/`); `scripts/check-nix-output.sh` passes against it; the flake has no `sekkai` package or overlay attribute.

- **Verdict**: met
- **Surface**: Nix package (`nix build`)
- **Check**: Walkthrough: `nix eval --raw .#default.name`, `nix eval --raw .#fluentim.name`, `nix eval --json .#packages.x86_64-linux --apply builtins.attrNames`, `nix eval --json .#overlays --apply builtins.attrNames`, `nix eval --raw .#{default,fluentim}.outPath`, `ls` of the built output; `check-nix-output.sh` from the recorded project Verify
- **Observed**: both names `fluentim-0.1.0`; packages attrs `["default","fluentim"]`; overlays attrs `["default"]`; both outPaths are the identical `/nix/store/75zgwnpd98fwcswsgm48qi3v6r4gynyb-fluentim-0.1.0` (same derivation as the one built by project Verify, so `.#default` builds the same output); output contains `lib/fcitx5/fluentim.so`, `share/fcitx5/addon/fluentim.conf` (`Name=fluentim`, `Library=fluentim`), `share/fcitx5/inputmethod/fluentim.conf` (`Name=fluentim`, `Addon=fluentim`), `share/fluentim/{system.dict,licenses/,zenz-v3.1-xsmall,zenz-v3.1-small}`; recorded `check-nix-output: ok (/nix/store/75zg…-fluentim-0.1.0)`.
- **Reference**: nix/package.nix:82-83; verify-ledger.jsonl entry b99e5458…
- **Finding**: none
- **Fix direction**: none

### SC3 — fluentim reads its settings only from `$XDG_CONFIG_HOME/fluentim/config.txt` (default `~/.config/fluentim/config.txt`). When that file is absent it uses built-in defaults, also when `~/.config/sekkai/config.txt` exists; it never opens, writes, moves or deletes anything under a `sekkai` config or state folder.

- **Verdict**: met
- **Surface**: config file `$XDG_CONFIG_HOME/fluentim/config.txt`
- **Check**: Walkthrough step 1: `paths_fluentim` test result from the recorded workspace `cargo test` (project Verify); step 2: read the harness config scenes incl. the former-name-config scene in recorded output; read `crates/engine/src/paths.rs` and `crates/engine/tests/paths_fluentim.rs`
- **Observed**: `test config_and_data_dirs_are_under_fluentim ... ok` (asserts `config_file() == $XDG_CONFIG_HOME/fluentim/config.txt`, `$HOME/.config/fluentim` fallback, no path component equal to the former name). Harness: `ok   former-name config.txt in place before typing: ('hold = 1\nstable_k = 5\nthreshold_nats = 9.0\nlog = off\n', 1000000000)`, default settings line `fluentim: config: … hold = 3 … stable_k = 1 …` in effect, `ok   former-name config.txt unchanged: (… , 1000000000)` (content and mtime), `ok   former-name config folder holds only config.txt`, `ok   no former-name state folder: False`; invalid key scene logs `fluentim: config.txt:3: key "hold" の値が不正なので既定値 3 にしました`. `APP_DIR = "fluentim"` at crates/engine/src/paths.rs:9; SC8 grep shows no `sekkai` path construction in code (N1).
- **Reference**: crates/engine/src/paths.rs:9,31-33; crates/engine/tests/paths_fluentim.rs; verify-ledger.jsonl entry b99e5458…
- **Finding**: none
- **Fix direction**: none

### SC4 — The input log is written only under `$XDG_STATE_HOME/fluentim/log` (or `$HOME/.local/state/fluentim/log` when `XDG_STATE_HOME` is not absolute), and every stderr line the addon prints starts with `fluentim:`.

- **Verdict**: met
- **Surface**: input log folder `$XDG_STATE_HOME/fluentim/log`
- **Check**: Walkthrough step 1: held-out E4 test `crates/log/tests/paths.rs` (PLAN.md Held-out checks, T001) result from the recorded workspace `cargo test`; step 2: read the harness log scenes in recorded output; `git grep -n 'eprint' -- crates/fcitx5 crates/log` for the stderr prefix
- **Observed**: E4: `test log_dir_follows_xdg_state_home_then_home ... ok` (suite 4 passed, 0 failed); the test asserts absolute `XDG_STATE_HOME` → `$XDG_STATE_HOME/fluentim/log`, relative/empty/unset → `$HOME/.local/state/fluentim/log`, absolute without HOME still resolves, neither → `None` and `Writer::append` returns `NoDir`. Harness: `ok   log: the log directory is under the temporary XDG_STATE_HOME: True`, `ok   log: the directory is 0700: 448`, `ok   log: every daily file is 0600: [384]`. Every addon stderr line in the harness output starts `fluentim:` (zenz load, config, config.txt warnings); all `eprintln!` sites in crates/fcitx5/src/lib.rs:157-394 and crates/log/src/writer.rs:87 format with a `fluentim:` prefix.
- **Reference**: crates/log/tests/paths.rs (E4); crates/log/src/writer.rs:87; crates/fcitx5/src/lib.rs:157,161,164,182,186,392,394; verify-ledger.jsonl entry b99e5458…
- **Finding**: none
- **Fix direction**: none

### SC5 — The crates `sekkai-rule`, `sekkai-input` and `sekkai-log` are renamed `fluentim-rule`, `fluentim-input` and `fluentim-log`; the upstream `sweet-*` crates, the C ABI (`sweet_ime.h`, `sweet_*` symbols) and `SWEET_*` env vars keep their names. The Cargo workspace, Nix package and CMake project all carry version `0.1.0`.

- **Verdict**: met
- **Check**: `grep -n '^name' crates/*/Cargo.toml`; `grep -n '^version' Cargo.toml`; `git grep -n 'project(' -- '*CMakeLists.txt'`; `grep pname/version nix/package.nix`; `git ls-files | grep sweet_ime.h`; `git grep -c SWEET_ -- crates`
- **Observed**: crates `fluentim-rule`, `fluentim-input`, `fluentim-log`; `sweet-engine`, `sweet-fcitx5`, `sweet-dictc`, `sweet-zenz`, `sweet-cli` unchanged; every crate uses `version.workspace = true`; Cargo.toml:6 `version = "0.1.0"`; crates/fcitx5/CMakeLists.txt:4 `project(fluentim-fcitx5 VERSION 0.1.0 …)`; nix/package.nix:83 `version = "0.1.0"`; `crates/fcitx5/cpp/sweet_ime.h` tracked; `SWEET_` occurrences remain in crates/cli and crates/fcitx5/cpp.
- **Reference**: Cargo.toml:6; crates/fcitx5/CMakeLists.txt:4; nix/package.nix:82-83; crates/*/Cargo.toml
- **Finding**: none
- **Fix direction**: none

### SC6 — `cargo test --workspace` (in the devShell) passes with no failures and the same counts as before the rename (313 passed, 4 ignored for needing assets), with no test's expected values for thresholds, defaults or commit behaviour changed.

- **Verdict**: met
- **Check**: sum of every `test result:` line of the recorded `CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` in project Verify; N3 diff check from .project/review/wave-1.cycle1.md
- **Observed**: totals `passed 313 failed 0 ignored 4`; harness default settings line still `threshold_nats = 3.0, strong_nats = 1.39, hold = 3 … stable_k = 1`; wave-1 review recorded no assertion/expected-value change in the test diff (only names, comments, `paths_fluentim` body, `RECORDED_DEFAULT` text with same `stable_k = 1`・`hold = 3`); wave 2 touched only scripts/.
- **Reference**: verify-ledger.jsonl entry b99e5458…; .project/review/wave-1.cycle1.md:22,74-75
- **Finding**: none
- **Fix direction**: none

### SC7 — `scripts/check-privacy.sh` (inside `nix develop`) and `scripts/check-provenance.sh` pass; provenance still records the derivation from sweet-ime v0.8.6, and the sweet-ime LICENSE plus the bundled dictionary, word-list and model licenses are still installed.

- **Verdict**: met
- **Check**: recorded project Verify steps `nix develop -c bash scripts/check-privacy.sh` and `bash scripts/check-provenance.sh`; `ls <out>/share/fluentim/licenses`; read scripts/check-provenance.sh
- **Observed**: `check-privacy: すべて ok` (index exception only `.project/build/verify-ledger.jsonl`), `check-provenance: ok`; check-provenance.sh pins `UPSTREAM_COMMIT=aff073b69154d25b11965e54181141508e1abb9c` and `Version: v0.8.6`; licenses installed: `sweet-ime.txt`, `dictionary-oss.txt`, `sudachidict.txt`, `english-words.txt`, `zenz.txt`, `zenz-small.txt` (N2).
- **Reference**: scripts/check-provenance.sh:5,13,26-28; /nix/store/75zgwnpd98fwcswsgm48qi3v6r4gynyb-fluentim-0.1.0/share/fluentim/licenses; verify-ledger.jsonl entry b99e5458…
- **Finding**: none
- **Fix direction**: none

### SC8 — Absence of the old name: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` at the reviewed HEAD prints exactly one line, a README.md line stating that fluentim was formerly named sekkai.

- **Verdict**: met
- **Surface**: README and docs/walkthrough.md
- **Check**: Walkthrough step 3: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` in the review sidecar at b99e5458…
- **Observed**: exactly one line: `README.md:5:fluentim は以前 sekkai という名前でした。` (case-insensitive, E8)
- **Reference**: README.md:5
- **Finding**: none
- **Fix direction**: none

### SC9 — README.md and docs/walkthrough.md describe the product as fluentim and resolve all nine DOCS-AUDIT remediation rows: the `forced` field description matches `Trigger::forced`, the English word-list license is listed, the walkthrough scope sentence and the example config log line match the code, references to tacitype (including `import-log` and its measurement records) are removed with the log format documented as fluentim's own interface, both PR templates list only fluentim areas, and the in-app conversion report issue template is rewritten for fluentim (no Sweet IME settings screen, no Windows/macOS/Android).

- **Verdict**: met
- **Surface**: README and docs/walkthrough.md
- **Check**: Walkthrough steps 1–2: read README.md and docs/walkthrough.md at the reviewed HEAD; compare README `forced` row with `Trigger::forced` (crates/log/src/lib.rs:100-115); compare walkthrough example line with the recorded harness default line; read `.github/pull_request_template.md`, `.github/PULL_REQUEST_TEMPLATE/japanese.md`, `.github/ISSUE_TEMPLATE/in_app_conversion_report.md`; `grep -rniE 'windows|macos|android|設定画面|sweet ime' .github`
- **Observed**: README and walkthrough name fluentim throughout (title `# fluentim`, IM `fluentim`, `$XDG_CONFIG_HOME/fluentim/config.txt`). `forced` described false for `judgment`・`period`・`punct`・`english_space`, true otherwise = `Trigger::forced`. README lists 英単語の表 (SCOWL, Kevin Atkinson) → `share/fluentim/licenses/english-words.txt`. Walkthrough line 3 scope sentence lists install, implicit commit, routes, config.txt, English/Japanese, input log (no milestone ids); example `fluentim: config: …` line identical to the harness default line incl. `log`, `log_xim`, `log_unknown_apps`, `log_english`, `log_exclude`. README states the log format is "fluentim 自身が定める形式"; SC10 grep empty (no tacitype/import-log). Both PR templates' areas list only fcitx5 addon / engine / rule / input / log / Nix / docs. Issue template is a hand-written fluentim report ("fluentim には報告を送る画面はありません"); the .github grep printed nothing. N4 (judgment, prohibition: must not stop telling users where the log lives, what it records, how to stop and delete it): README `## 入力ログ` still documents the folder `$XDG_STATE_HOME/fluentim/log/` with `$HOME/.local/state` fallback and 0700/0600 modes (### 置き場とファイル), the JSONL fields `v`/`t`/`ctx`/`kind` and per-kind fields (### 1 行の形), the keys that stop it `log = off`, `log_xim`, `log_unknown_apps`, `log_english`, `log_exclude` (### 入力ログの key, ### 止め方), and deletion with `rm ~/.local/state/fluentim/log/<date>.jsonl` / `rm -r ~/.local/state/fluentim/log` (### 消し方) — N4 satisfied.
- **Reference**: README.md (## 入力ログ, ## 出典とライセンス); docs/walkthrough.md:3 and config example block; crates/log/src/lib.rs:100-115; .github/pull_request_template.md; .github/PULL_REQUEST_TEMPLATE/japanese.md:5-7; .github/ISSUE_TEMPLATE/in_app_conversion_report.md
- **Finding**: none
- **Fix direction**: none

### SC10 — Absence of tacitype: `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` at the reviewed HEAD prints nothing.

- **Verdict**: met
- **Surface**: GitHub issue and PR templates
- **Check**: Walkthrough steps 1–2: read every file under `.github/` and run `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` in the review sidecar at b99e5458…
- **Observed**: grep printed nothing (exit 1); templates describe fluentim on Linux fcitx5 only (bug_report placeholder `NixOS 25.11 / Hyprland 0.5x / fcitx5 5.1.x`), no Sweet IME settings screen, no Windows/macOS/Android.
- **Reference**: .github/ISSUE_TEMPLATE/*, .github/pull_request_template.md, .github/PULL_REQUEST_TEMPLATE/japanese.md
- **Finding**: none
- **Fix direction**: none
