# Research Handoff

Phase: research
Status: complete
Intent: `.project/CHARTER.md`

## Dispatch

- `domain` — dispatched → `.project/research/evidence-domain.md` — TSF text-service essentials for an implicit-commit IME and how to drive typing in a Windows VM
- `stack` — dispatched → `.project/research/evidence-stack.md` — Nix cross toolchain for a TSF COM DLL plus ggml, mitsume-ggml build patching, installer tooling from Linux
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — mitsume-ggml cross-build traps, Windows paths/permissions/memmap, WinBoat SSH stability
- `similar` — dispatched → `.project/research/evidence-similar.md` — open-source TSF IMEs and how they build, install and register
- `capability-map` — dispatched → `.project/research/evidence-capability-map.md` — program scope: what exists vs. what must be built, and the shared-crate split

## Question assignments

- `[RESEARCH] Toolchain: mingw-w64 (GNU ABI) or clang-cl/MSVC ABI from Nix for a TSF in-process COM DLL plus ggml's C++; which C++ runtime is linked and how; is mingw ggml performance acceptable.` → `stack`
- `` [RESEARCH] How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev. `` → `stack`, `pitfalls`
- `[RESEARCH] Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration.` → `stack`, `similar`
- `[RESEARCH] TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list.` → `domain`, `similar`
- `` [RESEARCH] Shared-crate split: reuse the fluentim-fcitx5 C ABI from the TSF layer or extract a frontend-neutral crate; what `fluentim-eval` keeps depending on. `` → `capability-map`
- `` [RESEARCH] Windows replacements for XDG paths, the 0700/0600 permission rule and the `.git`-ancestor refusal; Windows behavior of memmap2 and path handling in the pinned engine. `` → `pitfalls`
- `[RESEARCH] Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks.` → `pitfalls`, `domain`
