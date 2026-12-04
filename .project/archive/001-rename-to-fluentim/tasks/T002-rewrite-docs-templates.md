---
id: T002
title: README・手順書・GitHub のテンプレートを fluentim 用に書き直し、sekkai と tacitype の名を消す
wave: 1
deps: [T001]
status: done
agent: build_T002
base: 1b6a5dc4debaff0f77e38bfefd8c2d7e6cac4b1f
worktree: null
task_branch: null
files:
  - README.md
  - docs/walkthrough.md
  - .github/ISSUE_TEMPLATE/bug_report.yml
  - .github/ISSUE_TEMPLATE/config.yml
  - .github/ISSUE_TEMPLATE/conversion_issue.yml
  - .github/ISSUE_TEMPLATE/feature_request.yml
  - .github/ISSUE_TEMPLATE/in_app_conversion_report.md
  - .github/PULL_REQUEST_TEMPLATE/japanese.md
  - .github/pull_request_template.md
---

# T002 — README・手順書・GitHub のテンプレートを fluentim 用に書き直し、sekkai と tacitype の名を消す

## Context

T001 (landed before this task) renamed the code, Nix package, folders, crates, scripts and stderr prefix from sekkai to fluentim (version 0.1.0) and removed every `sekkai`/`tacitype` mention outside docs. This task rewrites the user-facing docs (Japanese, like today) to match: README.md, docs/walkthrough.md and every file under `.github/`. fluentim stands alone from tacitype: tacitype's `import-log` is no longer the documented log consumer, and citations of tacitype records (e.g. tacitype's public-corpus document) are removed. Read `.project/intent/INTENT.md` (SC8, SC9, SC10, E8, E10, N4) and the nine DOCS-AUDIT remediation rows, all ruled fix-doc by the user ("Fix all docs now (Recommended)"; rewrite the issue template for fluentim; drop tacitype citations):

| # | Doc | Claim | Verdict | Suggested action |
|---|-----|-------|---------|------------------|
| 1 | .github/ISSUE_TEMPLATE/in_app_conversion_report.md | "Sweet IME の設定画面から、保存した変換報告を送る" | stale | rewrite for fluentim (no settings screen exists) |
| 2 | .github/PULL_REQUEST_TEMPLATE/japanese.md | "Windows / Linux (fcitx5) / macOS / Android / 共通エンジン / ドキュメントなど" | stale | list only fluentim areas (fcitx5 addon, engine/rule/input/log crates, Nix packaging, docs) |
| 3 | .github/pull_request_template.md | "Windows / Linux (fcitx5) / macOS / Android / shared engine / documentation" | stale | same as #2 in English |
| 4 | README.md | "`forced` はきっかけが判定以外（強制確定）か" | stale | `forced` is false for judgment, period, punct and english_space triggers and true for the rest (`crates/log/src/lib.rs` `Trigger::forced`) |
| 5 | README.md | "ログを読むのは tacitype の `import-log` だけです" | unverifiable | remove the tacitype claim; document the log format as fluentim's own interface |
| 6 | README.md | "出典とライセンス" lists sweet-ime, Mozc OSS, SudachiDict, zenz | stale | add the English word list (aspell SCOWL, Kevin Atkinson) → english-words.txt in the installed licenses folder |
| 7 | docs/walkthrough.md | "M001 … から … M008（入力ログ）までを扱います" | stale | scope sentence must match the body; with milestone citations dropped, describe the features covered instead of milestone ids |
| 8 | docs/walkthrough.md | "…: config: threshold_nats = 3.0, … stable_k = 1, zenz_model = xsmall" | stale | example line must match `summary()` in `crates/fcitx5/src/config.rs`, including `log`, `log_xim`, `log_unknown_apps`, `log_english`, `log_exclude`, with the `fluentim:` prefix |
| 9 | docs/walkthrough.md | "`stable_k` と `hold` の既定値は、tacitype の public-corpus の記録 … から写しました" | unverifiable | remove the tacitype citation |

## Approach

- Rename the product to fluentim throughout README.md and docs/walkthrough.md: Nix attribute (`nix build .#fluentim`), IM name to add in fcitx5 configuration (`fluentim`), the config file under the fluentim config folder, the fluentim log folder under the XDG state home, the fluentim data folder, the `fluentim:` log prefix, and the fluentim.so addon library. Take every name, path and key from the code as T001 left it — read the code, do not guess.
- README.md keeps exactly one line naming the former name, stating that fluentim was formerly named sekkai, plus the existing provenance (derived from sweet-ime v0.8.6, licenses). Add a short note that an existing fcitx5 profile must add `fluentim` once and that old config/log folders are not migrated (the user deletes them by hand if wanted) — without writing the former name a second time (e.g. "以前の名前のフォルダ").
- N4 (judgment): README must still tell users where the input log lives, what each JSONL field records, which config keys stop it, and how to delete it. Move or reword this text if needed, never drop it.
- Remove all milestone-id citations (`M00N`, `SCn`, `En`, `Nn` of the old project) and all tacitype mentions from these files; describe behaviour instead.
- `.github/`: rewrite every template for fluentim on Linux fcitx5 only (no Sweet IME settings screen, no Windows/macOS/Android); version fields ask for the fluentim version.
- Do not edit any file outside `files`.

## Interface contract

- None

## Intent coverage

- SC8
- SC9
- SC10

## Acceptance criteria

1. (SC8, E8) `git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project'` prints exactly one line, in README.md, stating that fluentim was formerly named sekkai.
2. (SC9, N4) README.md and docs/walkthrough.md describe fluentim and resolve DOCS-AUDIT rows 1–9 as listed in Context; README still documents the log folder, its fields (with the corrected `forced` rule), the keys that stop logging, and how to delete logs; PR templates list only fluentim areas; no `.github/` file mentions Sweet IME's settings screen, Windows, macOS or Android.
3. (SC10, E10) `git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` prints nothing.

## Verify

```bash
set -o pipefail; n=$(git grep -i -n sekkai -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!Cargo.lock' ':!.project' | tee /dev/stderr | wc -l) && test "$n" -eq 1 && git grep -i -q sekkai -- README.md && ! git grep -i -n tacitype -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' && grep -q 'fluentim' README.md && grep -q 'english-words' README.md && grep -q 'log_exclude' docs/walkthrough.md && grep -q 'fluentim: config:' docs/walkthrough.md && ! grep -n -i -E 'windows|macos|android|設定画面' .github/PULL_REQUEST_TEMPLATE/japanese.md .github/pull_request_template.md .github/ISSUE_TEMPLATE/* && ! grep -n -E '\bM00[0-9]\b' README.md docs/walkthrough.md
```

Heavy: no

## Log

- 2026-12-04 — created by orchestrator (quick lane)
- 2026-12-04 — build_t002: README.md rewritten for fluentim (one "以前 sekkai という名前でした" line; profile re-add and no-migration note without the former name; `forced` rule per `Trigger::forced`; tacitype `import-log` claim replaced by log format as fluentim's own interface; English word list (SCOWL, Kevin Atkinson) → `share/fluentim/licenses/english-words.txt` added; log folder, fields, stop keys and delete steps kept). docs/walkthrough.md: all names/paths/env vars renamed from code (FLUENTIM_DICT/FLUENTIM_ZENZ, `fluentim:` prefix, fluentim.so), every M00N/SCn/En/Nn/INTENT/LESSONS citation removed, scope sentence describes covered features, config example line regenerated from `summary()` incl. log keys and full default `log_exclude`, tacitype citation and checkout removed. `.github/` templates rewritten for fluentim on Linux fcitx5 (route dropdown, fluentim version, no settings screen/Windows/macOS/Android); PR templates list fluentim areas; config.yml unchanged. Verify (coder run via dispatch_driver, not evidence): pass, exit 0.
- 2026-12-04 — orchestrator Verify (sidecar gsd-path-verify/task-t002-verify): pass, exit 0; output tail:
  ```
  README.md:5:fluentim は以前 sekkai という名前でした。
  ```
