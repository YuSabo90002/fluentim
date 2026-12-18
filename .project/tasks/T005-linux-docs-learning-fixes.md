---
id: T005
title: 監査の fix-doc の 6 件（キュー 4・6・8・10・11・12）を直す — 入力ログと学習の関係、導入の置き場の表の学習の行、M008 の記録への注記、walkthrough の learn の行・設定の 1 行の例・学習の確認手順と記録欄
wave: 1
deps: []
status: done
agent: build_T005
base: 44797006ab4f411cab7ef7f3a3261e56193bfdb3
worktree: null
task_branch: null
files:
  - docs/input-log.md
  - docs/install.md
  - docs/walkthrough.md
  - docs/m008-mitsume.md
---

# T005 — 監査の fix-doc の 6 件（キュー 4・6・8・10・11・12）を直す — 入力ログと学習の関係、導入の置き場の表の学習の行、M008 の記録への注記、walkthrough の learn の行・設定の 1 行の例・学習の確認手順と記録欄

## Context

PR #5 (commit 638e4aa "fcitx5: 確定の履歴から手元で学習する") added local learning: on by default, `learn = on|off|true|false` in config.txt, stores `$XDG_STATE_HOME/fluentim/learn/history.tsv` and `input-history.tsv`, nothing leaves the machine, and the sensitive-field rules of the input log (`log_xim`, `log_unknown_apps`, `log_exclude`) also stop learning (`docs/learning.md`, `docs/configuration.md:49-51,70`). The docs audit (`.project/research/DOCS-AUDIT.md` § Remediation queue) found six stale claims; the owner ruled all six fix-doc, in this first milestone, with the verbatim words: "全部ドキュメントを直す (推奨) — fix-doc。M008 の記録は本文を書き換えず、「後に学習で commit を呼ぶようになった」と注記を足します。walkthrough には学習の確認手順も足します。最初のマイルストーンに入れます。" The planner has already set the Planned column of those six User-rulings rows to `T005`; this task edits only the four docs.

## Approach

- Queue 4, `docs/input-log.md:3`: "fluentim 自身はログを読み戻さず、変換や判定に使いません（履歴の学習をしません）" is stale. Keep that the IME never reads the log back, and say instead that local learning is a separate store (`docs/learning.md`) unaffected by `log = off`, so the parenthetical no longer denies learning.
- Queue 6, `docs/install.md:103-107` file-location table: add a learning-store row `$XDG_STATE_HOME/fluentim/learn`（既定 `~/.local/state/fluentim/learn`）linking `learning.md`, in the table's existing style.
- Queue 8, `docs/m008-mitsume.md`: do not rewrite or delete any existing line (the M008 record stays frozen). Add an annotation (e.g. a `注記` paragraph right after the paragraph at line 9, and one pointing to it near line 56, or one note covering both) stating that the IME later began calling the engine's `commit` (and history APIs) for local learning (PR #5, `docs/learning.md`), so the M008 statements describe M008 only.
- Queue 10, `docs/walkthrough.md` config key table (§ `key・値の範囲・既定値`, ~line 326-342): add the `learn` row (values `on`・`off`・`true`・`false`, default `on`, meaning as in `docs/configuration.md:49`) and point to the log keys / `docs/configuration.md` for the rest.
- Queue 11, `docs/walkthrough.md:352` summary-line example: insert `learn = on, ` between `stable_k = 1, ` and `log = off` exactly as `docs/configuration.md:70` shows.
- Queue 12, `docs/walkthrough.md`: add a learning walkthrough section (e.g. `## 学習`) with concrete manual steps on the author's installed fluentim — choose a candidate with Ctrl+J and commit, see it preferred next time, see `history.tsv` appear under `$XDG_STATE_HOME/fluentim/learn` with mode 600, `learn = off` stops learning and use of learned items, an excluded app (e.g. a terminal in `log_exclude`) does not learn, deleting the directory forgets — and a matching record template `### YYYY-MM-DD 学習` in `## 記録欄`, in the style of the existing sections.
- Judgment prohibition N6 (SC6) — Must not: describe learning as leaving the machine, or claim a Windows version already exists. Detail: the reviewer checks that the edited docs keep stating learning stays local (no network) and do not announce Windows support before it ships.
- Write in the docs' existing Japanese style. Do not touch queue items ruled accept-drift (1, 2, 3, 5, 7, 9, 13, 14).

## Interface contract

- None

## Intent coverage

- SC6

## Acceptance criteria

1. SC6: `docs/input-log.md`, `docs/install.md`, `docs/walkthrough.md` and `docs/m008-mitsume.md` state what the six fix-doc rulings require — input log separate from local learning (4), learning-store row (6), M008 annotation without rewriting the record (8), `learn` row in the walkthrough config table (10), `learn = on, ` in the summary-line example (11), learning walkthrough steps with a record template (12) — and `.project/research/DOCS-AUDIT.md` shows queue 4, 6, 8, 10, 11 and 12 planned as `T005`.
2. No existing line of `docs/m008-mitsume.md` is removed or changed (only additions).
3. N6: no edited text says learning data or logs leave the machine, and none announces Windows support.

## Verify

```bash
! grep -qF '履歴の学習をしません' docs/input-log.md && grep -qF 'learning.md' docs/input-log.md && grep -qF 'fluentim/learn' docs/install.md && grep -qE '^\| `learn` \|' docs/walkthrough.md && grep -qF 'stable_k = 1, learn = on, log = off' docs/walkthrough.md && grep -qE '^##+ .*学習' docs/walkthrough.md && grep -qF '### YYYY-MM-DD 学習' docs/walkthrough.md && grep -qF '`open_keys`・`convert_live`・`record_input`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`commit` は呼びません（INTENT N2、C9）' docs/m008-mitsume.md && grep -qF 'learning.md' docs/m008-mitsume.md && test "$(grep -cE '^\| (4|6|8|10|11|12) \| fix-doc \|.*\| T005 \|$' .project/research/DOCS-AUDIT.md)" -eq 6
```

Heavy: no

## Log

- 2026-12-18 — created by planner
- 2026-12-18 — coder: queue 4 docs/input-log.md (no longer denies learning; separate local store, unaffected by log = off, link learning.md); queue 6 docs/install.md learning-store row; queue 8 docs/m008-mitsume.md two 注記 additions only (3+/0-); queue 10 walkthrough `learn` table row + pointer to log keys/configuration.md; queue 11 summary line `learn = on, `; queue 12 walkthrough `## 学習` section (選んで確定・置き場 700/600・learn = off・消す・Alacritty で学習しない) + `### YYYY-MM-DD 学習` record template. N6: edits state learning stays local; no Windows mention. Verify (dispatch_driver verify): pass, exit 0.
- 2026-12-18 — orchestrator Verify (sidecar gsd-path-verify/task-t005-verify): pass, exit 0
