# Synthesis

<!-- Quick lane: research and decide skipped (INTENT.md Lane: quick). Settled-only. -->

## Settled

- Lane — quick: research and decide skipped; no open questions (INTENT.md Lane, Open questions: none)
- Product name — fluentim replaces sekkai for every user- and packager-facing name and the `sekkai-*` crates (INTENT.md Scope: in, SC1–SC5)
- Upstream names — `sweet-*` crates, C ABI (`sweet_ime.h`, `sweet_*`) and `SWEET_*` env vars unchanged (INTENT.md Scope: out)
- Migration — none; old sekkai folders never opened (INTENT.md SC3, N1, Scope: out)
- Version — 0.1.0 in Cargo, Nix and CMake (INTENT.md SC5)
- Behaviour — no change to thresholds, defaults or commit rules (INTENT.md SC6, N3)
- Build and test entry — Nix flake only; cargo exists only in `nix develop` (evidence-codebase.md § Map: Stack)
- Privacy and provenance gates — `scripts/check-privacy.sh`, `scripts/check-provenance.sh`, `scripts/check-nix-output.sh` stay authoritative and are renamed, not weakened (evidence-codebase.md § Map: Conventions; INTENT.md SC7, N2)
- Docs — all nine DOCS-AUDIT rows fix-doc; tacitype references removed (INTENT.md Current state: Doc-vs-code rulings; DOCS-AUDIT.md User rulings)

## For the planner

- **Wave-1 blockers**: none beyond the rename itself; the Nix build and D-Bus harness ran green at 8ba564e during inspection.
- **Walking skeleton**: T001 renames code, build and scripts so `nix build .#fluentim` + harness pass; T002 rewrites docs/templates and proves the repository-wide absence of `sekkai`/`tacitype`.
- **Pitfalls → tasks**: mechanical rename must not touch test expected values (T001, SC6); `check-privacy.sh` fails on untracked files, so task Verify uses `CHECK_PRIVACY_SCOPE=generated` (T001).

## User rulings

- none beyond INTENT.md

## Still unknown

- none
