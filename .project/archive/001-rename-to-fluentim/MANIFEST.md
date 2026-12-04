# Archive — 001-rename-to-fluentim

Milestone: rename-to-fluentim
Shipped: 2026-12-04
Final verdict: all criteria met; project verify passed
Waves: 2  Tasks: 3 done / 3 total  Review cycles used: 1/1
Carried forward: none

## Success criteria at ship

| Criterion | Verdict | Evidence |
|-----------|---------|----------|
| After the renamed package is built, the fcitx5 D-Bus harness (`crates/fcitx5/tests/run-dbus-harness.sh`) runs against the addon named `fluentim` and reports ALL PASSED with no FAIL lines, and the fcitx5 input method list it queries contains an entry named `fluentim` and none named `sekkai`. | met | /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (entry for b99e5458…, result pass); .project/review/final-gap-1.md |
| `nix build .#fluentim` and `nix build .#default` both succeed and produce a package whose name is `fluentim-0.1.0`, containing `lib/fcitx5/fluentim.so`, the addon and input-method `.conf` files named for fluentim, and `share/fluentim/` (system.dict and `licenses/`); `scripts/check-nix-output.sh` passes against it; the flake has no `sekkai` package or overlay attribute. | met | nix/package.nix:82-83; verify-ledger.jsonl entry b99e5458… |
| fluentim reads its settings only from `$XDG_CONFIG_HOME/fluentim/config.txt` (default `~/.config/fluentim/config.txt`). When that file is absent it uses built-in defaults, also when `~/.config/sekkai/config.txt` exists; it never opens, writes, moves or deletes anything under a `sekkai` config or state folder. | met | crates/engine/src/paths.rs:9,31-33; crates/engine/tests/paths_fluentim.rs; verify-ledger.jsonl entry b99e5458… |
| The input log is written only under `$XDG_STATE_HOME/fluentim/log` (or `$HOME/.local/state/fluentim/log` when `XDG_STATE_HOME` is not absolute), and every stderr line the addon prints starts with `fluentim:`. | met | crates/log/tests/paths.rs (E4); crates/log/src/writer.rs:87; crates/fcitx5/src/lib.rs:157,161,164,182,186,392,394; verify-ledger.jsonl entry b99e5458… |
| The crates `sekkai-rule`, `sekkai-input` and `sekkai-log` are renamed `fluentim-rule`, `fluentim-input` and `fluentim-log`; the upstream `sweet-*` crates, the C ABI (`sweet_ime.h`, `sweet_*` symbols) and `SWEET_*` env vars keep their names. The Cargo workspace, Nix package and CMake project all carry version `0.1.0`. | met | Cargo.toml:6; crates/fcitx5/CMakeLists.txt:4; nix/package.nix:82-83; crates/*/Cargo.toml |
| `cargo test --workspace` (in the devShell) passes with no failures and the same counts as before the rename (313 passed, 4 ignored for needing assets), with no test's expected values for thresholds, defaults or commit behaviour changed. | met | verify-ledger.jsonl entry b99e5458…; .project/review/wave-1.cycle1.md:22,74-75 |
| `scripts/check-privacy.sh` (inside `nix develop`) and `scripts/check-provenance.sh` pass; provenance still records the derivation from sweet-ime v0.8.6, and the sweet-ime LICENSE plus the bundled dictionary, word-list and model licenses are still installed. | met | scripts/check-provenance.sh:5,13,26-28; /nix/store/75zgwnpd98fwcswsgm48qi3v6r4gynyb-fluentim-0.1.0/share/fluentim/licenses; verify-ledger.jsonl entry b99e5458… |
| Absence of the old name: `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` at the reviewed HEAD prints exactly one line, a README.md line stating that fluentim was formerly named sekkai. | met | README.md:5 |
| README.md and docs/walkthrough.md describe the product as fluentim and resolve all nine DOCS-AUDIT remediation rows: the `forced` field description matches `Trigger::forced`, the English word-list license is listed, the walkthrough scope sentence and the example config log line match the code, references to tacitype (including `import-log` and its measurement records) are removed with the log format documented as fluentim's own interface, both PR templates list only fluentim areas, and the in-app conversion report issue template is rewritten for fluentim (no Sweet IME settings screen, no Windows/macOS/Android). | met | README.md (## 入力ログ, ## 出典とライセンス); docs/walkthrough.md:3 and config example block; crates/log/src/lib.rs:100-115; .github/pull_request_template.md; .github/PULL_REQUEST_TEMPLATE/japanese.md:5-7; .github/ISSUE_TEMPLATE/in_app_conversion_report.md |
| Absence of tacitype: `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` at the reviewed HEAD prints nothing. | met | .github/ISSUE_TEMPLATE/*, .github/pull_request_template.md, .github/PULL_REQUEST_TEMPLATE/japanese.md |

## Contents

- build/evidence.json
- build/verify-ledger.jsonl
- intent/INTENT.md
- plan/PLAN.md
- research/DOCS-AUDIT.md
- research/SYNTHESIS.md
- research/evidence-codebase.md
- review/FINAL.md
- review/PATCH-FINDINGS.md
- review/final-gap-1.md
- review/wave-1.cycle1.md
- review/wave-2.cycle1.md
- tasks/T001-rename-code-build-scripts.md
- tasks/T002-rewrite-docs-templates.md
- tasks/T003-allow-verify-ledger-in-privacy-check.md

## Notes

- none
