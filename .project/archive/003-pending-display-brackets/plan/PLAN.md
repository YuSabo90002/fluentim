# Plan — fluentim

<!-- Quick lane: written by the orchestrator (no planner agent). One wave, two tasks. -->

Project verify: `out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — pending display in 〔 〕

Goal: the preedit shows the commit form everywhere and wraps held and not-yet-judged parts in 〔 〕, with flushing unchanged, proven by unit tests and the D-Bus harness, and documented.
Review depth: full

## Surface contract

### fcitx5 preedit while typing — T001

Criteria: SC1, SC7
Entry: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"` (private fcitx5, typing over D-Bus)
States: empty — no preedit before typing; loading — a part not yet judged shows as 〔hiragana〕; error — a `FAIL` line or a mark other than 〔〕 in a preedit update; success — held segments show their judged surface inside 〔 〕, decided ones without brackets, Enter commits the text without the pairs, `ALL PASSED`.
Walkthrough:
1. Build the package and run the harness inside `nix develop`.
2. Read every `pending display:` check and the format check "every preedit update: only underline and the leading highlight, no marks".
3. Read the final `ALL PASSED` line.

### README.md and docs/walkthrough.md — T002

Criteria: SC8
Entry: open README.md and docs/walkthrough.md at the reviewed HEAD.
States: success — both describe the new display and cite the `pending display:` harness checks; nothing says pending segments are hiragana or that marks are never used.
Walkthrough:
1. Read README.md's 暗黙確定 bullet and any other preedit description.
2. Read docs/walkthrough.md's preedit step and the 機械で確かめる部分 description.

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T001 | AC1 |
| SC2 | T001 | AC2 |
| SC3 | T001 | AC3 |
| SC4 | T001 | AC4 |
| SC5 | T001 | AC5 |
| SC6 | T001 | AC6 |
| SC7 | T001 | AC7 |
| SC8 | T002 | AC1 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E6 | T001 | crates/input/tests/pending_display.rs |

## Dependency notes

- T002 → T001: T002's walkthrough cites the harness check-label prefix `pending display:` defined in T001's Interface contract and describes the display rules as landed in `render`; T002's Verify greps that prefix in crates/fcitx5/tests/dbus_harness.py, which exists only after T001 lands.
