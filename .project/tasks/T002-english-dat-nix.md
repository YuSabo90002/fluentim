---
id: T002
title: english.dat を SCOWL の一覧から mitsume-english で全語共通の固定の頻度で Nix の中で作り、2 回の構築が同じバイトになることを確かめ、作り直しのコマンドと「IME では使わない」ことを書く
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

# T002 — english.dat を SCOWL の一覧から mitsume-english で全語共通の固定の頻度で Nix の中で作り、2 回の構築が同じバイトになることを確かめ、作り直しのコマンドと「IME では使わない」ことを書く

## Context

INTENT E7 as corrected by C9 ("fluentim の英語判定を使う (推奨) … english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。"): `english.dat` is built in Nix, never committed, from fluentim's SCOWL list with one fixed uniform count for every word, documented with the rebuild command; two builds are byte-identical and the documented rebuild command reproduces the installed file byte for byte; it is installed with the package (T003) but recorded as not used by the IME (the IME's English comes from fluentim's SCOWL classification, E5); there is no evaluation-based count selection (C7's selection withdrawn). SYNTHESIS § english.dat build: a Nix derivation builds `mitsume-english` from the pinned `engineSrc` (`crates/mitsume-tools`, offline, the source's own `Cargo.lock`), writes every non-`#` line of `crates/input/src/english_words.txt` as `word<TAB>C`, and runs `mitsume-english --dictionary <pinned lexicon.dict> --words <input> --out english.dat`; `MIN_COUNT` is 5 (below it every word is dropped). This task is wave-1 blocker (e): output determinism of `mitsume-english` is unmeasured. N3: Mozc, SudachiDict and Mitsume data are used as pinned, only `english.dat` is built. Read evidence-codebase.md § `mitsume-english` needs input in "word TAB count" format.

## Approach

- In `nix/mitsume.nix`: a derivation building only the `mitsume-english` binary of `mitsume-tools` from `engineSrc` (pure Rust: mitsume-core + serde/serde_json; it does not need ggml or CMake), vendored offline from the pinned source's own `Cargo.lock` (no network beyond fixed-output fetches; if reading `${engineSrc}/Cargo.lock` needs import-from-derivation, that is acceptable, or use a fixed `cargoHash` — never an unpinned fetch); `englishDat` producing `$out/english.dat` from the SCOWL list (`crates/input/src/english_words.txt`, referenced from `nix/mitsume.nix` as ../crates/input/src/english_words.txt and taken with `builtins.path`, every line that is non-empty and does not start with `#` written as `word<TAB><englishCount>`, in file order) and the bundle's pinned `lexicon.dict`; `englishCount = 50;` — the one fixed uniform count (≥ `MIN_COUNT` 5 so no word is dropped; its value has no effect on the IME because the IME never consults `english.dat`, C9). A comment beside it says so. Export `englishCount`, `englishDat` and the tool for the flake.
- `flake.nix`: `packages.x86_64-linux.mitsume-english-dat` = `englishDat`. No per-count candidate packages. Nothing here installs into `.#fluentim` (T003 does).
- Determinism: `nix build .#mitsume-english-dat --rebuild` must succeed (Nix compares the rebuilt output with the first). If it fails, stop with NEEDS-ORCHESTRATOR quoting Nix's message and a `cmp` of the two outputs (do not sort or post-process the tool's output to hide it without an owner ruling: that would change what `mitsume-english` builds).
- README: a short section (Japanese) saying `english.dat` is built in Nix from the SCOWL list with one fixed uniform count (`englishCount` in `nix/mitsume.nix`) by `mitsume-english` from the pinned mitsume-engine, never committed, installed with the package but not used by the IME (English is decided by fluentim's SCOWL classification; owner ruling C9), and giving the documented rebuild command `nix build .#mitsume-english-dat --rebuild` plus the `cmp` against the installed file (path `$out/share/fluentim/mitsume-v1-nano/english.dat`, installed from T003 on).
- The header comment of `nix/mitsume.nix` ("evaluation only … english.dat is not fetched") stays true for this task's scope or is reworded to say `english.dat` is built from SCOWL; T003 rewrites it when Mitsume enters `.#fluentim`.

## Interface contract

- `nix/mitsume.nix` exports `englishCount` (an integer, the fixed uniform count of the installed `english.dat`) and `englishDat` (a derivation whose output holds exactly `english.dat`); flake package `mitsume-english-dat` (= `englishDat`, `$out/english.dat`). The documented rebuild command is `nix build .#mitsume-english-dat --rebuild`.

## Intent coverage

- None

## Acceptance criteria

1. (E7, blocker e) `nix build .#mitsume-english-dat` produces `english.dat` from the SCOWL list with one fixed uniform count (`englishCount`), offline from pinned inputs, and `nix build .#mitsume-english-dat --rebuild` succeeds (two builds byte-identical).
2. No per-count candidate packages exist (no evaluation-based count selection, C9).
3. README documents the rebuild command, the fixed count and that the IME does not use `english.dat`; no `english.dat` is committed.

## Verify

```bash
set -o pipefail; d=$(nix build .#mitsume-english-dat --no-link --print-out-paths) && nix build .#mitsume-english-dat --rebuild --no-link && grep -m1 -qF 'mitsume-english 1' "$d/english.dat" && grep -Eq '^[[:space:]]*englishCount = [0-9]+;' nix/mitsume.nix && ! grep -q 'mitsume-english-dat-c' flake.nix && grep -qF 'nix build .#mitsume-english-dat --rebuild' README.md && grep -q 'englishCount' README.md && test -z "$(git ls-files '*english.dat')"
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): per-count candidate packages (`-c5`…`-c5000`) and the provisional-count wording removed; `englishCount = 50` is the one fixed documented count; README records that the IME does not use `english.dat`.
