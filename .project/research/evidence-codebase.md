# Evidence — codebase

<!-- Written by the codebase mapper during /gsd-path-inspect. Read by define
     (brownfield mode), researchers (fifth standard dimension), the planner
     (conventions are binding), and reviewers. -->

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-05 (Audited HEAD 256218083dbd0e742203af78133dd744c91d9b61, verify sidecar at that revision, clean `git status`)
Checks run:
- `nix develop --offline -c cargo test --workspace --locked --offline` → exit 0; 57 test-result lines, 326 passed, 0 failed, 4 ignored (all `#[ignore = "needs assets"]`). Up from 313 passed at M003 start (08441d3); the delta is M003's `crates/input/tests/pending_display.rs`.
- `bash scripts/check-provenance.sh` → `check-provenance: ok`, exit 0
- `nix develop --offline -c bash scripts/check-privacy.sh` (strict default scope) → `check-privacy: すべて ok`, exit 0
- Not run: `nix build`, `scripts/check-nix-output.sh`, `crates/fcitx5/tests/run-dbus-harness.sh` (they need a full Nix build with large fetched assets and a live fcitx5/D-Bus session; static evidence only). The archived M003 FINAL/ledger records the harness passing (`ALL PASSED`) at ship.
- Baseline reuse: the M003 codebase map (`.project/archive/003-pending-display-brackets/research/evidence-codebase.md`, HEAD 08441d3) was re-checked against `git diff --stat 08441d3 HEAD -- . ':!.project'` (22 files, +629/−117: input crate, its tests, the D-Bus harness, README, walkthrough). Facts outside those files were spot-checked, not re-derived.

## Map

- **Stack**: Rust edition 2024, Cargo workspace resolver 3, version 0.1.0, MIT (`Cargo.toml:1-10`); 8 members: engine, dictc, cli, zenz, fcitx5, rule, input, log. Deps fst 0.4, memmap2 0.9, regex 1, anyhow 1, serde/serde_json 1, rayon 1, libc 0.2 (crate manifests). C++ fcitx5 frontend built by CMake against Fcitx5Core (`crates/fcitx5/CMakeLists.txt`). Nix flake pinned to nixpkgs `0dc498bf…`, x86_64/aarch64-linux (`flake.nix`); `nix/package.nix` fetches Mozc OSS dictionary, SudachiDict raw lexicons and zenz-v3.1 models by pinned hash. devShell adds clippy, rustfmt, dbus, python3 (dbus-python, pygobject3) for the D-Bus harness. 17,654 lines of Rust under `crates/*/src`.
- **Entry points**: (1) fcitx5 addon `fluentim.so` — C++ `crates/fcitx5/cpp/engine.cpp` over the C ABI in `crates/fcitx5/src/ffi.rs` (`sweet_*` functions, header `cpp/sweet_ime.h`), linked from `libsweet_fcitx5.a`; (2) `sweet-dictc` binary (`crates/dictc/src/main.rs`) builds `system.dict` at Nix build time; (3) `sweet-cli` dev tool (`crates/cli/src/main.rs`: repl / eval / eval-ajimee / bench / audit); (4) `sweet-zenz-pack` bin, 5 zenz examples, `romaji_probe` example.
- **Architecture**: `sweet-engine` (romaji, FST dictionary, lattice converter, rerank, user dict, tables) → `sweet-zenz` (native GPT-2 inference for rerank) → `fluentim-rule` (Judge/Engine: decision conditions, left-to-right flush rule, punctuation, stable-k) → `fluentim-input` (`InputMachine`, the implicit-commit state machine; never calls the judge itself, uses `judge_ticket`/`apply_judgment`; `preedit()`/`render()` build the display) → `sweet-fcitx5` (C ABI, one shared `JudgeWorker` thread, latest-request-only, `catch_unwind`, `config.txt` parser, logging gate) → C++ frontend. `fluentim-log` is the only file-writing crate (JSONL under `$XDG_STATE_HOME/fluentim/log/`). Since M003 the preedit shows every part in its commit form and wraps each run of held/not-yet-judged parts in one 〔…〕 pair inside `SpanKind::Pending` spans (`crates/input/src/lib.rs:26-31, 220-223, 905-956`).
- **Conventions**: Upstream crates keep `sweet-*` package names, `sweet_*` C symbols, `SWEET_*` env vars; fluentim-authored crates are `fluentim-*` with explicit `[lib] name`. Module-level `//!` docs carry detailed contracts. Errors: `anyhow::Result` in tools/judge; FFI returns bool/null; logging failures dropped with one warning. Tests: one integration-test file per behaviour under `crates/*/tests/` (25 entries in `crates/input/tests/` incl. `support/mod.rs` with mock `Judge`), asset-needing tests `#[ignore = "needs assets"]`; M003 test doc comments name the milestone's criterion/edge ids (`/// SC2, E1: …`). Commits: pipeline subjects (`plan:`, `build:`, `ship:`, `integrate:`) and task commits `T00N: <Japanese summary>`; repo scripts print Japanese.
- **Maturity**: Full workspace suite passes (326/0/4 ignored); privacy and provenance gates pass. No CI (`.github/` holds only issue/PR templates). Eval corpora `eval/everyday.tsv`, `eval/newwords.tsv` feed `sweet-cli eval`, not `cargo test`. Model-dependent behaviour (4 ignored tests) and the live addon (D-Bus harness, `docs/walkthrough.md`) are outside `cargo test`.
- **Recent activity**: 69 commits, single author. 2026-11-28 import of sweet-ime; 2026-11-28…12-02 external tacitype milestones built the rule/input/log crates; 2026-12-04 GSD Path M001 rename-to-fluentim and M002 privacy-check fix; 2026-12-04/05 M003 pending-display-brackets (`e83092e` input + harness, `8311017` docs; merged `2562180`). M003 was the first input-behaviour change under GSD Path.

## Finding: GSD Path milestones now add their own criterion ids to code comments

- **Claim**: Code-comment ids rose from 96 occurrences in 17 files (M003 baseline) to 104 in 18 files (`\b(E|N|C)[0-9]{1,2}\b` over `*.rs/*.cpp/*.h` in `crates/`), and `\bSC[0-9]{1,2}\b` appears 37 times in 7 files. The new ones come from M003: `crates/input/tests/pending_display.rs` doc comments (`/// SC2, E1: …`, `/// E6 (held-out): …`) and `crates/fcitx5/tests/dbus_harness.py`. Unlike the tacitype ids, these resolve to `.project/archive/003-pending-display-brackets/intent/INTENT.md`, but nothing in the comment names which milestone.
- **Source**: `grep -rnoE '\b(E|N|C)[0-9]{1,2}\b' crates --include=*.rs --include=*.cpp --include=*.h | wc -l` → 104; `… -l | wc -l` → 18; `grep -rnoE '\bSC[0-9]{1,2}\b' crates | wc -l` → 37; `git diff 08441d3 HEAD -- crates | grep -E '^\+.*\b(E|N|C|SC)[0-9]{1,2}\b'`
- **Confidence**: high (counts), medium (which matches are criterion ids vs. incidental tokens)
- **Why it matters here**: The known "bare criterion ids" leftover is growing, not static, and now mixes two id namespaces (tacitype and GSD Path M003). Each later milestone also reuses `SC1…`, so ids collide across milestones. A cleanup or convention decision needs to cover both sources and say whether future tasks may cite ids.

## Finding: Crate, ABI and env-var names remain `sweet-*` / `SWEET_*`

- **Claim**: Five of eight packages are `sweet-engine`, `sweet-zenz`, `sweet-cli`, `sweet-dictc`, `sweet-fcitx5`; the addon links `libsweet_fcitx5.a`; C symbols are `sweet_*`, header `sweet_ime.h`; env vars include `SWEET_ZENZ`, `SWEET_USER_DICT`, `SWEET_RERANK_N`, `SWEET_MIX`, `SWEET_DEBUG`, `SWEET_TEST_DBUS_CONFIG` (`flake.nix` devShell).
- **Source**: `crates/*/Cargo.toml`; `crates/fcitx5/cpp/sweet_ime.h`; `flake.nix`
- **Confidence**: high
- **Why it matters here**: Deliberate scope-out of M001–M003 (per brief). Any rename touches CMake, Nix, the C header, every `use sweet_engine` and user-facing env vars.

## Finding: Leftover `import-log` comment and one intentional `sekkai` mention

- **Claim**: `crates/log/src/lib.rs:42` still reads "An input context boundary (paragraph end for import-log)". The only other `tacitype|sekkai|import-log` hit in `crates scripts nix flake.nix README.md docs` is `README.md:5` "fluentim は以前 sekkai という名前でした。" (a deliberate former-name note).
- **Source**: `grep -rn "import-log\|tacitype\|sekkai" crates scripts nix flake.nix README.md docs`
- **Confidence**: high
- **Why it matters here**: Known leftover; unchanged since M003 start. A "no tacitype trace" criterion would need to exclude the README former-name line explicitly.

## Finding: Input state machine is one 2145-line file

- **Claim**: `crates/input/src/lib.rs` is 2145 lines (2112 before M003), about 12% of the Rust source, and holds the whole `InputMachine` including `render`; 24 behaviour test files exercise it.
- **Source**: `wc -l crates/input/src/lib.rs`; `ls crates/input/tests | wc -l` → 25 (incl. `support/`)
- **Confidence**: high
- **Why it matters here**: Any two input-behaviour tasks will share this file, so same-wave parallelism is effectively impossible for input work.

## Finding: Display change made most input tests assert preedit text with brackets

- **Claim**: M003 edited 17 existing test files to the new preedit form (e.g. `comma.rs`, `flush_rule.rs`, `keys.rs`, `period.rs`, `english_hold.rs`) plus `crates/fcitx5/tests/worker.rs`; held-out edge E6 (`pending_display.rs:366-381`) pins that a surface itself containing 〔/〕 is committed as given while the display adds only the outer pair.
- **Source**: `git diff --stat 08441d3 HEAD -- crates`; `crates/input/tests/pending_display.rs:366-381`
- **Confidence**: high
- **Why it matters here**: Any future change to the display, spans, or preedit length touches many test expectations at once; a planner should budget for broad test churn and keep the preedit/commit-equality invariant (archived M003 SC3) and the 4000-byte limit (`PREEDIT_MAX_BYTES`, `lib.rs:218`) in mind.

## Finding: No CI; all gates are local scripts

- **Claim**: No `.github/workflows/`; verification is `cargo test`, `scripts/check-privacy.sh` (needs devShell and a clean tree in strict mode), `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, `scripts/tests/check-privacy-test.sh`, and `crates/fcitx5/tests/run-dbus-harness.sh`.
- **Source**: `ls .github` → ISSUE_TEMPLATE, PULL_REQUEST_TEMPLATE, pull_request_template.md; `ls scripts`
- **Confidence**: high
- **Why it matters here**: Every success criterion must name a local command; nothing guards `main` between milestones.

## Finding: Privacy check is coupled to the pipeline layout

- **Claim**: `scripts/check-privacy.sh` bans tracked `*.jsonl` and similar data files except the pipeline's active and archived `build/verify-ledger.jsonl`; `.project/LESSONS.md` records that M001 shipped blocked because task Verifies used `CHECK_PRIVACY_SCOPE=generated`. Three archived ledgers now exist (`.project/archive/00{1,2,3}-*/build/verify-ledger.jsonl`) and strict mode passes at HEAD.
- **Source**: `scripts/check-privacy.sh`; `.project/LESSONS.md`; strict run above
- **Confidence**: high
- **Why it matters here**: Any milestone touching pipeline artifact layout or tracked data files must run the strict privacy check in a task Verify.

## Finding: Model-dependent and live-addon behaviour is outside `cargo test`

- **Claim**: 4 tests are `#[ignore = "needs assets"]` (`crates/rule/tests/engine_model.rs:10`, `crates/rule/tests/english_model.rs:92,108,135`); end-to-end addon behaviour is only checked by `crates/fcitx5/tests/dbus_harness.py` (1290 lines, needs the Nix-built addon and a session bus).
- **Source**: `grep -rn '#\[ignore' crates`; test run above
- **Confidence**: high
- **Why it matters here**: A green `cargo test` does not prove conversion quality or what the user sees in fcitx5; surface criteria need the harness or `docs/walkthrough.md`.

## Apparent intent

- fluentim is becoming a standalone Linux-only (fcitx5) Japanese implicit-commit IME forked from sweet-ime, now iterating on user-visible input behaviour after identity cleanup — inference from M003 being a preedit-display change following M001/M002 rename/tooling work.
- The local JSONL input log with a `parse_line` read-back API suggests planned offline analysis tooling (the former `import-log` role) — inference from `crates/log/src/lib.rs` header and line 42.

## Open questions for define

- What is M004's goal: further input/display behaviour, conversion quality (model/eval work), the comment cleanup (tacitype ids plus the new GSD Path SC/E/N ids, `import-log`), the deferred `sweet-*` → `fluentim-*` rename, CI, or something else?
- Should code comments cite pipeline criterion ids at all? If yes, should they name the milestone (e.g. `M003 SC2`) to avoid collisions across milestones?
- Should `sweet-*` crate/ABI/`SWEET_*` env-var names stay permanently as upstream provenance, or is renaming in scope (with env-var aliases for compatibility)?
- Is adding CI (cargo test plus privacy/provenance checks) wanted, or are local gates intentional?

## Blocked areas

- Nix package build, `scripts/check-nix-output.sh`, D-Bus harness — not run (need full `nix build` with large fetched assets and a live fcitx5/D-Bus session); archived M003 records the harness passing at ship, not re-verified here.
- Model-dependent tests (4 ignored, "needs assets") — not run; assets are not in the repo.
