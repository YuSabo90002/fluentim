# Evidence — capability-map

Dimension: capability-map
Questions assigned: Shared-crate split: reuse the fluentim-fcitx5 C ABI from the TSF layer or extract a frontend-neutral crate; what `fluentim-eval` keeps depending on.

<!-- Sources: repository files at HEAD 27e8353 on gsd-path/M001, opened read-only on 2026-12-18. No build, test or Nix evaluation was run. Line numbers are file lines. -->

## Finding: The fcitx5 crate's judge worker is already frontend-neutral

- **Claim**: `crates/fcitx5/src/worker.rs` depends only on `std`, `fluentim_input::JudgeTicket` and `fluentim_rule::{Commit, Judge, Learned, Response}` (worker.rs:31-37). It has no fcitx, X11 or file I/O references. `JudgeWorker` (worker.rs:98) is generic over any `Judge + Send` (worker.rs:105, :110) and runs on `std::thread` (worker.rs:114, :159).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/worker.rs:1-37, :98-211
- **Confidence**: high
- **Why it matters here**: Charter "Shared core" names the judge worker. It can move to a neutral crate unchanged, or be reused in place.

## Finding: config.txt parsing is a pure function and the location is the only platform-specific part

- **Claim**: `parse_config` is documented as a pure function from text to settings and warnings that reads no file (config.rs:7-8, :451). `Settings` (config.rs:233) holds `input`, `converter`, `learn` (default true, config.rs:239, :270) and `log: LogSettings`. The file is read in `lib.rs` `read_settings` (lib.rs:303-312) from `fluentim_paths::config_file()` (lib.rs:399-400). The module doc names the location as `$XDG_CONFIG_HOME/fluentim/config.txt` (config.rs:1).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/config.rs:1-46, :233-290, :451; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:303-312, :396-424
- **Confidence**: high
- **Why it matters here**: Charter "Windows features" asks for config.txt with the same keys at `%APPDATA%\fluentim\config.txt`. The parser can be reused as is. Only the path resolver needs a Windows branch.

## Finding: The sensitive-field gate is coded against fcitx capability bit positions and Linux app names

- **Claim**: `logging.rs` defines `CAP_PASSWORD = 1<<3`, `CAP_TERMINAL = 1<<32`, `CAP_SENSITIVE = 1<<36` and `CAP_DISABLE = 1<<40` as `fcitx::CapabilityFlag` values (logging.rs:24-33). `ContextInfo` carries the fcitx `program()`, `frontendName()` and `capabilityFlags()` (logging.rs:35-44). `should_record` rejects `frontend == "xim"` (logging.rs:58-72). `is_excluded` takes the basename after the last `/` only (logging.rs:48-55). `DEFAULT_LOG_EXCLUDE` lists Linux terminal and password-manager names such as `foot`, `kitty`, `keepassxc` and `seahorse` (config.rs:147-193). Learning reuses this gate with `learn` in place of `log` (config.rs:276-278; learning.rs:3-8).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/logging.rs:1-72; /home/yuta/Documents/fluentim/crates/fcitx5/src/config.rs:144-193, :274-279; /home/yuta/Documents/fluentim/crates/fcitx5/src/learning.rs:1-18
- **Confidence**: high
- **Why it matters here**: Charter "Windows features" and SC3 require a TSF-driven sensitive gate and a Windows default exclusion list. The gate logic is neutral. Its inputs are not: the fcitx bit layout, the `/` basename split (Windows paths use `\` and `.exe`) and the Linux-only list. A TSF layer would need either a neutral flag enum or to fabricate fcitx bits.

## Finding: The learning tracker is frontend-neutral; persistence goes through fluentim-log

- **Claim**: `learning::Tracker` uses only `fluentim_input::LogEvent` and `fluentim_rule::{Commit, CommitPiece}` (learning.rs:20-21, :25-74). The judge loads saved histories through `LearnStore::at_default()` (lib.rs:160-170). A saver closure on the worker thread calls `store.save` (lib.rs:173-181). `fluentim_mitsume::learn` touches no files and exchanges TSV text with the caller (crates/mitsume/src/learn.rs:12-15).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/learning.rs:1-75; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:157-181; /home/yuta/Documents/fluentim/crates/mitsume/src/learn.rs:1-15
- **Confidence**: high
- **Why it matters here**: Charter "Shared core" and SC2 (learning survives a restart on Windows). The tracker and the engine-side learning move or are reused without change. The Windows blocker is in fluentim-log's writer (next finding).

## Finding: fluentim-log does not compile for Windows as written

- **Claim**: `writer.rs` imports `std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}` (writer.rs:7). It creates directories 0700 and files 0600 and refuses group- or other-readable modes (writer.rs:100-101, :111, :115-117, :142, :231, :240). It names daily files with `libc::localtime_r` plus an `extern "C" tzset` (writer.rs:254-271). `LearnStore` lives in the same file, so the learn store is also blocked on Windows. Paths come only from `XDG_STATE_HOME`/`HOME` (log/src/paths.rs:9-27). The `.git`-ancestor refusal is in paths.rs:29-45 and is portable std code.
- **Source**: /home/yuta/Documents/fluentim/crates/log/src/writer.rs:1-30, :95-150, :180-275; /home/yuta/Documents/fluentim/crates/log/src/paths.rs:1-45; /home/yuta/Documents/fluentim/crates/log/Cargo.toml:12
- **Confidence**: high
- **Why it matters here**: Charter "Shared core" says fluentim-log's file writing must work on both systems with a Windows replacement for the 0700/0600 rule and XDG paths. This is mandatory work. It blocks any Windows link of the learn store, whichever split option is chosen.

## Finding: fluentim-paths and the bundle lookup are XDG/Unix-only

- **Claim**: `fluentim-paths` reads only `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `HOME` (paths/src/lib.rs:1-7, :28-49). `mitsume_paths` in the fcitx5 crate splits `XDG_DATA_DIRS` on `:` with a default of `/usr/local/share:/usr/share` (lib.rs:103-119). On Windows, `:` splitting would break drive-letter paths. The crate also bakes `FLUENTIM_DATADIR` in at compile time (lib.rs:108).
- **Source**: /home/yuta/Documents/fluentim/crates/paths/src/lib.rs:1-55; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:100-119
- **Confidence**: high
- **Why it matters here**: Charter "Windows features" (%LOCALAPPDATA%, %APPDATA%) and "Installer" (the model bundle installed beside the DLL). Bundle discovery and per-user paths need Windows branches. Bundle lookup currently sits in fluentim-fcitx5 `lib.rs`, not in a neutral crate.

## Finding: Key translation is X-keysym specific and lives in the fcitx5 crate

- **Claim**: `keysym::translate(sym, unicode, mods, active)` maps X keysym values to `fluentim_input::Key`, for example `0xff51` to Left, `0xff22` Muhenkan, `0xff23` Henkan_Mode, `0xff21/28/29/2a` Kanji/Zenkaku/Hankaku and Ctrl+J/K (keysym.rs:20-74). The machine-side `Key` enum is neutral: `Char`, `Space`, `Enter`, `Backspace`, `Convert`, `Approve`, arrows, `Escape` and `Move` (crates/input/src/lib.rs:235-252). The C++ frontend passes the raw fcitx keysym and unicode (engine.cpp:139-154). `keysym` is a private module (lib.rs:67) re-exported as `translate`/`Input` (lib.rs:78).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/src/keysym.rs:1-74; /home/yuta/Documents/fluentim/crates/input/src/lib.rs:235-252; /home/yuta/Documents/fluentim/crates/fcitx5/cpp/engine.cpp:135-154
- **Confidence**: high
- **Why it matters here**: Charter "TSF frontend" requires the same keys as the fcitx5 version. Under C ABI reuse, the TSF layer must translate Windows VK codes to X keysyms first. A neutral crate could instead take `Key` or an `Input` directly, with a separate VK table.

## Finding: The C ABI is about 24 functions plus a per-context object that bundles every neutral piece

- **Claim**: The header declares init, context new/free/set_notify, process_key, apply_live, select_candidate, commit_all, reset, is_active, is_open, set_open, set_left_context (ignored), set_info, focus_out, click, and getters for commit, preedit text/caret/spans, candidate count/item/cursor/aux (fluentim.h:31-65). `FluentimContext` owns the machine, open flag, live result, snapshot, config stamp, `ContextInfo`, recorder, learner gate and tracker (lib.rs:232-250). `process_key` runs the config reload, translate, handle, snapshot, log/learn and judgment request (lib.rs:426-454). Strings are UTF-8 `CString`s with byte offsets for caret and spans (lib.rs:524-553; ffi.rs:218-254). The notify callback runs on the worker thread, and the frontend must marshal it to its UI thread before `fluentim_apply_live` (lib.rs:8-13; ffi.rs:44-59; engine.cpp:6, :214).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/cpp/fluentim.h:1-69; /home/yuta/Documents/fluentim/crates/fcitx5/src/ffi.rs:1-296; /home/yuta/Documents/fluentim/crates/fcitx5/src/lib.rs:1-53, :203-575; /home/yuta/Documents/fluentim/crates/fcitx5/cpp/engine.cpp:1-10, :205-230
- **Confidence**: high
- **Why it matters here**: Charter "TSF frontend" and "Shared core". The whole session logic is already behind a frontend-agnostic surface, apart from the keysym and capability inputs. A TSF layer would get UTF-8 byte offsets and must convert them to UTF-16 for TSF ranges, whichever option is chosen.

## Finding: The crate is built as staticlib+rlib and linked by CMake into an fcitx module

- **Claim**: `crate-type = ["staticlib", "rlib"]` (crates/fcitx5/Cargo.toml:9). CMake runs `cargo build -p fluentim-fcitx5` and links `libfluentim_fcitx5.a` with `Fcitx5::Core`, `stdc++`, `m`, Threads and dl, using `--exclude-libs,ALL` (crates/fcitx5/CMakeLists.txt:10-50). The crate itself has no fcitx5 Rust dependency (crates/fcitx5/Cargo.toml:11-19).
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/Cargo.toml:1-23; /home/yuta/Documents/fluentim/crates/fcitx5/CMakeLists.txt:1-55
- **Confidence**: high
- **Why it matters here**: Charter "Windows build". The Rust side carries no fcitx link dependency, so in principle it can cross-compile to a Windows staticlib for a C++ TSF DLL. The blockers are fluentim-log (Unix APIs) and the mitsume-ggml build. A Rust TSF DLL would need a `cdylib` crate. Depending on fluentim-fcitx5 as an rlib would also carry its `#[no_mangle]` `fluentim_*` exports into that DLL.

## Finding: fluentim-eval depends on fluentim-fcitx5 only for config.rs items

- **Claim**: eval's manifest depends on `fluentim-fcitx5` (crates/eval/Cargo.toml:25). Every use in `crates/eval/src` is in cli.rs: `Settings::default()`, `MITSUME_THRESHOLD_NATS`, `MITSUME_STRONG_NATS`, `PREVIOUS_*_NATS`, `Converter` and `converter_thresholds` (cli.rs:99-138, :704). The tests (ablation.rs, cutoff_marginal.rs, marginal_cli.rs, sweep.rs, hold_sweep.rs, replay.rs) use only `Settings::default()`, `MITSUME_*_NATS` and `config::MARGINAL_RHO`. No eval code uses the C ABI, worker, logging, learning or keysym.
- **Source**: /home/yuta/Documents/fluentim/crates/eval/Cargo.toml:16-30; /home/yuta/Documents/fluentim/crates/eval/src/cli.rs:99-138, :704; /home/yuta/Documents/fluentim/crates/eval/tests/marginal_cli.rs:31-63; /home/yuta/Documents/fluentim/crates/eval/tests/hold_sweep.rs:44, :108; /home/yuta/Documents/fluentim/crates/eval/tests/replay.rs:18
- **Confidence**: high
- **Why it matters here**: The assigned question. If config.rs moves to a neutral crate, eval can depend on that crate. eval can also keep depending on fluentim-fcitx5 unchanged, because lib.rs:72-75 already re-exports these names and could re-export from the new crate. Either way the change touches only `Settings` and constant paths.

## Finding: fluentim-eval is itself Linux-only

- **Claim**: `latency.rs` calls `libc::sched_getaffinity`/`sched_setaffinity`/`cpu_set_t` without a `cfg` gate (eval/src/latency.rs:20-45). The only `cfg(` in eval/src is a `#[cfg(test)]` (mitsume.rs:103). `fluentim-mitsume-probe` already converts a fixed list of readings and prints candidates deterministically (eval/src/bin/fluentim-mitsume-probe.rs:1-25).
- **Source**: /home/yuta/Documents/fluentim/crates/eval/src/latency.rs:15-45; /home/yuta/Documents/fluentim/crates/eval/src/bin/fluentim-mitsume-probe.rs:1-25
- **Confidence**: high
- **Why it matters here**: SC6 (same candidates on Windows as on Linux for a fixed list of readings). The probe's reading list is a ready seed. Running it on Windows needs either a cfg gate in eval or a small probe outside eval that depends only on fluentim-mitsume. eval does not have to build for Windows otherwise.

## Finding: The fcitx5 crate's tests address the neutral modules by their current paths

- **Claim**: `crates/fcitx5/tests/` holds config_txt.rs (31 tests, 15 `fluentim_fcitx5::` references), keysym.rs (9), learning.rs (6), log_gate.rs (9), log_recorder.rs (14) and worker.rs (10), plus dbus_harness.py and run-dbus-harness.sh. They reference `fluentim_fcitx5::config`, `::logging`, `::learning`, `::worker` and `converter_thresholds`.
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/tests/ (directory listing and grep of `fluentim_fcitx5::` and `#[test]`)
- **Confidence**: high
- **Why it matters here**: Charter veto "Breaking the Linux fcitx5 version" and SC4. Extracting a crate means moving about 79 tests or keeping re-exports (`pub use newcrate::{config, logging, learning, worker}`) so they still compile. This is the main regression surface of the split.

## Finding: The privacy check is path-scoped and env-var-whitelisted to XDG names

- **Claim**: `scripts/check-privacy.sh` bans file-writing APIs in `crates/fcitx5/src`, `crates/fcitx5/cpp`, `crates/input/src` and `crates/rule/src` by path (check-privacy.sh:32-37, :378-379). It allows writes only in `crates/log/src/writer.rs` (:44-48, :390-391). It allows only `XDG_STATE_HOME`/`HOME` env reads in `crates/log/src/paths.rs` (:49-51, :409-411), and only `XDG_CONFIG_HOME`/`XDG_DATA_HOME`/`HOME` in `crates/paths/src` (:62-68). It also bans window-creation APIs, listing only GTK/Qt/Wayland/X names (:38-43).
- **Source**: /home/yuta/Documents/fluentim/scripts/check-privacy.sh:1-70, :375-415
- **Confidence**: high
- **Why it matters here**: Charter constraint: privacy checks keep passing and gain Windows equivalents. A new neutral crate path, or a TSF crate, is not covered until the script lists it. Reading `LOCALAPPDATA`/`APPDATA` in paths or log would fail the env-var rule unless the script is amended in the same milestone. The "no own window" rule was not carried into this charter (Corrections 2026-12-18), but the script still enforces it for its listed APIs. It does not list Win32 `CreateWindowEx`.

## Finding: The charter's "learning" shared crate does not exist as a crate

- **Claim**: The workspace members are fcitx5, rule, input, log, eval, mitsume and paths (Cargo.toml:3). Learning is split between `crates/fcitx5/src/learning.rs` (the tracker), `crates/mitsume/src/learn.rs` (the engine histories) and `fluentim_log::LearnStore` (persistence). rule, input and mitsume have no platform-specific dependencies (their Cargo.toml `[dependencies]`). The only `std::os::unix` use in them is a test symlink (crates/mitsume/tests/engine.rs:131).
- **Source**: /home/yuta/Documents/fluentim/Cargo.toml:1-3; /home/yuta/Documents/fluentim/crates/rule/Cargo.toml; /home/yuta/Documents/fluentim/crates/input/Cargo.toml; /home/yuta/Documents/fluentim/crates/mitsume/Cargo.toml; /home/yuta/Documents/fluentim/crates/mitsume/tests/engine.rs:131
- **Confidence**: high
- **Why it matters here**: Charter constraint "Shared crates (rule, input, mitsume, learning) stay platform-neutral". "learning" refers to code inside fluentim-fcitx5 and fluentim-log, not to a standalone crate. The split decision determines where that constraint is enforced.

## Finding: Nix builds only x86_64-linux and the ggml CPU floor is set by one cflags string

- **Claim**: `systems = [ "x86_64-linux" ]` (flake.nix:11). The ggml kernels are fixed by `cflags = "-mavx -mavx2 -mfma -mf16c"` (nix/mitsume.nix:94), injected as `NIX_CFLAGS_COMPILE` in `.#fluentim` (nix/package.nix:125) and the devShell (flake.nix:110-111). `.#fluentim` is a CMake build against fcitx5 (nix/package.nix:102-118). It installs the bundle and licenses under `share/fluentim` (nix/package.nix:126-129). There is no Windows, mingw or crossSystem output.
- **Source**: /home/yuta/Documents/fluentim/flake.nix:1-120; /home/yuta/Documents/fluentim/nix/mitsume.nix:80-117; /home/yuta/Documents/fluentim/nix/package.nix:100-130
- **Confidence**: high
- **Why it matters here**: Charter "Windows build", "Installer" and SC5. The whole cross toolchain, the Windows DLL output and the installer derivation must be built from scratch. Only the cflags, the bundle derivation and the license files can be reused.

## Finding: No TSF, installer or Windows verification code exists; the only harness is fcitx/D-Bus

- **Claim**: The only frontend is `crates/fcitx5/cpp/engine.cpp` (fcitx `InputMethodEngineV2`, classicui `CommonCandidateList`, engine.cpp:300-322). Verification is the Python D-Bus harness (crates/fcitx5/tests/dbus_harness.py, run-dbus-harness.sh) and the Linux scripts in `scripts/`. The repository has no Windows, COM, TSF, MSI or SSH-driven test material.
- **Source**: /home/yuta/Documents/fluentim/crates/fcitx5/cpp/engine.cpp:1-391; /home/yuta/Documents/fluentim/crates/fcitx5/tests/; /home/yuta/Documents/fluentim/scripts/; /home/yuta/Documents/fluentim/crates/ (listing)
- **Confidence**: high
- **Why it matters here**: Charter "TSF frontend", "Installer" and "Windows verification" are greenfield. engine.cpp is the reference for the call sequence a TSF frontend must reproduce: set_info before every key, focus_out/click boundaries, notify→UI-thread→apply_live, and candidate paging.

## Finding: The ruled doc fixes are confined to four existing docs

- **Claim**: The queue rows ruled fix-doc in the charter are 4 (docs/input-log.md), 6 (docs/install.md), 8 (docs/m008-mitsume.md annotation), and 10, 11 and 12 (docs/walkthrough.md). All four files exist under docs/. No Windows documentation exists. Current docs are configuration, evaluation, input-log, install, learning, manual, walkthrough and milestone records.
- **Source**: /home/yuta/Documents/fluentim/.project/research/DOCS-AUDIT.md:665-697; /home/yuta/Documents/fluentim/docs/ (listing)
- **Confidence**: high
- **Why it matters here**: Charter "Documentation" scope and the define ruling that these fixes go into the first milestone. They are Linux-only, small and independent of any Windows capability.

## Capability map (exists vs to build) — summary for the roadmap

| Charter "Full scope: in" area | Exists (evidence) | Must be built |
|---|---|---|
| Shared core | worker.rs (neutral), config.rs parse (pure), learning.rs Tracker (neutral), logging.rs gate logic, LearnStore, `.git` refusal (portable) | Split or relocation out of fluentim-fcitx5; neutral capability/sensitivity input instead of fcitx bits; Windows paths (paths crate, bundle lookup, log/learn dir); Windows replacement for unix-mode checks and `localtime_r`/`tzset` in fluentim-log; privacy-script coverage of new paths/env vars |
| Windows build | mitsume cflags string, bundle derivation, license files | Cross toolchain, Windows target for rule/input/mitsume/log/core, mitsume-ggml build patch in Nix, DLL output |
| TSF frontend | engine.cpp call sequence as reference; C ABI or Rust API surface; `Key` enum | Entire TSF TIP (COM DLL, composition, display attributes, candidate window, VK→Key table, UTF-8→UTF-16 range mapping, UI-thread marshalling of notify) |
| Windows features | learn on by default (config.rs:270), config keys, gate logic | Windows sensitive-field source (InputScope/disabled), Windows default exclusion list, `\`/`.exe`-aware basename, Windows paths |
| Installer | nix/package.nix install layout (bundle + licenses) | Installer derivation, TSF/COM register/unregister |
| Windows verification | D-Bus harness pattern (Linux) | SSH-driven install/typing checks, VM walkthrough |
| Documentation + doc fixes | docs/ files for queue 4, 6, 8, 10-12 | The fix-doc edits; Windows install/use/config/learning/files docs |
| SC6 parity | fluentim-mitsume-probe reading list | A probe that builds on Windows (eval is Linux-only via libc) and a Linux-vs-Windows comparison |

Natural capability boundaries, from the dependency structure above: (a) Linux-only doc fixes, independent; (b) neutral-core extraction plus portable log/paths, provable on Linux by the existing tests and harness; (c) Windows cross-build of the neutral crates and mitsume-ggml, provable with a headless probe for SC6 without any TSF; (d) TSF frontend over (b) and (c); (e) Windows features (gate, paths, learning persistence) on (d); (f) installer and SSH verification, needed for SC1-3 end to end. (b) can ship without (c). (c) can ship without (d). (d) and (e) cannot be observed by a user without some install/registration path, so the minimal registration step may need to travel with (d).

## Assigned questions — answers

- Shared-crate split: reuse the fluentim-fcitx5 C ABI from the TSF layer or extract a frontend-neutral crate; what `fluentim-eval` keeps depending on. → Evidence for both options, no decision. Frontend-neutral today: worker.rs (worker.rs:31-37), config.rs parsing and `Settings` (config.rs:7-8, :233), learning.rs Tracker (learning.rs:20-21), the logging.rs `Recorder`/`should_record` logic apart from its inputs, and the `FluentimContext` session flow (lib.rs:232-575). fcitx/X11/Unix-specific: the keysym.rs X keysym table (keysym.rs:20-74); the `CAP_*` fcitx bit layout and the `"xim"` frontend check (logging.rs:24-33, :65); the `/`-basename exclusion and the Linux `DEFAULT_LOG_EXCLUDE` (logging.rs:48-55; config.rs:147-193); the `XDG_DATA_DIRS` `:` split and compile-time `FLUENTIM_DATADIR` (lib.rs:103-119); the fcitx C++ (engine.cpp); the fluentim-paths XDG resolver (paths/src/lib.rs:28-49); fluentim-log's unix-mode and libc time code (writer.rs:7, :100-142, :254-271). Option A, a C++ TSF layer reusing the C ABI: lowest Rust churn (no moves; the fcitx5 tests are untouched). The TSF C++ must translate VK to X keysym and synthesize fcitx `CAP_*` bits and a frontend name. Windows paths and the log/learn writer still change inside shared crates. The crate keeps the fcitx5 name and fcitx-shaped ABI on Windows, and linking a Rust staticlib plus ggml C++ into a COM DLL raises the ABI and runtime questions assigned to `stack`. Option B, a new neutral Rust crate consumed by a Rust TSF cdylib: worker, config, learning, the gate and the context flow move out of fluentim-fcitx5, which shrinks to keysym, ffi and the fcitx `CAP_*` mapping and re-exports the moved items. The ~79 fcitx5 tests and the check-privacy.sh path lists must follow the move or rely on re-exports (crates/fcitx5/tests; check-privacy.sh:32-37, :378-379). It gives a typed Rust API without the `no_mangle` `fluentim_*` exports leaking into the TSF DLL (crates/fcitx5/Cargo.toml:9; ffi.rs:21-296), but the TSF COM layer must then be written in Rust. Under both options fluentim-log and fluentim-paths need Windows branches, which the charter requires anyway. fluentim-eval uses only config.rs items from fluentim-fcitx5: `Settings::default`, `MITSUME_*_NATS`, `PREVIOUS_*_NATS`, `Converter`, `converter_thresholds` and `config::MARGINAL_RHO` (eval/Cargo.toml:25; cli.rs:99-138, :704; eval tests). It does not use the ABI, worker, gate, learning or keysym, so it can keep depending on fluentim-fcitx5 through re-exports (lib.rs:72-75) or move its dependency to the neutral crate. eval is itself Linux-only through `libc::sched_*` (latency.rs:20-45) and does not constrain the Windows build.

## Dead ends

- No web search was needed. This dimension maps the repository, and every finding cites a file that was opened. External TSF, toolchain and installer facts belong to the domain, stack and similar dimensions.
- Searched `crates/rule`, `crates/input` and `crates/mitsume` for `std::os::unix`, `libc`, `cfg(unix)` and `cfg(target_os`. The only hit was a test-only symlink in crates/mitsume/tests/engine.rs:131, so there is no platform blocker in those crates' product code.
- Searched for an existing standalone learning crate, Windows/COM/TSF/MSI code, or SSH test scripts. None exist.
- Checked whether eval uses the C ABI, worker, logging, learning or keysym. It does not; only config items are used.
