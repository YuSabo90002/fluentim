# Evidence — similar

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: similar
Questions assigned: Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration.; TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list.

Projects surveyed (all opened through `gh api` on 2026-12-18 at default-branch HEAD unless noted): azooKey-Windows (fkunn1326), CorvusSKK (nathancorvussolis), Mozc (google), Weasel (rime), PIME (EasyIME), Microsoft Windows-classic-samples SampleIME, ime-rs (saschanaz), windows-chewing-tsf (chewing; GitHub mirror, development moved to Codeberg), sweet-ime (frost-1256; the project fluentim's earlier program descended from).

## Finding: windows-chewing-tsf builds its Rust TSF DLL from Linux with Nix + llvm-mingw (gnullvm target, static CRT)

- **Claim**: windows-chewing-tsf builds `chewing_tip.dll` for `x86_64-pc-windows-gnullvm` (also i686/aarch64) with crane, `TARGET_CC = llvmMingw/bin/clang`, `RC = llvm-rc`, `RUSTFLAGS = -Ctarget-feature=+crt-static`, and its CI "Build binaries" job runs `nix-build -A staging` on `ubuntu-latest` inside a `fedora:44` container; the README lists "Cross compile on Fedora using MinGW-W64" as a supported route alongside native MSVC.
- **Source**: https://github.com/chewing/windows-chewing-tsf/blob/main/nix/chewing-tip.nix ; https://github.com/chewing/windows-chewing-tsf/blob/main/default.nix ; https://github.com/chewing/windows-chewing-tsf/blob/main/.github/workflows/ci.yml ; README.md
- **Confidence**: high
- **Why it matters here**: It is a shipping, signed, 255-star Rust TSF IME that already does what the charter requires ("built from the Nix flake on Linux by cross-compilation"); the llvm-mingw (clang + libc++) route is a working precedent, but chewing's tip has no ggml C++ part, so ggml under gnullvm is not proven by it.

## Finding: windows-chewing-tsf produces its MSI on Linux by running the real WiX v7 CLI under wine inside a Nix derivation

- **Claim**: default.nix defines an `msi` derivation with `nativeBuildInputs = [ glibcLocales wine64Packages.stableFull ]` that runs `wineboot -i`, installs `wix-cli-x64.msi` (WiX v7.0.0, fetched by fixed hash in nix/wix-cli.nix) with `wine`, touches staged files ("MSI engine does not like timestamp 0") and runs `wine wix build -acceptEula wix7 -arch x64 ... windows-chewing-tsf.wxs`; the release CI still packages on `windows-latest` (msi-build.yml installs WiX via winget).
- **Source**: https://github.com/chewing/windows-chewing-tsf/blob/main/default.nix ; nix/wix-cli.nix ; .github/workflows/msi-build.yml
- **Confidence**: high
- **Why it matters here**: Direct precedent for "the Windows installer is built from Linux by one Nix command" (program SC5) with full WiX (custom actions, COM Class elements); the CI's choice to package on Windows for releases suggests wine packaging is the less exercised path (caveat: reason not stated in the repo).

## Finding: msitools/wixl supports deferred elevated EXE custom actions and perMachine scope, but has no `Class` element

- **Claim**: wixl's builder maps `ExeCommand`+`FileKey` to `EXE_FILE` custom actions, honors `Execute="deferred|rollback|commit"`, `Return="ignore"` and adds `NO_IMPERSONATE` when `Impersonate="no"` on an in-script action, and maps `InstallScope="perMachine"` to `ALLUSERS=1`; its element list (wix.vala) includes `CustomAction`, `InstallExecuteSequence`, `RegistryKey/RegistryValue`, `ProgId`, `Binary`, `MajorUpgrade` but no `Class`, `TypeLib` or `util:PermissionEx`. The builder carries the comment "FIXME: so many missing things here...". The GNOME wiki states wixl "lacks many features compared to WiX". nixpkgs packages it as `pkgs/by-name/ms/msitools`.
- **Source**: https://gitlab.gnome.org/GNOME/msitools/-/raw/master/tools/wixl/builder.vala (visit_custom_action, lines ~2371-2470; InstallScope ~637) ; https://gitlab.gnome.org/GNOME/msitools/-/raw/master/tools/wixl/wix.vala ; https://wiki.gnome.org/msitools ; https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ms/msitools/package.nix
- **Confidence**: medium
- **Why it matters here**: A wine-free MSI is feasible only if COM registration is written as raw HKCR/HKLM RegistryValue rows or done by a registration EXE custom action (the chewing `tsfreg` pattern); ACL grants for AppContainer would also need a custom action. Not verified by building an MSI here.

## Finding: NSIS's compiler is in nixpkgs as a native Linux build with the official Windows stubs

- **Claim**: nixpkgs `pkgs/by-name/ns/nsis/package.nix` (NSIS 3.12, `platforms = lib.platforms.unix`) builds `makensis` from source with scons (`SKIPSTUBS=all ...`) and copies `Contrib, Include, Plugins, Stubs` from the official Windows distributable zip into `$out/share/nsis`. Weasel (`output/install.nsi`, `RequestExecutionLevel admin`, HKLM keys) and PIME (`installer/installer.nsi`, `InstallDir "$PROGRAMFILES32\PIME"`, `RequestExecutionLevel admin`) ship NSIS installers.
- **Source**: https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ns/nsis/package.nix ; https://github.com/rime/weasel/blob/master/output/install.nsi ; https://github.com/EasyIME/PIME/blob/master/installer/installer.nsi
- **Confidence**: high
- **Why it matters here**: NSIS gives a wine-free, single-Nix-command installer route; the charter says "MSI or similar", so an NSIS .exe is in scope (caveat: nixpkgs HEAD was read, not the repo's pinned nixpkgs rev 0dc498bf).

## Finding: Every surveyed IME registers per-machine with admin rights; no project registers a TIP per-user

- **Claim**: azooKey (Inno `PrivilegesRequired=admin`, `regserver`, writes `HKEY_CLASSES_ROOT\CLSID`), CorvusSKK (Inno `PrivilegesRequired=admin`, `regsvr32` in `[Run]`, `RegCreateKeyExW(HKEY_CLASSES_ROOT, ...)`), Mozc (WiX v4 `Package` without Scope = per-machine, `ProgramFilesFolder`, deferred `Impersonate="no"` RegisterTIP action), Weasel and PIME (NSIS `RequestExecutionLevel admin`, HKLM), windows-chewing-tsf (WiX `ProgramFiles64Folder`, `<Class Context="InprocServer32">`, `tsfreg -r` with `Impersonate="no"`), and sweet-ime (`ops.rs` "run elevated", `tsf-shim/register.rs` writes `HKEY_LOCAL_MACHINE` CLSID/InprocServer32) all install per-machine. A Microsoft TSF team blog states "A text service is installed in 3 steps. All three steps write to the machine registry (HKLM), so you will need full admin rights"; a Praetorian write-up reports HKCU TSF entries "do not result in functional plugins".
- **Source**: installer files and register sources listed above (azooKey installer/Installer.iss, crates/client/src/register.rs; corvusskk installer/installer.iss, imcrvtip/Register.cpp; mozc src/win32/installer/installer_oss_64bit.wxs; chewing installer/windows-chewing-tsf.wxs; sweet-ime crates/tsf-shim/src/register.rs, crates/installer/src/ops.rs) ; https://learn.microsoft.com/en-us/archive/blogs/tsfaware/text-service-basics ; https://praetorian.com/?p=3491
- **Confidence**: high
- **Why it matters here**: The charter's installer must "register and unregister the TSF profile"; precedent and the (archived) Microsoft guidance point to a per-machine, elevated installer; a per-user install would be unprecedented and is reported not to work (the Praetorian test is a single non-official source).

## Finding: The common registration split is elevated COM+profile+categories, then non-elevated per-user enable via InstallLayoutOrTip

- **Claim**: windows-chewing-tsf's MSI runs `tsfreg -r` (`ITfInputProcessorProfileMgr::RegisterProfile` + `ITfCategoryMgr::RegisterCategory`, `Impersonate="no"`) and then `tsfreg -i` with `Impersonate="yes"`, which calls `input.dll!InstallLayoutOrTip(..., ILOT_INSTALL)`; Mozc has `EnableTipProfile` with `Impersonate="yes"`; Weasel's setup calls `EnableLanguageProfile`/`EnableLanguageProfileByDefault`. Microsoft's IME requirements page says to call `RegisterProfile` ("Don't write registry entries directly") and, to be usable immediately, `InstallLayoutOrTip` with `<LangID>:{CLSID}{ProfileGUID}`, and warns against writing the registry to set the default keyboard.
- **Source**: https://github.com/chewing/windows-chewing-tsf/blob/main/crates/tsfreg/src/main.rs ; installer/windows-chewing-tsf.wxs ; mozc installer_oss_64bit.wxs (CustomAction EnableTipProfile) ; https://github.com/rime/weasel/blob/master/WeaselSetup/imesetup.cpp ; https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements
- **Confidence**: high
- **Why it matters here**: SC1 requires fluentim to "appear as a Japanese input method" after install; the enable step must run as the interactive user, which an automated SSH install check (charter verification) must also account for.

## Finding: Registered TSF categories are nearly identical across Rust and C++ IMEs and include IMMERSIVESUPPORT/SYSTRAYSUPPORT

- **Claim**: azooKey and windows-chewing-tsf register `GUID_TFCAT_TIP_KEYBOARD, DISPLAYATTRIBUTEPROVIDER, TIPCAP_INPUTMODECOMPARTMENT, TIPCAP_UIELEMENTENABLED, TIPCAP_IMMERSIVESUPPORT, TIPCAP_SYSTRAYSUPPORT, TIPCAP_COMLESS`; CorvusSKK adds `TIPCAP_SECUREMODE`. Microsoft states IMEs "declare that they are compatible by registering the category GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT" and that the system tray Input Indicator shows branding/mode icons only for compatible IMEs, with icons stored in a DLL/EXE rather than a standalone .ico.
- **Source**: azooKey crates/client/src/register.rs ; chewing crates/tsfreg/src/main.rs ; corvusskk imcrvtip/Register.cpp ; https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements
- **Confidence**: high
- **Why it matters here**: A ready checklist for the TSF frontend's registration so fluentim shows in Windows 11's input switcher (SC1); the browser text field in SC1 may be an immersive/AppContainer context.

## Finding: IMEs loaded into AppContainer apps need DLL and data files readable by ALL APPLICATION PACKAGES

- **Claim**: Microsoft: an IME loaded by TSF "is subject to the same app container restrictions as the app"; dictionary files must be under Program Files or Windows directories, else ACLs must grant app-container access. Mozc runs an `EnsureAllApplicationPackagesPermisssions` deferred custom action on its server, renderer and both TIP DLLs; azooKey installs to `{userappdata}` and runs `icacls <dll> /grant "*S-1-15-2-1:(RX)"`; CorvusSKK installs its DLL under `{sys}` (System32); windows-chewing-tsf installs under `ProgramFiles64Folder`.
- **Source**: https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements ("IME must work in app container") ; mozc src/win32/custom_action/custom_action.cc ; azooKey installer/Installer.iss and Makefile.toml ; corvusskk installer/installer.iss ; chewing installer/windows-chewing-tsf.wxs
- **Confidence**: high
- **Why it matters here**: The charter installs "the DLL and the model bundle"; the mitsume model must sit under Program Files (or be ACL'd) for in-process inference to work in AppContainer hosts.

## Finding: Microsoft's AppContainer rules conflict with per-user learning files written from inside the IME DLL

- **Claim**: The Microsoft IME requirements page says an IME in an app container may lack access to share data between processes and suggests a web service for "Sharing information between processes", and that out-of-container work (e.g., updates) should run in "a separate desktop process"; CorvusSKK, Mozc, Weasel, PIME and sweet-ime keep user data in a separate per-user process reached by a named pipe whose SDDL grants `AC` (ALL APPLICATION PACKAGES) and sets a low mandatory label: CorvusSKK `D:(A;;GA;;;AC)(A;;GA;;;RC)(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;<user SID>)S:(ML;;NW;;;LW)`, PIMELauncher `D:(D;;GA;;;NU)(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;AC)(A;;GA;;;{})S:(ML;;NWNR;;;LW)`.
- **Source**: https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements ; https://github.com/nathancorvussolis/corvusskk/blob/master/imcrvmgr/ConfigMgr.cpp (CreateIpcName) ; https://github.com/EasyIME/PIME/blob/master/PIMELauncher/src/acl.rs
- **Confidence**: medium
- **Why it matters here**: The charter wants learning "saved under the per-user profile, e.g. %LOCALAPPDATA%" from an in-process DLL and vetoes network; in AppContainer hosts direct file writes to %LOCALAPPDATA% are expected to fail, so either learning is skipped there or a local helper process is needed (a web service is vetoed). Which SC1 hosts (Notepad, browser) are AppContainer was not verified.

## Finding: Most mature IMEs run conversion out-of-process; windows-chewing-tsf runs it in-process

- **Claim**: Mozc (mozc_server + mozc_renderer processes), Weasel (WeaselServer over WeaselIPC named pipe, RIME linked into the server), CorvusSKK (imcrvmgr.exe over a per-user named pipe, started from HKLM Run), PIME (PIMELauncher restarts crashed/hung backends), azooKey-Windows (azookey-server via gRPC over `\\.\pipe\azookey_server`; the Zenzai LLM converter runs in the server) and sweet-ime v2 (`sweet-core-server` "dictionary, user data and zenz live here", launched in an AppContainer by `sweet-core-broker`) isolate conversion; windows-chewing-tsf links libchewing into `chewing_tip.dll`.
- **Source**: mozc tree src/renderer/win32/, src/win32/custom_action/custom_action.cc ; https://github.com/rime/weasel/blob/master/WeaselServer/xmake.lua ; corvusskk imcrvtip/KeyHandlerDictionary.cpp, imcrvmgr/Server.cpp ; https://github.com/EasyIME/PIME/blob/master/PIMELauncher/README.md ; azooKey crates/client/src/engine/ipc_service.rs ; https://github.com/frost-1256/sweet-ime/blob/main/crates/core-server/src/main.rs
- **Confidence**: high
- **Why it matters here**: The charter fixes "a TSF text input processor (in-process COM DLL)" with embedded mitsume/ggml; the two LLM-based peers (azooKey, sweet-ime) both chose out-of-process inference, so an in-process ggml model loads per host process and a crash takes the host app down. This is a tension to record, not a ruling.

## Finding: Candidate windows are usually drawn in-process as owned, non-activating topmost tool windows; Mozc and azooKey use a separate renderer process

- **Claim**: CorvusSKK creates its candidate window in the TIP with `CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, ...)`; windows-chewing-tsf draws in-process with Direct2D (tip/src/ui/gfx.rs); Weasel's TSF DLL links WeaselUI and drives `_ui->Show()` from CandidateList.cpp; sweet-ime has an in-process `candidate_window.rs` (2689 lines); Mozc renders in `mozc_renderer.exe`; azooKey renders in a separate `ui.exe` (tao) using the same three extended styles plus a UIAccess token. Microsoft requires the candidate window to be owned by `ITfContextView::GetWnd` (fallback `GetFocus`), to raise `EVENT_OBJECT_IME_SHOW/HIDE/CHANGE`, to expose UIA `AutomationId` "IME_Candidate_Window", and not to declare its own DPI awareness.
- **Source**: corvusskk imcrvtip/CandidateWindow.cpp ; chewing tip/src/ui/gfx.rs ; https://github.com/rime/weasel/blob/master/WeaselTSF/CandidateList.cpp ; sweet-ime crates/tsf/src/candidate_window.rs ; azooKey crates/ui/src/candidate.rs, crates/ui/src/uiaccess.rs ; https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements
- **Confidence**: high
- **Why it matters here**: The charter's Ctrl+J reselection "with a candidate window" (SC2) can follow the in-process owned-window pattern; the Microsoft UIA/owned-window rules are concrete acceptance checks.

## Finding: Preedit display attributes in peers use underline styles registered through a DisplayAttributeProvider

- **Claim**: Mozc defines an input attribute `TF_LS_DOT` underline with `TF_ATTR_INPUT` and a converted attribute `TF_LS_SOLID`, bold, `TF_ATTR_TARGET_CONVERTED`, each with its own GUID; azooKey defines one attribute with `lsStyle: TF_LS_SOLID`, colors `TF_CT_NONE`; all surveyed IMEs register `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER`.
- **Source**: https://github.com/google/mozc/blob/master/src/win32/tip/tip_display_attributes.cc ; azooKey crates/client/src/globals.rs
- **Confidence**: high
- **Why it matters here**: The charter's "implicit commit with the underlined preedit" maps to one `TF_ATTR_INPUT` underline attribute applied to the composition range.

## Finding: Disabled/empty-context detection is the TSF compartment pair; password detection varies widely

- **Claim**: CorvusSKK, Weasel, Mozc (tip_status.cc) and windows-chewing-tsf read `GUID_COMPARTMENT_KEYBOARD_DISABLED` and `GUID_COMPARTMENT_EMPTYCONTEXT` on the focused context (chewing also checks `TF_SD_READONLY`); none of those four checks a password InputScope, and Mozc maps `IS_PASSWORD` only to DIRECT input mode via `GUID_PROP_INPUTSCOPE`/`ITfInputScope::GetInputScopes` and exposes `HasPrivateInputScope()` (IS_PRIVATE) used only in tests; azooKey has no disabled or password check at all (grep for inputscope/password/KEYBOARD_DISABLED in its crates is empty).
- **Source**: corvusskk imcrvtip/Compartment.cpp (`_IsKeyboardDisabled`) ; https://github.com/rime/weasel/blob/master/WeaselTSF/Compartment.cpp ; mozc src/win32/tip/tip_status.cc, tip_input_mode_manager.cc, tip_range_util.cc ; chewing tip/src/text_service/chewing.rs (`is_context_mutable`)
- **Confidence**: high
- **Why it matters here**: SC3 ("nothing is learned in a password field or an input-disabled field") is stricter than most peers implement; only the compartment pair is a common baseline.

## Finding: sweet-ime layers four signals for password/no-learn fields, including a Chromium-specific case

- **Claim**: sweet-ime classifies input scopes (`IS_PASSWORD`, `IS_NUMERIC_PIN` → Password; `IS_PRIVATE` → NoLearn), reads the two compartments (documenting that "Chromium switches documents for password fields and marks the focused document's context as disabled", so it gates on the focused context rather than the key event's), checks classic `Edit`/`RichEdit` controls for `ES_PASSWORD` or `EM_GETPASSWORDCHAR` (20 ms `SendMessageTimeoutW`), and falls back to UI Automation `UIA_IsPasswordPropertyId` on a dedicated MTA thread with cached, focus-generation-tagged answers ("Chromium exposes a password input as IS_PRIVATE through the TSF input scope and marks its TSF context with GUID_COMPARTMENT_KEYBOARD_DISABLED").
- **Source**: https://github.com/frost-1256/sweet-ime/blob/main/crates/tsf/src/password.rs ; crates/tsf/src/uia.rs ; crates/tsf/src/service.rs (gate, field_kind) ; crates/tsf/src/service/document.rs (classify_scopes)
- **Confidence**: high
- **Why it matters here**: SC1/SC3 name "a browser text field" and password fields; this is the most complete open precedent for the charter's sensitive-field gate, and its browser claims are worth re-checking on the WinBoat VM.

## Finding: App identity for exclusion lists comes from the host process module path

- **Claim**: windows-chewing-tsf identifies the host app by `GetModuleFileNameW(None, ...)` and matching the exe path suffix (e.g. `\MyAB.exe`) in tip/src/quirk.rs; no surveyed project ships a terminal/password-manager exclusion list.
- **Source**: https://github.com/chewing/windows-chewing-tsf/blob/main/tip/src/quirk.rs ; greps of the other projects' TSF sources for exclusion/denylist terms returned nothing
- **Confidence**: medium
- **Why it matters here**: The charter's default exclusion list (terminals, password managers) for Windows can key on the in-process host exe name; there is no off-the-shelf list to copy.

## Finding: In-process code must normalize the host's floating-point environment

- **Claim**: windows-chewing-tsf wraps every TSF entry point (`text_service/mod.rs`, candidate list, notification, UI window) in `FpGuard::enter()`, which saves the host's MXCSR (and x87 control word on x86), loads `MXCSR 0x1F80` (all SSE exceptions masked, FTZ/DAZ off) and restores the host state on drop, because host apps may unmask FP exceptions.
- **Source**: https://github.com/chewing/windows-chewing-tsf/blob/main/tip/src/quirk.rs ; tip/src/text_service/mod.rs
- **Confidence**: high
- **Why it matters here**: In-process ggml inference (charter) runs AVX2/FMA/F16C float code inside arbitrary hosts, and on a worker thread or not, FP state from the host could change results; SC6 (same candidates as Linux) depends on deterministic float behavior.

## Finding: Upgrades must cope with a TIP DLL locked by running apps

- **Claim**: windows-chewing-tsf installs versioned DLL names (`chewing_tip_x64_$(var.VersionSuffix).dll`) plus a small forwarder DLL; sweet-ime registers a small `sweet_tsf.dll` shim that loads `sweet_tsf_core-<version>-<hash>.dll` named in `core.txt` so running apps switch on next focus; CorvusSKK renames the old DLL and schedules deletion after reboot (`restartreplace`, `uninsrestartdelete`); azooKey's installer returns `UninstallNeedRestart = True`.
- **Source**: chewing installer/windows-chewing-tsf.wxs, nix/chewing-tip-forwarder.nix ; https://github.com/frost-1256/sweet-ime/blob/main/crates/tsf-shim/src/lib.rs ; corvusskk installer/installer.iss ; azooKey installer/Installer.iss
- **Confidence**: high
- **Why it matters here**: The charter's install/uninstall checks over SSH will hit locked DLLs on reinstall unless the installer uses one of these patterns or requires a reboot.

## Finding: Toolchains of the peers are almost all MSVC on Windows

- **Claim**: Mozc builds with Bazel + Visual Studio 2022 MSVC v143 + ATL and packages `Mozc64.msi` with WiX 5.0.2 as a dotnet tool; CorvusSKK uses MSBuild/vcxproj and ships VC runtime DLLs (`msvcp140.dll`, `vcruntime140.dll`); Weasel requires Visual Studio (xmake/vcxproj); azooKey-Windows builds on `windows-latest` with Rust MSVC, Swift for Windows, and Inno Setup (`iscc`); ime-rs requires Build Tools for Visual Studio and `msbuild`; sweet-ime builds its Windows installer on `windows-2025` with the MSVC Rust target. Only windows-chewing-tsf cross-builds from Linux.
- **Source**: https://github.com/google/mozc/blob/master/docs/build_mozc_in_windows.md, dotnet-tools.json ; corvusskk installer/installer.iss ; https://github.com/rime/weasel/blob/master/INSTALL.md ; azooKey Makefile.toml, .github/workflows/actions.yml ; https://github.com/saschanaz/ime-rs/blob/main/README.md ; sweet-ime .github/workflows/windows.yml
- **Confidence**: high
- **Why it matters here**: The charter's Linux-Nix cross-build has one precedent (chewing, pure Rust); the C++ ggml part has no precedent among TSF IMEs, which supports keeping the recorded MSVC-on-VM fallback ruling available.

## Finding: azooKey-Windows is an LLM-converter TSF IME but its LLM runs out-of-process on CPU/CUDA/Vulkan llama builds

- **Claim**: azooKey-Windows's README lists Zenzai neural kana-kanji conversion with CPU ("非常に遅いため、非推奨"), CUDA and Vulkan backends; post_build copies `llama_cpu`, `llama_cuda`, `llama_vulkan` and `zenz.gguf`; the TSF client (`azookey_windows.dll`, windows-rs 0.58, cdylib) talks to `azookey-server.exe` over tonic gRPC on a named pipe; learning is listed as not implemented.
- **Source**: https://github.com/fkunn1326/azooKey-Windows/blob/main/README.md ; Makefile.toml ; crates/client/Cargo.toml ; crates/client/src/engine/ipc_service.rs
- **Confidence**: high
- **Why it matters here**: Its GPU/llama.cpp backends are vetoed by the charter, so only its TSF client structure (Rust windows-rs TIP, registration, categories) transfers to fluentim.

## Assigned questions — answers

- Installer technology that can be produced from Linux Nix (e.g. WiX via wine, msitools/wixl, NSIS) and per-user vs per-machine TSF/COM registration. → Three Linux-producible routes have evidence: (a) real WiX v7 under wine in a Nix derivation, already done by windows-chewing-tsf's `msi` attribute (default.nix, nix/wix-cli.nix), though its release CI packages on Windows; (b) msitools `wixl` (nixpkgs), which supports deferred `Impersonate="no"` EXE custom actions and `InstallScope="perMachine"` but has no `Class` element, so COM registration must be raw RegistryValue rows or a registration EXE (builder.vala, wix.vala); (c) NSIS `makensis` native in nixpkgs with official stubs, used by Weasel and PIME. Inno Setup (azooKey, CorvusSKK) has no Linux-native compiler in the evidence gathered. Registration: every surveyed IME installs per-machine with admin (HKCR CLSID/InprocServer32 `ThreadingModel=Apartment` + `RegisterProfile` + `RegisterCategory`), then enables the profile as the interactive user (`InstallLayoutOrTip` / `EnableLanguageProfile`); Microsoft's TSF blog says all three steps write HKLM and need admin, and a Praetorian test reports HKCU TSF registrations do not work. No evidence was found for a working per-user TIP registration.
- TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list. → Display attributes: a DisplayAttributeProvider with a `TF_ATTR_INPUT` underline attribute (Mozc `TF_LS_DOT`, azooKey `TF_LS_SOLID`) and the `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER` category. Candidate window: in-process owned, `WS_EX_TOOLWINDOW|WS_EX_TOPMOST|WS_EX_NOACTIVATE` window (CorvusSKK, chewing Direct2D, Weasel, sweet-ime), owner from `ITfContextView::GetWnd` with `GetFocus` fallback, `EVENT_OBJECT_IME_*` events, UIA id "IME_Candidate_Window", no own DPI declaration (Microsoft). Sensitive fields: the common baseline is `GUID_COMPARTMENT_KEYBOARD_DISABLED` + `GUID_COMPARTMENT_EMPTYCONTEXT` (CorvusSKK, Weasel, Mozc, chewing); InputScope via `GUID_PROP_INPUTSCOPE`/`ITfInputScope` (Mozc, sweet-ime) with `IS_PASSWORD`, `IS_NUMERIC_PIN`, `IS_PRIVATE`; sweet-ime adds `ES_PASSWORD`/`EM_GETPASSWORDCHAR` for Win32 edits and a UIA `IsPassword` fallback, and documents that Chromium reports password inputs as `IS_PRIVATE` plus a disabled compartment on a switched document. App identity: host exe path via `GetModuleFileNameW(NULL)` (chewing quirk.rs); no peer ships a default exclusion list.

## Dead ends

- Microsoft SampleIME README (Windows-classic-samples/Samples/IME) — only says to use InstallShield "Self-registration"; no per-user or Linux-buildable guidance.
- ime-rs (saschanaz) — Rust port of SampleIME still built with msbuild/MSVC and deployed via `regsvr32` as admin; no installer, no cross-build.
- GitHub search for small Rust TSF IMEs (clay-ime, BornoMala, hangul-only-ime, khiin-rs, ajemi) — 0–90 stars, not inspected deeply; ajemi uses Inno (`installer.iss`), khiin-rs uses WiX (`windows/installer/Product.wxs`); none cross-builds from Linux per file listing.
- wiki.gnome.org/msitools — retired page with no feature list; the GitLab source was read instead.
- Search for official per-user (HKCU) TSF registration documentation — none found; only the archived TSF blog (HKLM, admin) and the Praetorian test.
- Whether Windows 11 Notepad or the browser used in SC1 run the IME inside an AppContainer — no reliable source found in this pass.
