# Plan — fluentim

<!-- Quick lane: written by the orchestrator (no planner agent). One wave, two tasks. -->

Project verify: `out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — rename sekkai to fluentim

Goal: the product builds, installs, configures, logs and documents itself as fluentim 0.1.0 with unchanged behaviour, and the repository no longer names sekkai (one README history line) or tacitype.
Review depth: full

## Wave 2 — patch P001: let check-privacy accept the pipeline verify ledger

Goal: the project Verify passes at ship: `scripts/check-privacy.sh` accepts exactly the tracked pipeline ledger `.project/build/verify-ledger.jsonl` and still rejects every other tracked dictionary, model, `.jsonl` or `.log` file, with both cases pinned by `scripts/tests/check-privacy-test.sh` (T003).
Review depth: full

## Surface contract

### fcitx5 input method list and typing — T001

Criteria: SC1
Entry: `nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$(nix build .#fluentim --no-link --print-out-paths)"`
States: error — the harness prints `FAIL` lines or `fluentim.so not found` and exits non-zero; success — every scene prints `ok`, the IM list check shows `fluentim` present and the former name absent, and the run ends with `ALL PASSED`.
Walkthrough:
1. Build the package with `nix build .#fluentim --no-link --print-out-paths`.
2. Run the harness against that output inside `nix develop`.
3. Read the IM-list and current-IM checks and the final `ALL PASSED` line.

### Nix package (`nix build`) — T001

Criteria: SC2
Entry: `nix build .#fluentim` and `nix build .#default`
States: error — evaluation fails or `check-nix-output.sh` prints failures; success — both attributes build the same `fluentim-0.1.0` output and `check-nix-output.sh` exits 0.
Walkthrough:
1. Run `nix eval --raw .#default.name` and `nix eval --raw .#fluentim.name`; both print `fluentim-0.1.0`.
2. Run `nix eval .#packages.x86_64-linux` attribute names and see no former-name attribute.
3. Build and run `bash scripts/check-nix-output.sh <out>`; list `<out>/lib/fcitx5/fluentim.so`, `<out>/share/fcitx5/addon/fluentim.conf`, `<out>/share/fcitx5/inputmethod/fluentim.conf`, `<out>/share/fluentim/`.

### config file `$XDG_CONFIG_HOME/fluentim/config.txt` — T001

Criteria: SC3
Entry: `crates/engine/tests/paths_fluentim.rs` and the harness config scenes (including the former-name-config scene), which write `$XDG_CONFIG_HOME/fluentim/config.txt` under a temporary home.
States: empty — no fluentim config: defaults apply (also when a former-name config exists); error — invalid key falls back to its default with one `fluentim:` line; success — values from the fluentim file take effect.
Walkthrough:
1. Run `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p sweet-engine --test paths_fluentim` and read it passing.
2. Read the harness config scenes, including the former-name-config scene (defaults in effect, old file unchanged), reporting `ok`.

### input log folder `$XDG_STATE_HOME/fluentim/log` — T001

Criteria: SC4
Entry: `crates/log/tests/paths.rs` and the harness log scenes, which write under a temporary `XDG_STATE_HOME`.
States: empty — no absolute `XDG_STATE_HOME` and no `HOME`: no log path; success — JSONL files appear under `<state>/fluentim/log` with 0700/0600 modes, and addon stderr lines start with `fluentim:`.
Walkthrough:
1. Run `CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-log --test paths`.
2. Read the harness log scenes (`log: the directory is 0700` etc.) reporting `ok`.

### README and docs/walkthrough.md — T002

Criteria: SC9, SC8
Entry: open `README.md` and `docs/walkthrough.md` on the reviewed HEAD.
States: success — the product is named fluentim throughout; exactly one README line says it was formerly named sekkai; the nine DOCS-AUDIT rows are resolved; the input log section still explains folder, fields, stop and delete.
Walkthrough:
1. Read README.md: name, install, IM selection (`fluentim`), config path, input log section (folder, fields incl. corrected `forced`, how to stop, how to delete), sources and licenses incl. the English word list, one former-name line.
2. Read docs/walkthrough.md: scope sentence, example config log line with the five log keys, no tacitype references.
3. Run the SC8 `git grep` and see exactly the README former-name line.

### GitHub issue and PR templates — T002

Criteria: SC10
Entry: open the files under `.github/` on the reviewed HEAD.
States: success — templates describe fluentim on Linux fcitx5 only; no Sweet IME settings screen, no Windows/macOS/Android, no tacitype.
Walkthrough:
1. Read `.github/PULL_REQUEST_TEMPLATE/japanese.md`, `.github/pull_request_template.md`, and every `.github/ISSUE_TEMPLATE/*` file.
2. Run the SC10 `git grep -i tacitype` and see no output.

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
| SC9 | T002 | AC2 |
| SC10 | T002 | AC3 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E4 | T001 | crates/log/tests/paths.rs |

## Dependency notes

- T002 → T001: SC8 and SC10 are repository-wide absence checks. T002's Verify greps the whole tree, which passes only after T001 has landed its removal of every `sekkai`/`tacitype` occurrence from code, build files and scripts. A reviewer sees it by running T002's Verify at T002's base: the grep output contains only the README former-name line.
