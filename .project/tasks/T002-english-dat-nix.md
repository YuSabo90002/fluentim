---
id: T002
title: english.dat を SCOWL の一覧から mitsume-english で Nix の中で作り、2 回の構築が同じバイトになることを確かめ、作り直しのコマンドを書く
wave: 1
deps: []
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - nix/mitsume.nix
  - flake.nix
  - README.md
---

# T002 — english.dat を SCOWL の一覧から mitsume-english で Nix の中で作り、2 回の構築が同じバイトになることを確かめ、作り直しのコマンドを書く

## Context

INTENT E7 (owner ruling C7 "全語に同じ頻度を付け、値は評価で選ぶ (推奨)"): `english.dat` is built in Nix, never committed, from fluentim's SCOWL list with one uniform count for every word; two builds are byte-identical and the documented rebuild command reproduces the installed file byte for byte; the count is chosen later (T007) from a few tried values. SYNTHESIS § english.dat build and count: a Nix derivation builds `mitsume-english` from the pinned `engineSrc` (`crates/mitsume-tools`, offline, the source's own `Cargo.lock`), writes every non-`#` line of `crates/input/src/english_words.txt` as `word<TAB>C`, and runs `mitsume-english --dictionary <pinned lexicon.dict> --words <input> --out english.dat`; candidate counts C ∈ {5, 50, 500, 5000} (5 is `MIN_COUNT`; below it every word is dropped). This task is wave-1 blocker (e): output determinism of `mitsume-english` is unmeasured. N3: Mozc, SudachiDict and Mitsume data are used as pinned, only `english.dat` is built. Read evidence-codebase.md § `mitsume-english` needs input in "word TAB count" format.

## Approach

- In `nix/mitsume.nix`: a derivation building only the `mitsume-english` binary of `mitsume-tools` from `engineSrc` (pure Rust: mitsume-core + serde/serde_json; it does not need ggml or CMake), vendored offline from the pinned source's own `Cargo.lock` (no network beyond fixed-output fetches; if reading `${engineSrc}/Cargo.lock` needs import-from-derivation, that is acceptable, or use a fixed `cargoHash` — never an unpinned fetch); a function `englishDat = count: …` producing `$out/english.dat` from the SCOWL list (`crates/input/src/english_words.txt`, referenced from `nix/mitsume.nix` as ../crates/input/src/english_words.txt and taken with `builtins.path`, every line that is non-empty and does not start with `#` written as `word<TAB><count>`, in file order) and the bundle's pinned `lexicon.dict`; `englishCount = 50;` as the provisional uniform count (a placeholder with no evidence; T007 chooses the value and records why). Export `englishCount`, `englishDat`, and the tool for the flake.
- `flake.nix`: `packages.x86_64-linux.mitsume-english-dat` = `englishDat englishCount`; `mitsume-english-dat-c5`, `-c50`, `-c500`, `-c5000` for the four candidates. Nothing here installs into `.#fluentim` (T003 does).
- Determinism: `nix build .#mitsume-english-dat --rebuild` must succeed (Nix compares the rebuilt output with the first). If it fails, stop with NEEDS-ORCHESTRATOR quoting Nix's message and a `cmp` of the two outputs (do not sort or post-process the tool's output to hide it without an owner ruling: that would change what `mitsume-english` builds).
- README: a short section (Japanese) saying `english.dat` is built in Nix from the SCOWL list with one uniform count by `mitsume-english` from the pinned mitsume-engine, never committed, and giving the documented rebuild command `nix build .#mitsume-english-dat --rebuild` plus the `cmp` against the installed file (path `$out/share/fluentim/mitsume-v1-nano/english.dat`, installed from T003 on).
- The header comment of `nix/mitsume.nix` ("evaluation only … english.dat is not fetched") stays true for this task's scope or is reworded to say `english.dat` is built from SCOWL; T003 rewrites it when Mitsume enters `.#fluentim`.

## Interface contract

- `nix/mitsume.nix` exports `englishCount` (an integer, the uniform count of the installed `english.dat`) and `englishDat = count: <derivation>` whose output holds exactly `english.dat`; flake packages `mitsume-english-dat` (= `englishDat englishCount`) and `mitsume-english-dat-c5`, `mitsume-english-dat-c50`, `mitsume-english-dat-c500`, `mitsume-english-dat-c5000`, each `$out/english.dat`. The documented rebuild command is `nix build .#mitsume-english-dat --rebuild`.

## Intent coverage

- None

## Acceptance criteria

1. (E7, blocker e) `nix build .#mitsume-english-dat` produces `english.dat` from the SCOWL list with one uniform count, offline from pinned inputs, and `nix build .#mitsume-english-dat --rebuild` succeeds (two builds byte-identical).
2. The four candidate packages build, and the `c5` and `c5000` outputs differ (the count is used).
3. README documents the rebuild command; no `english.dat` is committed.

## Verify

```bash
set -o pipefail; d=$(nix build .#mitsume-english-dat --no-link --print-out-paths) && nix build .#mitsume-english-dat --rebuild --no-link && grep -m1 -qF 'mitsume-english 1' "$d/english.dat" && for c in 5 50 500 5000; do nix build ".#mitsume-english-dat-c$c" --no-link || exit 1; done && ! cmp -s "$(nix build .#mitsume-english-dat-c5 --no-link --print-out-paths)/english.dat" "$(nix build .#mitsume-english-dat-c5000 --no-link --print-out-paths)/english.dat" && grep -q 'englishCount' nix/mitsume.nix && grep -qF 'nix build .#mitsume-english-dat --rebuild' README.md && test -z "$(git ls-files '*english.dat')"
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
