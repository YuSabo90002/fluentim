# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-04 (Audited HEAD bede7d6810c15df0985d744bcd886ed2afa8f382, sidecar `verify/inspect-codebase`, clean tree apart from ignored `target/`)
Checks run:
- `CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked` → exit 0; 56 test binaries, 313 passed, 0 failed, 4 ignored (`#[ignore = "needs assets"]`: crates/rule/tests/engine_model.rs:10, crates/rule/tests/english_model.rs:92,108,135). Same counts as the M001 baseline.
- `nix develop -c bash scripts/check-privacy.sh` (strict form) → exit 1: `NG index: git ls-files に辞書・モデル・ログのファイルがあります: .project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`; every other tree/index/code/crates/deps check ok.
- `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0.
- `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` → one line, README.md:5 (「fluentim は以前 sekkai という名前でした。」).
- `git grep -i -c tacitype -- . ':!.claude' ':!.project'` → no output; `git grep -n import-log` → crates/log/src/lib.rs:42 only.
- Not run: `nix build .#default`, `scripts/check-nix-output.sh`, `crates/fcitx5/tests/run-dbus-harness.sh`, the 4 asset tests (need the full Nix build with network-fetched dictionaries/models and a private fcitx5 session). M001 FINAL.md records them passing at b99e545 (harness ALL PASSED, 209 ok); not re-verified here.

## Map

- **Stack**: Rust 2024 edition, Cargo workspace resolver 3, workspace version `0.1.0` (Cargo.toml:6), 8 crates: upstream `sweet-engine`, `sweet-dictc`, `sweet-cli`, `sweet-zenz`, `sweet-fcitx5`, and own `fluentim-rule`, `fluentim-input`, `fluentim-log`. Deps: fst 0.4, memmap2 0.9, regex 1, anyhow 1, serde/serde_json 1, rayon 1, libc 0.2. C++ fcitx5 frontend via CMake, `project(fluentim-fcitx5 VERSION 0.1.0 …)` (crates/fcitx5/CMakeLists.txt:4). Built only through the Nix flake (flake.nix, nixpkgs pinned `0dc498bf…`, x86_64/aarch64-linux); package `fluentim-0.1.0` (nix/package.nix). Nix fetches Mozc OSS dictionary rev `1527a4cd…`, SudachiDict raw `20261015`, zenz-v3.1 xsmall (default) and small from Hugging Face. cargo exists only in the devShell; no rust-toolchain file.
- **Entry points**: (1) `fluentim.so` fcitx5 addon: `crates/fcitx5/cpp/engine.cpp` over the C ABI `crates/fcitx5/cpp/sweet_ime.h` / `crates/fcitx5/src/ffi.rs`, statically linking `libsweet_fcitx5.a`; addon/IM configs `crates/fcitx5/data/fluentim-addon.conf.in`, `fluentim.conf` (`Name=fluentim`, `Label=あ`). (2) `sweet-dictc` — build-time dictionary compiler run in Nix `postBuild` to make `share/fluentim/system.dict`. (3) `sweet-cli` (crates/cli/src/main.rs) — dev REPL/eval/bench/audit tool, not installed; reads `SWEET_USER_DICT`, `SWEET_ZENZ`, `SWEET_RERANK_N`, `SWEET_MIX`; `eval/everyday.tsv` (175 lines) and `eval/newwords.tsv` (51) are its eval sets. (4) `sweet-zenz-pack` bin and zenz examples (dev tools).
- **Architecture**: fcitx5 key event → C++ `engine.cpp` → C ABI (`SweetContext` per input context) → `fluentim_input::InputMachine` (pure state machine; keystrokes are the source of truth; no I/O) which hands out `JudgeTicket`s. One shared worker thread (crates/fcitx5/src/worker.rs) runs `fluentim_rule::Engine` (lattice converter from `sweet-engine` + zenz reranker from `sweet-zenz`); the frontend applies results on the main thread (stale ones dropped) and flushes left segments meeting the hold/decision rule (flush triggers enumerated in crates/input/src/lib.rs:9-25). After each change, log events drain into `logging::Recorder`, gated by app name, frontend, capability flags and config, and written as JSONL by `fluentim-log` (the only crate allowed to write files). `config.txt` (`$XDG_CONFIG_HOME/fluentim/config.txt`, 16 keys, crates/fcitx5/src/config.rs:41-58) is re-read on mtime change at key-event start. Candidates use fcitx5's `CommonCandidateList`; no own windows.
- **Conventions**: Commit subjects in Japanese, pipeline form `T###: <説明>`, plus `build:`/`plan:`/`ship:`/`integrate: M00N — merge gsd-path/M00N into main`. Code comments/doc comments in English; user-facing docs, script messages, and some test headers in Japanese. Comments and tests cite bare criterion ids (`E6`, `N3`, `N5`, …) and quote user rulings verbatim (crates/fcitx5/tests/config_txt.rs:3, log_gate.rs:3, log_recorder.rs:7-14). Tests are integration files per behaviour under `crates/*/tests/` with a mock judge (crates/input/tests/support/mod.rs); real-asset tests are `#[ignore = "needs assets"]`. Errors: `anyhow::Result` in rule/engine; addon stderr lines prefixed `fluentim:` and never contain typed text; invalid config keys fall back per key with one warning. Naming: upstream `sweet-*`/`sweet_*`/`SWEET_*` kept (M001 veto); own code `fluentim-*`. Enforcement scripts binding on any change: `scripts/check-privacy.sh` (no network, file-write APIs only in crates/log/src/writer.rs, no learning/user-dict/reranker refs in fcitx5/input/rule, no own windows, no tracked dict/model/jsonl/log files, tsv allowlist, clean tree), `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, `scripts/tests/check-privacy-test.sh`.
- **Maturity**: Workspace tests 313/313 pass (4 asset-gated ignored). The D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh` + `dbus_harness.py`) needs a built package and is manual. No CI (`.github/` has only issue/PR templates). Shipped behaviour: implicit commit, candidate mode, edit mode, forced commit, punctuation/comma modes, stability K, English/Japanese detection, config.txt with live reload, switchable zenz model, local input log. Source lines (rs/cpp/h/py/sh): engine 7256, input 6798, fcitx5 5297, zenz 4057, rule 2347, log 1163, cli 461, dictc 437; largest file crates/input/src/lib.rs (2112).
- **Recent activity**: 51 commits, 2026-11-28 → 2026-12-04. e9c02ca imports sweet-ime v0.8.6 without history; six milestones from the external tacitype pipeline (tags `milestone/tacitype-004…009`); 8ba564e adds GSD/GSD Path install files; then this repo's M001 "rename-to-fluentim" (T001 code/build rename, 80 files; T002 docs/templates, 9 files; T003 privacy-check ledger exception), shipped 7441940 and integrated bede7d6 with tag `milestone/001-rename-to-fluentim`. No product change since; current branch `gsd-path/M002` = bede7d6 = origin/main.

## Finding: The strict privacy check fails at the shipped HEAD because the archived verify ledger is tracked

- **Claim**: At bede7d6, `nix develop -c bash scripts/check-privacy.sh` exits 1 with only one NG: the tracked `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`. T003 allowed exactly one path, `.project/build/verify-ledger.jsonl` (full-path match); ship then moved the ledger into the archive, where the exception does not apply.
- **Source**: command above; scripts/check-privacy.sh:16-18 (exception wording); `git ls-files .project` lists the archived ledger; .project/LESSONS.md (same class of failure in M001).
- **Confidence**: high
- **Why it matters here**: M001's SC7 ("check-privacy.sh passes") held at the reviewed HEAD b99e545 but no longer holds on main. Any M002 task or project Verify that runs the strict privacy check will fail until the exception covers archived ledgers (or the ledger stops being tracked), and every future ship will add another archived `*.jsonl`. Archives are read-only, so the fix must be in the script.

## Finding: Code cites bare criterion ids whose source INTENTs are not in this repo

- **Claim**: About 87 lines in crates/ and scripts/ cite ids like `E6`, `E7`, `E11`, `N3`, `N5`, `N6` and quote "user ruling, INTENT" text; M001 dropped the `sekkai M00N` prefixes, so these ids now have no milestone qualifier. They come from tacitype milestones M004–M009 whose INTENT files are not tracked here, while this repo's own M001 INTENT uses `E1–E10`/`N1–N10` with different meanings. crates/input/src/lib.rs:4 also cites a "design memo 操作体系" that is not in the tree.
- **Source**: `git grep -nE '\b(SC[0-9]+|E[0-9]+|N[0-9]+|C[0-9]+)\b' -- crates scripts | wc -l` → 87; crates/fcitx5/src/logging.rs:4-17; crates/fcitx5/tests/config_txt.rs:1-13; scripts/check-privacy.sh:16 (`E2`), :29 (`N1・N2`); .project/archive/001-rename-to-fluentim/intent/INTENT.md Edge/Prohibitions tables.
- **Confidence**: high
- **Why it matters here**: A planner or reviewer reading `N3` or `E6` in code may map it to the current milestone's ids and misread the rule it protects. New criteria ids in M002 will collide again.

## Finding: One tacitype reference survives in code

- **Claim**: crates/log/src/lib.rs:42 still says `Boundary` is the "paragraph end for import-log"; `import-log` was tacitype's tool. M001 SC10 only grepped for the word "tacitype", so this passed.
- **Source**: `git grep -n import-log -- . ':!.claude' ':!.project'` → crates/log/src/lib.rs:42 only.
- **Confidence**: high
- **Why it matters here**: Minor doc-comment drift against the M001 "Stand alone" veto. Note it for cleanup if M002 touches the log crate.

## Finding: The input log has no reader in this repo

- **Claim**: `fluentim_log::parse_line` is described as "the single read-back entry point, for tools outside the addon". Within the repo only tests call it (crates/log/tests/*.rs, crates/fcitx5/tests/log_recorder.rs). The privacy check forbids fcitx5/input/rule from referencing it. After tacitype was removed, nothing in the repo consumes the log, and the defaults the log was meant to tune (`stable_k = 1`, `hold = 3`, crates/fcitx5/src/config.rs:15-17, 35-37) are fixed constants.
- **Source**: crates/log/src/lib.rs:13-15; `git grep -n parse_line -- crates`; scripts/check-privacy.sh output line "parse_line・Writer::at(・serde_json の読む関数の参照はない".
- **Confidence**: high
- **Why it matters here**: The log is written by default (`log = on`) but nothing reads it. If M002 is about analysing or tuning from the log, a new reader (a CLI or a tool crate) must stay outside fcitx5/input/rule to pass the privacy check.

## Finding: Upstream learning and user-dictionary code is compiled but unreachable from the addon

- **Claim**: `crates/engine/src/learning.rs` (`UserHistory`) and `user_dict.rs` are still wired into `Converter` (crates/engine/src/converter.rs:8,115,153,179-194; converter/extras.rs:791). Only `sweet-cli` calls `with_user_dict` (crates/cli/src/main.rs:27, via `SWEET_USER_DICT`). The privacy check forbids `with_history`/`with_user_dict`/`ZenzReranker` refs in fcitx5/input/rule.
- **Source**: `git grep -n 'with_user_dict\|with_history\|UserHistory' -- crates`.
- **Confidence**: high
- **Why it matters here**: Learning is disabled by reachability, not deleted. Any user-dictionary or learning feature conflicts with an enforced privacy rule and needs an explicit user ruling.

## Finding: Live-fcitx5 and real-model checks are outside cargo test

- **Claim**: `cargo test` covers the state machine and config/log with a mock judge only. The D-Bus harness and the 4 `needs assets` tests require `nix build` (network-fetched dictionary and models) and a private fcitx5 session. The Nix derivation runs no tests, and there is no CI.
- **Source**: test run above; nix/package.nix (no checkPhase); `.github/` has no workflows; M001 PLAN/FINAL used `nix build .#fluentim` + `run-dbus-harness.sh` as project Verify.
- **Confidence**: high
- **Why it matters here**: Verify commands that need real conversion quality or fcitx5 behaviour are slow and must go through the Nix build plus harness.

## Finding: Installed GSD toolkits are tracked in the public product repo

- **Claim**: 879 files under `.claude/` (a separate GSD toolkit using `.planning/`), `.gsd-path/` (runtime 1.7.1), AGENTS.md and WORKFLOW.md are tracked. `.project/` (STATE.md, LESSONS.md, archive) is now tracked too. M001 kept these by user ruling ("Keep tracked").
- **Source**: `git ls-files .claude | wc -l` → 879; `.gsd-path/runtime.json`; `git ls-files .project`.
- **Confidence**: high
- **Why it matters here**: Excluded from this map. Any repo-wide grep, privacy index check (see the ledger finding) or absence criterion must exclude them explicitly.

## Finding: Local ref oddities after M001 integration

- **Claim**: Local `main` is at 8ba564e, behind `origin/main` (bede7d6). An annotated tag object for `milestone/001-rename-to-fluentim` is also stored as a remote-tracking branch `refs/remotes/origin/tags/milestone/001-rename-to-fluentim` (→ tag ba1a3f8 → bede7d6). There is no local `gsd-path/M001` branch.
- **Source**: `git rev-parse origin/main main gsd-path/M002 origin/tags/milestone/001-rename-to-fluentim`; `git cat-file -p ba1a3f8`; `git branch -a`.
- **Confidence**: medium (cause of the `origin/tags/...` ref not established; likely the tag-mirroring fetch)
- **Why it matters here**: WORKFLOW.md says a lagging local main is harmless. The `origin/tags/...` ref may confuse tooling that lists remote branches. Informational only.

## Apparent intent

- (inference) fluentim is now a standalone, privacy-first, Linux/fcitx5-only implicit-commit Japanese IME at 0.1.0, maintained by one developer through its own GSD Path pipeline. Based on the M001 INTENT, README's "formerly sekkai" line, and no tacitype references left.
- (inference) The input log was built to drive measurement-based tuning of rule defaults (tacitype M009 "rule-tuning-from-log"). Now that tacitype is gone there is no in-repo consumer, so log analysis or tuning may be a candidate next goal. Based on crates/log/src/lib.rs:13-15 and config.rs "measured values".
- (inference) Upstream sweet-ime pieces outside the addon path (sweet-cli, eval sets, learning/user-dict code) are kept as dev tooling and to keep the diff from upstream small (scripts/check-privacy.sh comment on ZenzReranker).

## Open questions for define

- What is M002's goal? Nothing in the tree points to a specific next feature.
- Should M002 fix the strict privacy check failure on main (archived `verify-ledger.jsonl`)? If so, how: widen the exception to `.project/archive/*/build/verify-ledger.jsonl`, or stop tracking ledgers?
- Should the bare criterion ids in code (`E6`, `N3`, …, from tacitype INTENTs not in this repo) be requalified, removed, or left as is?
- Is a log reader or tuning tool wanted now that tacitype no longer consumes the log, and should `log = on` stay the default?
- Is CI still out of scope (M001 veto "Not in this milestone")?
- Do the M001 vetoes carry forward: `sweet-*` names, C ABI and `SWEET_*` unchanged; no migration from sekkai; privacy invariants (no network, no learning, no own windows)?

## Blocked areas

- Full Nix build, `scripts/check-nix-output.sh`, the fcitx5 D-Bus harness and the 4 `needs assets` tests were not run: they need network-fetched dictionaries/models, a long build and a private fcitx5 session. Recorded unverifiable here; M001 FINAL.md recorded them passing at b99e545.
- Real Wayland/X11 application behaviour (docs/walkthrough.md manual procedures) needs a live desktop session.
- `.claude/`, `.gsd-path/`, AGENTS.md, WORKFLOW.md and `.project/archive/` were excluded by the brief, apart from reading the M001 archive for context.
