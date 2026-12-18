# Intent — fluentim for Windows: M001 windows-build-skeleton

Lane: milestone

Review panel: off

Finding skeptics: off

Surfaces: Windows probe Nix build, parity check command, VM SSH setup steps, Linux fcitx5 docs

## Summary

A single Linux Nix command cross-builds a Windows x86_64 conversion probe from the pinned mitsume-engine with clang-cl, the probe runs on the WinBoat VM over SSH and returns the same candidates as Linux, the automated typing route into the VM is proven, and the ruled Linux doc fixes land (ROADMAP.md M001 Goal). This milestone burns the riskiest program decisions — the clang-cl toolchain, the Nix-only mitsume-ggml build patch, the CPU-floor guard, VM access and the typing route — before any TSF code is written.

## Problem

The program's whole Windows path depends on assumptions nobody has run: that the pinned mitsume-engine with its ggml cross-compiles from Linux Nix with clang-cl without touching its C++ source, that the result keeps the AVX2/FMA/F16C floor although the VM passes an AVX-512 host CPU through, that the owner's WinBoat VM can be driven from Linux over SSH, and that real key input can reach a desktop app in the VM. Until these are proven, every later milestone is built on guesses. The Linux docs also still contradict the local learning that shipped in PR #5.

## Users

The owner (sole developer, technical, Linux desktop with fcitx5; owns the WinBoat Windows 11 VM). Later milestones serve people who install the Windows build; this milestone has no end-user surface on Windows.

## Success criteria

1. Windows probe Nix build: one Nix command on Linux produces a Windows x86_64 probe executable from the pinned mitsume-engine rev with no diff to engine inference code, and a dependency listing of the executable shows only Windows system DLLs.
2. Windows probe Nix build: the ggml and bridge compiles use the AVX2/FMA/F16C floor with no native-arch flag and no global AVX-512 enablement, and a deliberately injected native-arch flag makes the build fail; if the AVX-512 VNNI kernels cannot be compiled by flags alone, the build failure is recorded as evidence and the milestone stops for the fallback ruling instead of any source edit.
3. VM SSH setup steps: following the written steps on the WinBoat VM gives key-based SSH on 127.0.0.1:2222, and the preflight reports success while the entries are present and prints the re-apply steps when the compose entry is removed.
4. Parity check command: run from Linux, it copies and runs the Windows probe on the VM and reports that the candidates for every fixed reading are byte-identical to the Linux probe output; the VM output includes the `cpu_features()` line.
5. Typing spike: from Linux over SSH, a key sequence typed into Notepad on the VM through the scheduled-task helper is read back by UI Automation as the expected text, and the AppContainer/virtualization status of Notepad and the SC1 browser is recorded.
6. Linux fcitx5 docs: docs/input-log.md, docs/install.md, docs/walkthrough.md and the M008 record state what the six fix-doc rulings require, and DOCS-AUDIT.md marks queue 4, 6, 8, 10, 11 and 12 as planned.
7. The Linux workspace tests pass, the D-Bus harness prints `ALL PASSED`, and `scripts/check-privacy.sh` passes.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | boundary | held-out | "Only Windows system DLLs" means every imported DLL is one that ships in C:\Windows\System32 on Windows 10/11 (e.g. KERNEL32, USER32, ADVAPI32, ole32, OLEAUT32, bcrypt, ntdll, api-ms-win-core-*); any VCRUNTIME*, MSVCP*, ucrtbase, api-ms-win-crt-*, libstdc++, libgcc or other non-system DLL import fails the check (static CRT). A test checks the import table of the built probe against this rule. |
| E2 | SC2 | boundary | held-out | The guard fails the build when any of `-march=native`, `-mtune=native`, `-mavx512*`, `/arch:AVX512` or `/arch:AVX10*` reaches a Windows ggml/bridge compile line; the injected-flag test injects `-march=native` and expects the build to fail. |
| E3 | SC4 | encoding | held-out | Both probes write UTF-8 with LF line endings and no BOM; the comparison is byte-for-byte with no normalization, and a CRLF or BOM difference counts as a mismatch. |
| E4 | SC4 | precision | held-out | Parity compares each reading's candidate surfaces and their order only; scores are not part of the compared output (MSVC and GCC/Clang floating point may differ in the last bits), so the probe prints scores, if at all, outside the compared section. |
| E5 | SC4 | empty | dismissed | the reading list is the fixed non-empty list from `fluentim-mitsume-probe`; a reading with zero candidates is compared like any other (both sides must print the same empty list). |
| E6 | SC3 | idempotency | criterion SC3 | the preflight is read-only and is run both with the entries present and with the compose entry removed, as SC3 states. |
| E7 | SC5 | encoding | held-out | The spike types the ASCII sequence `fluentim 123` (US virtual keys, no IME active) into a new empty Notepad document and the UI Automation read-back must equal exactly `fluentim 123`. |
| E8 | SC5 | concurrency | held-out | The helper opens its own new Notepad window and closes it without saving; it never types into a window it did not open, and the scheduled task is deleted after the run. |
| E9 | SC6 | none | dismissed | documentation edits have no data shape; SC6 is checked by reading the four files and the DOCS-AUDIT rows. |
| E10 | SC7 | none | dismissed | existing commands with fixed pass/fail output (`cargo test`, harness `ALL PASSED`, check-privacy exit code). |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC3 | expose the VM's SSH beyond this machine or allow password login | criterion SC3 | SC3 requires the port on 127.0.0.1 only and key-based login; the written steps disable password authentication for that sshd. |
| N2 | SC5 | leave a persistent auto-run task or a stored Windows password on the VM | judgment | the reviewer checks that the helper's scheduled task runs only on demand in the logged-on session, stores no password (`/it`, no `/rp`), and is removed after the spike. |
| N3 | SC1 | redistribute Microsoft SDK/MSVC files beyond what the licence allows | judgment | the probe links the CRT statically and the Nix output contains no copied SDK/MSVC headers, import libraries or DLLs; the licence acceptance stays a build-time flag. |
| N4 | SC2 | none | dismissed | compiler-flag checks inside the build affect no person directly. |
| N5 | SC4 | carry the owner's typed text or learn/log files to the VM | dismissed | the probe's only input is the fixed public reading list from `fluentim-mitsume-probe` and the model bundle; no user data is involved. |
| N6 | SC6 | describe learning as leaving the machine, or claim a Windows version already exists | judgment | the reviewer checks that the edited docs keep stating learning stays local (no network) and do not announce Windows support before it ships. |
| N7 | SC7 | none | dismissed | existing Linux test commands; no new behavior reaches a person. |

## Scope: in

- clang-cl / MSVC-ABI cross toolchain in the Nix flake (`pkgsCross.x86_64-windows`, Rust `x86_64-pc-windows-msvc`, licence acceptance per the 2026-12-18 ruling), static CRT matched between Rust and ggml so outputs import only Windows system DLLs
- Nix-only build-step patch of pinned mitsume-ggml for Windows: env-injected CMake toolchain file, bridge `GGML_NATIVE` forced OFF with `GGML_AVX2` ON, AVX-512 VNNI bridge kernels resolved by compile flags only; rev and inference code unchanged
- CPU-floor guard: a native-arch flag reaching the Windows compile fails the build; the probe prints `cpu_features()` on the VM
- Headless SC6 parity probe depending only on fluentim-mitsume, seeded from the fixed reading list of `fluentim-mitsume-probe`, built for Linux and Windows from the same engine and bundle derivations with the same thread count and FP state
- Prepared owner steps for SSH into the WinBoat VM (fixed loopback `127.0.0.1:2222:22`, `USER_PORTS`, OpenSSH Server capability, key login) and a preflight that checks the compose entries and reachability and prints the re-apply steps when they are gone
- Linux-to-VM parity check: copy the probe over SSH, run it, compare its output byte-for-byte with the Linux run
- Typing-route spike: an SSH-triggered interactive scheduled task sends real virtual-key input into Notepad and reads the text back through UI Automation; records whether Notepad and the SC1 browser are AppContainer or MSIX-virtualized hosts and which session receives the keys
- Docs-audit fix-doc rulings: queue 4 (docs/input-log.md), 6 (docs/install.md learning-store row), 8 (annotation added to the M008 record without rewriting it), 10, 11, 12 (docs/walkthrough.md config table, summary line, learning walkthrough steps)

## Scope: out (vetoes)

- Neutral-core extraction and Windows paths/log — M002
- TSF text input processor, installer and any user-visible Windows typing — M003
- MSVC build on the VM — allowed only under the charter fallback ruling with recorded evidence that the cross-build fails or is too slow
- mingw-w64 GNU ABI — ruled out by the 2026-12-18 toolchain ruling ("clang-cl（MSVC 形式）、Microsoft のライセンスに同意 (推奨)")
- Docs-audit queue 1, 2, 3, 5, 7, 9, 13, 14 — accept-drift, not to be raised again
- Any change to the pinned mitsume-engine rev or its inference code (charter veto)
- Network access from the IME; GPU or inference libraries other than the pinned mitsume-engine with its ggml; IMM32; ARM64 (charter vetoes)
- Breaking the Linux fcitx5 version (charter veto; SC7)

## Constraints

- Inherited from CHARTER.md: targets Linux x86_64 (fcitx5, unchanged) and Windows 10/11 x86_64 with AVX2, FMA and F16C; Windows 11 verified on the owner's WinBoat VM, Windows 10 documented as unverified; everything built from the Nix flake on Linux by cross-compilation; shared crates stay platform-neutral; privacy and provenance checks keep passing; third-party licences ship with outputs; latency is not a Windows success criterion.
- Toolchain: clang-cl / MSVC ABI with `config.microsoftVisualStudioLicenseAccepted = true` (owner ruling 2026-12-18).
- Unsigned outputs in this program (owner ruling 2026-12-18).
- The VM is the owner's WinBoat (dockur/windows 6.05, Windows 11 Japanese, podman, `~/.winboat/podman-compose.yml`); changes to the VM and its compose file are made by the owner following written steps; agents never print VM credentials.
- Heavy checks run once in the authoritative/project Verify, not repeatedly per coder (owner preference).
- Repository: origin github.com/YuSabo90002/fluentim; bound branch gsd-path/M001; integration `direct` onto `main`.

## Current state (brownfield only)

- **What exists**: Rust 2024 workspace of 7 crates (rule, input, log, paths, mitsume, fcitx5, eval) plus a C++20 fcitx5 addon built by CMake through the Nix flake (x86_64-linux only); the pinned mitsume-engine (mitsume-core, mitsume-ggml with ggml) is built by its own build.rs via CMake with `GGML_NATIVE ON` and no Windows branch; ggml's CPU floor comes from `NIX_CFLAGS_COMPILE` (`-mavx -mavx2 -mfma -mf16c`); `fluentim-mitsume-probe` exists in crates/eval/src/bin; 506 tests; no CI.
- **Must not break**: the Linux fcitx5 IME and its tests, the D-Bus harness, check-privacy.sh and check-provenance.sh.
- **Doc-vs-code rulings**: queue 4, 6, 8, 10, 11, 12 → fix-doc; queue 1, 2, 3, 5, 7, 9, 13, 14 → accept-drift (CHARTER.md Constraints; DOCS-AUDIT.md User rulings).
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- clang-cl may not compile the bridge AVX-512 VNNI kernels without raising the ISA floor or editing source; that evidence unlocks the MSVC-on-VM fallback and reshapes every later Windows build
- The VM passes through an AVX-512 host CPU, so only the build-time guard, not a VM run, catches an ISA leak
- WinBoat's RDP session may own the desktop, so SendInput from a scheduled task may not reach Notepad; QMP key injection is the fallback
- The Microsoft SDK in the build closure is unfree and may be heavy or fragile to fetch through Nix

## Open questions

- None

## Corrections

- C1 2026-12-18: "承認して M001 を始める" (roadmap approved; M001 derived from its entry)
- C2 2026-12-18: edge rulings E1–E8 — "この案でよい (推奨) — 6 つを、それぞれ名前の付いたテストで固定します。E4 は、成功の条件⑥の「同じ候補」を「同じ表記が同じ順で並ぶこと」と読む判断です。"
- C3 2026-12-18: prohibitions N1–N7 — "この案でよい (推奨) — N1 は成功の条件③で確かめます。N2・N3・N6 は、最後の検査で検査役が見て判断します。"
- C4 2026-12-18: evidence reach for SC3–SC5 (the VM) — "その場で回し、結果を記録する (推奨) — 作業中に「SSH を設定して VM を起動しておいて」とお願いします。その上で SSH 経由で動かし、出力をそのまま証拠として残します。検査役はその記録を読みます。"
- C5 2026-12-18: intent approval — "承認して計画へ (推奨)"
