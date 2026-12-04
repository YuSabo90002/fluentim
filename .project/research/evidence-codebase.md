# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-04 (Audited HEAD 08441d362f1e1f6bd188b9cdd5ab9aad65920686, verify sidecar at that revision)
Checks run:
- `nix develop --offline -c cargo test --workspace --locked --offline` → 56 suites, 313 passed, 0 failed, 4 ignored (all `#[ignore = "needs assets"]`)
- `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0
- `nix develop --offline -c bash scripts/check-privacy.sh` (strict default scope) → `check-privacy: すべて ok`, exit 0
- Not run: `nix build`, `scripts/check-nix-output.sh`, `crates/fcitx5/tests/run-dbus-harness.sh` (needs a full Nix build and a live fcitx5/D-Bus session; static evidence only)

## Map

- **Stack**: Rust edition 2024, Cargo workspace resolver 3, version 0.1.0, MIT (`Cargo.toml:1-10`); deps fst 0.4, memmap2 0.9, regex 1, anyhow 1, serde/serde_json 1, rayon 1, libc 0.2 (crate manifests). C++20 fcitx5 frontend built by CMake ≥3.16 against Fcitx5Core ≥5.0.0 (`crates/fcitx5/CMakeLists.txt:3-11`). Nix flake pinned to nixpkgs `0dc498bf…`, x86_64/aarch64-linux (`flake.nix`); package fetches Mozc OSS dictionary, SudachiDict 20261015 raw lexicons and zenz-v3.1 xsmall/small models by pinned hash (`nix/package.nix`). Python (dbus-python, pygobject3) only for the D-Bus test harness in the devShell. ~18k lines of Rust under `crates/*/src`.
- **Entry points**: (1) the fcitx5 addon `fluentim.so` — C++ `crates/fcitx5/cpp/engine.cpp` over the C ABI in `crates/fcitx5/src/ffi.rs` (`sweet_init`, `sweet_context_new`, `sweet_process_key`, `sweet_apply_live`, `sweet_select_candidate`, `sweet_commit_all`, `sweet_reset`, `sweet_context_set_info`, …; header `cpp/sweet_ime.h`), linked from `libsweet_fcitx5.a`; (2) `sweet-dictc` binary (`crates/dictc/src/main.rs`) — builds `system.dict` from Mozc + Sudachi at Nix build time; (3) `sweet-cli` dev tool (`crates/cli/src/main.rs:1-7`: `repl | eval | eval-ajimee | bench | audit`, driven by `SWEET_ZENZ`, `SWEET_USER_DICT`, `SWEET_RERANK_N`, `SWEET_MIX`); (4) `sweet-zenz-pack` bin plus 5 zenz examples and `romaji_probe` example.
- **Architecture**: Layered crates: `sweet-engine` (romaji, FST dictionary, lattice converter, rerank hooks, user dict, special/number/width/english tables) → `sweet-zenz` (native GPT-2 inference for zenz rerank: gguf/safetensors loader, kernels, tokenizer) → `fluentim-rule` (Judge/Engine: judges a reading with dictionary + zenz; decision conditions and left-to-right flush rule, punctuation, stable-k) → `fluentim-input` (`InputMachine`, the implicit-commit state machine; keystrokes are source of truth; never calls the judge itself, uses `judge_ticket`/`apply_judgment`) → `sweet-fcitx5` (C ABI, one `JudgeWorker` thread shared by all input contexts with latest-request-only, `catch_unwind`, async model swap; `config.txt` parser; logging gate) → C++ frontend. `fluentim-log` is the only crate allowed to write files (JSONL under `$XDG_STATE_HOME/fluentim/log/`, 0700/0600, refuses dirs inside a git repo) (`crates/log/src/lib.rs:1-15`).
- **Conventions**: Upstream crates keep `sweet-*` package names, `sweet_*` C symbols and `SWEET_*` env vars; fluentim-authored crates are `fluentim-*` with explicit `[lib] name` (`crates/{rule,input,log}/Cargo.toml`). Module-level `//!` docs describe contracts in detail, often citing bare criterion ids (E7, N3…). Errors: `anyhow::Result` in tools/judge; FFI returns bool/null; failures in logging are dropped with one warning (`crates/fcitx5/src/logging.rs:80`). Tests are integration tests per behaviour file under `crates/*/tests/` (e.g. 23 files in `crates/input/tests/` with a shared `support/mod.rs` and mock `Judge`); asset-needing tests are `#[ignore = "needs assets"]`. Commit style: pipeline subjects (`plan:`, `build:`, `ship:`, `integrate:`) and task commits `T00N: <Japanese summary>`; repo-script comments and output are in Japanese.
- **Maturity**: Full workspace test suite passes (313/0/4 ignored). Privacy and provenance gates pass. No CI: `.github/` holds only issue/PR templates, no `workflows/`. Evaluation corpora `eval/everyday.tsv` (173 lines) and `eval/newwords.tsv` (51 lines) are consumed by `sweet-cli eval`, not by `cargo test`. Model-dependent behaviour (4 ignored tests) and the fcitx5 D-Bus harness are not exercised by `cargo test`.
- **Recent activity**: 59 commits, single author. Root commit `e9c02ca` (2026-11-28) imports sweet-ime v0.8.6; 2026-11-28…12-02 the external "tacitype" pipeline milestones M001–M009 built sekkai (rule/input/log crates, English/Japanese classification, input log, walkthrough fixes). 2026-12-04: GSD Path install (`8ba564e`), M001 rename-to-fluentim (`553c707`, `ae7d73b`, `38f3c28`; merged `bede7d6`), M002 archived-ledger privacy fix (`32b6aba`; merged `08441d3`). Recent work is identity/tooling, not input behaviour.

## Finding: Crate names are split between `sweet-*` and `fluentim-*`

- **Claim**: Five of eight workspace packages are still `sweet-engine`, `sweet-zenz`, `sweet-cli`, `sweet-dictc`, `sweet-fcitx5`; only rule/input/log are `fluentim-*`. The addon static lib is `libsweet_fcitx5.a` and the Nix build invokes `sweet-dictc`.
- **Source**: `crates/*/Cargo.toml`; `crates/fcitx5/CMakeLists.txt:22,28`; `nix/package.nix` postBuild
- **Confidence**: high
- **Why it matters here**: This is a deliberate M001/M002 scope-out ("Renaming `sweet-*` crates, the C ABI or `SWEET_*` env vars", archived INTENT M001:80, M002:55). A planner reading only README/product name would assume a uniform `fluentim-*` namespace; any rename touches CMake, Nix, the C header and every `use sweet_engine` import.

## Finding: `SWEET_*` env vars and C ABI remain the user/dev-facing knobs

- **Claim**: Runtime/dev environment variables are `SWEET_ZENZ`, `SWEET_USER_DICT`, `SWEET_RERANK_N`, `SWEET_MIX`, `SWEET_DEBUG`, `SWEET_WARN`, `SWEET_VERBOSE`, `SWEET_PROF`, `SWEET_TEST_DBUS_CONFIG`; C enum constants are `SWEET_MOD_*`, `SWEET_RESULT_*`, `SWEET_SPAN_*`.
- **Source**: `grep -rhoE "SWEET_[A-Z_]*" crates`; `crates/cli/src/main.rs:26-38`; `flake.nix` devShell
- **Confidence**: high
- **Why it matters here**: Any milestone touching logging verbosity, debug output or the CLI inherits these names; they are covered by the existing scope-out, not oversight.

## Finding: Bare external criterion ids remain in code comments

- **Claim**: 96 occurrences of `E\d+|N\d+|C\d+` tokens across 17 source files under `crates/` (e.g. `crates/fcitx5/src/logging.rs:4,12,13,17,80`; `crates/fcitx5/src/config.rs` "(E7)"), referring to the external tacitype pipeline's criteria, which no longer exist in this repository. (Brief quoted ~87; my regex `\b(E|N|C)[0-9]{1,2}\b` over `*.rs/*.cpp/*.h` counts 96 and may include a few non-criterion matches.)
- **Source**: `grep -rnoE '\b(E|N|C)[0-9]{1,2}\b' crates --include=*.rs --include=*.cpp --include=*.h | wc -l` → 96; `grep -rlE … | wc -l` → 17
- **Confidence**: medium (count depends on regex)
- **Why it matters here**: Comments cite requirements a reader cannot look up; a cleanup milestone would need a defined search space and a rule for what replaces each id.

## Finding: Leftover `import-log` reference in fluentim-log

- **Claim**: `crates/log/src/lib.rs:42` documents a record variant as "An input context boundary (paragraph end for import-log)"; `import-log` is a tacitype tool not present in this repo. No other `tacitype`/`sekkai` string remains in `crates/`, `scripts/`, `nix/`, `flake.nix` (grep returned only this line).
- **Source**: `grep -rn "import-log\|tacitype\|sekkai" crates scripts nix flake.nix`
- **Confidence**: high
- **Why it matters here**: M001 SC9 removed tacitype/import-log references from docs; this code comment is the one remaining trace.

## Finding: No CI; all gates are local scripts

- **Claim**: There is no `.github/workflows/`; verification is `cargo test`, `scripts/check-privacy.sh` (needs devShell), `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, `scripts/tests/check-privacy-test.sh`, and the D-Bus harness `crates/fcitx5/tests/run-dbus-harness.sh`.
- **Source**: `ls .github` (ISSUE_TEMPLATE, PULL_REQUEST_TEMPLATE, pull_request_template.md only); `ls scripts`
- **Confidence**: high
- **Why it matters here**: Every success criterion must name a local command; nothing guards main between milestones.

## Finding: Privacy check is coupled to the GSD Path pipeline layout

- **Claim**: `scripts/check-privacy.sh` bans every tracked `*.jsonl/*.log/*.dict/…` except exactly `.project/build/verify-ledger.jsonl` and `.project/archive/NNN-slug/build/verify-ledger.jsonl`; its self-test (`scripts/tests/check-privacy-test.sh`) pins that allowlist. LESSONS.md records that M001 shipped blocked once because task Verifies used `CHECK_PRIVACY_SCOPE=generated`.
- **Source**: `scripts/check-privacy.sh:9-20`; `scripts/tests/check-privacy-test.sh:1-15`; `.project/LESSONS.md`
- **Confidence**: high
- **Why it matters here**: Any milestone that changes pipeline artifact layout or adds tracked data files must include the strict privacy check (against a tree tracking `.project/`) in a task Verify. Strict mode also requires a clean `git status`.

## Finding: Model-dependent and live-fcitx5 behaviour is outside `cargo test`

- **Claim**: 4 tests are `#[ignore = "needs assets"]` (`crates/rule/tests/engine_model.rs:10`, `crates/rule/tests/english_model.rs:92,108,135`); the fcitx5 end-to-end behaviour is only checked by the Python D-Bus harness (`crates/fcitx5/tests/dbus_harness.py`), which needs the Nix-built addon and a session bus.
- **Source**: `grep -rn "#\[ignore" crates`; test run above (4 ignored)
- **Confidence**: high
- **Why it matters here**: A green `cargo test` does not prove conversion quality or addon behaviour; surface criteria need the harness or the manual walkthrough (`docs/walkthrough.md`).

## Finding: Input state machine is concentrated in one large file

- **Claim**: `crates/input/src/lib.rs` is 2112 lines — the largest source file, ~12% of the Rust code — holding the whole `InputMachine`; it is covered by 23 behaviour test files.
- **Source**: `wc -l crates/*/src/*.rs …`; `ls crates/input/tests`
- **Confidence**: high
- **Why it matters here**: Tasks changing input behaviour will almost always share this file, which forces serialisation under the no-shared-file rule for same-wave tasks.

## Apparent intent

- fluentim is becoming a standalone, privately-maintained Linux-only (fcitx5) Japanese IME fork of sweet-ime, with its own name and pipeline, now cleaning residue from its previous tacitype/sekkai history — based on M001/M002 scope, the remaining `import-log`/criterion-id leftovers, and the user-supplied context.
- Input behaviour is considered stable for now; the last behaviour work was tacitype M006–M009 (English/Japanese classification, input log) — based on git history since 2026-12-02 touching only rename/tooling.
- The local JSONL input log plus `parse_line` read-back API suggest planned offline analysis tooling outside the addon (the role `import-log` played in tacitype) — inference from `crates/log/src/lib.rs:12-15`.

## Open questions for define

- What is M003's goal: the comment cleanup (bare criterion ids, `import-log`), the deferred `sweet-*` → `fluentim-*` rename (crates, C ABI, `SWEET_*` env vars), new input behaviour, or something else?
- If criterion ids are cleaned: delete them, replace with inline plain-language rationale, or map them to a fluentim-owned requirements list?
- Should the `sweet-*` crate/ABI/env-var names stay permanently as an upstream-provenance marker, or is renaming now in scope (and would `SWEET_*` env vars need backward-compatible aliases)?
- Is adding CI (e.g. GitHub Actions running `cargo test` and the privacy/provenance checks) wanted, or are local gates intentional?
- Is an offline log-analysis tool (successor to tacitype's `import-log`) planned in this repo, which would decide how the `import-log` comment is reworded?

## Blocked areas

- Nix package build, `scripts/check-nix-output.sh`, and the D-Bus harness — not run (require a full `nix build` with large fetched assets and a live fcitx5/D-Bus session); prior archived INTENT reports them passing at M002 start, not re-verified here.
- Model-dependent tests (4 ignored, "needs assets") — not run; assets are not in the repo.
