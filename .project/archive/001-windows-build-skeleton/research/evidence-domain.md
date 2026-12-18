# Evidence — domain

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: domain
Questions assigned: TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list.; Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks.

## Finding: The preedit is a TSF composition, and implicit commit can move the composition start forward

- **Claim**: A text service starts a composition with `ITfContextComposition::StartComposition` and ends it with `ITfComposition::EndComposition`. `ITfComposition::ShiftStart` moves the composition's start anchor inside a read/write edit session and removes `GUID_PROP_COMPOSING` from text that leaves the composition. So the flushed prefix can become committed text while the unflushed tail stays as preedit, without ending the composition.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/tsf/compositions ; https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcomposition-shiftstart
- **Confidence**: high
- **Why it matters here**: The charter's "implicit commit with the underlined preedit" needs commit-as-you-type. ShiftStart is the documented TSF primitive for a partial commit. Ending and restarting the composition is the other option. The docs do not say which one apps handle better, so check both in Notepad and the browser.

## Finding: The underline comes from a display attribute provider that the app draws

- **Claim**: To get underlined composition text, the TIP registers `GUID_TFCAT_DISPLAYATTRIBUTEPROVIDER`. It implements `ITfDisplayAttributeProvider`, `IEnumTfDisplayAttributeInfo` and one `ITfDisplayAttributeInfo` per style (`TF_DISPLAYATTRIBUTE`: colors, `TF_LS_*` underline style, `TF_ATTR_*`). In a read/write edit session it sets `GUID_PROP_ATTRIBUTE` on the range to a `TfGuidAtom` from `ITfCategoryMgr::RegisterGUID`. The application, not the IME, draws the result. Microsoft's SampleIME uses `TF_LS_DOT` + `TF_ATTR_INPUT` for input and `TF_ATTR_TARGET_CONVERTED` for the converted segment. Mozc uses `TF_LS_DOT`/`TF_ATTR_INPUT` for input and `TF_LS_SOLID`/`TF_ATTR_TARGET_CONVERTED` for converted text.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/tsf/providing-display-attributes ; https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/IME/cpp/SampleIME/DisplayAttributeInfo.cpp ; https://github.com/google/mozc/blob/master/src/win32/tip/tip_display_attributes.cc
- **Confidence**: high
- **Why it matters here**: This is how the fcitx5 "unflushed segments underlined" preedit maps to TSF. The look depends on the app, so the manual walkthrough must check both Notepad and the browser.

## Finding: Edit sessions must be requested on the TSF thread; worker results need async sessions

- **Claim**: Every document read or write goes through `ITfContext::RequestEditSession`. `TF_ES_SYNC` "should only be used in documented situations (such as keystroke handling)", and is otherwise likely to fail with `TF_E_SYNCHRONOUS`. `TF_ES_ASYNCDONTCARE` or `TF_ES_ASYNC` returns `TF_S_ASYNC` when the session is deferred. A synchronous read/write request fails inside `OnEndEdit`, `OnLayoutChange` and `OnStatusChange`.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfcontext-requesteditsession
- **Confidence**: high
- **Why it matters here**: The shared `JudgeWorker` finishes on its own thread (fcitx5 marshals to the main loop with `EventDispatcher::schedule`). The TSF frontend needs the same hop: back to the thread that owns the TSF objects, then an async read/write edit session to apply the preedit or commit and the underline.

## Finding: The candidate window should go through ITfUIElementMgr with ITfCandidateListUIElement

- **Claim**: A TIP in `GUID_TFCAT_TIPCAP_UIELEMENTENABLED` "must use ITfUIElementMgr to show any UI". Before showing a candidate list it creates an `ITfCandidateListUIElement` and calls `BeginUIElement`. If the app returns FALSE in pbShow, the TIP must not draw its own window and must call `UpdateUIElement`. A TIP that does not implement `ITfTextInputProcessorEx` is not activated on UI-less threads such as games or full-screen apps. Paging is preferred over scrolling. SampleIME's `CCandidateListUIPresenter` follows this pattern.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/tsf/uiless-mode-overview ; https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/IME/cpp/SampleIME/CandidateListUIPresenter.h
- **Confidence**: high
- **Why it matters here**: Ctrl+J candidate reselection needs a candidate window. This is the documented contract for it, and it is the same interface set the charter lists.

## Finding: Windows IME requirements: owned candidate window, IMMERSIVESUPPORT category, UIA ids, RegisterProfile

- **Claim**: The candidate window must be an owned window, owned by `ITfContextView::GetWnd` or, as a fallback, by `GetFocus`. It should raise `EVENT_OBJECT_IME_SHOW`, `EVENT_OBJECT_IME_HIDE` and `EVENT_OBJECT_IME_CHANGE`. Compatibility is declared with `GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT`. Accessible candidate lists use UIA AutomationId `IME_Candidate_Window`. Installers should call `ITfInputProcessorProfileMgr::RegisterProfile` rather than write registry keys, and `InstallLayoutOrTip` to enable the IME right away. Microsoft now blocks IMM32 IMEs. SampleIME registers KEYBOARD, DISPLAYATTRIBUTEPROVIDER, UIELEMENTENABLED, SECUREMODE, COMLESS, INPUTMODECOMPARTMENT, IMMERSIVESUPPORT and SYSTRAYSUPPORT.
- **Source**: https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements ; https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/IME/cpp/SampleIME/Register.cpp
- **Confidence**: high
- **Why it matters here**: Success criterion 1 needs fluentim to "appear as a Japanese input method" from the installer. The UIA AutomationId also gives automated checks a way to find the candidate window.

## Finding: The DLL runs inside every app process and under that app's sandbox

- **Claim**: "When an app starts, TSF loads the IME DLL … it's subject to the same app container restrictions as the app." In an AppContainer, dictionary or model files must live under Program Files or Windows; anywhere else needs ACL changes. IMEs that share state between processes are told to use a web service, which fluentim cannot do. `ITfThreadMgrEx::GetActiveFlags` reports `TF_TMF_IMMERSIVEMODE` (Store app), `TF_TMF_SECUREMODE`, `TF_TMF_CONSOLE` and `TF_TMF_UIELEMENTENABLEDONLY`.
- **Source**: https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements ; https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfthreadmgrex-getactiveflags
- **Confidence**: high
- **Why it matters here**: On Linux one fcitx5 process owns the one judge and learn store. On Windows each app process loads its own copy of the engine and learning state, so the model bundle belongs under Program Files and the `%LOCALAPPDATA%` learn store has to cope with several writer processes. In AppContainer apps the learn store may not be writable at all. The no-network veto rules out the web-service route.

## Finding: The keyboard-disabled and empty-context compartments live on the context, not the thread manager

- **Claim**: `GUID_COMPARTMENT_KEYBOARD_DISABLED` ("nonzero if the keyboard is disabled") and `GUID_COMPARTMENT_EMPTYCONTEXT` are VT_I4 compartments "specific to a context object". `GUID_COMPARTMENT_KEYBOARD_OPENCLOSE` belongs to the thread manager. Mozc reads both compartments from the `ITfContext` (`TipStatus::IsDisabledContext` / `IsEmptyContext`). SampleIME's `_IsKeyboardDisabled` reads them from the thread manager, and its second read overwrites the first result. It also treats "no focused document manager or no context" as disabled.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/tsf/predefined-compartments ; https://github.com/google/mozc/blob/master/src/win32/tip/tip_status.cc ; https://github.com/microsoft/Windows-classic-samples/blob/main/Samples/IME/cpp/SampleIME/KeyEventSink.cpp
- **Confidence**: high
- **Why it matters here**: Success criterion 3 (nothing learned in an input-disabled field) depends on reading the compartment from the focused context. Copying SampleIME's check as written would read the wrong object. The "no context" case should also count as not-learnable.

## Finding: Browsers mark password fields differently; detection must combine scopes and compartments

- **Claim**: Chromium does not set `IS_PASSWORD` for `<input type=password>`. It maps that field to `IS_PRIVATE`, and it also sets `GUID_COMPARTMENT_KEYBOARD_DISABLED=1` and `GUID_COMPARTMENT_EMPTYCONTEXT=1` on the password context (`InitializeDisabledContext`). It adds `IS_PRIVATE` in incognito/guest (`should_do_learning` false). Firefox maps password fields to `IS_PASSWORD` and adds `IS_PRIVATE` in private browsing. Microsoft documents `IS_PASSWORD` (31) as "not supported and may be altered or unavailable" and says password fields should have text services disabled. Windows 10 added `IS_PRIVATE` (61), `IS_NUMERIC_PASSWORD` (63), `IS_NUMERIC_PIN` (64), `IS_ALPHANUMERIC_PIN` (65) and `IS_ALPHANUMERIC_PIN_SET` (66). The TIP reads scopes with `ITfContext::GetAppProperty(GUID_PROP_INPUTSCOPE)`, then `ITfReadOnlyProperty::GetValue`, QI to `ITfInputScope`, then `GetInputScopes`.
- **Source**: https://chromium.googlesource.com/chromium/src/+/refs/heads/main/ui/base/ime/win/tsf_input_scope.cc ; https://chromium.googlesource.com/chromium/src/+/refs/heads/main/ui/base/ime/win/tsf_bridge.cc ; https://github.com/mozilla-firefox/firefox/blob/main/widget/windows/WinIMEHandler.cpp ; https://github.com/mozilla-firefox/firefox/blob/main/widget/windows/TSFTextStoreBase.cpp ; https://learn.microsoft.com/en-us/windows/win32/api/inputscope/ne-inputscope-inputscope ; https://learn.microsoft.com/en-us/windows/win32/api/inputscope/nn-inputscope-itfinputscope
- **Confidence**: high
- **Why it matters here**: A gate that checks only `IS_PASSWORD` misses Chromium/Edge password fields, and those are the "browser text field" in success criteria 1 and 3. The charter's "TSF の欄の情報で止める" needs the scope set (PASSWORD, PRIVATE, NUMERIC_PASSWORD, the PINs) plus the disabled and empty compartments. The source code shows Chromium's disabled password context. I did not check whether Edge on the VM sends any keys to the TIP there.

## Finding: Mozc treats IS_PASSWORD as direct input and IS_PRIVATE as a separate signal

- **Claim**: Mozc's `TipInputModeManagerImpl::GetOverriddenState` switches to DIRECT (no conversion) for `IS_PASSWORD`, URL, e-mail, digits, number, telephone, time and `IS_ALPHANUMERIC_HALFWIDTH`. It keeps a separate `HasPrivateInputScope()` check for `IS_PRIVATE`. Key events are passed through when `IsDisabledContext` is true (`tip_keyevent_handler.cc`).
- **Source**: https://github.com/google/mozc/blob/master/src/win32/tip/tip_input_mode_manager.cc ; https://github.com/google/mozc/blob/master/src/win32/tip/tip_keyevent_handler.cc
- **Confidence**: high
- **Why it matters here**: This is a mature Japanese TSF IME with the same sensitive-field split: turn off conversion in password-type scopes and use the private scope to stop learning. It is a precedent for the decider, not a requirement.

## Finding: App identity comes from the host process image; terminals host their own TSF

- **Claim**: The TIP is in-process, so `GetModuleFileNameW(NULL, …)` returns "the path of the executable file of the current process". That is the identity to match against an exclusion list such as `WindowsTerminal.exe` or `KeePassXC.exe`. Windows Terminal ships its own TSF host (`src/tsf/Implementation.cpp`: `ITfContextOwner`, `ITfContextOwnerCompositionSink`). It can report an `ITfInputScope` of `IS_ALPHANUMERIC_HALFWIDTH` when its DefaultInputScope setting asks for it. TSF also reports `TF_TMF_CONSOLE` / `TF_TMAE_CONSOLE` when activated for a console.
- **Source**: https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulefilenamew ; https://github.com/microsoft/terminal/blob/main/src/tsf/Implementation.cpp ; https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itftextinputprocessorex-activateex
- **Confidence**: medium
- **Why it matters here**: The charter wants a Windows default exclusion list for terminals and password managers, like the Linux `config.rs` list of app ids. On Windows the key is an exe name, and the console flag is an extra signal. The exact exe names (conhost.exe or OpenConsole.exe, and the password-manager binaries) are not confirmed from primary sources and should be checked on the VM.

## Finding: WinBoat 0.9.2 rewrites the compose file only on Config "Apply", migration, or reinstall, and keeps extra short-syntax ports and env

- **Claim**: In the installed WinBoat 0.9.2 bundle, `replaceCompose` (backup, then `writeCompose`, then `compose up`) is called from the Config page's `saveCompose`. That function re-reads the current file, changes only RAM_SIZE, CPU_CORES, the home-folder volume, restart policy and the RDP port mappings, and writes `portMapper.composeFormat`. `composeFormat` keeps every short-syntax port entry. Long-syntax entries are dropped (`// TODO!!!: handle long syntax port mappings`). Entries with no host IP are written back as `0.0.0.0`. YAML is re-serialized, so comments are lost. `performAutoMigrations` runs on every app start, but its only migration (`migrateComposePorts_Pre090`) fires only when NoVNC's host port is literally 8006. When it fires it replaces `ports`, `image` and `USER_PORTS` with defaults. Setup and reset write the compose file from the default template.
- **Source**: /nix/store/clrncrl738aa7c9pzbyp7bbgk8ndfq03-winboat-0.9.2/share/winboat/resources/app.asar (embedded sources: `replaceCompose`, `saveCompose`/`assignValues`, `ComposePortMapper.composeFormat`, `ComposePortEntry.entry`, `performAutoMigrations`, `migrateComposePorts_Pre090`, `PODMAN_DEFAULT_COMPOSE`)
- **Confidence**: high
- **Why it matters here**: For the charter's "SSH を足す", a short-syntax `127.0.0.1:2222:22` entry plus `USER_PORTS` containing 22 survives normal WinBoat use. It is lost only on reinstall/reset, a future WinBoat migration, or if written in long syntax or without `127.0.0.1`. Pinning the WinBoat version (it comes from Nix) keeps the migration set fixed.

## Finding: The owner's compose file has gone unchanged since 2026-09-28

- **Claim**: `~/.winboat/podman-compose.yml` has mtime 2026-09-28 20:59, and a hand-made `podman-compose.yml.bak.20260928-205959` differs from it only by a removed `/dev/bus/usb` device. WinBoat's own last rewrite was logged on 2026-09-11 ("Going to replace compose config … Wrote new compose file"). `migrations.log` shows many app starts from 2026-09-13 through 2026-12-12 with "Finished automatic migrations" and no rewrite. The current file uses `NETWORK: user`, `USER_PORTS: "7148"`, and dynamic loopback ports (`127.0.0.1::8006`, `::7148`, `::7149`, `::3389`).
- **Source**: ~/.winboat/podman-compose.yml, ~/.winboat/podman-compose.yml.bak.20260928-205959, ~/.winboat/winboat.log (lines ~679-686), ~/.winboat/migrations.log (read with credentials redacted)
- **Confidence**: high
- **Why it matters here**: This is direct evidence that a manual edit survived about 2.5 months of WinBoat starts. The dynamic host ports (`127.0.0.1::22`) would change on each `compose up`, so a stable SSH target needs a fixed host port.

## Finding: With dockur's user-mode networking, guest port 22 must be listed in USER_PORTS

- **Claim**: dockur/windows v6.05 is built `FROM qemux/qemu:7.48`. In that version's `src/network.sh`, user-mode (passt/slirp) forwards only `getUserPorts()`. Those are the defaults (`22` for generic VMs, but `3389/tcp,3389/udp` when `BOOT_MODE` is windows*) plus `USER_PORTS`. Ports in `HOST_PORTS` or reserved by the container are skipped with a warning. When `USER_PORTS` is empty it logs "add them to the USER_PORTS variable".
- **Source**: https://raw.githubusercontent.com/dockur/windows/v6.05/Dockerfile ; https://raw.githubusercontent.com/qemus/qemu/v7.48/src/network.sh (getUserPorts, getSlirp, getPasst)
- **Confidence**: medium
- **Why it matters here**: The charter's "port 22 published on 127.0.0.1 only" needs two edits: `USER_PORTS: "7148,22"` and a `ports:` entry `127.0.0.1:<fixed>:22`. Publishing the container port alone does not reach the Windows guest. Medium because `BOOT_MODE` for this image was inferred from the code path, not seen in a running container.

## Finding: In-box OpenSSH Server is a Windows 11 optional capability with an automatic firewall rule

- **Claim**: On Windows 11, `Add-WindowsCapability -Online -Name OpenSSH.Server~~~~0.0.1.0`, then `Start-Service sshd` and `Set-Service sshd -StartupType Automatic`, installs and enables the server. Setup creates the `OpenSSH-Server-In-TCP` rule for port 22, and the docs give a `New-NetFirewallRule` fallback.
- **Source**: https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_install_firstuse
- **Confidence**: high
- **Why it matters here**: These are the "prepared steps" the owner applies inside the VM for the charter's SSH-based verification. The Automatic start type keeps SSH up across VM restarts.

## Finding: SSH sessions cannot type into the desktop; input injection must run in the logged-on session

- **Claim**: Windows OpenSSH runs in Session 0, which has no desktop, so window and input tools find nothing there. The documented workaround is a helper running in the interactive session (started by a scheduled task) that SSH talks to. `schtasks /create … /it` runs a task "only when the run as user … is logged on". Tasks run as SYSTEM have no interactive logon rights. `SendInput` is subject to UIPI (only same or lower integrity level), and it fails silently, without an error code, when UIPI blocks it. With `KEYEVENTF_UNICODE`, TSF key sinks see `VK_PACKET` rather than real virtual keys.
- **Source**: https://cua.ai/docs/cua-driver/guide/getting-started/windows-ssh ; https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/schtasks-create ; https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput ; https://learn.microsoft.com/en-us/windows/apps/design/input/input-method-editor-requirements (VK_PACKET note)
- **Confidence**: medium
- **Why it matters here**: Running SendInput, PowerShell or AutoHotkey directly from the SSH shell will not reach Notepad. The automated typing checks need an `/it` scheduled task (or a resident helper) in the user's session. They must send real virtual-key events, not Unicode packets, or the romaji path is never exercised. Medium because the Session 0 statement comes from a third-party product doc.

## Finding: dockur's unattended install sets up autologon, so an interactive console session exists at boot

- **Claim**: dockur/windows v6.05 `assets/win11x64.xml` sets `<AutoLogon><Enabled>true</Enabled><LogonCount>65432</LogonCount>` for the created user and runs `SetupComplete.cmd` at first logon.
- **Source**: https://raw.githubusercontent.com/dockur/windows/v6.05/assets/win11x64.xml
- **Confidence**: medium
- **Why it matters here**: Interactive-only scheduled tasks and QMP keystrokes both need a logged-on desktop. Autologon makes that available after an unattended VM boot. Medium because WinBoat may override the unattend username/password, and I did not confirm the lock-screen or timeout state on the running VM.

## Finding: QMP send-key / input-send-event inject hardware-level keys, but WinBoat holds the single QMP socket

- **Claim**: QEMU QMP `send-key` (`keys: [KeyValue]`, `hold-time` in ms, default 100) and `input-send-event` (key events with `down` true/false, `qcode` or number) inject keyboard events into the guest's virtual keyboard. The WinBoat compose publishes QMP (`-qmp tcp:0.0.0.0:7149,server,wait=off`) on `127.0.0.1::7149`. WinBoat's own `QMPManager.createConnection` "May block if there is another connection taking up the socket", and `#connectQMPManager` keeps a connection open for USB passthrough.
- **Source**: https://gitlab.com/qemu-project/qemu/-/raw/master/qapi/ui.json (send-key, input-send-event) ; ~/.winboat/podman-compose.yml ; WinBoat 0.9.2 app.asar (`QMPManager`, `#connectQMPManager`)
- **Confidence**: medium
- **Why it matters here**: QMP keystrokes go through the real keyboard driver, so the TSF `ITfKeyEventSink` sees ordinary virtual keys, as it would from a person typing. This avoids the Session 0, UIPI and VK_PACKET problems of SendInput. But it needs the WinBoat GUI's QMP connection closed and a dynamic port looked up. Input goes to the console session, which may be locked while an RDP session is active; that is my inference, not checked on the VM.

## Finding: The WinBoat guest server API has no input endpoint

- **Claim**: The guest server (`oem/main.go`) exposes only `/apps`, `/health`, `/version`, `/metrics`, `/rdp/status`, `/update`, `/get-icon` and `/auth/set-hash`. It runs as an NSSM service under `NT AUTHORITY\SYSTEM` (oem/install.bat).
- **Source**: ~/.winboat/oem/main.go (router setup) ; ~/.winboat/oem/install.bat
- **Confidence**: high
- **Why it matters here**: Port 7148 cannot drive typing checks. A SYSTEM service is also non-interactive, so it would hit the same Session 0 limit.

## Assigned questions — answers

- TSF essentials for an implicit-commit IME: composition/preedit display attributes, candidate window, sensitive-field detection (InputScope password, disabled), app identity for the exclusion list. → **Preedit:** an `ITfComposition` from `StartComposition` inside an async read/write edit session. Flushed text leaves the composition through `ShiftStart` or EndComposition/restart. The underline is a `GUID_PROP_ATTRIBUTE` `TfGuidAtom` from a registered display attribute provider (`TF_ATTR_INPUT` + `TF_LS_DOT`/`TF_LS_SOLID`, as in SampleIME and Mozc), and the app draws it. Worker results come back to the TSF thread and go through `RequestEditSession` with `TF_ES_ASYNCDONTCARE`. **Candidate window:** `ITfCandidateListUIElement` through `ITfUIElementMgr::BeginUIElement`/`UpdateUIElement`/`EndUIElement`, honoring pbShow; an owned window from `ITfContextView::GetWnd`; UIA id `IME_Candidate_Window`; categories UIELEMENTENABLED and IMMERSIVESUPPORT. **Sensitive fields:** read `GUID_COMPARTMENT_KEYBOARD_DISABLED` and `GUID_COMPARTMENT_EMPTYCONTEXT` from the focused `ITfContext`, and treat no context as disabled. Read `GUID_PROP_INPUTSCOPE` → `ITfInputScope::GetInputScopes` and treat `IS_PASSWORD`, `IS_PRIVATE`, `IS_NUMERIC_PASSWORD` and the `IS_*PIN*` scopes as sensitive. Chromium uses `IS_PRIVATE` plus the disabled compartment for passwords, and Firefox uses `IS_PASSWORD`. Secure mode is `TF_TMAE_SECUREMODE`/`TF_TMF_SECUREMODE`. **App identity:** the host exe from `GetModuleFileNameW(NULL)`, because the TIP is in-process, plus `TF_TMF_CONSOLE` for consoles. Exact exe names need confirming on the VM. Because the TIP is in-process, every app has its own engine and learn state, and AppContainer apps limit file access to Program Files/Windows. (Sources: the Compositions, ShiftStart, Display Attributes, RequestEditSession, UILess, IME requirements, predefined compartments and InputScope pages; Chromium tsf_bridge.cc and tsf_input_scope.cc; Firefox WinIMEHandler.cpp; Mozc tip_status.cc and tip_input_mode_manager.cc; SampleIME.)
- Whether WinBoat regenerates its podman-compose.yml (losing a published port 22) and how to keep SSH access stable; how to drive key input in the VM for automated typing checks. → **Regeneration:** WinBoat 0.9.2 does not regenerate the file on start. It rewrites it on Config "Apply", which keeps short-syntax ports and env, drops long-syntax ports, and loses comments. It also rewrites on reset or reinstall (default template), and in the pre-0.9.0 migration, which resets `ports` and `USER_PORTS` but only when NoVNC is on host port 8006. The owner's manual edit from 2026-09-28 has survived since then. **Keeping SSH stable:** add `22` to `USER_PORTS` (for example `"7148,22"`) and a fixed short-syntax `127.0.0.1:<port>:22` entry. Install in-box OpenSSH Server with Automatic start. Keep a copy of the edited compose file to re-apply after a WinBoat reset or upgrade, and keep WinBoat pinned through Nix. **Key input:** commands run over SSH run in Session 0 and cannot type into Notepad. Options: (a) an `/it` scheduled task, or a helper in the autologon user's session, that SSH triggers and that uses SendInput with real virtual keys, not `KEYEVENTF_UNICODE`; it is subject to UIPI. (b) Host-side QMP `send-key`/`input-send-event` on the published 7149 port, which gives real keyboard events but needs WinBoat's QMP connection free and the console session unlocked. Results can be checked with UI Automation in the same session; the candidate window has AutomationId `IME_Candidate_Window`. The WinBoat guest API (7148) has no input endpoint.

## Dead ends

- `GUID_PROP_INPUTSCOPE` and `GUID_COMPARTMENT_KEYBOARD_DISABLED` standalone pages on learn.microsoft.com — 404; the same facts come from the predefined-compartments page and the ITfInputScope page.
- Primary Microsoft source for how a Win32 `ES_PASSWORD` EDIT control looks to a TIP (whether its context is disabled) — no reliable source found. Only the IS_PASSWORD note that password fields "should have text services disabled". Needs a check on the VM.
- dockur/windows readme — says nothing about `USER_PORTS`/`NETWORK`; the behavior comes from the qemus/qemu network.sh source instead.
- WinBoat guest server (port 7148) as an input driver — it has no input endpoints and runs as SYSTEM.
- WinBoat OEM `install.bat` as a way to pre-install OpenSSH — it runs only during the first Windows install, so it does not apply to the existing VM.
- QEMU QMP HTML reference — truncated in the fetch; the qapi/ui.json source was used instead.
