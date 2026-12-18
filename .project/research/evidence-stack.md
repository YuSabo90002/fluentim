# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: Toolchain: mingw-w64 (GNU ABI) or clang-cl/MSVC ABI from Nix for a TSF in-process COM DLL plus ggml's C++; which C++ runtime is linked and how; is mingw ggml performance acceptable.; How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev.; Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration.

## Finding: The pinned nixpkgs already provides a GNU-ABI mingw-w64 cross toolchain with Rust

- **Claim**: At nixpkgs 0dc498bf…, `pkgsCross.mingwW64` evaluates to `x86_64-w64-mingw32-gcc-wrapper-15.3.0`, `mingw-w64-x86_64-w64-mingw32-13.0.0`, `rustc-wrapper-1.95.0` with `rust.rustcTarget = x86_64-pc-windows-gnu`, and `hostPlatform.libc = "msvcrt"`. `pkgsCross.ucrt64` (gcc 15.3, UCRT) and `pkgsCross.mingw-ucrt-x86_64-llvm` (`x86_64-w64-mingw32-clang-wrapper-21.1.8`, rustc target `x86_64-pc-windows-gnullvm`) also evaluate. `mingwW64` is marked as a back-compat alias, with the comment "TODO: Warn after 26.05, and remove after 26.11", for `mingw-msvcrt-x86_64`.
- **Source**: `nix eval` of `github:NixOS/nixpkgs/0dc498bfe49baeb18b0f9891e800b53bb2603193#legacyPackages.x86_64-linux.pkgsCross.{mingwW64,ucrt64,mingw-ucrt-x86_64-llvm}.…` (run 2026-12-18); nixpkgs source `lib/systems/examples.nix` lines 370-411.
- **Confidence**: high
- **Why it matters here**: The charter requires the Windows build to come from Linux Nix with one command (SC5). A GNU-ABI cross toolchain needs no new flake input or unfree licence. Since the alias may be removed in later nixpkgs, use the `mingw-msvcrt-x86_64` or `mingw-ucrt-x86_64` name rather than `mingwW64`.

## Finding: The MSVC-ABI cross set exists in nixpkgs but is unfree and needs a licence-acceptance config flag

- **Claim**: `lib/systems/examples.nix` defines `x86_64-windows = { config = "x86_64-pc-windows-msvc"; useLLVM = true; }`. Evaluating `pkgsCross.x86_64-windows.stdenv.cc` or `.rustc` fails even with `NIXPKGS_ALLOW_UNFREE=1` until `config.microsoftVisualStudioLicenseAccepted` is set (`fetchWinSdk.nix:53`). `windows.sdk` (version 17.14.36623.8) is built by running `xwin splat` over a fixed manifest. Its meta is `license.free = false` ("Microsoft Software License Terms") with `sourceProvenance = binaryNativeCode`. Its own test compiles a program with `clang-cl --target=x86_64-pc-windows-msvc -fuse-ld=lld /vctoolsdir … /winsdkdir …`.
- **Source**: nixpkgs source `pkgs/os-specific/windows/msvcSdk/default.nix`, `fetchWinSdk.nix`; `nix eval --impure` with `NIXPKGS_ALLOW_UNFREE=1` of `pkgsCross.x86_64-windows.stdenv.cc.name` (error text quoted above) and `.windows.sdk.version`.
- **Confidence**: high
- **Why it matters here**: A clang-cl/MSVC-ABI route through Nix works, but the flake must accept the Microsoft licence in its nixpkgs config, and the closure gains unfree Microsoft binaries. That bears on SC5 ("one Nix command") and on the licence and attribution constraint for the shipped installer.

## Finding: Rust target support levels for the three candidate ABIs

- **Claim**: The rustc platform-support table lists `x86_64-pc-windows-gnu` as Tier 1 with host tools ("64-bit MinGW (Windows 10+…)"), `x86_64-pc-windows-msvc` as Tier 1, and `x86_64-pc-windows-gnullvm` as Tier 2 with host tools. The windows-gnu page says the target has no maintainers and "may be demoted in the future". It gives the oldest supported toolchain as GCC 14.2, Binutils 2.44 and mingw-w64 12.0.0, with MSVCRT as the default CRT. gnullvm uses UCRT and LLVM tools and needs a static libunwind.
- **Source**: https://doc.rust-lang.org/rustc/platform-support.html; https://doc.rust-lang.org/rustc/platform-support/windows-gnu.html; https://doc.rust-lang.org/rustc/platform-support/windows-gnullvm.html
- **Confidence**: high
- **Why it matters here**: The pinned nixpkgs mingw toolchain (gcc 15.3, mingw-w64 13) meets the windows-gnu minimums. The "no maintainers / may be demoted" note is a long-term risk to weigh against the MSVC ABI.

## Finding: A Rust cdylib on windows-gnu links libgcc_eh and libpthread statically but never links libstdc++

- **Claim**: rustc's `windows_gnu.rs` target base always passes `-lmsvcrt -lmingwex -lmingw32 -lgcc … -luser32 -lkernel32`. When every crate is linked statically it adds `-lgcc_eh -l:libpthread.a`; otherwise it adds `-lgcc_s`, which needs the libgcc_s DLL. It passes no `-lstdc++`. nixpkgs `buildRustPackage` adds `windows.pthreads` to `buildInputs` when `stdenv.hostPlatform.isMinGW`.
- **Source**: https://raw.githubusercontent.com/rust-lang/rust/master/compiler/rustc_target/src/spec/base/windows_gnu.rs (lines 30-80); nixpkgs `pkgs/build-support/rust/build-rust-package/default.nix:163`.
- **Confidence**: high
- **Why it matters here**: The ggml and bridge C++ code must have libstdc++ supplied by fluentim's build, statically if the DLL is to stand alone when loaded into every TSF host process. Nothing in rustc or the pinned build.rs supplies it.

## Finding: nixpkgs mingw GCC uses the "mcf" thread model, so C++ std::thread pulls in mcfgthread

- **Claim**: In nixpkgs, `threads = { model = "mcf"; package = windows.mcfgthreads; }` for MinGW when not using LLVM, and GCC is configured with `--enable-threads=${threadsCross.model or "win32"}`. The pinned bridge `cpu_kernels.hpp` uses `std::thread`, `std::mutex` and `std::condition_variable`, for its thread pool. Upstream mcfgthread's LICENSE.md says the library is LGPL with the GCC Runtime Library Exception, can now be linked statically, and that such linking may be conveyed "under any terms". The nixpkgs meta for mcfgthreads says `license = lib.licenses.gpl3Plus`, which conflicts with the upstream text.
- **Source**: nixpkgs `pkgs/top-level/all-packages.nix` ~6114 (`threads =`), `pkgs/development/compilers/gcc/common/configure-flags.nix:116-121`, `pkgs/os-specific/windows/mcfgthreads/default.nix`; https://raw.githubusercontent.com/lhmouse/mcfgthread/master/LICENSE.md; vendored `mitsume-ggml-0.1.0/cpp/cpu_kernels.hpp` lines 4-14, 203-215.
- **Confidence**: medium
- **Why it matters here**: Under the GNU ABI the TSF DLL either ships `libmcfgthread-*.dll` beside it or links mcfgthread statically. The installer must also carry its licence (the charter's licence and attribution constraint). The nixpkgs and upstream licence labels disagree, so the decider should go by the upstream text. Whether a static `.a` is present in the nixpkgs mcfgthreads output was not checked; that needs a build.

## Finding: Pinned mitsume-ggml build.rs emits no Windows C++ runtime and no cross-compile wiring

- **Claim**: The pinned `build.rs` runs plain `cmake -S cpp -B OUT_DIR/cmake_build -DCMAKE_BUILD_TYPE=Release` (+ Ninja if found), with no `CMAKE_TOOLCHAIN_FILE`, system name or compiler argument. It emits `rustc-link-lib` for the C++ runtime only for `macos` (`c++`) and `linux` (`stdc++`, `m`, `pthread`); for `windows` it emits only `vulkan-1` when Vulkan is on. The crate declares `crate-type = ["rlib","staticlib","cdylib"]`. In this repository's own `target/release/deps/` Cargo has built `libmitsume_ggml-*.so` and `.a` next to the `.rlib`, so the dependency's cdylib is linked too.
- **Source**: `/home/yuta/Documents/fluentim/target/nix-mitsume/vendor/mitsume-ggml-0.1.0/build.rs` (end of file), `Cargo.toml` `[lib]`; `find target -name 'libmitsume_ggml*'` → `target/release/deps/libmitsume_ggml-2e79f232bf95ee6c.{rlib,a,so}`.
- **Confidence**: medium
- **Why it matters here**: For a Windows target Cargo will also try to link a `mitsume_ggml.dll` cdylib, whose undefined libstdc++ (GNU) symbols nothing supplies. A `cargo:rustc-link-lib` in fluentim's own build.rs does not reach that dependency's link, so the C++ runtime has to be injected at the target-RUSTFLAGS level (e.g. `-l static=stdc++` or link-args) or by patching build.rs in Nix. This is the "runtime libs" part of the patch question. The failure is inferred from the code and was not reproduced.

## Finding: On WIN32, ggml names its static libs without the "lib" prefix, which rustc's windows-gnu search misses

- **Claim**: The pinned ggml `CMakeLists.txt` sets `CMAKE_STATIC_LIBRARY_PREFIX ""` under `if (WIN32)` (comment: "remove the lib prefix on win32 mingw"). Under MinGW the ggml archives therefore come out as `ggml.a`, `ggml-base.a` and `ggml-cpu.a`. The bridge's own `libmitsume_ggml_bridge.a` is defined in the parent scope and keeps its prefix. rustc resolves `static=NAME` by trying the target's `(staticlib_prefix, staticlib_suffix)` plus `("lib", ".a")`, which on windows-gnu is only `libNAME.a`. On windows-msvc it tries `NAME.lib` first, which matches CMake's MSVC output.
- **Source**: `/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/third_party/ggml/CMakeLists.txt` lines 78-82; https://raw.githubusercontent.com/rust-lang/rust/master/compiler/rustc_codegen_ssa/src/back/link.rs (lines 216-239); rustc `spec/mod.rs` default `staticlib_suffix ".a"`.
- **Confidence**: medium
- **Why it matters here**: A mingw build through the unchanged build.rs is expected to fail with "could not find native static library `ggml`". The fix belongs to the build steps the charter allows patching in Nix, for example a `substituteInPlace` on the ggml copy linked into `third_party/ggml` (which is not inference code) or a renamed copy. The code facts are high-confidence; the failure itself was not reproduced.

## Finding: CMake picks up a toolchain file from the environment, so build.rs need not change

- **Claim**: CMake honours a `CMAKE_TOOLCHAIN_FILE` environment variable as the default toolchain file (added in 3.21). The pinned nixpkgs CMake is 4.1.6 and the bridge requires ≥3.18. In nixpkgs' cmake setup hook, the compiler, AR, RANLIB and STRIP are passed only as `cmakeFlags` of a derivation's own configurePhase, not to a `cmake` spawned by a Cargo build script.
- **Source**: https://cmake.org/cmake/help/latest/envvar/CMAKE_TOOLCHAIN_FILE.html; `nix eval …#legacyPackages.x86_64-linux.cmake.version` → 4.1.6; nixpkgs `pkgs/by-name/cm/cmake/setup-hook.sh` lines 30-41.
- **Confidence**: medium
- **Why it matters here**: Exporting `CMAKE_TOOLCHAIN_FILE` (with `CMAKE_SYSTEM_NAME Windows`, the mingw or clang-cl compilers, and `CMAKE_SYSTEM_PROCESSOR x86_64`) in the Nix derivation targets Windows without editing build.rs or the rev. Without it, the build.rs CMake sees a Linux system with a cross compiler, so WIN32/MINGW logic is skipped and Linux-only settings apply.

## Finding: GGML_NATIVE is FORCE-set ON by the bridge; under GCC the existing Nix CFLAGS approach carries over, but under MSVC/clang-cl it breaks the cross build

- **Claim**: The bridge `cpp/CMakeLists.txt` runs `set(GGML_NATIVE ON CACHE BOOL "" FORCE)`, which overrides any `-DGGML_NATIVE=OFF` (ggml would otherwise default NATIVE to OFF when `CMAKE_CROSSCOMPILING`).
  - **Non-MSVC compilers**: NATIVE adds only `-march=native`. The nixpkgs cc-wrapper drops `-m*=native` when `NIX_ENFORCE_NO_NATIVE_<salt>` is 1. The wrapper also maps unsuffixed `NIX_CFLAGS_COMPILE` to the host-role compiler (the mingw cross gcc) through `mangleVarList`. So `nix/mitsume.nix`'s `cflags = "-mavx -mavx2 -mfma -mf16c"` gives the same AVX2/FMA/F16C floor as on Linux.
  - **MSVC, including clang-cl**: NATIVE includes `FindSIMD.cmake`, which uses `check_c_source_runs`. When cross-compiling, that needs an emulator, so the bridge CMakeLists must be patched (`GGML_NATIVE OFF`, `GGML_AVX2 ON`, which on MSVC gives `/arch:AVX2` with `GGML_AVX2 GGML_FMA GGML_F16C` defines).
- **Source**: vendored `mitsume-ggml-0.1.0/cpp/CMakeLists.txt`; pinned ggml `CMakeLists.txt` lines 104-110, 141-170; `src/ggml-cpu/CMakeLists.txt` lines 288-372; `ggml-cpu/cmake/FindSIMD.cmake:61`; nixpkgs `pkgs/build-support/cc-wrapper/cc-wrapper.sh:128-140`, `pkgs/build-support/wrapper-common/utils.bash:1-35`.
- **Confidence**: medium
- **Why it matters here**: This answers the `GGML_NATIVE OFF` question. Under mingw, no CMake edit is needed for the CPU floor (the constraint is AVX2+FMA+F16C, the same as Linux). Under clang-cl, the bridge CMakeLists must be edited in Nix, which the charter allows because it is a build step, not inference code. The GCC route relies on the wrapper stripping `-march=native`. That was read in source, not observed in a cross build.

## Finding: Bridge AVX kernels use per-function target attributes only on non-MSVC compilers, which favours GCC/clang-GNU over clang-cl

- **Claim**: `cpu_kernels.hpp` defines `MITSUME_TARGET_AVX2`, `…_AVX2_F16C`, `…_AVXVNNI` and `…_AVX512VNNI` as `__attribute__((target("…")))` when `!defined(_MSC_VER)`. Under `_M_X64` with `_MSC_VER` (MSVC and clang-cl) they expand to nothing, and `MITSUME_HAVE_AVX512VNNI_TARGET` is still defined for `_MSC_VER >= 1929`, so AVX-512 VNNI matmul kernels are compiled.
- **Source**: vendored `mitsume-ggml-0.1.0/cpp/cpu_kernels.hpp` lines 176-194, 1835-1908.
- **Confidence**: medium
- **Why it matters here**: With mingw GCC, the runtime-dispatched AVX-512/AVX-VNNI kernels compile per function while the global floor stays AVX2. With clang-cl, those functions have no target attribute, so clang would reject AVX-512 intrinsics unless AVX-512 is enabled globally. That would let the compiler emit AVX-512 anywhere, which breaks the AVX2-only CPU floor. This inference was not compiled; it is a toolchain-choice risk.

## Finding: The MSVC ABI makes Rust's CRT linkage and ggml's /MD-/MT choice a matching problem

- **Claim**: The Rust reference says MSVC targets support both static and dynamic CRTs selected by the `crt-static` target feature, that C code "must be compiled differently (e.g. `/MT` or `/MD`)" depending on it, and that targets link dynamically by default unless listed otherwise (x86_64-pc-windows-msvc is not in the static-by-default list).
- **Source**: https://doc.rust-lang.org/reference/linkage.html (section "Static and dynamic C runtimes")
- **Confidence**: medium
- **Why it matters here**: Under clang-cl/MSVC ABI, the ggml CMake build (driven by build.rs) and the Rust DLL must agree on `/MD` versus `/MT`. `/MD` makes the TSF DLL depend on the VC++ redistributable DLLs being installed on the user's machine. `/MT` requires `+crt-static` and a matching CMake runtime setting, which is one more patched build step. "Static by default is not MSVC" is an inference from the list.

## Finding: windows-rs provides COM implementation macros and TSF bindings, with no import libraries needed

- **Claim**: The windows-rs repository says `windows-core` provides "COM and WinRT types, traits, and authoring macros" including `#[implement]`. The `windows` crate (0.101.0, `rust-version = "1.85"`) has a `Win32_UI_TextServices` feature. `windows-link`'s `link!` macro declares imports with `kind = "raw-dylib"`, documented as "Declare Windows DLL imports without import libraries".
- **Source**: https://github.com/microsoft/windows-rs; https://raw.githubusercontent.com/microsoft/windows-rs/master/crates/libs/windows/Cargo.toml (line 707, rust-version); https://raw.githubusercontent.com/microsoft/windows-rs/master/crates/libs/link/readme.md and `src/lib.rs`.
- **Confidence**: medium
- **Why it matters here**: A TSF in-proc COM server can be written in Rust against the pinned rustc 1.95, so the TSF layer adds no C++ beyond ggml's. raw-dylib reduces dependence on SDK import libraries, but that needs `dlltool` on GNU targets. The windows-rs pages opened do not state support for GNU targets; that is unverified and needs a build.

## Finding: cargo-xwin downloads the MSVC CRT/SDK at run time unless pointed at an existing sysroot

- **Claim**: cargo-xwin cross-compiles to the MSVC target using xwin (or windows-msvc-sysroot), defaults to `clang-cl`, generates a CMake toolchain file automatically (Ninja required), and downloads and caches the CRT/SDK. `XWIN_MSVC_SYSROOT` / `--msvc-sysroot` can point it at an existing sysroot instead (clang backend only). Using it means accepting Microsoft's licence.
- **Source**: https://github.com/rust-cross/cargo-xwin; nixpkgs pin evaluates `cargo-xwin-0.22.0`, `xwin-0.7.0`.
- **Confidence**: medium
- **Why it matters here**: A Nix build has no network in its sandbox, so cargo-xwin can only be used with a pre-fetched sysroot such as nixpkgs `windows.sdk`. That duplicates what `pkgsCross.x86_64-windows` already wires up, so cargo-xwin adds no new capability inside Nix.

## Finding: No benchmark compares ggml built with mingw GCC against MSVC or clang on Windows

- **Claim**: Searches found build guides (llama.cpp docs; Qualcomm's LLVM-MinGW/MSVC guide for ARM) and unrelated compiler anecdotes, but no controlled ggml or llama.cpp CPU benchmark by Windows toolchain. ggml's x86 kernels are selected by explicit ISA flags (`-mavx2 -mfma -mf16c` on GCC, `/arch:AVX2` on MSVC) and hand-written intrinsics.
- **Source**: web search "llama.cpp mingw gcc vs msvc clang performance Windows build ggml" (results incl. https://www.qualcomm.com/developer/blog/2024/04/big-performance-boost-for-llama-cpp-and-chatglm-cpp-with-windows, https://lemire.me/blog/2023/02/27/visual-studio-versus-clangcl/); pinned `src/ggml-cpu/CMakeLists.txt` lines 288-372.
- **Confidence**: low
- **Why it matters here**: The charter says latency is not a Windows program criterion, so mingw performance only needs to be usable on the VM. No source says mingw ggml is unacceptable. The charter's fallback ruling (MSVC on the VM) requires recorded evidence that the cross build "fails or is too slow"; none exists yet.

## Finding: Registering a TSF text service writes HKLM, so a per-machine, admin-elevated install is required

- **Claim**: Microsoft's TSF team blog ("Text Service Basics") says a text service is installed in three steps: in-proc COM registration, `ITfInputProcessorProfileMgr::RegisterProfile`, and `ITfCategoryMgr::RegisterCategory`. It states "All three steps write to the machine registry (HKLM), so you will need full admin rights." A Praetorian write-up reports that TSF registration entries "can technically exist under HKCU" but "do not result in functional plugins". It names `HKLM\SOFTWARE\Microsoft\CTF\TIP\{GUID}\LanguageProfile\{LANG}` and `HKCR\CLSID\{GUID}\InProcServer32`.
- **Source**: https://learn.microsoft.com/en-us/archive/blogs/tsfaware/text-service-basics; https://praetorian.com/blog/leveraging-microsoft-text-services-framework-tsf-for-red-team-operations
- **Confidence**: medium
- **Why it matters here**: The installer (charter: "registers and unregisters the TSF profile") must be per-machine and elevated. Per-user learn and config data stay in %LOCALAPPDATA%/%APPDATA% as the charter says. The Microsoft source is an archived Vista-era blog; behaviour should be confirmed on the WinBoat VM.

## Finding: msitools/wixl is in nixpkgs and supports the registry, custom actions and per-machine scope, but not SelfReg or COM Class elements

- **Claim**: The pinned nixpkgs has `msitools-0.106`, including `wixl` (a "WiX-like tool" that builds MSI from WiX XML, per the msitools README). wixl's `wix.vala` element classes include Component, File, Directory, RegistryKey, RegistryValue, CustomAction, InstallExecuteSequence, MajorUpgrade, Property and Package. `builder.vala` maps `Package/@InstallScope` `perMachine` to `ALLUSERS=1` (and accepts `perUser`), supports `Win64` and `Platform`/`-a x64`, and supports CustomAction `DllEntry`/`BinaryKey`/`ExeCommand`/`FileKey`. Neither file contains a SelfReg table or a WiX `Class`/TypeLib element. WiX toolset itself is not packaged in nixpkgs (`pkgs/by-name/wi` has no wix).
- **Source**: https://gitlab.gnome.org/GNOME/msitools/-/raw/master/README.md; https://gitlab.gnome.org/GNOME/msitools/-/raw/master/tools/wixl/wix.vala; https://gitlab.gnome.org/GNOME/msitools/-/raw/master/tools/wixl/builder.vala (lines 637-643, 2377-2391); `nix eval …#msitools.name` → msitools-0.106; nixpkgs `pkgs/by-name/ms/msitools/package.nix`.
- **Confidence**: high
- **Why it matters here**: An MSI can be built reproducibly in a Nix derivation with no Wine and no unfree tools (SC5). COM/TSF registration has to be written either as explicit RegistryValue rows (HKCR CLSID/InprocServer32 plus HKLM CTF\TIP) or as a custom action that calls the DLL's DllRegisterServer/DllUnregisterServer. wixl's master branch was read, not the 0.106 tag; feature parity at 0.106 is assumed.

## Finding: Microsoft advises MSI authors against self-registration

- **Claim**: The MSI SelfReg table page says "Installation package authors are strongly advised against using self registration". It gives these reasons: rollback cannot safely use DllUnregisterServer; DllRegisterServer "do[es] not support the notion of a per-user HKCR key"; and self-registering DLLs can fail when their auxiliary DLLs are missing.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/msi/selfreg-table
- **Confidence**: high
- **Why it matters here**: This argues for authoring TSF/COM keys as MSI registry rows that the installer tracks and removes on uninstall. Conflict for the decider: the TSF blog above describes registration through `RegisterProfile`/`RegisterCategory` API calls, which normally run in DllRegisterServer or a custom action.

## Finding: NSIS 3.11 is in nixpkgs as a Linux-hosted makensis with prebuilt Windows stubs

- **Claim**: nixpkgs `nsis` 3.11 builds `makensis` from source for `platforms.unix` with `SKIPSTUBS=all`, and copies `Contrib`, `Include`, `Plugins` and `Stubs` from the official prebuilt `nsis-3.11.zip`. NSIS docs say `RegDLL` "Loads the specified DLL and calls DllRegisterServer", and `UnRegDLL` likewise calls DllUnregisterServer. By default, 32-bit apps on 64-bit Windows see only the 32-bit registry view, and `SetRegView 64` gives access to the 64-bit view.
- **Source**: nixpkgs `pkgs/by-name/ns/nsis/package.nix` (lines 16-48, 73-76); https://nsis.sourceforge.io/Docs/Chapter4.html (sections 4.9.2.20, 4.9.3.15-16).
- **Confidence**: medium
- **Why it matters here**: NSIS can also produce the installer from Linux Nix, but its stubs are binary blobs from upstream, not built from source. The installer process is 32-bit unless built as amd64. A 32-bit installer cannot `LoadLibrary` the x86_64 TSF DLL for `RegDLL`, so it would have to run the 64-bit regsvr32 or a helper instead; that limit is inferred, not stated in the docs.

## Finding: Existing flake pieces are reusable for a cross derivation; the migration cost is new outputs, not a rewrite

- **Claim**: `flake.nix` has `systems = [ "x86_64-linux" ]` and builds every package from `nixpkgs.legacyPackages.${system}`. `nix/mitsume.nix` exports `engineSrc`, `ggmlSrc`, `ggmlBuild.{nativeBuildInputs,linkGgml,cflags}`, `bundle`, `englishDat` and `cargoOutputHashes` as plain values, with no fcitx5 dependency. `nix/package.nix` is Linux-only (`meta.platforms = lib.platforms.linux`, patchelf, fcitx5, CMake-driven cargo).
- **Source**: `/home/yuta/Documents/fluentim/flake.nix`; `/home/yuta/Documents/fluentim/nix/mitsume.nix`; `/home/yuta/Documents/fluentim/nix/package.nix` lines 80-157.
- **Confidence**: high
- **Why it matters here**: A Windows output can live under the existing `x86_64-linux` system as `pkgs.pkgsCross.<mingw-or-msvc>.callPackage …`. It would reuse the same pins, ggml link trick, CPU flags, model bundle and licence files, so the "same candidates on both systems" goal (SC6) shares one engine and bundle derivation. No new nixpkgs pin or flake input is needed for the mingw route.

## Assigned questions — answers

- Toolchain: mingw-w64 (GNU ABI) or clang-cl/MSVC ABI from Nix for a TSF in-process COM DLL plus ggml's C++; which C++ runtime is linked and how; is mingw ggml performance acceptable. → Both exist at the pinned nixpkgs. **mingw-w64**: `pkgsCross.mingw-msvcrt-x86_64` (alias `mingwW64`; gcc 15.3, mingw-w64 13, rustc 1.95, `x86_64-pc-windows-gnu`, Tier 1 but unmaintained) or `ucrt64`/`mingw-ucrt-x86_64-llvm` (gnullvm, Tier 2). It is free and needs no config flag. The C++ runtime is libstdc++ plus mcfgthread (thread model "mcf"). rustc adds static `-lgcc_eh -l:libpthread.a` but never libstdc++, and the pinned build.rs emits nothing for Windows. fluentim must therefore add libstdc++ itself, statically for a self-contained DLL, at the RUSTFLAGS level so that the dependency's cdylib also links. mcfgthread is LGPL+GCC RLE upstream (nixpkgs meta says GPL3+, a conflict) and must be either shipped as a DLL or linked statically. **clang-cl/MSVC ABI**: `pkgsCross.x86_64-windows` is unfree and needs `config.microsoftVisualStudioLicenseAccepted`. The C++ runtime is the MSVC STL/CRT with `/MD` (VC++ redistributable DLLs) or `/MT` plus Rust `+crt-static`, and the two must match. It also forces patching `GGML_NATIVE` (FindSIMD try-run), and the bridge's AVX-512 kernels lack target attributes under `_MSC_VER`. **Performance**: no reliable source benchmarks mingw against MSVC ggml. Kernels are ISA-flag and intrinsic driven, and the charter excludes Windows latency from the success criteria. (Findings: toolchain, MSVC-ABI cross, Rust tiers, windows-gnu link, mcf thread model, bridge target attributes, CRT matching, no benchmark.)
- How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev. → Keep the rev and change only the build environment and build files in Nix: **Toolchain**: export a `CMAKE_TOOLCHAIN_FILE` environment variable (CMake ≥3.21; the pin has 4.1.6) naming `CMAKE_SYSTEM_NAME Windows` and the cross compilers. The unmodified build.rs spawns cmake and inherits it. **CPU floor**: `GGML_NATIVE` is FORCE-set ON by the bridge CMakeLists, so `-D` cannot turn it off. Under mingw GCC this is harmless: the cc-wrapper strips `-march=native`, and the existing `NIX_CFLAGS_COMPILE = "-mavx -mavx2 -mfma -mf16c"` reaches the host-role cross compiler, giving the same AVX2/FMA/F16C floor as Linux. Under clang-cl the bridge CMakeLists must be edited with `substituteInPlace` to `GGML_NATIVE OFF` plus `GGML_AVX2 ON`, because NATIVE runs `check_c_source_runs`. **Library names (mingw)**: ggml's `if (WIN32) set(CMAKE_STATIC_LIBRARY_PREFIX "")` yields `ggml.a`, which rustc's windows-gnu `static=ggml` lookup (`libggml.a` only) will not find. Patch that line in the Nix-linked `third_party/ggml` copy or provide `lib`-prefixed copies. **Runtime libs**: add the C++ runtime through target RUSTFLAGS, or a Nix patch of build.rs's link section, because the cdylib crate-type also links. The existing `linkGgml` `third_party/ggml` placement is reused unchanged. None of these touch inference code; all are build-step changes as the charter allows. They were read in source and not built. (Findings: build.rs, lib prefix, toolchain env, GGML_NATIVE.)
- Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration. → Candidates: **msitools/wixl** (nixpkgs 0.106) builds MSI natively on Linux. It is free and built from source, with RegistryKey/Value, CustomAction (DllEntry/ExeCommand), MajorUpgrade, `InstallScope="perMachine"`→`ALLUSERS=1` and Win64. It has no SelfReg table and no COM `Class` element, so TSF/COM keys are authored as registry rows or by a custom action calling DllRegisterServer. **NSIS 3.11** (nixpkgs) runs makensis on Linux but ships prebuilt upstream stubs. It has `RegDLL`/`UnRegDLL` and needs `SetRegView 64`; a 32-bit installer cannot load the x64 DLL itself (inferred). **WiX v4+** is a .NET tool absent from nixpkgs, and no source shows it working under Wine or on Linux. **Registration scope**: TSF registration writes HKLM (Microsoft TSF blog: "full admin rights"; Praetorian: HKCU TSF entries are not functional), so the install must be per-machine and elevated. Per-user data stays in %LOCALAPPDATA%/%APPDATA%. **Conflict for the decider**: Microsoft's MSI guidance strongly discourages self-registration in favour of registry tables, while the TSF registration path documented by Microsoft is the RegisterProfile/RegisterCategory API. (Findings: TSF HKLM, wixl, SelfReg, NSIS.)

## Dead ends

- WiX toolset under Wine or .NET on Linux — the search returned only the WiX NuGet/.NET tool pages and a 2014 Mono issue; no current source shows a working Linux or Wine MSI build, and nixpkgs does not package WiX.
- A Microsoft page stating explicitly which hive `ITfInputProcessorProfileMgr::RegisterProfile` writes — the current "Text Service Registration" docs do not name the hive; only the archived TSF blog does.
- A Cargo reference statement that dependency crate-types (cdylib) are built — the cargo-targets page is silent; the behaviour was established from this repo's `target/release/deps/libmitsume_ggml-*.so` instead.
- `mcfgthread` static-archive availability in the nixpkgs output — not checkable without building; meson.build was skimmed but the default library type was not confirmed.
- rustc `native_libs.rs` — current master moved the static-lib search into `rustc_codegen_ssa/src/back/link.rs`, which was read instead.
