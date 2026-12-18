# Synthesis — M001 windows-build-skeleton

<!-- Milestone-mode synthesis: Settled lines only, citing the program
     SYNTHESIS decisions, charter constraints and the ROADMAP M001 entry. -->

## Settled

- Windows toolchain — clang-cl / MSVC ABI from Nix (`pkgsCross.x86_64-windows`, Rust `x86_64-pc-windows-msvc`), Microsoft VS licence accepted, static CRT matched between Rust and ggml (.project/SYNTHESIS.md § Windows toolchain (ABI and C++ runtime); User rulings 2026-12-18)
- mitsume-ggml build — Nix-only build-step patch set: env-injected `CMAKE_TOOLCHAIN_FILE`, bridge `GGML_NATIVE` OFF with `GGML_AVX2` ON by Nix substitution, AVX-512 VNNI kernels by compile flags only; rev and inference code unchanged; failure is recorded evidence for the MSVC-on-VM fallback (.project/SYNTHESIS.md § mitsume-ggml build-step patch set (under clang-cl); CHARTER.md Constraints)
- CPU floor — every Windows build checks that no native-arch or AVX-512 flag reaches the compile, and the probe prints `cpu_features()` (.project/SYNTHESIS.md § CPU-floor guard for the Windows build)
- Parity probe — a small probe depending only on fluentim-mitsume, seeded from `fluentim-mitsume-probe`'s fixed reading list, built for Linux and Windows and compared byte-for-byte (.project/SYNTHESIS.md § Conversion-parity check (SC6))
- SSH to the VM — owner steps: fixed `127.0.0.1:2222:22`, `USER_PORTS: "7148,22"`, OpenSSH Server auto-start, key login; preflight before every run (.project/SYNTHESIS.md § SSH access to the WinBoat VM)
- Typing route — SSH-triggered interactive scheduled task (`/it`) runs a helper that sends real virtual keys with SendInput and reads back through UI Automation; QMP send-key is the fallback (.project/SYNTHESIS.md § Automated typing checks in the VM)
- Doc fixes — DOCS-AUDIT queue 4, 6, 8, 10, 11, 12 fix-doc in the first milestone; 1, 2, 3, 5, 7, 9, 13, 14 accept-drift (CHARTER.md Constraints; DOCS-AUDIT.md User rulings)
- Linux version unbroken — workspace tests, D-Bus harness and check-privacy.sh pass (CHARTER.md vetoes; ROADMAP.md M001 SC7)
- Success criteria — ROADMAP.md M001 SC1–SC7 as copied into .project/intent/INTENT.md with edge rulings E1–E10 and prohibitions N1–N7

## For the planner

- **Walking skeleton**: one Nix command builds the Windows parity probe with clang-cl from the pinned mitsume-engine; the parity check copies it to the WinBoat VM over SSH, runs it, and compares its output byte-for-byte with the Linux probe.
- **Wave-1 blockers**: the clang-cl cross-build of pinned mitsume-ggml (AVX-512 VNNI kernels, GGML_NATIVE, static CRT, import table) — its failure stops the milestone for the fallback ruling (INTENT SC2).
