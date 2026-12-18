# Evidence — codebase

Repo root: /home/yuta/Documents/fluentim
Scanned: 2026-12-18
Checks run: static only, at sidecar revision 27e83534d532a5ed3a963da5ff8430bd7e6653af (`git rev-parse HEAD` → 27e8353…, clean). `which cargo rustc cmake x86_64-w64-mingw32-gcc` → none on PATH outside `nix develop`; no build, test, or Nix evaluation was run (brief: prefer static evidence). Read-only inspection of the vendored mitsume-engine crates at /home/yuta/Documents/fluentim/target/nix-mitsume/vendor (Nix-store symlink created by the devShell hook): `build.rs`, `cpp/CMakeLists.txt`, `Cargo.toml` of mitsume-ggml-0.1.0 and mitsume-core-0.1.0. `grep -c '#[test]' -r crates` → 506 test functions across 79 files under `crates/*/tests/`.

## Map

- **Stack**: Rust 2024 edition, Cargo workspace resolver 3, 7 members (Cargo.toml:1-3): `fluentim-rule`, `fluentim-input`, `fluentim-log`, `fluentim-paths`, `fluentim-mitsume`, `fluentim-fcitx5`, `fluentim-eval`. C++20 fcitx5 frontend (crates/fcitx5/cpp/engine.cpp, 391 lines) built by CMake ≥3.16 against Fcitx5Core ≥5.0.0 (crates/fcitx5/CMakeLists.txt). Converter: pinned git dep `mitsume-ggml`/`mitsume-core` at sizumita/mitsume-engine rev 2eb50237… (crates/mitsume/Cargo.toml:19-20) with ggml-org/ggml 4b326040… as a submodule, built by mitsume-ggml's `build.rs` via CMake into static libs. Nix flake pinned to nixpkgs 0dc498bf… (flake.nix:4), systems = `[ "x86_64-linux" ]` only (flake.nix:10). Model bundle mitsume-v1-nano rev 43996932… fetched as 4 fixed-output files from Hugging Face (nix/mitsume.nix:29-36). Third-party crate deps are small: anyhow, regex, serde, serde_json, libc.
- **Entry points**: (1) `fluentim.so` fcitx5 addon module = `cpp/engine.cpp` linked with `libfluentim_fcitx5.a` (staticlib) through the C ABI in crates/fcitx5/cpp/fluentim.h (≈24 `fluentim_*` functions, crates/fcitx5/src/ffi.rs). (2) `fluentim-eval` binary (crates/eval/src/main.rs) and `fluentim-mitsume-probe` (crates/eval/src/bin/). (3) Nix outputs `.#fluentim` (default), `.#eval`, `.#eval-data`, `.#mitsume-v1-nano`, `.#mitsume-english-dat`, `apps.eval`, `overlays.default`, `devShells.default` (flake.nix).
- **Architecture**: Layered crates: `rule` (pure decision rule + `Judge` trait seam, no I/O; crates/rule/src/lib.rs:33) ← `input` (implicit-commit state machine `InputMachine`, own `Key` enum, no I/O; crates/input/src/lib.rs:34, :236) ← `mitsume` (wraps pinned engine as `ImeJudge`; `learn.rs` keeps histories in memory, reads/writes no file) ← `fcitx5` (C ABI, X-keysym table, config.txt parsing, one shared `JudgeWorker` std::thread, input-log gate, learning tracker) → C++ `engine.cpp` (fcitx5 `InputMethodEngineV2`, candidate list via fcitx classicui, worker notify marshalled to the main loop with `fcitx::EventDispatcher::schedule`, engine.cpp:6,214). `log` is the only crate that writes files (input log JSONL and `LearnStore`); `paths` resolves XDG config/data dirs read-only. Flow: fcitx key event → `fluentim_process_key(sym, unicode, mods)` → `keysym::translate` → `InputMachine` → judge ticket submitted to worker thread → notify callback on worker thread → C++ schedules `fluentim_apply_live` on main thread → C++ reads preedit/commit/candidates via getters.
- **Conventions**: Module-level `//!` doc comments state contracts and invariants (each crate root documents what it may and may not do: I/O bans, write ownership). Errors: `anyhow::Result` in judge/engine seams; product code never panics across the C ABI (`guard` = `catch_unwind`, ffi.rs:13); file failures warn once to stderr and never change returned state (log/src/writer.rs:76-93). Tests are integration tests in `crates/*/tests/*.rs` with mock `Judge` impls; a Python D-Bus harness drives a private fcitx5 (crates/fcitx5/tests/dbus_harness.py, run-dbus-harness.sh). Commit style: pipeline subjects (`T00N: …`, `build: …`, `ship: M00N — slug`, `integrate: …`) and Japanese descriptive subjects scoped by area (`fcitx5: …`, `docs: …`, `router: …`). User-facing stderr messages and docs are in Japanese; code identifiers and comments in English. Charter/INTENT IDs (C1, E10, SC7, N9) are cited in comments.
- **Maturity**: Shipped 10 milestones (tags milestone/001…010, plus legacy tacitype-* tags). Product runs as a Linux fcitx5 addon; 506 `#[test]` functions in 79 test files (input 29 files, eval 22, fcitx5 8 incl. D-Bus harness, mitsume 7, rule 6, log 4, paths 1). No CI workflow: `.github/` holds only issue/PR templates; Nix derivations set `doCheck = false` (nix/eval.nix:49, nix/mitsume.nix:117) and the CMake-driven `.#fluentim` runs no cargo tests. Verification scripts in scripts/ (check-inference-libs.sh, check-nix-output.sh, check-privacy.sh, check-provenance.sh) are ELF/Nix-closure specific.
- **Recent activity**: 272 commits. Since 2026-12-10 the changed paths cluster in .project/ (pipeline artifacts, now removed from tree), crates/eval (210 file-touches), crates/fcitx5 (78), crates/rule (45), crates/input (32), crates/mitsume (22). Last product commits on 2026-12-18: local learning (638e4aa, PR #5), input log default off (5a7672c, PR #2), README split (8a4b278), M010 marginal-cutoff ship/integrate (dc1b8fc/95e1867). HEAD 8c983b6/27e8353 removed the finished program's `.project/` from the tree.

## Finding: Platform-neutral core is rule + input + (mostly) mitsume

- **Claim**: `fluentim-rule` and `fluentim-input` contain no `std::fs`, `std::env`, `std::process`, `std::os`, or `libc` use; `fluentim-mitsume` uses only `std::fs::read_to_string` (ime.rs:147, bundle config.json), `std::env::var_os` (lib.rs:152), and `std::thread::available_parallelism` (lib.rs:46). Its only `cfg` is `target_arch = "x86_64"` for ggml CPU-feature FFI (lib.rs:51-80).
- **Source**: `grep -rln "std::fs\|std::env\|std::process\|std::os" crates/input/src crates/rule/src crates/mitsume/src` → only crates/mitsume/src/lib.rs and ime.rs; crates/rule/src/lib.rs:33 and crates/input/src/lib.rs:34 state "no file, network or process I/O".
- **Confidence**: high
- **Why it matters here**: These three crates (the input machine, the rule, the Mitsume judge with local learning in memory) are the reusable core for a TSF frontend; the port surface is concentrated in fcitx5, log, paths, eval, and the native build.

## Finding: fluentim-log does not compile for a Windows target as written

- **Claim**: crates/log/src/writer.rs unconditionally imports `std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}` (line 7), enforces POSIX modes 0700/0600 (`mode & 0o077 == 0`, lines 99-101, 108-118, 141-149), and uses `libc::time_t`/`libc::localtime_r` plus an `extern "C" safe fn tzset()` for the local-date file name (lines 252-275). Both the input log `Writer` and local learning's `LearnStore` live in this file; there is no `cfg(unix)`/`cfg(windows)` anywhere in `crates/`.
- **Source**: crates/log/src/writer.rs:7, :99, :108-118, :141-149, :252-275; `grep -rn "cfg(unix\|cfg(windows\|cfg(target_os" crates --include=*.rs` → no hits outside mitsume's target_arch.
- **Confidence**: high
- **Why it matters here**: Local learning persistence (wanted by the owner) depends on `LearnStore`; a Windows build needs a platform split for permissions/ACL semantics, atomic replace (`std::fs::rename` over an existing file), and local-time computation. The privacy rule "never write into a dir open to group/others" has no direct Windows equivalent.

## Finding: All per-user paths are XDG/HOME-only

- **Claim**: `fluentim-paths` reads only `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `HOME` (paths/src/lib.rs:1-7, 26-50; crate description "XDG base directories", Linux only). `fluentim-log` reads only `XDG_STATE_HOME`/`HOME` for `…/fluentim/log` and `…/fluentim/learn` (log/src/paths.rs:1-27). Bundle lookup is `FLUENTIM_MITSUME`, compile-time `FLUENTIM_DATADIR`, user data dir, then `XDG_DATA_DIRS` split on `:` with default `/usr/local/share:/usr/share` (fcitx5/src/lib.rs:102-119). Log/learn writes are refused when any ancestor has a `.git` entry (log/src/paths.rs:31-45).
- **Source**: files/lines above.
- **Confidence**: high
- **Why it matters here**: On Windows, `HOME` is normally unset, so every path function returns `None` → no config, no bundle found via user dirs, and no log/learn writes; the `:` separator also conflicts with drive letters. Windows needs %APPDATA%/%LOCALAPPDATA%/install-dir resolution.

## Finding: fluentim-fcitx5 mixes portable logic with fcitx/X11-specific contracts

- **Claim**: The crate holds portable pieces (config.txt parser `config.rs`, `JudgeWorker` on std threads/Condvar `worker.rs`, learning `Tracker` `learning.rs`, recording gate `logging.rs`, the C ABI) alongside fcitx/X-specific ones: X keysym constants and table (`keysym.rs:20-27`, e.g. Muhenkan 0xff22, Henkan 0xff23); fcitx `CapabilityFlag` bit values for password/terminal/sensitive/disable (`logging.rs:24-33`); `log_xim` key and XIM-frontend gating; default log-exclude list of Linux terminal app ids (`config.rs:147-160`: foot, kitty, konsole, org.gnome.terminal…); `ContextInfo` mirrors `InputContext::program()/frontendName()/capabilityFlags()`. `fluentim-eval` depends on `fluentim-fcitx5` for `Settings`, thresholds, and `Converter` (eval/Cargo.toml; eval/src/cli.rs:99-117).
- **Source**: files/lines above.
- **Confidence**: high
- **Why it matters here**: A TSF frontend would either reuse this crate's C ABI (with VK→keysym translation and capability remapping on the C++ side) or extract the portable parts into a shared crate; eval's dependency on the fcitx5 crate couples it to that choice. The notify-on-worker-thread + main-thread `apply_live` pattern maps to TSF's need to edit the document only inside an edit session on the UI thread.

## Finding: mitsume-ggml's build.rs has no Windows link branch and no cross-compile wiring

- **Claim**: The pinned mitsume-ggml `build.rs` invokes host `cmake -S cpp -B OUT_DIR/cmake_build -DCMAKE_BUILD_TYPE=Release` (+ Ninja if found) with no `CMAKE_TOOLCHAIN_FILE`, `CMAKE_SYSTEM_NAME`, or compiler arguments; link lines for the C++ runtime are emitted only for `target_os == "macos"` (c++, Accelerate) and `"linux"` (stdc++, m, pthread) — nothing for `windows`. Its library search covers both `lib*.a` and MSVC `Release/*.lib` layouts. Its CMakeLists forces `GGML_NATIVE ON`, `GGML_OPENMP OFF`, static ggml, and `-O3` only `if(NOT MSVC)`. The crate declares `crate-type = ["rlib","staticlib","cdylib"]` and depends on `libc`, `memmap2`.
- **Source**: /home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/build.rs (cmake invocation; `if target_os == "macos" … else if target_os == "linux"` at end), cpp/CMakeLists.txt (GGML_NATIVE/OPENMP lines), Cargo.toml.
- **Confidence**: high for what the file contains; medium for the consequence (cross-build via mingw would need CMake to pick up the cross compiler from env/toolchain, and libstdc++/winpthread linkage supplied by the fluentim side).
- **Why it matters here**: The settled "cross-build from Linux Nix" path runs through this upstream build script that the project pins and does not modify ("no port", memory ruling 2026-12-16). Any fix is either env/toolchain injection from Nix or a patch to the vendored crate — an open decision.

## Finding: ggml CPU level is fixed by Nix CFLAGS, not by the build host

- **Claim**: Because mitsume-ggml forces `GGML_NATIVE`, whose `-march=native` the Nix cc-wrapper strips, nix/mitsume.nix sets `NIX_CFLAGS_COMPILE = "-mavx -mavx2 -mfma -mf16c"` (ggmlBuild.cflags, lines ~95-107) for `.#fluentim`, `.#eval`, and the devShell (with `NIX_ENFORCE_NO_NATIVE=1`, flake.nix devShell). The ggml tree is placed at `$NIX_BUILD_TOP/third_party/ggml` via symlink because mitsume-ggml's CMake looks for `<crate>/cpp/../../../third_party/ggml` (nix/mitsume.nix `linkGgml`; nix/package.nix `preConfigure`). The devShell uses `.cargo/config.toml` source replacement → `target/nix-mitsume/vendor` symlink created by the shellHook (flake.nix devShell; .cargo/config.toml).
- **Source**: nix/mitsume.nix, nix/package.nix:96-104, flake.nix devShells, .cargo/config.toml.
- **Confidence**: high
- **Why it matters here**: A mingw/clang cross toolchain from Nix does not necessarily honour `NIX_CFLAGS_COMPILE` the same way, and `GGML_NATIVE` on a cross build behaves differently (no `-march=native` probe of the target). The AVX2/FMA/F16C minimum is a current product requirement that a Windows build must decide on explicitly. The third_party/ggml path trick must be replicated for any cross derivation.

## Finding: Nix packaging is Linux/fcitx5-only end to end

- **Claim**: `.#fluentim` is a `stdenv.mkDerivation` with `cmakeDir = "../crates/fcitx5"`, `buildInputs = [ fcitx5 ]`, `patchelf` RPATH surgery and `remove-references-to` on `lib/fcitx5/fluentim.so`, `meta.platforms = lib.platforms.linux` (nix/package.nix:89-157). The addon CMake links `Fcitx5::Core`, `stdc++ m`, `${CMAKE_DL_LIBS}` and uses GNU ld options `--exclude-libs,ALL` / `--as-needed` (crates/fcitx5/CMakeLists.txt:37-41). CMake drives `cargo build --release --locked -p fluentim-fcitx5` as a custom target (CMakeLists.txt:24-31). The flake has no Windows or cross outputs and only `x86_64-linux` systems.
- **Source**: nix/package.nix, crates/fcitx5/CMakeLists.txt, flake.nix:10.
- **Confidence**: high
- **Why it matters here**: Nothing in the existing build is reusable as-is for a TSF DLL beyond `nix/mitsume.nix`'s source/bundle pins and license-notice assembly; a new derivation (pkgsCross.mingwW64 or clang-cl/xwin style) is greenfield.

## Finding: Remaining Linux-only code in eval and scripts

- **Claim**: `fluentim-eval` uses `libc::sched_getaffinity`/`sched_setaffinity`/`cpu_set_t` for latency pinning (crates/eval/src/latency.rs:24-43). scripts/check-inference-libs.sh checks the Nix closure and ELF symbols with `nm`/`nm -D` on `lib/fcitx5/fluentim.so`; the D-Bus harness needs fcitx5, dbus-run-session, dbus-python, PyGObject (crates/fcitx5/tests/run-dbus-harness.sh:14-25).
- **Source**: files/lines above.
- **Confidence**: high
- **Why it matters here**: Eval and the absence/privacy checks cannot be run against a Windows artifact unchanged; they can keep running on Linux if eval stays Linux-hosted. Surface-level (end-to-end) verification of a TSF IME has no existing harness equivalent to the D-Bus harness.

## Finding: Local learning is engine-history based and file-free outside fluentim-log

- **Claim**: `crates/mitsume/src/learn.rs` keeps commits in `mitsume_core::history::History` and `input_history::InputHistory`, exposes TSV snapshots (`history.tsv`, `input-history.tsv`) and touches no files (learn.rs:1-30). fcitx5 loads them once at judge construction via `LearnStore::at_default()` and saves on the worker thread after a quiet moment (fcitx5/src/lib.rs:24-31, 152-176; worker.rs:242-282). Learning is gated like the input log with `learn` (default on) in place of `log` (fcitx5/src/learning.rs:1-18).
- **Source**: files/lines above.
- **Confidence**: high
- **Why it matters here**: The learning logic itself ports with the mitsume crate; only storage (`LearnStore` in fluentim-log) and the gate inputs (fcitx capability flags, program names) are platform-bound.

## Finding: Stale comment in .cargo/config.toml

- **Claim**: .cargo/config.toml:1-2 says mitsume-engine is "a git dependency of fluentim-eval only", while crates/fcitx5/Cargo.toml and crates/mitsume/Cargo.toml show the IME embeds it (charter correction 2026-12-16).
- **Source**: .cargo/config.toml:1-5; crates/fcitx5/Cargo.toml (`fluentim-mitsume` dep).
- **Confidence**: high
- **Why it matters here**: Minor; a planner reading the comment would misjudge where the engine is consumed.

## Finding: No CI; verification is local devShell + Nix

- **Claim**: `.github/` contains only ISSUE_TEMPLATE, PULL_REQUEST_TEMPLATE, pull_request_template.md — no workflows. Tests run via cargo inside `nix develop` (cargo is not on PATH outside it).
- **Source**: `ls .github`; `which cargo` → not found outside devShell.
- **Confidence**: high
- **Why it matters here**: A Windows build can only be exercised by cross-compiling on Linux plus some Windows runtime (VM, Wine, or a real machine); there is no existing runner either way.

## Apparent intent

- The project is a single-user, privacy-first, offline Japanese implicit-commit IME whose behaviour lives in Rust crates behind a narrow C ABI, with the frontend kept deliberately thin — based on crates/fcitx5/src/lib.rs:1-54 and the 69-line C ABI header crates/fcitx5/cpp/fluentim.h.
- A Windows port would most naturally reuse rule/input/mitsume unchanged and either reuse the fluentim-fcitx5 C ABI or split it into a frontend-neutral crate — inference from the layering and the eval→fcitx5 dependency.
- The pinned engine is treated as immutable upstream ("embed pinned, no port"), so cross-build fixes are expected in Nix, not in mitsume-engine — inference from nix/mitsume.nix comments and the 2026-12-16 ruling.

## Open questions for define

- Does the Windows program reuse the existing `fluentim-fcitx5` C ABI (keysym translation done in the TSF layer) or extract a frontend-neutral crate (e.g. moving config/worker/learning/gate out of fluentim-fcitx5), and must eval keep depending on it?
- Which Windows per-user locations replace XDG (config.txt, bundle, log, learn), and how is the bundle (≈ model.safetensors + lexicon.dict + english.dat) installed alongside the TSF DLL?
- What replaces the 0700/0600 "never write into group/other-readable places" privacy rule on Windows (ACL check, or accept the per-user profile)? Does the `.git`-ancestor refusal stay?
- Is the input log in scope on Windows (it is default off since 5a7672c), and what replaces fcitx capability flags (password/sensitive) and the Linux terminal exclusion list for gating log and learning?
- Toolchain: mingw-w64 (GNU ABI, libstdc++/winpthread) or clang-cl/MSVC ABI via Nix (needs Windows SDK headers/libs)? TSF COM in-proc server needs a DLL with `DllGetClassObject`/`DllRegisterServer`; which ABI also determines how ggml's C++ is linked given build.rs emits no Windows runtime libs.
- Is patching/overriding the pinned mitsume-ggml build (toolchain env, link libs) acceptable, given "embed pinned, no port"?
- Keep the AVX2/FMA/F16C minimum on Windows, or require a different CPU baseline?
- Architectures: x86_64 only (consistent with aarch64 removal), or also ARM64 Windows?
- How will a TSF surface be verified (real Windows machine, VM, Wine?) — there is no harness analogous to the D-Bus harness.
- Installer/registration (TSF profile + COM registration, per-user vs per-machine) and code signing: in scope?

## Blocked areas

- Build and test execution — no cargo/cmake outside `nix develop`; builds were optional per brief and not run, so test pass/fail status is unverified.
- mitsume-core/mitsume-ggml internals beyond build.rs, CMakeLists, and Cargo.toml (e.g. Windows behaviour of memmap2 file mapping, path handling in `GgmlRuntime::open`) were not inspected in depth.
- ggml's own Windows/mingw CMake behaviour at the pinned revision was not inspected.
