# Roadmap — fluentim for Windows (TSF)

<!-- Written and owned by /gsd-path-roadmap. Rolling-wave: milestone-granularity
     scope for EVERY milestone; waves and tasks are planned only for the active
     milestone. Never edit a shipped entry except its Status, Archive, and
     Integrated fields; never edit an abandoned entry at all. Lives at
     .project/ top
     level and persists across milestones; it never archives. -->

## Milestones

### M001 — windows-build-skeleton

Goal: A single Linux Nix command cross-builds a Windows x86_64 conversion probe from the pinned mitsume-engine with clang-cl, the probe runs on the WinBoat VM over SSH and returns the same candidates as Linux, the automated typing route into the VM is proven, and the ruled Linux doc fixes land.
Depends on: []
Surfaces: Windows probe Nix build, parity check command, VM SSH setup steps, Linux fcitx5 docs
Status: shipped
Archive: .project/archive/001-windows-build-skeleton
Integrated: null

Scope: in
- clang-cl / MSVC-ABI cross toolchain in the Nix flake (`pkgsCross.x86_64-windows`, Rust `x86_64-pc-windows-msvc`, licence acceptance per the 2026-12-18 ruling), static CRT matched between Rust and ggml so outputs import only Windows system DLLs
- Nix-only build-step patch of pinned mitsume-ggml for Windows: env-injected CMake toolchain file, bridge `GGML_NATIVE` forced OFF with `GGML_AVX2` ON, AVX-512 VNNI bridge kernels resolved by compile flags only; rev and inference code unchanged
- CPU-floor guard: a native-arch flag reaching the Windows compile fails the build; the probe prints `cpu_features()` on the VM
- Headless SC6 parity probe depending only on fluentim-mitsume, seeded from the fixed reading list of `fluentim-mitsume-probe`, built for Linux and Windows from the same engine and bundle derivations with the same thread count and FP state
- Prepared owner steps for SSH into the WinBoat VM (fixed loopback `127.0.0.1:2222:22`, `USER_PORTS`, OpenSSH Server capability, key login) and a preflight that checks the compose entries and reachability and prints the re-apply steps when they are gone
- Linux-to-VM parity check: copy the probe over SSH, run it, compare its output byte-for-byte with the Linux run
- Typing-route spike: an SSH-triggered interactive scheduled task sends real virtual-key input into Notepad and reads the text back through UI Automation; records whether Notepad and the SC1 browser are AppContainer or MSIX-virtualized hosts and which session receives the keys
- Docs-audit fix-doc rulings: queue 4 (docs/input-log.md), 6 (docs/install.md learning-store row), 8 (annotation added to the M008 record without rewriting it), 10, 11, 12 (docs/walkthrough.md config table, summary line, learning walkthrough steps)

Scope: out
- Neutral-core extraction and Windows paths/log — M002
- TSF text input processor, installer and any user-visible Windows typing — M003
- MSVC build on the VM — allowed only under the charter fallback ruling with recorded evidence that the cross-build fails or is too slow
- mingw-w64 GNU ABI — ruled out by the 2026-12-18 toolchain ruling
- Docs-audit queue 1, 2, 3, 5, 7, 9, 13, 14 — accept-drift, not to be raised again

Success criteria
1. Windows probe Nix build: one Nix command on Linux produces a Windows x86_64 probe executable from the pinned mitsume-engine rev with no diff to engine inference code, and a dependency listing of the executable shows only Windows system DLLs.
2. Windows probe Nix build: the ggml and bridge compiles use the AVX2/FMA/F16C floor with no native-arch flag and no global AVX-512 enablement, and a deliberately injected native-arch flag makes the build fail; if the AVX-512 VNNI kernels cannot be compiled by flags alone, the build failure is recorded as evidence and the milestone stops for the fallback ruling instead of any source edit.
3. VM SSH setup steps: following the written steps on the WinBoat VM gives key-based SSH on 127.0.0.1:2222, and the preflight reports success while the entries are present and prints the re-apply steps when the compose entry is removed.
4. Parity check command: run from Linux, it copies and runs the Windows probe on the VM and reports that the candidates for every fixed reading are byte-identical to the Linux probe output; the VM output includes the `cpu_features()` line.
5. Typing spike: from Linux over SSH, a key sequence typed into Notepad on the VM through the scheduled-task helper is read back by UI Automation as the expected text, and the AppContainer/virtualization status of Notepad and the SC1 browser is recorded.
6. Linux fcitx5 docs: docs/input-log.md, docs/install.md, docs/walkthrough.md and the M008 record state what the six fix-doc rulings require, and DOCS-AUDIT.md marks queue 4, 6, 8, 10, 11 and 12 as planned.
7. The Linux workspace tests pass, the D-Bus harness prints `ALL PASSED`, and `scripts/check-privacy.sh` passes.

Risks
- clang-cl may not compile the bridge AVX-512 VNNI kernels without raising the ISA floor or editing source; that evidence unlocks the MSVC-on-VM fallback and reshapes every later Windows build
- The VM passes through an AVX-512 host CPU, so only the build-time guard, not a VM run, catches an ISA leak
- WinBoat's RDP session may own the desktop, so SendInput from a scheduled task may not reach Notepad; QMP key injection is the fallback
- The Microsoft SDK in the build closure is unfree and may be heavy or fragile to fetch through Nix

Open questions
- None

### M002 — neutral-core

Goal: The platform-neutral parts of the fcitx5 frontend move into a frontend-neutral core crate with Windows-capable log, learn and path code, while the Linux fcitx5 IME behaves exactly as before and the core cross-compiles for Windows.
Depends on: [M001]
Surfaces: Linux fcitx5 IME
Status: pending
Archive: null
Integrated: null

Scope: in
- Frontend-neutral crate (working name `fluentim-core`) holding the judge worker, config.txt parsing and `Settings`, the learning tracker, the log/learn gate with a neutral sensitivity/context-flags input, a separator- and `.exe`-aware app basename, and the per-context session flow
- fluentim-fcitx5 reduced to keysym translation, the C ABI and the fcitx `CAP_*` to neutral-flag mapping, re-exporting the moved modules so the fcitx5 tests and fluentim-eval compile unchanged
- Windows branches in fluentim-paths and fluentim-log: known-folder per-user dirs (LocalAppData for learn, RoamingAppData for config), module-relative bundle lookup, `split_paths` for path lists, protected-DACL directory creation and refusal to write when the DACL grants broad groups, `.git`-ancestor refusal kept; the input-log writer cfg-gated to unix
- `scripts/check-privacy.sh` path and env-var lists extended together with each move, including the Windows API and env names
- Cross-compile of the neutral crates (rule, input, mitsume, core, log, paths) for the Windows target with the M001 toolchain

Scope: out
- Any TSF code, Windows UI or installer — M003
- Windows input log — out of program scope (correction 2026-12-18)
- Multi-process learn-store merge and locking — M005

Success criteria
1. Linux fcitx5 IME: the D-Bus harness prints `ALL PASSED`, and the Linux walkthrough checks for implicit commit, Ctrl+J candidates, edit mode, config.txt keys and learning give the same results as before the move.
2. The Linux workspace tests, including the fcitx5 tests and fluentim-eval, pass with their existing module paths, and `scripts/check-privacy.sh` passes with the extended lists.
3. The neutral crates build for the Windows x86_64 target from the Nix flake, and unit tests on Linux cover the Windows path-selection and gate-flag logic that can run without Windows.

Risks
- Moving modules may change behaviour the fcitx5 tests do not cover; the harness and walkthrough are the backstop
- Windows DACL semantics are only exercised on the VM later (M005), so the permission rule may need adjustment then

Open questions
- None

### M003 — tsf-typing-installer

Goal: A Windows installer built from Linux by one Nix command installs fluentim as a Japanese TSF input method on the WinBoat VM, and typing romaji in Notepad and in a browser text field commits Japanese by implicit commit with an underlined preedit.
Depends on: [M001, M002]
Surfaces: Windows installer, Notepad on the VM, browser text field on the VM, Windows install doc
Status: pending
Archive: null
Integrated: null

Scope: in
- Rust `cdylib` TSF text input processor (windows-rs) driving `fluentim-core`: VK to `fluentim_input::Key` table with the same keys as fcitx5, implicit commit through one composition per input run with `ShiftStart` partial commit (end-and-restart fallback), underline from a registered display attribute provider, English mixed typing, UTF-8 to UTF-16 range mapping, worker results applied through async edit sessions
- In-process safety: engine opened lazily on a worker thread after activation, bundle validated before any ggml call, `DllCanUnloadNow` holding the DLL while the worker runs, no-unwind and MXCSR guards on every COM entry
- Learning off on Windows in this milestone (no learn writer runs) so no sensitive field can be learned before the gate exists
- msitools `wixl` per-machine x64 MSI from a Nix derivation: DLL, model bundle, third-party licences and registration EXE under Program Files; COM keys as MSI registry rows; deferred no-impersonate registration EXE for the TSF profile and categories, then per-user enable; reverse on uninstall; VERSIONINFO and versioned DLL file name for locked-DLL upgrades; unsigned per the 2026-12-18 ruling
- Windows equivalents of the privacy and provenance checks for the Windows build (no network APIs, no inference library other than the pinned mitsume-engine with its ggml, window-API rules amended for the TIP crate)
- Automated install, registration and typing checks run from Linux over SSH with the M001 preflight and scheduled-task helper
- Windows install doc: install, SmartScreen warning for the unsigned installer, choosing the input method, uninstall; Windows 11 verified, Windows 10 unverified

Scope: out
- Ctrl+J candidate window, arrow-key edit mode and Windows config.txt — M004
- Learning, sensitive-field gate and default exclusion list — M005
- IMM32 and ARM64 — vetoed
- Out-of-process converter — only via NEEDS-USER if the escalation trigger in SYNTHESIS.md fires

Success criteria
1. Windows installer: one Nix command on Linux produces the MSI; installing it on the VM over SSH registers fluentim, which appears in the Windows language settings as a Japanese input method; uninstalling removes the profile, COM keys and installed files; reinstalling a newer build over a running install succeeds or reports the documented reboot.
2. Notepad on the VM: with fluentim active, typing romaji commits Japanese by implicit commit with no conversion key, the uncommitted tail shows underlined, and English words typed mixed in commit as on Linux, observed by the automated check through UI Automation and in a manual walkthrough.
3. Browser text field on the VM: the same romaji typing commits Japanese by implicit commit in a browser text field.
4. Windows install doc: the doc describes install, the SmartScreen warning, enabling and uninstalling, and following it on the VM gives the result of criterion 1.
5. The Windows privacy and provenance checks pass on the MSI contents (no network code, no inference library other than the pinned mitsume-engine with its ggml, licences present), and the Linux workspace tests and D-Bus harness (`ALL PASSED`) still pass.

Risks
- Notepad or the browser may mishandle `ShiftStart`, or the browser may be an AppContainer host where the in-process engine cannot load; the latter triggers the NEEDS-USER escalation to an out-of-process converter
- wixl 0.106 may lack a table the registration needs; WiX under wine is the recorded fallback
- A crash in the in-process engine kills the host app; guards must hold under real typing

Open questions
- None

### M004 — candidates-editmode-config

Goal: On Windows, Ctrl+J candidate reselection with a candidate window, the arrow-key edit mode and config.txt keys work as on Linux.
Depends on: [M003]
Surfaces: Notepad on the VM, Windows config.txt, Windows usage doc
Status: pending
Archive: null
Integrated: null

Scope: in
- Candidate window: in-process owned non-activating topmost tool window behind `ITfCandidateListUIElement` and `ITfUIElementMgr`, paging, IME show/hide/change events, UIA AutomationId `IME_Candidate_Window`
- Ctrl+J reselection and the arrow-key edit mode with the same keys and behaviour as fcitx5
- config.txt with the same keys at %APPDATA%\fluentim\config.txt, read through the neutral core
- Automated checks over SSH for reselection, edit mode and config keys
- Windows usage and configuration doc

Scope: out
- Learning and the sensitive-field gate — M005
- Windows input log — out of program scope

Success criteria
1. Notepad on the VM: Ctrl+J after a commit opens the candidate window (found by UI Automation as `IME_Candidate_Window`), choosing another candidate replaces the committed text, and the arrow-key edit mode moves and re-converts as on Linux.
2. Windows config.txt: changing a key in %APPDATA%\fluentim\config.txt (for example a judgment key) changes typing behaviour in Notepad on the VM in the same way the key does on Linux.
3. Windows usage doc: the doc lists the keys, the candidate window, the edit mode and every config.txt key with its Windows location, and matches the observed behaviour.
4. The Linux workspace tests and D-Bus harness (`ALL PASSED`) still pass.

Risks
- Candidate window placement and focus may differ across hosts; the browser may hide or mis-position an in-process owned window

Open questions
- None

### M005 — learning-and-sensitive-gate

Goal: On Windows, local learning is on by default and shared across apps, survives a restart, and never learns in password, input-disabled or excluded fields, completing the program's Windows feature set.
Depends on: [M004]
Surfaces: Notepad on the VM, browser password field on the VM, Windows learn files, Windows learning doc
Status: pending
Archive: null
Integrated: null

Scope: in
- Sensitive-field detection feeding the neutral gate: no focused context, keyboard-disabled and empty-context compartments on the focused context, password/private/PIN input scopes, secure mode, `ES_PASSWORD` edits, console host, AppContainer/immersive host, and the Windows default exclusion list of terminals and password managers by host exe name
- Learning on by default under %LOCALAPPDATA%\fluentim with one shared learn file set: merge-on-save under an exclusive lock file, reload when changed on activation, flush on focus-out and deactivation; in-place write if M001 found a virtualized host; learning neither reads nor writes in AppContainer hosts; merge logic in neutral code tested on Linux
- VM verification of the M002 DACL rule and default profile ACL
- Automated SC2 learning and SC3 sensitive-field checks over SSH
- Windows learning and files doc (where files live, how to clear learning, which fields never learn)
- Program closing checks: SC1 to SC6 run on the final build, including the parity check and the manual VM walkthrough

Scope: out
- Cross-container learning helper or web service — vetoed by the no-network rule and rejected in SYNTHESIS.md
- UI Automation `IsPassword` fallback — only if the VM checks find a password field the detection set misses
- Windows input log — out of program scope

Success criteria
1. Notepad on the VM: after a candidate is reselected with Ctrl+J, typing the same reading again offers that candidate first; it is still first after the host app and the VM restart, and a choice made in Notepad is offered first in the browser.
2. Browser password field on the VM: typing in a browser password field, a Win32 password edit and an input-disabled field leaves the learn files byte-identical, and typing in an app on the default exclusion list also leaves them unchanged.
3. Windows learn files: the learn files exist only under %LOCALAPPDATA%\fluentim with an ACL limited to the user, SYSTEM and Administrators, and the writer refuses a directory whose ACL grants broad groups.
4. Windows learning doc: the doc describes default-on learning, file locations, clearing learning and the never-learn fields, and matches the observed behaviour.
5. The final build passes SC1 to SC6 of the charter: installer and implicit commit (SC1), candidates, edit mode, learning and config.txt (SC2), no learning in sensitive fields (SC3), Linux workspace tests and D-Bus harness `ALL PASSED` (SC4), one-command Nix build with no network code or other inference library (SC5), and byte-identical parity output (SC6).

Risks
- Exact exe names for terminals and password managers and the look of a Win32 password edit are unverified; a missed signal breaks SC3
- Lock and merge across many host processes may lose a choice under contention
- Per-process engine memory may make some hosts slow or fail to load, triggering the out-of-process escalation in SYNTHESIS.md

Open questions
- None

## Charter coverage

| Charter Full scope: in | Milestones |
|---|---|
| Shared core | M002 (extraction, Windows log/paths), M005 (multi-process learn store) |
| Windows build | M001 (toolchain, mitsume-ggml patch, probe), M002 (neutral crates), M003 (TIP DLL) |
| TSF frontend | M003 (implicit commit, preedit, English mixed, same keys), M004 (Ctrl+J candidate window, edit mode) |
| Windows features | M004 (config.txt), M005 (learning, sensitive-field gate, exclusion list) |
| Installer | M003 |
| Windows verification | M001 (SSH, typing route, parity), M003 to M005 (automated checks), M005 (manual walkthrough, closing checks) |
| Documentation and ruled doc fixes | M001 (queue 4, 6, 8, 10, 11, 12), M003 to M005 (Windows docs) |
