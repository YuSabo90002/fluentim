# Intent — fluentim

Lane: quick   <!-- two deliverable-sized tasks in one wave (code/build rename; docs/templates), disjoint files, no RESEARCH or NEEDS-USER items, no cross-wave risk -->

Review panel: off

Finding skeptics: off

Surfaces: fcitx5 input method list and typing, Nix package (`nix build`), config file `$XDG_CONFIG_HOME/fluentim/config.txt`, input log folder `$XDG_STATE_HOME/fluentim/log`, README and docs/walkthrough.md, GitHub issue and PR templates

## Summary

The repository at github.com/YuSabo90002/fluentim is a copy of sekkai, an implicit-commit Japanese input method for fcitx5 on Linux derived from sweet-ime v0.8.6, but the name "fluentim" appears nowhere in it. This milestone renames the product to fluentim everywhere a user or packager meets it — the fcitx5 addon and input method, the Nix package, the config, data and log folders, the stderr log prefix, the `sekkai-*` crates, scripts and docs — sets the version to 0.1.0, fixes the nine doc-vs-code drifts found by inspection, and makes fluentim stand alone from tacitype. Input behaviour does not change, existing sekkai config and logs are not migrated or touched, and the upstream `sweet-*` crates and C ABI keep their names.

## Problem

The product's identity (fluentim, its own repository) does not match the code, which still installs, configures, logs and documents itself as "sekkai" and cites the external tacitype project's milestone records. Docs also disagree with code in nine places, and the issue/PR templates still describe the upstream Sweet IME platforms.

## Users

The repository owner (single developer, highly technical) who installs the addon through Nix and uses it in fcitx5 daily; future users installing from the public repo.

## Success criteria

1. After the renamed package is built, the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh`) runs against the addon named `fluentim` and reports ALL PASSED with no FAIL lines, and the fcitx5 input method list it queries contains an entry named `fluentim` and none named `sekkai`.
2. `nix build .#fluentim` and `nix build .#default` both succeed and produce a package whose name is `fluentim-0.1.0`, containing `lib/fcitx5/fluentim.so`, the addon and input-method `.conf` files named for fluentim, and `share/fluentim/` (system.dict and `licenses/`); `scripts/check-nix-output.sh` passes against it; the flake has no `sekkai` package or overlay attribute.
3. fluentim reads its settings only from `$XDG_CONFIG_HOME/fluentim/config.txt` (default `~/.config/fluentim/config.txt`). When that file is absent it uses built-in defaults, also when `~/.config/sekkai/config.txt` exists; it never opens, writes, moves or deletes anything under a `sekkai` config or state folder.
4. The input log is written only under `$XDG_STATE_HOME/fluentim/log` (or `$HOME/.local/state/fluentim/log` when `XDG_STATE_HOME` is not absolute), and every stderr line the addon prints starts with `fluentim:`.
5. The crates `sekkai-rule`, `sekkai-input` and `sekkai-log` are renamed `fluentim-rule`, `fluentim-input` and `fluentim-log`; the upstream `sweet-*` crates, the C ABI (`sweet_ime.h`, `sweet_*` symbols) and `SWEET_*` env vars keep their names. The Cargo workspace, Nix package and CMake project all carry version `0.1.0`.
6. `cargo test --workspace` (in the devShell) passes with no failures and the same counts as before the rename (313 passed, 4 ignored for needing assets), with no test's expected values for thresholds, defaults or commit behaviour changed.
7. `scripts/check-privacy.sh` (inside `nix develop`) and `scripts/check-provenance.sh` pass; provenance still records the derivation from sweet-ime v0.8.6, and the sweet-ime LICENSE plus the bundled dictionary, word-list and model licenses are still installed.
8. Absence of the old name: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` at the reviewed HEAD prints exactly one line, a README.md line stating that fluentim was formerly named sekkai.
9. README.md and docs/walkthrough.md describe the product as fluentim and resolve all nine DOCS-AUDIT remediation rows: the `forced` field description matches `Trigger::forced`, the English word-list license is listed, the walkthrough scope sentence and the example config log line match the code, references to tacitype (including `import-log` and its measurement records) are removed with the log format documented as fluentim's own interface, both PR templates list only fluentim areas, and the in-app conversion report issue template is rewritten for fluentim (no Sweet IME settings screen, no Windows/macOS/Android).
10. Absence of tacitype: `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` at the reviewed HEAD prints nothing.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC1 | none | dismissed | No data shape: the harness checks a fixed IM name and its own scripted typing cases. Evidence ruling (criterion restated to be observable): the headless fcitx5 D-Bus harness plus the queried IM list is sufficient proof; no manual real-app walkthrough is required ("Harness is enough (Recommended)") |
| E2 | SC2 | empty | dismissed | Package outputs are a fixed set produced by one derivation; there is no empty or partial input shape — `check-nix-output.sh` covers the closed file list |
| E3 | SC3 | empty | criterion SC3 | Ruling "Defaults, ignore old (Recommended)": with no fluentim config but an existing `~/.config/sekkai/config.txt`, built-in defaults apply and the sekkai folder is never opened |
| E4 | SC4 | empty | held-out | `XDG_STATE_HOME` unset or relative → `$HOME/.local/state/fluentim/log`; `XDG_STATE_HOME` absolute → `$XDG_STATE_HOME/fluentim/log`; neither `HOME` nor an absolute `XDG_STATE_HOME` → no log path (same rule as today, folder name changed). Pinned by the log crate paths test |
| E5 | SC5 | none | dismissed | Crate and version renames are fixed identifiers with no data shape |
| E6 | SC6 | none | dismissed | Test-count comparison is a fixed baseline (313 passed, 4 ignored) recorded at the inspected HEAD 8ba564e |
| E7 | SC7 | none | dismissed | Existing scripts with pass/fail exit status; no data shape |
| E8 | SC8 | encoding | criterion SC8 | Case-insensitive match (`-i`) so `Sekkai`, `SEKKAI_DATADIR` and `sekkai` all count; search space is tracked files at the reviewed HEAD minus the listed exclusions; absent result is exactly one README.md line naming the former name |
| E9 | SC9 | none | dismissed | Doc content judged against the nine enumerated DOCS-AUDIT rows; closed list |
| E10 | SC10 | encoding | criterion SC10 | Case-insensitive match over tracked files at the reviewed HEAD minus the listed exclusions; absent result is empty output |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC3 | read, write, move or delete the old `~/.config/sekkai` or `~/.local/state/sekkai` folders, which may hold keystroke logs | criterion SC3 | Checked by a test that places a sekkai config and asserts defaults are used, plus code search showing no `sekkai` path construction (SC8) |
| N2 | SC7 | drop the sweet-ime derivation, its LICENSE, or the bundled dictionary, word-list and model licenses | criterion SC7 | `check-provenance.sh` and `check-nix-output.sh` pass |
| N3 | SC6 | change thresholds, defaults or commit behaviour while renaming | criterion SC6 | Same test counts; no changed expected values in tests |
| N4 | SC9 | stop telling users where the input log lives, what it records, and how to stop and delete it | judgment | The final reviewer checks that README.md still documents the log folder (now fluentim), its JSONL fields, the config keys that turn it off, and how to delete it — the rename may move this text but must not drop it |
| N5 | SC1 | none | dismissed | Only the IM's displayed name changes; typing behaviour is guarded by N3/SC6 |
| N6 | SC2 | none | dismissed | Package naming affects no person beyond the name itself; licenses are guarded by N2/SC7 |
| N7 | SC4 | none | dismissed | Log location and prefix rename only; what is logged and the old folders are guarded by N3 and N1 |
| N8 | SC5 | none | dismissed | Internal crate names and version numbers affect no person directly |
| N9 | SC8 | none | dismissed | Code search over the repository affects no person directly |
| N10 | SC10 | none | dismissed | Code search over the repository affects no person directly |

## Scope: in

- Rename the fcitx5 addon and input method (`Name=`, `Library=`, `Addon=`, conf file names, `.so` name) to fluentim.
- Rename the Nix package/overlay attribute, `pname`, flake description, `share/` data dir and CMake `*_DATADIR` define to fluentim.
- Rename XDG config, data and state folder names and the stderr prefix to fluentim.
- Rename crates `sekkai-rule`, `sekkai-input`, `sekkai-log` to `fluentim-*` (and their paths/imports, tests such as `paths_sekkai.rs`).
- Reword or drop code comments citing "sekkai M00N …" / tacitype milestone records.
- Set version 0.1.0 in Cargo workspace, Nix and CMake.
- Rename user-facing text in scripts (`check-privacy.sh`, `check-provenance.sh`, `check-nix-output.sh`, harness).
- Rewrite README.md and docs/walkthrough.md for fluentim, with one "formerly sekkai" line and the sweet-ime provenance; apply all nine DOCS-AUDIT fix-doc rulings; rewrite issue/PR templates for fluentim.

## Scope: out (vetoes)

- Migration of existing sekkai config or logs — "No migration".
- Renaming the upstream `sweet-*` crates, the C ABI (`sweet_ime.h`, `sweet_*` symbols) or `SWEET_*` env vars — "User-facing + sekkai-* (Recommended)".
- CI — "Not in this milestone (Recommended)".
- Changing input behaviour: thresholds, defaults, commit rules — "Input behaviour unchanged (Recommended)".
- Untracking or changing `.claude/`, `.gsd-path/`, AGENTS.md, WORKFLOW.md — "Keep tracked (Recommended)".
- Keeping any link to tacitype (references, `import-log` consumer contract) — "Stand alone".

## Constraints

- Linux / fcitx5 only; Rust workspace + C++ addon; built only through the Nix flake (cargo exists only in the devShell).
- Existing privacy invariants stay: no network, no learning or user dictionary, file writes only in `crates/log/src/writer.rs`, no own windows (enforced by `scripts/check-privacy.sh`).
- `check-privacy.sh` fails on any untracked file; project commands run in clean verify worktrees.
- Repository: origin github.com/YuSabo90002/fluentim (public), old remote kept as `sekkai`; nothing is pushed to the sekkai remote. Integration mode `direct` onto `main`.

## Current state (brownfield only)

- **What exists**: sekkai — Rust 2024 workspace (8 crates: upstream `sweet-*` engine/dictc/cli/zenz/fcitx5 and `sekkai-rule/input/log`) plus a C++20 fcitx5 frontend, built via a Nix flake that fetches Mozc OSS, SudachiDict and zenz models. Implicit commit, candidate/edit/forced modes, English/Japanese detection, config.txt and a local JSONL input log are shipped (six milestones run by the external tacitype pipeline). 313 workspace tests pass; the D-Bus harness reports 204 ok; no CI.
- **Must not break**: input behaviour and defaults; privacy invariants; sweet-ime provenance and bundled licenses.
- **Doc-vs-code rulings**: DOCS-AUDIT rows 1–9 → fix-doc ("Fix all docs now (Recommended)"; issue template rewritten for fluentim; tacitype citations dropped).
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- Changing the fcitx5 addon/IM name means an existing fcitx5 profile that lists `sekkai` loses it; the user must add `fluentim` in fcitx5 configuration once (documented in README).
- Mechanical rename across ~80 files and 312 comment citations can accidentally alter a test's expected values or a config key; SC6 guards this.
- The D-Bus harness and Nix build fetch large assets and take long; verification depends on them being reachable (they ran successfully during inspection).

## Open questions

- none

## Corrections
