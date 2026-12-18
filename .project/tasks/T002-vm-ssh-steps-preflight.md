---
id: T002
title: WinBoat の Windows 11 VM に鍵だけで SSH（127.0.0.1:2222）する手順書を書き、compose の項目・loopback だけでの待ち受け・鍵での接続・パスワード認証の無効を読むだけで確かめ、項目が消えたら入れ直しの手順を出す preflight を作り、VM で実際に確かめる
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - docs/windows-vm.md
  - scripts/vm/preflight.sh
  - scripts/tests/vm-preflight-test.sh
---

# T002 — WinBoat の Windows 11 VM に鍵だけで SSH（127.0.0.1:2222）する手順書を書き、compose の項目・loopback だけでの待ち受け・鍵での接続・パスワード認証の無効を読むだけで確かめ、項目が消えたら入れ直しの手順を出す preflight を作り、VM で実際に確かめる

## Context

Program SYNTHESIS § SSH access to the WinBoat VM (confidence high): prepared owner steps — in ~/.winboat/podman-compose.yml add a short-syntax fixed loopback port entry `127.0.0.1:2222:22` and set `USER_PORTS: "7148,22"` (NETWORK is `user`, so guest port 22 must also be in `USER_PORTS`); inside Windows add the `OpenSSH.Server` capability, start `sshd` with Automatic start, confirm the `OpenSSH-Server-In-TCP` firewall rule; key-based login. WinBoat's own style (`127.0.0.1::22`, empty host port) lost because podman picks a new host port on every container recreate. WinBoat rewrites the compose file only on Config "Apply", migration or reinstall and may reset ports and `USER_PORTS`; so the owner keeps a copy of the edited compose file, and every verification run starts with a preflight that checks the compose entries and SSH reachability and stops with the re-apply steps if they are gone (evidence-pitfalls § WinBoat rewrites the compose file…, § WinBoat publishes ports with an empty host port, § With NETWORK user…; evidence-domain § In-box OpenSSH Server is a Windows 11 optional capability). INTENT constraints: the VM is the owner's WinBoat (dockur/windows 6.05, Windows 11 Japanese, podman); changes to the VM and its compose file are made by the owner following written steps; agents never print VM credentials. INTENT C4: during build the orchestrator asks the owner to apply the steps and start the VM ("SSH を設定して VM を起動しておいて"), then runs the checks over SSH and records the output as evidence.

## Approach

- `docs/windows-vm.md` (Japanese, like the other docs; a developer verification document, not a user install guide): the owner steps in order — back up the compose file; add `127.0.0.1:2222:22` to `ports` (short syntax) and `22` to `USER_PORTS` (keep the existing `7148`); recreate the container the way WinBoat expects; in an elevated PowerShell in the VM add `OpenSSH.Server~~~~0.0.1.0`, `Set-Service sshd -StartupType Automatic`, `Start-Service sshd`, confirm the `OpenSSH-Server-In-TCP` rule; generate or choose a Linux key, install its public key (for an administrator account: `C:\ProgramData\ssh\administrators_authorized_keys` with the required ACL; otherwise `%USERPROFILE%\.ssh\authorized_keys`); set `PasswordAuthentication no` in `C:\ProgramData\ssh\sshd_config` and restart sshd; add the `fluentim-vm` Host alias to `~/.ssh/config` (HostName 127.0.0.1, Port 2222, User set to the VM account name, IdentityFile, IdentitiesOnly yes); keep a copy of the edited compose file and how to re-apply it after WinBoat rewrites it. The default remote shell stays `cmd.exe`. The doc contains placeholders only — no user name, password, key or fingerprint of the owner. It does not claim a Windows version of fluentim exists.
- Prohibition N1 (criterion SC3): the VM's SSH is never exposed beyond this machine and never allows password login — the port is bound to 127.0.0.1 only and the steps disable password authentication for that sshd; the preflight checks both.
- `scripts/vm/preflight.sh` is read-only (INTENT E6): it reads the compose file, inspects listeners and runs read-only commands over SSH; it never edits `~/.winboat` files, never restarts containers, never prints secrets. Checks, in order: compose file exists; it has the `127.0.0.1:2222:22` port entry; `USER_PORTS` contains `22`; the host listener on port 2222 is bound to 127.0.0.1 only (e.g. `ss -ltnH 'sport = :2222'`; no `0.0.0.0`/`[::]`/`*` listener); `ssh -o BatchMode=yes -o PasswordAuthentication=no -o KbdInteractiveAuthentication=no -o ConnectTimeout=10 "$FLUENTIM_VM_SSH" exit` succeeds (key login); the VM's effective sshd config has password authentication disabled (e.g. reading `C:\ProgramData\ssh\sshd_config` over SSH for an uncommented `PasswordAuthentication no`). Each failure prints `vm-preflight: NG <reason>` and then the re-apply steps (short form plus a pointer to `docs/windows-vm.md`).
- Missing client tools (`ssh`, `ss`) are provisioned through Nix inside the script when absent, or reported as NG; the script must run from a fresh sidecar worktree.
- `scripts/tests/vm-preflight-test.sh` runs offline (no VM): it uses fixture compose files written to a temp dir and stubs `ssh`/`ss` on `PATH` to cover: all present → `vm-preflight: ok`, exit 0; `127.0.0.1:2222:22` removed → NG + re-apply steps, exit 1; `USER_PORTS` without 22 → NG; WinBoat-style `127.0.0.1::22` instead of the fixed entry → NG; listener on 0.0.0.0 → NG; key login failure → NG; password auth not disabled → NG; and the fixture compose file is byte-identical after every run (read-only).
- Live evidence (INTENT C4): when the VM is reachable, record in the Log the full output of `bash scripts/vm/preflight.sh` and of the removed-entry run on a temporary copy (`FLUENTIM_VM_COMPOSE=<tmp copy without the entry>`), with any user name or host key fingerprint in the output redacted. If the owner has not yet applied the steps, stop with `NEEDS-ORCHESTRATOR: owner must apply docs/windows-vm.md and start the VM` rather than editing anything.

## Interface contract

- `scripts/vm/preflight.sh` — no arguments; run from the repository root. Environment: `FLUENTIM_VM_COMPOSE` (default `$HOME/.winboat/podman-compose.yml`), `FLUENTIM_VM_SSH` (ssh destination, default `fluentim-vm`). Prints one `vm-preflight: check <name>` line per check; on success the last line is `vm-preflight: ok` and the exit status is 0; on any failure it prints `vm-preflight: NG <reason>` lines followed by the re-apply steps and exits 1. Read-only.
- SSH destination: `ssh "${FLUENTIM_VM_SSH:-fluentim-vm}" <command>` reaches the VM user over key login on 127.0.0.1:2222; the remote default shell is `cmd.exe`; relative `scp` paths resolve under the VM user's profile directory. Consumers keep their remote files under `fluentim-dev\<their name>` in that profile.

## Intent coverage

- SC3

## Acceptance criteria

1. SC3: following `docs/windows-vm.md` on the WinBoat VM gives key-based SSH on 127.0.0.1:2222 with password authentication disabled (N1); `bash scripts/vm/preflight.sh` prints `vm-preflight: ok` (exit 0) while the compose entries are present, and with the `127.0.0.1:2222:22` entry removed (temporary copy via `FLUENTIM_VM_COMPOSE`) it prints `vm-preflight: NG` and the re-apply steps (exit 1); both live outputs are recorded in the Log (credentials and fingerprints redacted).
2. `scripts/tests/vm-preflight-test.sh` passes offline and covers each NG case of the Approach plus the read-only property (fixture compose file unchanged after every run).
3. `docs/windows-vm.md` contains the exact entries `127.0.0.1:2222:22` and `USER_PORTS: "7148,22"`, the OpenSSH Server install with automatic start, key installation for administrator and non-administrator accounts, `PasswordAuthentication no`, the `fluentim-vm` ssh alias and the compose backup/re-apply steps, and no user name, password, key or fingerprint of the owner.
4. No file under `~/.winboat` is modified by the task or by the scripts.

## Verify

```bash
set -o pipefail; t=$(mktemp -d) && bash scripts/tests/vm-preflight-test.sh && grep -qF '127.0.0.1:2222:22' docs/windows-vm.md && grep -qF 'USER_PORTS: "7148,22"' docs/windows-vm.md && grep -qF 'PasswordAuthentication no' docs/windows-vm.md && c="${FLUENTIM_VM_COMPOSE:-$HOME/.winboat/podman-compose.yml}" && sha256sum "$c" > "$t/before" && bash scripts/vm/preflight.sh && grep -vF '127.0.0.1:2222:22' "$c" > "$t/compose.yml" && { FLUENTIM_VM_COMPOSE="$t/compose.yml" bash scripts/vm/preflight.sh > "$t/removed.txt" 2>&1; test $? -eq 1; } && cat "$t/removed.txt" && grep -q '^vm-preflight: NG' "$t/removed.txt" && grep -qF 'docs/windows-vm.md' "$t/removed.txt" && sha256sum -c "$t/before"
```

Heavy: no

## Log

- 2026-12-18 — created by planner
