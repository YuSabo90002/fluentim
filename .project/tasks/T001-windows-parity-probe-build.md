---
id: T001
title: 固定版の mitsume-engine から clang-cl（MSVC 形式・静的 CRT）で Windows x86_64 の一致確認プローブを 1 つの Nix コマンドで作り、AVX2/FMA/F16C の床を守る検査と、System32 の DLL だけを読むことの検査を足し、Linux 版（テスト・D-Bus ハーネス・秘匿検査）を壊さない
wave: 1
deps: []
status: done
agent: build_T001
base: d46e57dda31d09150f9268987c283b67640f21ac
worktree: null
task_branch: null
files:
  - flake.nix
  - nix/mitsume.nix
  - nix/windows-toolchain.nix
  - nix/windows-floor-guard.sh
  - nix/parity-probe.nix
  - Cargo.toml
  - Cargo.lock
  - crates/parity/Cargo.toml
  - crates/parity/src/lib.rs
  - crates/parity/src/main.rs
  - crates/parity/tests/output.rs
  - crates/mitsume/src/lib.rs
  - crates/eval/src/bin/fluentim-mitsume-probe.rs
  - scripts/check-windows-output.sh
  - scripts/tests/check-windows-output-test.sh
  - scripts/tests/windows-floor-guard-test.sh
---

# T001 — 固定版の mitsume-engine から clang-cl（MSVC 形式・静的 CRT）で Windows x86_64 の一致確認プローブを 1 つの Nix コマンドで作り、AVX2/FMA/F16C の床を守る検査と、System32 の DLL だけを読むことの検査を足し、Linux 版（テスト・D-Bus ハーネス・秘匿検査）を壊さない

## Context

Program SYNTHESIS (§ Windows toolchain, owner ruling 2026-12-18 "clang-cl（MSVC 形式）、Microsoft のライセンスに同意 (推奨)") settles clang-cl / MSVC ABI from Nix: `pkgsCross.x86_64-windows`, Rust `x86_64-pc-windows-msvc`, `config.microsoftVisualStudioLicenseAccepted = true`, static CRT on both sides (`/MT` via `CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded`, Rust `+crt-static`) so the output imports only system DLLs. § mitsume-ggml build-step patch set: keep the pinned rev and build.rs; export `CMAKE_TOOLCHAIN_FILE` (CMAKE_SYSTEM_NAME Windows, CMAKE_SYSTEM_PROCESSOR x86_64, clang-cl/lld-link/llvm-lib, static MSVC runtime) so the build.rs-spawned CMake targets Windows; substitute, in the bridge CMake file (cpp/CMakeLists.txt of the vendored mitsume-ggml crate), the line `set(GGML_NATIVE ON CACHE BOOL "" FORCE)` to OFF and set `GGML_AVX2 ON` (MSVC branch → `/arch:AVX2` with AVX2/FMA/F16C defines, no FindSIMD try-run). The bridge AVX-512 VNNI kernels (`cpu_kernels.hpp` lines 176-194, 1835-1908: `MITSUME_TARGET_*` expand to nothing under `_MSC_VER`, `MITSUME_HAVE_AVX512VNNI_TARGET` defined for `_MSC_VER >= 1929`) must be resolved by compile flags only — never by enabling AVX-512 globally or per source, never by editing kernel source. § CPU-floor guard: every Windows build fails when a native-arch flag reaches the compile, and the probe prints `cpu_features()`. § Conversion-parity check: a small probe depending only on fluentim-mitsume (fluentim-eval is Linux-only through `libc::sched_*`), seeded from `fluentim-mitsume-probe`'s fixed reading list, built for Linux and Windows from the same engine and bundle derivations, same thread count and FP state. Confidence of the clang-cl route is low: this task is the wave-1 burn-down; its failure is the recorded evidence for the charter's MSVC-on-VM fallback.

## Approach

- Stop rule (INTENT SC2, charter veto): if the AVX-512 VNNI bridge kernels (or anything else in pinned mitsume-ggml/ggml) cannot be compiled by clang-cl through flags and Nix build-step changes alone, do not edit any C++ source, do not change `engineRev`/`engineHash` in `nix/mitsume.nix`, do not switch to mingw-w64 or any GNU ABI target, and do not enable AVX-512 by any flag. Record in the Log the exact failing compile command, the clang-cl diagnostics (first ~40 lines), each flag-only option tried and its result, then stop with `NEEDS-ORCHESTRATOR: clang-cl cannot compile the pinned bridge AVX-512 VNNI kernels by flags alone — readings: MSVC-on-VM fallback ruling | NEEDS-USER`. Candidate flag-only options to try first (not exhaustive, not prescriptive): making the `_MSC_VER >= 1929` test false through clang-cl's MSVC-compatibility version flag for the bridge sources only (watch MSVC STL's compiler-version check; `_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH` is a define, not a source edit), or other per-target CMake options injected by the toolchain file.
- Toolchain (`nix/windows-toolchain.nix`): a separate `import nixpkgs { localSystem = "x86_64-linux"; config = { microsoftVisualStudioLicenseAccepted = true; allowUnfreePredicate = <only the MSVC/Windows SDK packages>; }; }` used only by the Windows outputs; the Linux outputs keep `nixpkgs.legacyPackages` untouched (pure evaluation, no `--impure`, no `NIXPKGS_ALLOW_UNFREE`). It exports the CMake toolchain file, the guard-wrapped compilers and the mitsume-ggml substitution so later milestones (TSF DLL) reuse them. CMake reads `CMAKE_TOOLCHAIN_FILE` from the environment (≥3.21; pinned 4.1.6); the nixpkgs cmake setup hook does not reach a build.rs-spawned cmake (evidence-stack § CMake picks up a toolchain file from the environment).
- mitsume-ggml patch: apply the `GGML_NATIVE` OFF / `GGML_AVX2` ON substitution to the vendored crate copy inside the build (the vendored crates carry empty `.cargo-checksum.json` files, evidence-pitfalls § The vendored engine crates carry empty checksum lists). Reuse `mitsume.ggmlBuild.linkGgml` for the `third_party/ggml` placement. On WIN32 ggml names its libs `ggml.lib` etc., which matches rustc's MSVC `static=ggml` lookup; build.rs emits no C++ runtime link lines for Windows, which is right for the MSVC ABI (the CRT/STL come from the static CRT).
- CPU-floor guard (`nix/windows-floor-guard.sh`, INTENT E2): a compiler wrapper or launcher that sees the arguments exactly as CMake passes them to every Windows ggml/bridge C/C++ compile (including configure-time try-compiles), before any Nix cc-wrapper stripping, and exits non-zero with `windows-floor-guard: forbidden flag <flag>` on stderr when any argument matches `-march=native`, `-mtune=native`, `-mavx512*`, `/arch:AVX512` or `/arch:AVX10*` (also the `-`-prefixed `/arch` spellings clang-cl accepts). The guard is an executable script callable directly with arguments, so the test can exercise it without a build. The injected-flag variant reaches the guard through the same derivation (e.g. an override argument that adds a flag to the ggml/bridge compile), not through a separate code path.
- Probe crate `crates/parity` (package `fluentim-parity`, bin `fluentim-parity-probe`): depends only on `fluentim-mitsume` and `anyhow` (no fluentim-eval, no libc). It sets MXCSR to 0x1F80 (round-to-nearest, no FTZ/DAZ, all exceptions masked) before opening the engine, opens `Mitsume::open(<BUNDLE_DIR>, 1)`, converts each `fluentim_mitsume::PROBE_READINGS` entry with k = 5 and writes the output of the Interface contract with `\n` line endings, UTF-8, no BOM, and no score anywhere (INTENT E3, E4 are pinned by T003's tests on this format). Keep the rendering in `crates/parity/src/lib.rs` (e.g. a function returning the whole output as a `String` for a bundle dir) with `crates/parity/src/main.rs` only printing it, because `crates/parity/tests/output.rs` must not spawn the binary: `scripts/check-privacy.sh` check 3 forbids `Command::new` anywhere under `crates/` (its `CODE_COMMAND_ALLOW` is empty, and stays empty). The test calls the library on `FLUENTIM_TEST_MITSUME` (pattern of `crates/mitsume/tests/engine.rs:12-25`) and checks the format: header lines, exactly one `== compared ==` line, ten readings, no `\r`, no BOM, no `score`.
- Reading list: `fluentim_mitsume::PROBE_READINGS: [(&str, &str); 10]` (internal to this task): move the `READINGS` array of `crates/eval/src/bin/fluentim-mitsume-probe.rs` unchanged into `crates/mitsume/src/lib.rs` as `PROBE_READINGS` and make the eval probe use it; the eval probe's output must stay byte-identical.
- Outputs: `packages.x86_64-linux.parity-probe` (Linux, built like `nix/eval.nix`: `rustPlatform.buildRustPackage -p fluentim-parity`, `mitsume.ggmlBuild` nativeBuildInputs/linkGgml/cflags, `dontUseCmakeConfigure`) and `packages.x86_64-linux.parity-probe-windows` (clang-cl cross). Both take `engineSrc`, `ggmlSrc`, `cargoOutputHashes` from the same `mitsumeFor pkgs` value in `flake.nix`. The Windows output contains only bin/fluentim-parity-probe.exe and share/licenses/ with the mitsume-engine and ggml licence texts (charter: third-party licences ship with outputs).
- Judgment prohibition N3 (SC1) — Must not: redistribute Microsoft SDK/MSVC files beyond what the licence allows. Detail: the probe links the CRT statically and the Nix output contains no copied SDK/MSVC headers, import libraries or DLLs; the licence acceptance stays a build-time flag. `scripts/check-windows-output.sh` therefore also fails on any `*.dll`, `*.lib`, `*.h`, `*.pdb` or other file outside the allowed list in the output, and the acceptance flag never appears in an output file.
- `scripts/check-windows-output.sh <out>` (INTENT E1): lists the PE imports of `<out>/bin/fluentim-parity-probe.exe` (e.g. `llvm-readobj --coff-imports` or `llvm-objdump -p` from the Nix store, provisioned by the script via `nix shell`/`nix build` or run inside `nix develop`; the coder chooses, the script must work from a fresh sidecar) and checks every DLL case-insensitively against an explicit allowlist of DLLs that ship in `C:\Windows\System32` on Windows 10/11 (KERNEL32, USER32, ADVAPI32, ole32, OLEAUT32, bcrypt, bcryptprimitives, ntdll, ws2_32 only if actually imported by std, `api-ms-win-core-*`, …). Any `VCRUNTIME*`, `MSVCP*`, `ucrtbase*`, `api-ms-win-crt-*`, `libstdc++*`, `libgcc*`, `libwinpthread*`, `mcfgthread*` or unlisted DLL fails. Output: one line per import, then `check-windows-output: ok` (exit 0) or `check-windows-output: NG <reason>` lines (exit 1); no argument → usage, exit 2. A mode that reads an import list from a file/stdin lets the test feed fixtures.
- Linux must not break (charter veto, SC7): adding the workspace member updates `Cargo.lock` (`--locked` runs everywhere); `scripts/check-privacy.sh` scans `crates/` sources and resolves deps for `x86_64-unknown-linux-gnu` — the probe must not use `Command::new`, sockets or file-writing APIs, and no new external crate should be needed (if one is, its check-privacy deps allowlist consequences are part of this task's diff only through files listed here; otherwise stop and ask). Out-of-scope crate names in check-privacy (`crates/{tsf,tsf-shim,macos,android,installer,settings,ui}/`) must not be used.
- Owner preference ("Verify once"): coders skip the full Verify locally; run the targeted pieces (the Windows build, the two script tests, `cargo test -p fluentim-parity`). New files need `git add -N` before a Nix flake build sees them.

## Interface contract

- Flake outputs: `packages.x86_64-linux.parity-probe` → `$out/bin/fluentim-parity-probe` (Linux x86_64); `packages.x86_64-linux.parity-probe-windows` → `$out/bin/fluentim-parity-probe.exe` (Windows x86_64, MSVC ABI, static CRT). Both built from the same `mitsumeFor pkgs` engine/ggml sources; the bundle is `packages.x86_64-linux.mitsume-v1-nano`.
- CLI: `fluentim-parity-probe <BUNDLE_DIR>` (exactly one argument, the directory with `config.json`, `vocab.json`, `lexicon.dict`, `model.safetensors`). Exit 0 on success; on error a message on stderr starting `fluentim-parity-probe: ` and exit 1; wrong argument count prints `usage: fluentim-parity-probe BUNDLE_DIR` on stderr and exits 2.
- Stdout format (UTF-8, `\n` only, no BOM, no trailing spaces, no score anywhere):
  ```
  tool: fluentim-parity-probe
  cpu features: <fluentim_mitsume::cpu_features().join("+")>
  backend: <Mitsume::backend()>
  threads: 1
  k: 5
  == compared ==
  reading <n>: context <context:?> reading <reading:?>
    candidate <i>: <candidate surface>
  ```
  The `reading`/`candidate` block repeats for n = 0..9 in `PROBE_READINGS` order, candidates in engine order (i from 0). The compared section is every byte after the line `== compared ==\n` to end of output; nothing machine-dependent appears in it.

## Intent coverage

- SC1
- SC2
- SC7

## Acceptance criteria

1. SC1: `nix build .#parity-probe-windows` (pure, one command, on x86_64-linux) produces `bin/fluentim-parity-probe.exe`, a PE32+ x86-64 executable, from the pinned mitsume-engine rev with no diff to engine inference code (`nix/mitsume.nix` `engineRev`/`engineHash` unchanged, no engine C++/Rust source edited; only the Nix build-step substitution), and `bash scripts/check-windows-output.sh <out>` lists its imports and prints `check-windows-output: ok` — only Windows System32 DLLs are imported and the output holds no SDK/MSVC headers, import libraries or DLLs (N3).
2. SC2: every Windows ggml and bridge compile runs with `GGML_NATIVE` OFF and `GGML_AVX2` ON (`/arch:AVX2` level: AVX2, FMA, F16C), with no native-arch flag and no AVX-512 flag; a build with `-march=native` injected into the ggml/bridge compile fails with `windows-floor-guard: forbidden flag -march=native`. If the AVX-512 VNNI kernels cannot be compiled by flags alone, the failing compile and diagnostics are recorded in the Log and the task stops with `NEEDS-ORCHESTRATOR` for the fallback ruling, with no source edit, rev change or mingw switch.
3. Held-out E1 (ruling: "Only Windows system DLLs" means every imported DLL is one that ships in C:\Windows\System32 on Windows 10/11, e.g. KERNEL32, USER32, ADVAPI32, ole32, OLEAUT32, bcrypt, ntdll, api-ms-win-core-*; any VCRUNTIME*, MSVCP*, ucrtbase, api-ms-win-crt-*, libstdc++, libgcc or other non-system DLL import fails the check — static CRT): `scripts/tests/check-windows-output-test.sh <out>` passes on the built probe and shows `check-windows-output.sh` rejecting import-list fixtures containing each of `VCRUNTIME140.dll`, `MSVCP140.dll`, `ucrtbase.dll`, `api-ms-win-crt-runtime-l1-1-0.dll`, `libstdc++-6.dll`, `libgcc_s_seh-1.dll` and an unlisted DLL, and rejecting an output tree with an extra `.dll`/`.lib`/`.h` file.
4. Held-out E2 (ruling: the guard fails the build when any of `-march=native`, `-mtune=native`, `-mavx512*`, `/arch:AVX512` or `/arch:AVX10*` reaches a Windows ggml/bridge compile line; the injected-flag test injects `-march=native` and expects the build to fail): `scripts/tests/windows-floor-guard-test.sh` calls `nix/windows-floor-guard.sh` with each forbidden flag (exit non-zero, guard message) and with the real floor flags such as `/arch:AVX2` (exit 0), then builds the Windows probe with `-march=native` injected and passes only when that build fails and its log contains `windows-floor-guard: forbidden flag -march=native`.
5. `nix build .#parity-probe` gives the Linux probe; run on the `.#mitsume-v1-nano` bundle it prints the Interface-contract format, which `crates/parity/tests/output.rs` checks (ten readings, one `== compared ==` line, no `\r`, no BOM, no `score`), and `fluentim-mitsume-probe` output is byte-identical to before (its readings now come from `fluentim_mitsume::PROBE_READINGS`).
6. SC7: with the bundle env as the repo sets it (`FLUENTIM_TEST_ASSETS`, `FLUENTIM_TEST_MITSUME`, `FLUENTIM_TEST_MITSUME_IME`), `cargo test --workspace --locked` passes in `nix develop`, `crates/fcitx5/tests/run-dbus-harness.sh` on `.#fluentim` prints `ALL PASSED`, and `scripts/check-privacy.sh` passes.

## Verify

```bash
set -o pipefail; t=$(mktemp -d) && w=$(nix build .#parity-probe-windows --no-link --print-out-paths) && bash scripts/check-windows-output.sh "$w" && bash scripts/tests/check-windows-output-test.sh "$w" && bash scripts/tests/windows-floor-guard-test.sh && l=$(nix build .#parity-probe --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && "$l/bin/fluentim-parity-probe" "$mn" > "$t/probe.txt" && grep -qx '== compared ==' "$t/probe.txt" && out=$(nix build .#fluentim --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && { nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" > "$t/harness.txt" 2>&1; cat "$t/harness.txt"; grep -qx 'ALL PASSED' "$t/harness.txt"; } && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh
```

Heavy: yes

## Log

- 2026-12-18 — created by planner
- 2026-12-19 — coder (resumed attempt): reviewed the previous coder's uncommitted work against the contract and kept it; one fix: crates/parity/tests/output.rs now allows 0..=K candidates per reading (INTENT E5: a zero-candidate reading is compared like any other) instead of 1..=K. Implementation: nix/windows-toolchain.nix (separate `import nixpkgs` with microsoftVisualStudioLicenseAccepted + allowUnfreePredicate for win-sdk/xwin-fetch-msvc only; clang-cl wrapper behind nix/windows-floor-guard.sh; CMake toolchain file with /MT (CMAKE_MSVC_RUNTIME_LIBRARY MultiThreaded) and /arch:AVX2 init flags; official Rust 1.95.0 + rust-std x86_64-pc-windows-msvc fixed-output fetch because pkgsCross.x86_64-windows compiler-rt fails at the pinned nixpkgs (`unknown type name 'xf_float'` in divxc3.c); Rust +crt-static); bridge patch at build time: GGML_NATIVE OFF + GGML_AVX2 ON, and `target_compile_options(mitsume_ggml_bridge PRIVATE -fms-compatibility-version=19.28)` so cpu_kernels.hpp's `_MSC_VER >= 1929` test is false and the runtime-dispatched AVX-VNNI/AVX-512 VNNI kernels are not compiled (flag-only, Approach candidate; no source edit, engineRev/engineHash unchanged, no AVX-512 flag). Consequence for T003 parity: the Windows bridge runs its AVX2/FMA kernels on the VM even though the VM CPU has AVX-512 VNNI.
- 2026-12-19 — coder evidence: reproduced the configure with the generated toolchain file (cmake -G Ninja, compile_commands.json): ggml reports "Setting GGML_NATIVE_DEFAULT to OFF" and "Adding CPU backend variant ggml-cpu: /arch:AVX2 GGML_AVX2;GGML_FMA;GGML_F16C"; every compile line carries /arch:AVX2 and -MT, bridge lines add -fms-compatibility-version=19.28, none carries a native/AVX-512 flag. `nix build .#parity-probe-windows` → bin/fluentim-parity-probe.exe + share/licenses/{mitsume-engine,ggml}.txt; `bash scripts/check-windows-output.sh <out>` → format COFF-x86-64, imports bcryptprimitives.dll, api-ms-win-core-synch-l1-2-0.dll, KERNEL32.dll, ntdll.dll, ADVAPI32.dll, `check-windows-output: ok`; check-windows-output-test.sh: all 20 cases passed; windows-floor-guard-test.sh: all 19 cases passed (injected -march=native build fails with `windows-floor-guard: forbidden flag -march=native`); `nix build .#parity-probe` + run on .#mitsume-v1-nano: exit 0, Interface-contract format, one `== compared ==`; no-arg exit 2 with usage, missing bundle exit 1 with `fluentim-parity-probe: ` message; `cargo test -p fluentim-parity --locked`: 2 passed; fluentim-eval bins build (PROBE_READINGS moved verbatim).
- 2026-12-19 — coder full Verify (dispatch_driver.py verify, not evidence): fail, exit 1. Every step passed (Windows build, both script tests, Linux probe, `cargo test --workspace --locked`, D-Bus harness `ALL PASSED`) except the last: `scripts/check-privacy.sh` check 1 `tree: git status --porcelain が空ではありません` listing exactly this task's staged patch; all other check-privacy checks are ok. check-privacy.sh documents `CHECK_PRIVACY_SCOPE=generated` for "自分のパッチを未コミットで持つ task Verify"; the Verify uses the strict default, and neither the script nor the Verify text is mine to edit.
- NEEDS-ORCHESTRATOR: T001's Verify ends with strict `nix develop -c bash scripts/check-privacy.sh`, which fails in a verify sidecar holding this task's uncommitted staged patch (tree check) while every other step passes — how should the Verify be satisfied? — readings: (a) amend the Verify's last step to `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh` (the script's documented task-Verify mode); (b) landing verifies a committed tree, so the strict form passes there and the coder-verify failure is expected; (c) the orchestrator decides the failure is environmental.
- 2026-12-19 — Orchestrator answer: (a) — the Verify's last step becomes `CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh`. scripts/check-privacy.sh:11-14 documents the generated scope for a task Verify that holds its own uncommitted patch, and the landing Verify runs in a sidecar holding the uncommitted patch, so (b) does not hold; SC7's strict check-privacy stays in PLAN.md's project Verify, which runs on the committed tree at ship. Plan-defect repair of the Verify field only; retry from a new base reapplies the preserved patch.
- 2026-12-19 — coder (retry from base d46e57d): applied the preserved product patch /tmp/t001-save/T001-product.patch unchanged (15 product files, all in `files`; new files intent-to-add only, nothing staged or committed); no further product edits. `dispatch_driver.py verify --task-id T001` (not evidence): status pass, exit 0 — Windows probe build and both script tests passed, `cargo test --workspace --locked` all ok, D-Bus harness `ALL PASSED`, `CHECK_PRIVACY_SCOPE=generated` check-privacy `すべて ok`.
- 2026-12-18 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
     Doc-tests fluentim_rule
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・crates/engine/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: crates/paths/src にファイルやディレクトリを作る・書く・権限を変える API はない
  check-privacy: ok code: crates/paths/src で環境変数を読むのは XDG_CONFIG_HOME・XDG_DATA_HOME・HOME だけ
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（8 件）
  check-privacy: すべて ok
  ```
