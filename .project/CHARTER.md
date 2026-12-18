# Charter — fluentim for Windows (TSF)

Review panel: off

## Vision

fluentim becomes a Japanese implicit-commit IME on both Linux (fcitx5) and Windows (TSF). The judgment, input state machine, conversion (pinned Mitsume) and local learning are shared Rust crates, so the same typing gives the same candidates on both systems; the existing fcitx5 version keeps working ("Linux と Windows の両方 (推奨)"). The Windows version is built from Linux through Nix and handed to other people as an installer ("インストーラーで配る — MSI などのインストーラーを作り、他の人にも配れる形にします。署名は別に決めます。").

## Full scope: in

- Shared core: split what is platform-neutral (judge worker, config.txt parsing, learning tracker, learn/log gating, per-user paths) out of the fcitx5-specific code so the fcitx5 frontend and a TSF frontend both use it; `fluentim-log`'s file writing (learn store; input log on Linux) works on both systems with a Windows replacement for the 0700/0600 rule and XDG paths.
- Windows build: cross-build of the TSF DLL, the shared crates and the pinned mitsume-engine (with its ggml) from Linux Nix (mingw or clang-cl); the pinned mitsume-engine rev stays fixed and only its build steps (build.rs, CMake settings) are patched in Nix — "Nix でパッチを当てる (推奨) — 版（rev）は固定のまま、ビルドの手順（build.rs と CMake の設定）だけを Nix のパッチで直します。推論のコードは変えません。"
- TSF frontend: a TSF text input processor (in-process COM DLL) that drives the shared input machine: implicit commit with the underlined preedit, Ctrl+J candidate reselection with a candidate window, the arrow-key edit mode, English mixed typing, the same keys as the fcitx5 version.
- Windows features: local learning on by default (saved under the per-user profile, e.g. %LOCALAPPDATA%), config.txt with the same keys (e.g. %APPDATA%\fluentim\config.txt), and the sensitive-field gate — "TSF の欄の情報で止める (推奨) — TSF が知らせる「パスワード」「入力を無効」などの欄では覚えず、端末とパスワード管理ソフトの既定の除外リスト（Windows 版）も持ちます。Linux 版と同じ考え方です。"
- Installer: an installer (MSI or similar) that installs the DLL and the model bundle, registers and unregisters the TSF profile; code signing is decided separately (open question).
- Windows verification: automated install/registration and typing checks run from this Linux machine against the owner's WinBoat Windows 11 VM over SSH (OpenSSH server in Windows, port 22 published on 127.0.0.1 only in the WinBoat podman compose — the owner applies the prepared steps), plus a manual walkthrough on the VM — "SSH を足す (推奨)".
- Documentation for Windows (install, use, configuration, learning, files) and the doc fixes ruled at define (DOCS-AUDIT queue 4, 6, 8, 10, 11, 12: fix-doc).

## Full scope: out (vetoes)

- Network access from the IME, including update checks — "通信しない (推奨) — IME からネットワークに一切つながない。更新の確認もしない。"
- GPU inference and any inference library other than the pinned mitsume-engine (with its ggml), e.g. onnxruntime, DirectML, llama.cpp — "GPU と他の推論ライブラリを使わない (推奨) — CPU だけ。固定版 mitsume-engine（ggml）以外の推論ライブラリ（onnxruntime・DirectML など）は入れない。"
- IMM32 support — owner ruling 2026-12-18: "入力の仕組みは TSF だけ（IMM32 なし）".
- ARM64 Windows and any non-x86_64 target — "Windows 10/11 の x86_64、AVX2 必須 (推奨) — … ARM64 は対象外です（aarch64 を外した判断とそろいます）。"
- Breaking the Linux fcitx5 version: no milestone may leave the workspace tests or the D-Bus harness failing — "fcitx5 版を壊さずに TSF 版を足します".
- Changing the pinned mitsume-engine's inference code or moving to another rev for the port (build steps may be patched in Nix only).
- Learning or logging in password, input-disabled or otherwise sensitive fields.

## Constraints

- Targets: Linux x86_64 (fcitx5, unchanged) and Windows 10/11 x86_64 with AVX2, FMA and F16C (the same CPU floor as the Linux build). Windows 11 is verified on the owner's WinBoat VM (dockur/windows, Windows 11, Japanese); Windows 10 is documented as unverified — "11 で確かめる、10 は未確認と書く (推奨)".
- Build: everything is built from the Nix flake on Linux by cross-compilation. Fallback ruling: "VM 上の MSVC に切り替えてよい — クロスビルドが通らなければ、WinBoat の中で MSVC でビルドする方式に移ってかまいません。" A switch to MSVC is made only with recorded evidence that the cross-build fails or is too slow.
- Shared crates (rule, input, mitsume, learning) stay platform-neutral; the fcitx5 build, its tests and the D-Bus harness pass at every milestone.
- Privacy checks (`scripts/check-privacy.sh`) and provenance checks keep passing on Linux and gain Windows equivalents where they apply (no network APIs, writes only in the log/learn writer).
- Third-party licenses and attribution (Mitsume engine and model, ggml, SCOWL, Mozc single-kanji table, Unicode data) ship inside the Windows installer as they do in the Nix output.
- Latency is not a program success criterion on Windows (the VM cannot measure on a quiet host); the Linux latency rules stay as they are.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`; milestones restart at gsd-path/M001 (the earlier program's .project/ lives in git history and tags milestone/001–010).
- Docs-audit rulings (define 2026-12-18): queue 4, 6, 8, 10, 11, 12 fix-doc — "全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。"; queue 1, 2, 3, 5, 7, 9, 13, 14 accept-drift — "未確認のまま受け入れる (推奨) — accept-drift。Windows のプログラムとは関係が薄く、確かめるには高い検査が要ります。後の監査では候補に出しません。"

## Program success criteria

1. On the WinBoat Windows 11 VM, fluentim installed from the installer appears as a Japanese input method, and typing romaji in Notepad and in a browser text field commits Japanese by implicit commit (no conversion key).
2. On Windows, Ctrl+J candidate reselection, the arrow-key edit mode, local learning (a reselected candidate is offered first next time, and survives a restart) and config.txt keys work as on Linux.
3. On Windows, nothing is learned in a password field or an input-disabled field: the learn files do not change after typing there.
4. The Linux fcitx5 version keeps passing the workspace tests and the D-Bus harness (`ALL PASSED`) at the last milestone.
5. The Windows installer is built from Linux by one Nix command (or, only under the recorded fallback ruling, by the documented MSVC build on the VM); the Windows build contains no network code and no inference library other than the pinned mitsume-engine with its ggml.
6. For the same readings, the Windows build returns the same conversion candidates as the Linux build (a fixed list of readings compared on both).

## Open questions

- [RESEARCH] Toolchain: mingw-w64 (GNU ABI) or clang-cl/MSVC ABI from Nix for a TSF in-process COM DLL plus ggml's C++; which C++ runtime is linked and how; is mingw ggml performance acceptable.
- [RESEARCH] How to patch the pinned mitsume-ggml build.rs/CMake in Nix for a Windows target (toolchain file, `GGML_NATIVE OFF` with AVX2/FMA/F16C, runtime libs) without changing the rev.
- [RESEARCH] Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration.
- [RESEARCH] TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list.
- [RESEARCH] Shared-crate split: reuse the fluentim-fcitx5 C ABI from the TSF layer or extract a frontend-neutral crate; what `fluentim-eval` keeps depending on.
- [RESEARCH] Windows replacements for XDG paths, the 0700/0600 permission rule and the `.git`-ancestor refusal; Windows behavior of memmap2 and path handling in the pinned engine.
- [RESEARCH] Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks.
- [NEEDS-USER] Code signing of the DLL and installer ("署名は別に決めます").

## Corrections

- 2026-12-18: "Windows版を新しいプログラムとして作る。判断: 入力の仕組みは TSF だけ（IMM32 なし）、ビルドは Linux の Nix からクロスビルド（mingw か clang-cl）"
- 2026-12-18: the earlier program (M001–M010, fluentim own engine / 脱 sweet-ime) is complete and retired from the tree; numbering restarts at M001 — "M001 から始め直す (推奨)". Its veto "learning from the user" is lifted — "むしろこれは有効にするべきだな"; "own windows" and "user dictionaries" are not carried over (the owner selected only the network and GPU/inference-library vetoes).
- 2026-12-18: the Windows input log is not in the program scope (the owner selected learning, candidates/edit mode and config.txt, not the input log).
- 2026-12-18 (decide checkpoint): code signing — "このプログラムでは署名しない (推奨) — 証明書はまだなく、VM での確認に署名は要りません。未署名だと、入れるときに SmartScreen の警告が出ます。そのことを導入のドキュメントに書き、署名は後で足せる形にしておきます。" Toolchain — "clang-cl（MSVC 形式）、Microsoft のライセンスに同意 (推奨)" (the open question on signing is answered; the Visual Studio licence is accepted for the Nix cross toolchain).
