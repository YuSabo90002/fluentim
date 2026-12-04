# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-04 (Audited HEAD 8ba564eac99b47a1d74089cfe85f00ca98a23339, sidecar `verify/inspect-codebase`)
Checks run:
- `nix develop -c cargo test --workspace --locked --offline` → exit 0; 56 test binaries, 313 passed, 0 failed, 4 ignored (`#[ignore = "needs assets"]`: crates/rule/tests/engine_model.rs:10, crates/rule/tests/english_model.rs:92,108,135).
- `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0.
- `bash scripts/check-privacy.sh` (outside devShell) → all tree/index/code checks ok; `crates`/`deps` checks NG because `cargo` is not on PATH outside the devShell.
- `nix develop -c bash scripts/check-privacy.sh` → `crates` and `deps` checks ok, exit 0 (sidecar tree clean apart from ignored `target/`).
- Not run: `nix build .#default`, `scripts/check-nix-output.sh`, `crates/fcitx5/tests/run-dbus-harness.sh` (need a full Nix build with network-fetched dictionaries/models and a private fcitx5 session) → unverifiable here.

## Map

- **Stack**: Rust 2024 edition, Cargo workspace resolver 3, workspace version `0.8.6` (Cargo.toml:6-8), 8 crates: `sweet-engine`, `sweet-dictc`, `sweet-cli`, `sweet-zenz`, `sweet-fcitx5`, `sekkai-rule`, `sekkai-input`, `sekkai-log`. Deps: fst 0.4, memmap2 0.9, regex 1, anyhow 1, serde/serde_json 1, rayon 1, libc 0.2. C++20 fcitx5 frontend via CMake ≥3.16 and `Fcitx5Core 5.0.0` (crates/fcitx5/CMakeLists.txt). Build/distribution only through a Nix flake pinned to nixpkgs `0dc498bf…` (flake.nix), systems x86_64/aarch64-linux; Nix package version string is `0.1.0` (nix/package.nix) while Cargo says `0.8.6`. Runtime assets fetched by Nix fixed-output derivations: Mozc OSS dictionary rev `1527a4cd…`, SudachiDict raw `20261015`, zenz-v3.1 xsmall and small from Hugging Face. No `rust-toolchain` file; cargo comes only from the devShell (not on the host PATH).
- **Entry points**: (1) `sekkai.so` fcitx5 addon = `crates/fcitx5/cpp/engine.cpp` (C++ frontend) statically linking `libsweet_fcitx5.a` (C ABI in `crates/fcitx5/src/ffi.rs`, `lib.rs`); addon/IM config `crates/fcitx5/data/sekkai-addon.conf.in`, `sekkai.conf`. (2) `sweet-dictc` binary (crates/dictc) — build-time dictionary compiler run in Nix `postBuild` to produce `share/sekkai/system.dict`. (3) `sweet-cli` (crates/cli/src/main.rs) — dev REPL/eval/bench/audit tool, not installed by the Nix package. (4) `sweet-zenz-pack` bin and zenz examples (dev tools). Data dir is compiled in via `option_env!("SEKKAI_DATADIR")` (crates/fcitx5/src/lib.rs:113,133).
- **Architecture**: fcitx5 key event → C++ `engine.cpp` → C ABI (`SweetContext` per input context) → `sekkai_input::InputMachine` (pure state machine; keystrokes are source of truth; no I/O) which emits `JudgeTicket`s. A single shared `worker::JudgeWorker` thread runs `sekkai_rule::Engine` (lattice converter from `sweet-engine` + zenz neural reranker from `sweet-zenz`) and notifies; the frontend calls `sweet_apply_live` on the main thread, which applies the judgment (stale results dropped) and flushes left segments that meet the hold/decision rule. After each state change the context drains `take_log_events` into `logging::Recorder`, gated by `should_record` (app name, frontend, capability flags, config), writing JSONL through `sekkai-log`. `config.txt` is re-read when its mtime changes at the start of a key event. Candidate UI uses fcitx5's own `CommonCandidateList` (no own windows).
- **Conventions**: Japanese commit subjects in pipeline form `T###: <description>` with body fields `Task:`, `Base:`, `Contract:`, `Files:`; integration merges `integrate: tacitype M00N — merge gsd-path/tacitype-M00N into main` with `Archive:`/`Member: sekkai`/`Reviewed-HEAD:`. Code comments/doc comments in English, cite milestone criteria (`sekkai M001 SC4`, `M006 E11`, `N3`). User-facing docs (README, walkthrough, scripts' messages) in Japanese. Tests are integration-style files per behavior under `crates/*/tests/` with a mock judge (`crates/input/tests/support/mod.rs`), each file headed by the criteria it pins; tests needing real assets are `#[ignore = "needs assets"]`. Errors: `anyhow::Result` in rule/engine; fcitx5 crate prints to stderr with `sekkai:` prefix and never typed text; config errors fall back per-key to defaults with one log line. Naming: upstream `sweet-*`/`Sweet*`/`sweet_` identifiers kept in crate names, C ABI (`sweet_ime.h`, `sweet_apply_live`), env vars (`SWEET_ZENZ`, `SWEET_TEST_DBUS_CONFIG`); new crates are `sekkai-*`. Enforcement scripts: `scripts/check-privacy.sh` (forbids network, file-write APIs outside `crates/log/src/writer.rs`, own windows, learning/user-dict hooks in fcitx5/input/rule, tracked dict/model/jsonl files, untracked .tsv), `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`.
- **Maturity**: Workspace tests all pass (313/313 non-ignored). Real-asset model tests and the D-Bus harness against a live fcitx5 exist but are manual/asset-gated. No CI workflow (`.github/` holds only issue/PR templates). Shipped behavior per history: implicit commit, candidate mode, edit mode, forced commit, English/Japanese detection, config.txt, local input log. Largest sources: crates/input/src/lib.rs (2114 lines), crates/zenz/src/kernels.rs (1350), crates/engine/src/converter/lattice.rs (1162). Approx. source lines: engine 7236, input 6801 (incl. tests), zenz 4057, fcitx5 3969, rule 2358, log 1164, cli 461, dictc 437.
- **Recent activity**: 36 commits total, 2026-11-28 → 2026-12-04. Root commit e9c02ca imports sweet-ime v0.8.6 tree without history; then six integrated milestones from the external "tacitype" Path project (tags `milestone/tacitype-004` … `-009`): M004 skeleton, M005 shared rule core/counting, M006 operation & display, M007 English/Japanese detection, M008 input log/privacy, M009 rule-tuning-from-log (only a walkthrough doc fix landed here, 9bc5040). Latest commit 8ba564e (2026-12-04) adds the GSD/GSD Path install files only (`.claude/` 879 files, `.gsd-path/`, `AGENTS.md`, `WORKFLOW.md`).

## Finding: The product is still named "sekkai" everywhere; "fluentim" appears nowhere in the tree

- **Claim**: `git grep -il fluentim` (excluding `.claude/`) returns no files; the flake, package (`pname = "sekkai"`), addon/IM name, XDG dirs (`~/.config/sekkai`, `~/.local/state/sekkai/log`), README title and docs all use `sekkai`.
- **Source**: `git grep -il fluentim -- ':!.claude'` → empty; flake.nix:2, nix/package.nix `pname`, crates/engine/src/paths.rs:9 `APP_DIR = "sekkai"`, README.md:1.
- **Confidence**: high
- **Why it matters here**: The repo was re-pointed to github.com/YuSabo90002/fluentim. A rename touches the addon name users enable, config/data/log paths (existing users' files), the Nix attribute, scripts and tests (e.g. crates/engine/tests/paths_sekkai.rs). Whether and how far to rename is a define decision.

## Finding: Three naming layers coexist — sweet-ime upstream, sekkai, and tacitype references

- **Claim**: Crates `sweet-engine/-dictc/-cli/-zenz/-fcitx5`, C header `crates/fcitx5/cpp/sweet_ime.h`, C ABI `sweet_*`, env vars `SWEET_*`, LICENSE copyright "Sweet IME contributors", and `.github/ISSUE_TEMPLATE/*` still ask for "Sweet IME のバージョン" and offer Windows/Android/macOS platforms; new crates are `sekkai-*`; code comments and README reference tacitype commits, `tacitype import-log`, and measured defaults from tacitype docs.
- **Source**: Cargo manifests; `.github/ISSUE_TEMPLATE/bug_report.yml:18-34`, `conversion_issue.yml:18-27`; crates/rule/src/lib.rs:2-24; crates/fcitx5/src/config.rs:15,35,37; README.md:59.
- **Confidence**: high
- **Why it matters here**: Issue templates are stale relative to the Linux/fcitx5-only scope. The README's statement that only tacitype reads the log ties this repo to a separate project that is no longer its Path owner.

## Finding: Pipeline history belongs to an external "tacitype" project; no local archives exist

- **Claim**: All prior milestones were run as member `sekkai` of the tacitype Path project; commit bodies reference `.project/tasks/...` and `.project/archive/009-rule-tuning-from-log`, but no `.project/` is tracked in this repo (`.project/` is currently untracked in the primary worktree, created for this new pipeline). Milestone tags are `milestone/tacitype-NNN-*`, branch `remotes/sekkai/gsd-path/tacitype-M009` exists.
- **Source**: `git show be8c0c6` body; `git ls-files | grep ^.project` → none; `git tag`; `git branch -a`.
- **Confidence**: high
- **Why it matters here**: Milestone criteria IDs cited in code/tests (`sekkai M001 SC4`, `M006 E11`, …) refer to INTENT files that live in tacitype's archive, not here. New milestones here start at M001, so ID collisions with the cited `sekkai M00N` labels are possible.

## Finding: Workspace tests pass; asset-dependent and live-fcitx5 checks are not automated

- **Claim**: 313 tests pass, 0 fail; 4 tests are ignored because they need the real dictionary/zenz assets; the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh`, `dbus_harness.py` 1202 lines) needs a built package and is not wired into cargo or CI; the Nix derivation does not run tests.
- **Source**: test run above; `grep -rn '#\[ignore'`; nix/package.nix (no `doCheck`/checkPhase); `.github/` has no workflows.
- **Confidence**: high
- **Why it matters here**: Planner Verify commands that need real conversion quality or fcitx5 behavior require `nix build` plus the harness; plain `cargo test` covers the state machine with a mock judge only.

## Finding: Upstream learning and user-dictionary code remains in sweet-engine but is unreachable from the addon

- **Claim**: `crates/engine/src/learning.rs` (271 lines, `UserHistory`) and `user_dict.rs` (517 lines) are still compiled and wired into `Converter`; only `sweet-cli` calls `with_user_dict`; the privacy check forbids `with_history`/`with_user_dict`/`ZenzReranker` references in fcitx5/input/rule crates.
- **Source**: `git grep UserHistory|UserDictionary` → crates/engine/src/converter.rs:8-194, crates/cli/src/main.rs:27; scripts/check-privacy.sh header.
- **Confidence**: high
- **Why it matters here**: README says learning is removed; it is disabled by reachability, not deleted. Any feature touching learning/user dictionaries collides with an enforced privacy rule.

## Finding: Privacy check requires a fully clean worktree and the devShell

- **Claim**: `scripts/check-privacy.sh` check 1 fails on any `git status --porcelain` output (unless `CHECK_PRIVACY_SCOPE=generated`), and checks `crates`/`deps` fail without `cargo` (outside `nix develop`). The primary worktree currently has untracked `.project/`, so the default strict form would fail there.
- **Source**: scripts/check-privacy.sh header lines 10-15; run outside devShell → `NG crates`, `NG deps`; gitStatus shows `?? .project/`.
- **Confidence**: high (the primary-worktree failure is inferred from the script's rule, not run there)
- **Why it matters here**: Task Verify commands using this script must run in the devShell and with `CHECK_PRIVACY_SCOPE=generated` or on a committed tree; `.project/` artifacts must be committed or the strict check fails.

## Finding: Installed GSD toolkits are committed into the product repo

- **Claim**: Commit 8ba564e added 879 files under `.claude/` (GSD agents, commands, hooks, gsd-core — a non-Path "GSD" toolkit using `.planning/`), plus `.gsd-path/runtime.json` (runtime 1.7.1), `.gsd-path/status_runtime.py`, `AGENTS.md`, `WORKFLOW.md` (~327k inserted lines total).
- **Source**: `git show --stat 8ba564e`; `git ls-files .claude | wc -l` → 879.
- **Confidence**: high
- **Why it matters here**: Excluded from the product map. They are tracked in a public repo and will appear in any repo-wide scan, grep, or privacy-index check; two workflow systems (`.planning/` GSD and `.project/` GSD Path) are installed side by side.

## Finding: Version identifiers disagree

- **Claim**: Cargo workspace version is `0.8.6` (inherited from sweet-ime), Nix package and CMake project version are `0.1.0`.
- **Source**: Cargo.toml:6; nix/package.nix `version = "0.1.0"`; crates/fcitx5/CMakeLists.txt:4.
- **Confidence**: high
- **Why it matters here**: Any release/versioning work for the renamed project needs a decision on which number is authoritative.

## Apparent intent

- The project is becoming a standalone Linux/fcitx5 implicit-commit Japanese IME, now under the name "fluentim" with its own Path pipeline, detached from tacitype's member orchestration — based on the repo re-point, the fresh GSD Path install commit, and no "fluentim" text yet in the tree. (inference)
- Earlier direction was measurement-driven tuning: the input log exists so an external tool (tacitype `import-log`) can tune rule defaults (M009 "rule-tuning-from-log") — based on README.md:59 and tags. (inference)
- Strong privacy-first constraints (local-only, no network, no learning, no own windows) are treated as invariants via enforced scripts. (observation of scripts; intent inferred)

## Open questions for define

- Is the goal of the first milestone to rename sekkai → fluentim? If so, which surfaces: addon/IM name, Nix attribute, XDG config/data/log directories (and migration of existing `~/.config/sekkai`, `~/.local/state/sekkai/log`), crate names (`sweet-*`/`sekkai-*`), C ABI symbols, docs?
- Does tacitype remain a consumer of the input log (`import-log`), or does fluentim stand alone? Should README references to tacitype stay?
- Do the privacy invariants (no learning, no user dictionary, no network, no own windows, Linux/fcitx5 only) carry over unchanged as vetoes?
- Should the committed `.claude/` GSD toolkit, `.gsd-path/`, `AGENTS.md`, `WORKFLOW.md` stay tracked in the public product repo?
- Which version number is authoritative (0.8.6 vs 0.1.0)?
- Should stale upstream issue templates (Windows/macOS/Android, "Sweet IME") be rewritten?
- Is CI desired (no workflows exist)?

## Blocked areas

- Full Nix build, `scripts/check-nix-output.sh`, and the fcitx5 D-Bus harness — not run: need network-fetched dictionaries/models and a long build; recorded unverifiable.
- The 4 `needs assets` tests — not run for the same reason.
- Behavior on real Wayland/X11 applications (docs/walkthrough.md manual procedures) — requires a live desktop session.
