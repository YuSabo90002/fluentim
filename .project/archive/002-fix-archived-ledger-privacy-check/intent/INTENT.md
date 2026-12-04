# Intent — fluentim

Lane: quick   <!-- one deliverable-sized task in one wave (scripts/check-privacy.sh + its test), no RESEARCH or NEEDS-USER items, no cross-wave risk -->

Review panel: off

Finding skeptics: off

Surfaces: `scripts/check-privacy.sh` command

## Summary

On main (bede7d6) the strict privacy check `scripts/check-privacy.sh` fails: the M001 ship moved the GSD Path verify ledger into `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`, but M001's T003 allowed only the exact active path `.project/build/verify-ledger.jsonl`. Every future ship adds another archived ledger that would fail the same way. This milestone makes the index check also allow exactly the archived ledger shape `.project/archive/NNN-slug/build/verify-ledger.jsonl` (NNN three digits, slug lowercase letters, digits and hyphens) and keeps rejecting every other tracked dictionary, model, `.jsonl` or `.log` file, so the strict check passes on main now and after each later ship.

## Problem

M001's success criterion SC7 ("`scripts/check-privacy.sh` … pass[es]") held at the reviewed pre-ship commit b99e545 but no longer holds at the integrated main, because shipping archives the tracked verify ledger. The privacy check is the guard that no keystroke log, dictionary or model enters the public repository; while it fails on main it cannot be relied on.

## Users

The repository owner (single developer) who runs the privacy check by hand before committing and whose pipeline runs it as part of the project Verify at every ship.

## Success criteria

1. In a checkout of the reviewed HEAD — which tracks both `.project/build/verify-ledger.jsonl` and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl` — running `nix develop -c bash scripts/check-privacy.sh` (strict default scope) exits 0, and its `check-privacy: ok index:` line names the allowed ledger paths (the active path and the archived shape).
2. `scripts/tests/check-privacy-test.sh` (run as `nix develop -c bash scripts/tests/check-privacy-test.sh`) ends with `check-privacy-test: N 件すべて期待どおり`, keeps every existing case unchanged, and pins these cases: pass — a copy tracking `.project/build/verify-ledger.jsonl`; pass — a copy tracking `.project/archive/001-x/build/verify-ledger.jsonl`; pass — a copy tracking two archived ledgers `.project/archive/001-x/build/verify-ledger.jsonl` and `.project/archive/002-y-z/build/verify-ledger.jsonl`; fail with `NG index:` naming the path — each of `.project/archive/01-x/build/verify-ledger.jsonl`, `.project/archive/0001-x/build/verify-ledger.jsonl`, `.project/archive/001-X/build/verify-ledger.jsonl`, `.project/archive/001-x/sub/build/verify-ledger.jsonl`, `.project/archive/001-x/build/other.jsonl`, `.project/archive/001-x/build/verify-ledger.log`, `.project/archive/build/verify-ledger.jsonl`, `nested/.project/archive/001-x/build/verify-ledger.jsonl`.
3. Every other check in `scripts/check-privacy.sh` (tree in both scopes, `*.tsv` allowlist, out-of-scope paths, code, crates, deps) behaves as before, and `bash scripts/check-provenance.sh` still passes.

## Edge coverage

| Edge | Criterion | Category | Disposition | Detail |
|------|-----------|----------|-------------|--------|
| E1 | SC2 | boundary | criterion SC2 | Ruling "番号 3 桁＋小文字名（推奨）": NNN is exactly three digits — `01-x` and `0001-x` are rejected |
| E2 | SC2 | encoding | criterion SC2 | slug is lowercase ASCII letters, digits and hyphens only — `001-X` is rejected; the match is on the whole repository-relative path, case-sensitive |
| E3 | SC2 | adjacency | criterion SC2 | deeper (`001-x/sub/build/…`), shallower (`archive/build/…`), prefixed (`nested/.project/…`), other basenames (`other.jsonl`) and other extensions (`verify-ledger.log`) are rejected |
| E4 | SC2 | idempotency | criterion SC2 | several archived ledgers at once (one per shipped milestone) are all allowed |
| E5 | SC1 | none | dismissed | SC1 is one command at one fixed commit; its data shapes are covered by SC2's cases |
| E6 | SC3 | none | dismissed | unchanged behaviour of existing checks is a fixed baseline pinned by the existing test cases |

## Prohibitions

| Prohibition | Criterion | Must not | Disposition | Detail |
|-------------|-----------|----------|-------------|--------|
| N1 | SC2 | let a tracked keystroke log, dictionary or model under `.project/` (or anywhere) pass the index check | criterion SC2 | every non-ledger `.jsonl`/`.log` case under `.project/archive/` fails with `NG index:` |
| N2 | SC1 | none | dismissed | running a local check affects no person beyond its result |
| N3 | SC3 | none | dismissed | unchanged checks affect no person directly |

## Scope: in

- Extend the index-check exemption in `scripts/check-privacy.sh` from the one active ledger path to also the archived ledger shape `.project/archive/NNN-slug/build/verify-ledger.jsonl`, with the header comment and `ok index:` message updated.
- Add the SC2 cases to `scripts/tests/check-privacy-test.sh`.

## Scope: out (vetoes)

- Renaming `sweet-*` crates, the C ABI or `SWEET_*` env vars — carried from M001: "すべて引き継ぐ（推奨）".
- Migration from the former product name's folders — carried from M001.
- Network access, learning, user dictionary, own windows — carried from M001 (privacy invariants).
- CI — carried from M001.
- Changing input behaviour, thresholds, defaults or commit rules — carried from M001.
- Cleaning up the bare criterion ids in code comments or the `import-log` doc comment — "秘匿検査の修復だけ（推奨）".
- Exempting all of `.project/` from the index check — "アーカイブの記録も許す（推奨）" chose the narrow shape.
- Untracking the verify ledgers or changing GSD Path itself.

## Constraints

- Linux / fcitx5; tools exist only in `nix develop`.
- `check-privacy.sh` fails on any untracked file; task Verify runs with an uncommitted patch, so it uses `CHECK_PRIVACY_SCOPE=generated` for the real script, while `check-privacy-test.sh` exercises strict scope in throwaway repositories. The project Verify at ship runs the strict script.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`.

## Current state (brownfield only)

- **What exists**: fluentim 0.1.0 — Rust workspace (`sweet-*` upstream crates plus `fluentim-rule/input/log`) and a C++ fcitx5 addon built via a Nix flake; M001 renamed it from sekkai and shipped at 7441940 / main bede7d6. Workspace tests 313 passed / 4 ignored; Nix build, check-nix-output, check-provenance and the D-Bus harness (209 ok, ALL PASSED) pass; strict `check-privacy.sh` fails only on the tracked archived ledger.
- **Must not break**: every existing privacy check and test case; provenance; input behaviour.
- **Doc-vs-code rulings**: DOCS-AUDIT row 1 (README "対象の経路" has no dated records) → accept-drift ("そのまま認める（推奨）").
- **Ground truth**: `.project/research/evidence-codebase.md`, `.project/research/DOCS-AUDIT.md`

## Risks

- A pattern written with shell globs could accidentally match deeper or prefixed paths; SC2's negative cases guard this.

## Open questions

- none

## Corrections
