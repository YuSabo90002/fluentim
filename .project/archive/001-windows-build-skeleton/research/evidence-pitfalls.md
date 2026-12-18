# Evidence — pitfalls

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: pitfalls
Questions assigned: How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev.; Windows replacements for XDG paths, the 0700/0600 permission rule and the `.git`-ancestor refusal; Windows behavior of memmap2 and path handling in the pinned engine.; Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks.

## Finding: mitsume-ggml forces GGML_NATIVE ON with CACHE FORCE, so `-DGGML_NATIVE=OFF` cannot switch it off

- **Claim**: The pinned mitsume-ggml `cpp/CMakeLists.txt` runs `set(GGML_NATIVE ON CACHE BOOL "" FORCE)` before `add_subdirectory(third_party/ggml)`, and CMake documents that `set(... CACHE ... FORCE)` overwrites a value given with `-D`; so neither a `-DGGML_NATIVE=OFF` argument nor a toolchain file can turn it off. ggml's own cross-build default (`GGML_NATIVE_DEFAULT OFF` when `CMAKE_CROSSCOMPILING` or `SOURCE_DATE_EPOCH` is set) is also overridden. With GGML_NATIVE ON, ggml's x86 branch for non-MSVC compilers adds only `-march=native` and no `GGML_AVX2`/`GGML_FMA`/`GGML_F16C` definitions; the explicit `-mavx2 -mfma -mf16c` list is emitted only when GGML_NATIVE is OFF.
- **Source**: /home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/cpp/CMakeLists.txt (GGML_NATIVE line); /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/third_party/ggml/CMakeLists.txt:105-166 and src/ggml-cpu/CMakeLists.txt:282-408; https://cmake.org/cmake/help/latest/command/set.html
- **Confidence**: high
- **Why it matters here**: The charter allows patching only build steps in Nix. Getting `GGML_NATIVE OFF` with AVX2/FMA/F16C needs a substituted CMakeLists line (a build-step patch). The other route keeps the Linux trick: let the Nix cc-wrapper strip `-march=native` and add `-mavx -mavx2 -mfma -mf16c` through the wrapper's flags.

## Finding: An unstripped `-march=native` in a cross or VM build produces AVX-512 code that the WinBoat VM cannot catch

- **Claim**: The Nix cc-wrapper drops `-m*=native` only when `NIX_ENFORCE_NO_NATIVE_<role salt>` is 1, and the variables are name-mangled per wrapper role. qemus/qemu v7.48, the base of the pinned `dockur/windows:6.05` image, defaults KVM guests to `CPU_MODEL="host"` with `migratable=no`. This host's CPU (AMD Ryzen 7 9800X3D) reports `avx512f`. ggml's MSVC branch with GGML_NATIVE includes `FindSIMD.cmake`, which probes the build machine.
- **Source**: https://github.com/NixOS/nixpkgs/blob/0dc498bfe49baeb18b0f9891e800b53bb2603193/pkgs/build-support/cc-wrapper/cc-wrapper.sh (lines 128-141) and add-flags.sh; https://github.com/qemus/qemu/blob/v7.48/src/proc.sh (configureKvmCpuModel); https://github.com/dockur/windows/blob/v6.05/Dockerfile (`FROM qemux/qemu:7.48`); `grep avx512f /proc/cpuinfo` on this machine; ggml src/ggml-cpu/CMakeLists.txt:288-292.
- **Confidence**: high
- **Why it matters here**: If `-march=native` leaks into the cross build, or the MSVC fallback builds with GGML_NATIVE on the VM, the DLL can contain AVX-512 code. It passes every VM check but crashes host apps on AVX2-only CPUs, which breaks the charter's AVX2/FMA/F16C floor. `fluentim_mitsume::cpu_features()` (crates/mitsume/src/lib.rs:49-80) reports the compiled-in ggml features and can show this on Windows. The qemus `CPU_FLAGS` variable could mask `avx512f` in the VM.

## Finding: mitsume-ggml's build.rs gives CMake no cross toolchain and emits no Windows runtime libraries

- **Claim**: The pinned build.rs runs host `cmake -S cpp -B OUT_DIR/cmake_build -DCMAKE_BUILD_TYPE=Release` (adding `-G Ninja` when `ninja` is on PATH). It passes no `CMAKE_SYSTEM_NAME`, toolchain file or compiler, and declares `rerun-if-env-changed` only for `MITSUME_GGML_METAL/CUDA/VULKAN`. Its runtime link lines cover only `target_os == "macos"` and `"linux"` (`stdc++`, `m`, `pthread`). CMake ≥3.21 reads a `CMAKE_TOOLCHAIN_FILE` environment variable, but only on the first configure of a new build tree.
- **Source**: /home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/build.rs; https://cmake.org/cmake/help/latest/envvar/CMAKE_TOOLCHAIN_FILE.html
- **Confidence**: high
- **Why it matters here**: Without an environment-injected toolchain file (or CC/CXX) the CMake step silently builds Linux ELF objects during a `--target x86_64-pc-windows-gnu` cargo build. The C++ runtime (libstdc++ plus the thread library) must be linked from the fluentim side or through a build.rs patch. A changed toolchain environment does not trigger a rebuild in a reused OUT_DIR. A fresh Nix build is unaffected; incremental devShell builds are.

## Finding: ggml drops the `lib` prefix on WIN32, but rustc on windows-gnu looks only for `libggml.a`

- **Claim**: ggml's top-level CMakeLists sets `CMAKE_STATIC_LIBRARY_PREFIX ""` when `WIN32`, so a mingw build produces `ggml.a`, `ggml-base.a` and `ggml-cpu.a`. build.rs emits `rustc-link-lib=static=ggml` / `ggml-base` / `ggml-cpu`. rustc's `try_find_native_static_library` tries the target's `(staticlib_prefix, staticlib_suffix)` plus `("lib", ".a")`, and the windows-gnu target spec keeps the default `lib`/`.a`. `ggml.a` therefore matches neither pattern. The parent-scope `mitsume_ggml_bridge` keeps its `lib` prefix.
- **Source**: ggml CMakeLists.txt:78-83 (pinned tree in /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023); https://github.com/rust-lang/rust/blob/master/compiler/rustc_codegen_ssa/src/back/link.rs (`try_find_native_static_library`); https://github.com/rust-lang/rust/blob/master/compiler/rustc_target/src/spec/base/windows_gnu.rs
- **Confidence**: medium
- **Why it matters here**: This is a likely first link failure (`could not find native static library ggml`) of a mingw cross-build. The fix is a build-step patch: drop the prefix override, or symlink `libggml*.a` beside the outputs before linking. Not reproduced by a build; inferred from source.

## Finding: mitsume-ggml's C++ calls `posix_memalign` on every non-MSVC compiler, and mingw-w64 does not provide it

- **Claim**: `cpp/cpu_kernels.hpp` `AlignedVec::resize` uses `_aligned_malloc` under `#if defined(_MSC_VER)` and `posix_memalign` otherwise; `release()` uses `_aligned_free`, else `std::free`. mingw-w64's `stdlib.h`/`malloc.h` declare `__mingw_aligned_malloc`/`_aligned_malloc` but no `posix_memalign`. A code search of the mingw-w64 repository returns no `posix_memalign`. mingw GCC and mingw clang (gnullvm) do not define `_MSC_VER`; clang-cl does.
- **Source**: /home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/cpp/cpu_kernels.hpp:62-89; https://github.com/mingw-w64/mingw-w64/blob/master/mingw-w64-headers/crt/malloc.h (lines 43-48); `gh search code posix_memalign --repo mingw-w64/mingw-w64` → no hits.
- **Confidence**: medium
- **Why it matters here**: A mingw (GNU ABI) build of the pinned bridge likely fails to compile. A `-include` shim that defines `posix_memalign` over `_aligned_malloc` would pair with `std::free` and corrupt the heap. A safe fix touches the bridge's C++ source, which conflicts with the charter's limit of "build steps (build.rs and CMake settings) only; no inference-code change". The clang-cl/MSVC-ABI route avoids this branch. This conflict needs a ruling and should not be averaged.

## Finding: Nix's mingw GCC uses the `mcf` thread model, so libstdc++ threads depend on mcfgthread

- **Claim**: At the pinned nixpkgs, `threads` for MinGW (non-LLVM) is `{ model = "mcf"; package = windows.mcfgthreads; }`, and GCC is configured with `--enable-threads=${threadsCross.model}`. The bridge uses `std::thread`, `std::mutex` and `std::condition_variable` (cpu_kernels.hpp, ggml_common.hpp). mcfgthread is licensed LGPL with the GCC Runtime Library Exception and now supports static linking. Its README says a DLL must call `__cxa_finalize(&__dso_handle)` on `DLL_PROCESS_DETACH` for correct static destructors when it is unloaded with `FreeLibrary`, unless the CRT is patched.
- **Source**: https://github.com/NixOS/nixpkgs/blob/0dc498bfe49baeb18b0f9891e800b53bb2603193/pkgs/top-level/all-packages.nix (lines 6114-6121); pkgs/development/compilers/gcc/common/configure-flags.nix:116-123; pkgs/os-specific/windows/mcfgthreads/default.nix; https://github.com/lhmouse/mcfgthread (README, LICENSE.md)
- **Confidence**: high
- **Why it matters here**: The TSF DLL must carry libstdc++, libgcc and mcfgthread statically, or ship extra DLLs (next finding). The mcfgthread license must be in the installer's third-party notices (charter constraint on licenses). DLL unload needs care with C++ static destructors.

## Finding: Dependencies of an in-process DLL resolve by module name in the host app's search order, not from the DLL's folder

- **Claim**: Microsoft documents that "if a DLL has dependencies, the system searches for the dependent DLLs as if they were loaded by using only their module names. That's true even if the first DLL was loaded by specifying a full path." The loaded-module list is checked first. The DLL's own folder is searched only with `LOAD_WITH_ALTERED_SEARCH_PATH` or `LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR`.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order
- **Confidence**: high
- **Why it matters here**: A TSF DLL that imports `libstdc++-6.dll`, `libgcc_s_seh-1.dll` or `libmcfgthread-*.dll` may fail to load in Notepad or a browser. It may also bind to a different version already loaded by the host app (many apps ship their own mingw runtimes). Fully static runtime linking, or the MSVC-ABI route with only system DLLs, avoids crashes in other people's processes.

## Finding: Rust's x86_64-pc-windows-gnu links MSVCRT, and nixpkgs' MSVCRT mingw alias is scheduled for removal

- **Claim**: rustc's windows-gnu base passes `-lmsvcrt -lmingwex -lmingw32 -lgcc …` as late link args, and Rust's platform page lists "MSVCRT library as the default". The `*-windows-gnu` targets currently have no maintainers. In the pinned nixpkgs, `mingwW64` is an alias for `mingw-msvcrt-x86_64`, `ucrt64` is UCRT, and `mingw-ucrt-x86_64-llvm` uses rustc target `x86_64-pc-windows-gnullvm`. A comment says the old aliases warn after 26.05 and are removed after 26.11.
- **Source**: https://github.com/rust-lang/rust/blob/master/compiler/rustc_target/src/spec/base/windows_gnu.rs; https://github.com/rust-lang/rust/blob/master/src/doc/rustc/src/platform-support/windows-gnu.md; https://github.com/NixOS/nixpkgs/blob/0dc498bfe49baeb18b0f9891e800b53bb2603193/lib/systems/examples.nix (lines 371-411)
- **Confidence**: high
- **Why it matters here**: Mixing a UCRT-built ggml/C++ with Rust's MSVCRT-linked std mixes two C runtimes in one DLL. Use matched pairs: msvcrt toolchain with `-windows-gnu`, or UCRT/LLVM with `-windows-gnullvm`. A later nixpkgs bump loses the `mingwW64` name.

## Finding: The vendored engine crates carry empty checksum lists, so Nix-side patches do not trip cargo verification

- **Claim**: Both `mitsume-ggml-0.1.0/.cargo-checksum.json` and `mitsume-core-0.1.0/.cargo-checksum.json` are `{"files":{},"package":null}`. The `.cargo-config` maps the git source at the pinned rev `2eb50237…` to `vendored-sources`.
- **Source**: /home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/.cargo-checksum.json and .cargo-config
- **Confidence**: high
- **Why it matters here**: Patching build.rs or CMakeLists inside the Nix vendor derivation (substituteInPlace or a patch) keeps the rev fixed and is not rejected by cargo. This supports "Nix でパッチを当てる" as written in the charter.

## Finding: fluentim-log's privacy rule has no direct Windows translation; std exposes only the read-only bit

- **Claim**: crates/log/src/writer.rs imports `std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt}` without a cfg and enforces `mode & 0o077 == 0`. On Windows, `std::fs::Permissions` is only `FILE_ATTRIBUTE_READONLY`, and the attribute-level `PermissionsExt` is nightly-only. A captured `icacls` of `C:\Users\<user>\AppData\Local` shows inherited Full Control for `NT AUTHORITY\SYSTEM`, `BUILTIN\Administrators` and the user. `file_name_for` uses `libc::localtime_r` and `tzset`, but the input log is out of Windows scope.
- **Source**: crates/log/src/writer.rs:7, :99-149, :252-275; https://doc.rust-lang.org/std/fs/struct.Permissions.html; https://www.postgresql.org/message-id/attachment/103457/icacls_output.txt
- **Confidence**: medium
- **Why it matters here**: A Windows equivalent of "closed to group/others" checked with the Win32 security API must allow SYSTEM and Administrators, or it refuses every normal profile. Without an ACL check, the rule reduces to "inside the per-user profile". The icacls capture is a single user-supplied example, not an official default listing.

## Finding: Bundle lookup splits XDG_DATA_DIRS on ':' and bakes the data dir in at compile time

- **Claim**: crates/fcitx5/src/lib.rs `mitsume_paths()` splits `XDG_DATA_DIRS` with `split(':')` (default `/usr/local/share:/usr/share`) and uses `option_env!("FLUENTIM_DATADIR")`. `std::env::split_paths` uses ';' on Windows and also unquotes. fluentim-log and fluentim-paths resolve only `XDG_STATE_HOME`/`XDG_*`/`HOME`.
- **Source**: crates/fcitx5/src/lib.rs:102-119; crates/log/src/paths.rs:1-27; https://doc.rust-lang.org/std/env/fn.split_paths.html
- **Confidence**: high
- **Why it matters here**: On Windows a ':' split cuts `C:\…` into `C` and `\…`. The install directory is chosen when the MSI runs, not when the code is built, so the DLL must find the bundle at runtime, for example from its own module path. With HOME normally unset, learn and config resolve to `None` and learning silently does nothing.

## Finding: Inside AppContainer apps the IME can read only Program Files or Windows, its `%LOCALAPPDATA%` is redirected, and sharing between apps needs a web service

- **Claim**: Microsoft's IME requirements say that a loaded IME "is subject to the same app container restrictions as the app". Read-only dictionary files must sit under Program Files or Windows directories (or carry ACLs for app containers). For "sharing information between processes … in different app containers. Use a web service". Circumventing the rules may get the IME treated as malware. An AppContainer process's `LOCALAPPDATA`, `TEMP` and `TMP` point to `…\AppData\Local\Packages\<name>\AC`. The IME is told it runs immersive through `ITfThreadMgrEx::GetActiveFlags` with `TF_TMF_IMMERSIVEMODE`, and declares compatibility with `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`.
- **Source**: https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements; https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer
- **Confidence**: high
- **Why it matters here**: The network veto rules out the web-service route. In AppContainer apps, learning cannot read or write `%LOCALAPPDATA%\fluentim`, and `%APPDATA%\fluentim\config.txt` may be unreadable. The model bundle must install per-machine under Program Files to be readable there. Resolving paths through the `LOCALAPPDATA` environment variable silently points into the package's AC folder.

## Finding: In MSIX-virtualized desktop apps, new files under AppData go to a private per-package store

- **Claim**: For virtualized packaged desktop apps on Windows 10 1903+, "newly created files and folders under … Local … Roaming are redirected to a per-user, per-package private location". On open, the OS tries the private location first, then the real AppData. Changes to existing files in the real AppData are not virtualized.
- **Source**: https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-behind-the-scenes
- **Confidence**: medium
- **Why it matters here**: `LearnStore::save` writes a new temp file `.{name}.{pid}.tmp` and renames it over the target (writer.rs:235-246). Inside a virtualized packaged app, that new file can land in the app's private store, so learning saved there is invisible to other apps and lost on uninstall. Learning might then appear in one app only. Whether the Windows 11 Notepad used for program SC1/SC2 is a virtualized package was not verified.

## Finding: Each host process gets its own engine and learned history, and saves replace the whole file (last writer wins)

- **Claim**: fcitx5 is one process. A TSF DLL is loaded into every app that has focus (MS IME requirements: "When an app starts, TSF loads the IME DLL"). fluentim loads `history.tsv`/`input-history.tsv` once when the judge is built (`LearnStore::at_default()`, fcitx5/src/lib.rs:24-31, 152-176). It saves whole snapshots after a quiet moment (worker.rs:242-282) by replacing the whole file (writer.rs:195-246).
- **Source**: crates/fcitx5/src/lib.rs, crates/fcitx5/src/worker.rs, crates/log/src/writer.rs (per evidence-codebase.md); https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements
- **Confidence**: high
- **Why it matters here**: Program SC2 says a reselected candidate is offered first next time and survives a restart. With one in-memory history per process, a choice made in Notepad is not seen by the browser until that process restarts. Concurrent saves from two apps overwrite each other's learning. The Linux single-writer assumption does not hold on Windows.

## Finding: Threads are already gone when DllMain runs at process exit, so a pending quiet-moment save is lost

- **Claim**: Microsoft's DLL best practices: "By the time DllMain is called at process exit, all the process's threads have been forcibly cleaned up … the ideal DLL_PROCESS_DETACH handler is empty". Never call LoadLibrary, CoInitializeEx, registry functions, CreateThread (risky) or synchronize with threads inside DllMain. Threads still running when a DLL is unloaded can crash the process.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-best-practices
- **Confidence**: high
- **Why it matters here**: The worker thread saves learning only after a quiet moment, so closing Notepad right after a reselection can drop it, which threatens SC2's "survives a restart". Engine opening and worker start must not happen in DllMain. `DllCanUnloadNow` must keep the DLL loaded while the worker runs.

## Finding: The engine memory-maps a 157 MB lexicon and copies model weights into ggml buffers in every process

- **Claim**: mitsume-core `Dictionary::open` and mitsume-ggml `SafetensorsFile::open` use `memmap2::Mmap::map` on a `std::fs::File`. On Windows, memmap2 calls `CreateFileMappingW` and `MapViewOfFile` read-only, maps zero-length files specially, and keeps a duplicated file handle. Rust opens files by default with `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`. `SetEndOfFile` fails until all views are unmapped. The bundle holds `lexicon.dict` 157,521,310 B and `model.safetensors` 19,763,268 B. The charLM allocates `ggml_backend_alloc_ctx_tensors` weight buffers, and the pruner keeps host copies (`std::vector` tables). Engine paths are handled as Rust `Path`/`PathBuf` (`dir.join(...)`), with no C-string paths passed to C++.
- **Source**: target/nix-mitsume/vendor/mitsume-core-0.1.0/src/dictionary.rs:624-631; mitsume-ggml-0.1.0/src/config.rs:110-113, src/lib.rs:843-913, cpp/ggml_charlm.cpp:525-531, cpp/ggml_pruner.cpp:70-85; https://github.com/RazrFalcon/memmap2-rs/blob/v0.9.8/src/windows.rs; https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html; https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setendoffile; `ls -laL` of /nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693
- **Confidence**: medium
- **Why it matters here**: Path handling in the pinned engine carries over to Windows unchanged. Each process that loads the IME, however, pays its own engine open and private weight copies. Lexicon pages are shared, but the cost grows with the number of open apps. Updating files in place under a live mapping fails, so upgrades must replace files rather than rewrite them. Per-process private bytes and load time were not measured.

## Finding: Failures inside the IME kill the host app: ggml_abort calls abort() and Rust aborts on unwinds through extern "C"

- **Claim**: ggml's `ggml_abort` runs an optional callback and then calls `abort()` (ggml.c:255-274). Since Rust 1.81, non-unwind ABIs such as `extern "C"` abort on an uncaught unwind. fluentim's C ABI wraps each entry in `catch_unwind` (`guard`, ffi.rs:13-15), but that guard cannot intercept a C `abort()`.
- **Source**: /nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/third_party/ggml/src/ggml.c:255-274; https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/; crates/fcitx5/src/ffi.rs:13-15
- **Confidence**: high
- **Why it matters here**: In fcitx5 a crash takes down the IME daemon. In TSF it takes down the user's Notepad or browser with unsaved work. The COM entry points (C++ or Rust) need the same no-unwind guard. A missing or corrupt bundle must be found before ggml asserts on it.

## Finding: An MSI replaces an unversioned DLL only by date rules

- **Claim**: Windows Installer compares the version, date and language of an installed key file under file versioning rules. In Microsoft's example table, an unversioned file whose modified date is later than its create date is kept as the "original" over the package's new file.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/msi/replacing-existing-files
- **Confidence**: medium
- **Why it matters here**: A mingw-linked TSF DLL with no VERSIONINFO resource (added with windres) may not be replaced on upgrade. Combined with the DLL being in use in every process, upgrades can leave an old IME running. This affects the installer scope.

## Finding: WinBoat rewrites the compose file on settings changes and keeps unknown port entries, but migrations reset ports and USER_PORTS

- **Claim**: WinBoat v0.9.2 `replaceCompose` stops the container and runs `compose down`, moves the old file to `~/.winboat/backup/<ms>-podman-compose.yml`, writes a fresh YAML serialization, and runs `compose up`. The Config view rebuilds `ports` through `ComposePortMapper` from the file on disk, keeping entries it does not manage while rewriting the RDP entries. `migrateComposePorts_Pre090` replaces `ports`, `image` and `USER_PORTS` with the defaults wholesale, but only for pre-0.9.0 layouts. This machine's log records "Going to replace compose config" on 2026-09-11. A backup file and a `.bak.20260928-205959` file (diff: `/dev/bus/usb` volume removed) exist. The installed version is 0.9.2, which is the latest release.
- **Source**: https://github.com/TibixDev/winboat/blob/v0.9.2/src/renderer/lib/winboat.ts (lines 522-562); src/renderer/views/Config.vue (lines 750-813); src/renderer/lib/migrate.ts; src/renderer/utils/port.ts; ~/.winboat/winboat.log, ~/.winboat/migrations.log, ~/.winboat/backup/ (read, secrets not printed)
- **Confidence**: high
- **Why it matters here**: A hand-added `127.0.0.1:2222:22/tcp` entry and a `USER_PORTS` change survive WinBoat settings edits in v0.9.2. They are lost by a reset or reinstall, a future migration of the same kind, or a hand edit that YAML re-serialization does not keep (comments). The verification steps should re-check the compose file before each SSH run.

## Finding: WinBoat publishes ports with an empty host port, so host ports change when the container is recreated

- **Claim**: The live compose publishes `127.0.0.1::8006`, `::7148`, `::7149` and `::3389`, leaving the host port empty for podman to choose. winboat.log shows the RDP host port changing from 43437 to 40875 across container recreations. WinBoat's default Docker compose uses fixed ranges instead (`127.0.0.1:47300-47309:3389/tcp`).
- **Source**: ~/.winboat/podman-compose.yml; ~/.winboat/winboat.log (xfreerdp `/port:` values); https://github.com/TibixDev/winboat/blob/v0.9.2/src/renderer/data/docker.ts
- **Confidence**: high
- **Why it matters here**: An SSH entry copied in the same style (`127.0.0.1::22`) would get a new random host port after each recreate. The prepared owner steps need a fixed host port bound to 127.0.0.1 (for example `127.0.0.1:2222:22/tcp`), as the charter requires.

## Finding: With NETWORK user, guest port 22 must also be listed in USER_PORTS

- **Claim**: The compose uses `NETWORK: user`, `USER_PORTS: "7148"`. qemus/qemu (base of dockur/windows) documents: "When using user-mode networking (for example when running under Podman), you will also need to add those ports to the USER_PORTS variable", for example `USER_PORTS: "22,80,443"`. In v7.48 `getUserPorts`, the defaults for a Windows boot are only `3389/tcp,3389/udp`. The listed ports become `hostfwd` rules, after checks that skip ports reserved by the container or not bindable by the current user.
- **Source**: https://github.com/qemus/qemu (readme, "ports" section); https://github.com/qemus/qemu/blob/v7.48/src/network.sh (lines 296-315, 623-702); ~/.winboat/podman-compose.yml
- **Confidence**: high
- **Why it matters here**: Publishing `2222:22` on the container alone gives a refused or hanging SSH. The owner's steps need `USER_PORTS: "7148,22"`. Inside Windows, the OpenSSH Server capability with the `OpenSSH-Server-In-TCP` firewall rule (created by setup; Microsoft's install page) must accept port 22.

## Finding: SSH sessions cannot type into the desktop; automated typing needs the logged-on session or QEMU-level key injection

- **Claim**: Programs started by OpenSSH on Windows run as children of the sshd service, outside the user's desktop, so GUI interaction from SSH is not possible (Microsoft Q&A). `schtasks /create … /it` runs a task only while the run-as user is logged on, and System tasks are "Background only" with no desktop. QMP `send-key` (since 1.3) and `input-send-event` (since 2.6) inject keyboard events at the virtual hardware. QKeyCode includes `henkan`, `muhenkan`, `hiragana`, `katakanahiragana`, `yen` and `ro`. The compose already enables QMP (`-qmp tcp:0.0.0.0:7149`, published as `127.0.0.1::7149`). `tscon`'s Microsoft page says "You can't connect to the console session", so moving the RDP session to the console is not documented.
- **Source**: https://learn.microsoft.com/en-us/answers/questions/960134/run-executable-via-ssh; https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks-create; https://github.com/qemu/qemu/blob/master/qapi/ui.json (send-key, input-send-event, QKeyCode); https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tscon; ~/.winboat/podman-compose.yml; https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_install_firstuse
- **Confidence**: medium
- **Why it matters here**: Install and registration work over SSH, but SC1–SC3 typing checks need input inside the interactive session. Two paths exist: a scheduled interactive task (`/it`, run as the logged-on user) that calls SendInput, or QMP key events into the guest keyboard, which reach whichever session owns the console. WinBoat's RDP sessions own the user desktop, so console-versus-RDP session ownership is an untested risk for the QMP path.

## Assigned questions — answers

- How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev. → Patch inside the vendored crate's Nix derivation (substituteInPlace or a patch); the empty `.cargo-checksum.json` means cargo will not object, and the rev in `.cargo-config` stays `2eb50237…`. Items needed: (a) Toolchain: export `CMAKE_TOOLCHAIN_FILE` (CMake ≥3.21 env var, read on first configure) or CC/CXX for the mingw or clang-cl cross compiler, because build.rs passes none. (b) CPU flags: `GGML_NATIVE` is forced with `CACHE FORCE`, so `-DGGML_NATIVE=OFF` is ignored. Either substitute that line to OFF and pass `GGML_AVX2/FMA/F16C/AVX` ON, or keep it ON and rely on the cross cc-wrapper stripping `-march=native` (NIX_ENFORCE_NO_NATIVE for the right role salt) plus `-mavx -mavx2 -mfma -mf16c` as on Linux. A leaked `-march=native` produces AVX-512 code on this AVX-512 host that the VM (CPU passthrough) will not expose. (c) Runtime libs: build.rs emits nothing for windows. stdc++/gcc/mcfgthread (Nix mingw GCC uses the mcf thread model) must be linked statically from the fluentim side, because a TSF DLL's dependencies resolve by module name in the host app. (d) Expected breakages: ggml's WIN32 empty static-lib prefix (`ggml.a` vs rustc's `libggml.a`), and `posix_memalign` in cpu_kernels.hpp on non-MSVC compilers. The second is a C++ source issue that a build-step-only patch cannot fix safely; conflict with the charter's "inference code unchanged" rule recorded. (e) Pair Rust's MSVCRT `-windows-gnu` with the msvcrt mingw toolchain (`mingwW64`, scheduled for removal after nixpkgs 26.11) or UCRT with `-windows-gnullvm`. Sources: findings above.
- Windows replacements for XDG paths, the 0700/0600 permission rule and the `.git`-ancestor refusal; Windows behavior of memmap2 and path handling in the pinned engine. → Paths: Bundle: resolve at runtime from the DLL's own location; it must be under Program Files for AppContainer apps to read it. Lists: use `split_paths` (';') instead of `split(':')`. Learn store: under the per-user profile (%LOCALAPPDATA%), but AppContainer apps see a redirected LOCALAPPDATA and cannot share across containers without a web service (vetoed). Virtualized packaged apps send new AppData files to a private store, and LearnStore's temp+rename always creates new files. Every host process keeps its own history and overwrites the whole file, and a pending save is lost at process exit. Permission rule: std only exposes the read-only bit. A real ACL check must allow SYSTEM and Administrators, which have Full Control on a normal profile, or it refuses always. No authoritative default-ACL listing was found (low-quality capture only). `.git` ancestor: the check ports as-is (`Path::ancestors` plus `symlink_metadata`). In an AppContainer an access-denied ancestor reads as "no .git", which weakens the rule silently (inference from the code). memmap2 and engine paths: memmap2 uses `CreateFileMappingW`/`MapViewOfFile` read-only and keeps a file handle, files are opened with full sharing, and in-place truncation fails while mapped. Engine paths are pure Rust `Path` joins, with no C path strings, so drive letters and backslashes are fine. Each process maps the 157 MB lexicon and copies weights. Sources: findings above.
- Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks. → Regeneration: Yes. v0.9.2 rewrites the file (with backup) whenever settings are applied, but it re-reads the existing ports and keeps unmanaged entries. The pre-0.9.0 migration replaces `ports`/`USER_PORTS` wholesale, and a reset or reinstall writes defaults. This machine shows one rewrite (2026-09-11) and a USB-volume edit (2026-09-28). Stable SSH: a fixed host port bound to 127.0.0.1 (`127.0.0.1:2222:22/tcp`, not podman's empty host port, which changed RDP from 43437 to 40875 on this machine), plus `USER_PORTS: "7148,22"` because NETWORK is `user`, plus the OpenSSH Server capability with its firewall rule. Re-check the compose before each run. Key input: an SSH session cannot interact with the desktop. Use either a `schtasks /it` task as the logged-on user that sends input, or QMP `send-key`/`input-send-event` on the already-enabled QMP port (Japanese QKeyCodes exist). Which session receives console keys while WinBoat's RDP session is active is untested. Sources: findings above.

## Dead ends

- Web search for "could not find native static library ggml mingw" found no direct report; the `ggml.a` naming finding rests on reading CMake and rustc sources only.
- Searched for an authoritative Microsoft listing of the default ACL on `%LOCALAPPDATA%`; only old TechNet pages and a user-supplied icacls capture were found.
- Searched for a Microsoft statement on how COM loads in-proc server DLLs (`LOAD_WITH_ALTERED_SEARCH_PATH` or not); none was opened, so the module-name search rule is taken from the general DLL search-order page.
- Looked for a Microsoft source on replacing a memory-mapped data file while other processes map it; only the SetEndOfFile restriction was found. Rename-over behaviour under a live mapping is unverified.
- Looked for a Windows Installer page on in-use file handling for a DLL loaded in every process; not found in the time available.
- The tscon page contradicts the common `tscon <id> /dest:console` practice ("You can't connect to the console session"); left as a stated conflict, not resolved.
- The WinBoat main branch after v0.9.2 was not inspected; findings are for the installed v0.9.2 only.
