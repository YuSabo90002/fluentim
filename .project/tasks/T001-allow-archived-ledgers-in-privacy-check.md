---
id: T001
title: check-privacy.sh でアーカイブされた検証台帳の形も許し、ほかのデータファイルは落とし続ける
wave: 1
deps: []
status: done
agent: build_T001
base: d502c6358456e36a2fddc3cb71fa8e518ed78d6a
worktree: null
task_branch: null
files:
  - scripts/check-privacy.sh
  - scripts/tests/check-privacy-test.sh
---

# T001 — check-privacy.sh でアーカイブされた検証台帳の形も許し、ほかのデータファイルは落とし続ける

## Context

On main (bede7d6) strict `nix develop -c bash scripts/check-privacy.sh` exits 1 with `check-privacy: NG index: git ls-files に辞書・モデル・ログのファイルがあります:` naming ".project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl". The GSD Path ship step moves the tracked verify ledger ".project/build/verify-ledger.jsonl" into ".project/archive/NNN-slug/build/" and every later ship adds another; M001 T003 exempted only the exact active path through `readonly INDEX_DATA_EXEMPT=".project/build/verify-ledger.jsonl"` (scripts/check-privacy.sh line 134, compared at line 238 with `[ "$path" = "$INDEX_DATA_EXEMPT" ] && continue`, ok message at line 245). User rulings (verbatim): goal "秘匿検査の修復だけ（推奨）"; fix "アーカイブの記録も許す（推奨）"; shape "番号 3 桁＋小文字名（推奨）". Read ".project/intent/INTENT.md" fully: SC1–SC3, E1–E4 and N1 bind this task.

## Approach

- Allow exactly two shapes of whole repository-relative path in the index check's 辞書・モデル・ログ rule: the existing exact ".project/build/verify-ledger.jsonl", and the archived shape ".project/archive/NNN-slug/build/verify-ledger.jsonl" where NNN is exactly three ASCII digits and slug is one or more of `[a-z0-9-]`. Equivalent anchored regex: `^\.project/archive/[0-9]{3}-[a-z0-9-]+/build/verify-ledger\.jsonl$`.
- Do NOT use a shell `case` glob such as ".project/archive/*/build/...": `*` matches `/` there and would accept deeper paths. Use `[[ $path =~ ... ]]` with the regex in a variable, or `grep -Eqx`, keeping the match anchored at both ends and case-sensitive.
- Keep the allowance in one named place (e.g. the existing readonly plus one readonly regex, or one small function) with a one-line reason comment; keep `is_data_file` and `is_generated` unchanged so the tree check behaves exactly as before. Update the header comment for 検査 2 and the `ok index:` message so they name the active path and the archived shape. Keep the `check-privacy: ok index:` prefix.
- In `scripts/tests/check-privacy-test.sh` keep the harness and every existing case unchanged and add the INTENT SC2 cases: pass for ".project/archive/001-x/build/verify-ledger.jsonl"; pass for two archived ledgers `001-x` and `002-y-z`; fail with marker `NG index:` for each of ".project/archive/01-x/build/verify-ledger.jsonl", ".project/archive/0001-x/build/verify-ledger.jsonl", ".project/archive/001-X/build/verify-ledger.jsonl", ".project/archive/001-x/sub/build/verify-ledger.jsonl", ".project/archive/001-x/build/other.jsonl", ".project/archive/001-x/build/verify-ledger.log", ".project/archive/build/verify-ledger.jsonl", "nested/.project/archive/001-x/build/verify-ledger.jsonl". Each fail case should also track the allowed ledgers so only the extra file can cause the failure, and should check that the `NG index:` output names the offending path.
- The test copies the working tree, which already tracks the archived M001 ledger; the existing 手を加えない写し case must therefore pass after this change (it fails today).
- Add no former product name or external project name to either file. Do not touch `.gitignore`, ".project/", `.claude/`, `.gsd-path/`, AGENTS.md, WORKFLOW.md or any other file.

## Interface contract

- None

## Intent coverage

- SC1
- SC2
- SC3

## Acceptance criteria

1. (SC1) In a clean checkout of the landed commit (tracking the active ledger and `.project/archive/001-rename-to-fluentim/build/verify-ledger.jsonl`), `nix develop -c bash scripts/check-privacy.sh` exits 0 and its `check-privacy: ok index:` line names the active ledger path and the archived shape.
2. (SC2, E1–E4, N1) `nix develop -c bash scripts/tests/check-privacy-test.sh` ends with `check-privacy-test: N 件すべて期待どおり`, includes every pass and fail case listed in Approach (each fail case's output names the offending path), and every pre-existing case is unchanged.
3. (SC3) All other checks in `scripts/check-privacy.sh` behave as before (pinned by the unchanged existing cases) and `bash scripts/check-provenance.sh` exits 0.

## Verify

```bash
set -o pipefail; grep -qF '0001-x/build' scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/tests/check-privacy-test.sh 2>&1 | tee /dev/stderr | grep -q 'すべて期待どおり' && CHECK_PRIVACY_SCOPE=generated nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh
```

Heavy: no

## Log

- 2026-12-04 — created by orchestrator (quick lane)
- 2026-12-04 — build_T001: scripts/check-privacy.sh — added readonly INDEX_DATA_EXEMPT_ARCHIVED_RE `^\.project/archive/[0-9]{3}-[a-z0-9-]+/build/verify-ledger\.jsonl$` (+ display shape) and is_index_data_exempt() (exact active path, else bash `=~` under `local LC_ALL=C`); index loop uses it; header 検査 2 comment and `ok index:` message name both the active path and the archived shape; is_data_file/is_generated unchanged. scripts/tests/check-privacy-test.sh — harness and existing cases unchanged; added track_file/track_archived_ledger/track_two_archived_ledgers, 2 pass cases (001-x; 001-x + 002-y-z) and run_index_path_case for the 8 SC2 fail paths (each tracks active + both archived ledgers, requires non-0, `check-privacy: NG index:` and the exact `  <path>` line). Coder Verify (dispatch_driver verify, not evidence): pass — check-privacy-test 55 件すべて期待どおり (手を加えない写し now passes), CHECK_PRIVACY_SCOPE=generated check-privacy すべて ok, check-provenance ok.
- 2026-12-04 — orchestrator Verify (sidecar gsd-path-verify/task-t001-verify): pass, exit 0; output tail:
  ```
  check-privacy-test: ok   .project/archive/build/verify-ledger.jsonl を追跡に足す（exit 1、NG index: と .project/archive/build/verify-ledger.jsonl）
  check-privacy-test: ok   nested/.project/archive/001-x/build/verify-ledger.jsonl を追跡に足す（exit 1、NG index: と nested/.project/archive/001-x/build/verify-ledger.jsonl）
  check-privacy-test: 55 件すべて期待どおり
  warning: Git tree '/home/yuta/.gsd-path/projects/f5dc7dc94669a76b7a2cdd621d4323e3053a6a09329eb723da896b4862ece8f6/ca900e87a283c2e65828043da678a8eaa2f066596e9cd16dfc5d98f040dc7a2f/verify/task-t001-verify' is dirty
  check-privacy: ok tree: git status --untracked-files=all に生成物・辞書・モデルのパスはない（CHECK_PRIVACY_SCOPE=generated）
  check-privacy: ok index: git ls-files に *.dict *.dic *.safetensors *.swz *.gguf *.jsonl *.log はない（例外はパイプラインの検証台帳 .project/build/verify-ledger.jsonl と .project/archive/NNN-slug/build/verify-ledger.jsonl（NNN は数字 3 桁、slug は小文字・数字・-）だけ）
  check-privacy: ok index: 追跡している *.tsv は名指しした同梱データと許可リストだけ
  check-privacy: ok index: 範囲外のクレート・android/・macos/・simeji・reports.rs・更新確認・旧 Session のパスに追跡ファイルはない
  check-privacy: ok code: crates/ のソースに curl・simeji・std::net・ソケット・HTTP クライアント・surrounding text の語はない
  check-privacy: ok code: crates/ のソースの Command::new は許可（0 件）の外にない
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに ZenzReranker・with_reranker・with_history・with_user_dict・correct_with_gain・note_typed_word・UndoCommit・ファイルへの書き込みの API の参照はない
  check-privacy: ok code: crates/log/src でファイルやディレクトリを作る・書く・権限を変える API は crates/log/src/writer.rs の中だけ
  check-privacy: ok code: crates/log/src で環境変数を読むのは crates/log/src/paths.rs の XDG_STATE_HOME と HOME だけ（書き先は $XDG_STATE_HOME か $HOME/.local/state の下）
  check-privacy: ok code: fcitx5 クレート・状態機械・規則のクレートに parse_line・Writer::at(・serde_json の読む関数の参照はない
  check-privacy: ok code: crates/input/Cargo.toml と crates/rule/Cargo.toml は fluentim-log に依存しない
  check-privacy: ok code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない
  check-privacy: ok code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない
  check-privacy: ok crates: 依存の木に reqwest・ureq・hyper・curl・isahc・eframe はない
  check-privacy: ok deps: 依存のソースの外部コマンド・通信・動的ロードの箇所は許可リストと一致（7 件）
  check-privacy: すべて ok
  ```
