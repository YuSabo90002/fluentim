---
id: T006
title: 評価に IME 向けの Mitsume（--adapter ime）、文脈つきの項目と拡張・表の切り出し（--slices）、保留条件を 1 つずつ外した結果（--ablation）、dev だけの閾値の格子探索（--sweep）を足す
wave: 2
deps: [T005]
status: pending
agent: null
base: null
worktree: null
task_branch: null
files:
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/src/compare.rs
  - crates/eval/src/conversion.rs
  - crates/eval/src/cutoff.rs
  - crates/eval/src/mitsume.rs
  - crates/eval/src/slices.rs
  - crates/eval/src/sweep.rs
  - crates/eval/tests/slices.rs
  - crates/eval/tests/ablation.rs
  - crates/eval/tests/sweep.rs
  - nix/eval.nix
  - docs/evaluation.md
---

# T006 — 評価に IME 向けの Mitsume（--adapter ime）、文脈つきの項目と拡張・表の切り出し（--slices）、保留条件を 1 つずつ外した結果（--ablation）、dev だけの閾値の格子探索（--sweep）を足す

## Context

SYNTHESIS § Evaluation report changes: every new behaviour enters behind a recorded argument whose absence reproduces earlier reports (the `--hold`/`--typing-split` convention): the IME-grade Mitsume adapter, the E3 and E4 slice lines, condition ablation; `--versus` stays. § Measured effect of lattice extras and dropped tables (E4, N6): item slices — for each live sweet-engine extra (numbers, English spellings, long vowels, release/greeting/casual phrases, katakana and katakana-name candidates) and width, and for each dropped table (five sweet-authored tables, `emoji.tsv`), the AJIMEE and Mozc items whose expected output exercises it (numbers: digits or kanji numerals; katakana; Latin letters; long-vowel marks; full-width alnum; table: expected surface contains a table entry), with exact-match counts; a zero-item slice is "not exercised (0 items)". § Hold conditions under E4: the measured effect of each condition = the run with that one condition off versus all on. § Threshold re-fit (E9, owner ruling C5 "開発分割で1コマンドの格子探索 (推奨)"): one command on the dev split replays the Mitsume default configuration and evaluates the fixed `GAP_GRID` of `threshold_nats`; rule: the largest threshold whose dev hold rate is ≤ the previous default's dev hold rate read from a committed previous-default dev report; prints every grid line and `chosen: …`, committed verbatim (N8: never on the test split). INTENT E3: context-bearing items = AJIMEE items with a non-empty `context_text` (100 of 200; 89 typable), exact match. Owner ruling "推論を使い回す形に直して": ablation lines and sweep grid points share inference in one process like M006's `--curves` (`crates/eval/src/cutoff.rs` `JudgeCache`). Read INTENT.md (E3, E4, E9, N4, N6, N8), docs/evaluation.md (`--curves`, `--compare`, `--hold`), `crates/eval/src/{cli,lib,cutoff,conversion,compare}.rs`.

## Approach

- `--adapter ime` (only with `--engine mitsume`; zenz → usage error exit 2): judge with `fluentim_mitsume::ImeJudge` opened on the installed bundle — new baked path `FLUENTIM_EVAL_MITSUME_IME_DIR = ${fluentim}/share/fluentim/mitsume-v1-nano` in `nix/eval.nix`, `--mitsume-assets` still overrides; the M006 adapter (no `--adapter`) keeps reading `FLUENTIM_EVAL_MITSUME_DIR` (`.#mitsume-v1-nano`, no `english.dat`) so its reports reproduce. With `--adapter ime` the default `--threshold-nats` is `sweet_fcitx5::MITSUME_THRESHOLD_NATS`, `== mitsume ==` adds `adapter: ime` and `english.dat: sha256 <64 hex>` or `english.dat: none`, and `convert calls` / `result hash` come from `ImeJudge::take_calls` / `hasher`. `args:` carries `--adapter ime`; an `args:` without it means the M006 adapter (`compare.rs`). Latency passes, when run, time `ImeJudge` the way the Mitsume path times `MitsumeJudge` (fresh judge per pass).
- `--slices` (both engines): a compared, deterministic `== slices ==` section after the quality sections: first `context-bearing exact match: <a>/<b> (<p>%)` over the judged AJIMEE items with non-empty `context_text` (same judgment as `ajimee exact match`, `crates/eval/src/conversion.rs` per-item results), then one line per slice `slice <name>: ajimee <a>/<b>, mozc <c>/<d>` or `slice <name>: not exercised (0 items)`, names exactly: `numbers`, `english-spellings`, `long-vowels`, `release-phrases`, `greeting-phrases`, `casual-phrases`, `katakana`, `katakana-names`, `width`, `compounds.tsv`, `cost_adjustments.tsv`, `vrchat.tsv`, `tech_terms.tsv`, `net_slang.tsv`, `emoji.tsv`. Membership is by expected output only, each rule written in `crates/eval/src/slices.rs` and `docs/evaluation.md`; table and phrase membership read the pinned tables/lists of `crates/engine` (and `crates/dictc` for `compounds.tsv`/`cost_adjustments.tsv`) by `include_str!` — these reads exist only for the E1 runs and T011 removes them (E8). Percentages by integer arithmetic as elsewhere.
- `--ablation` (both engines): a compared `== ablation ==` section with exactly `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`, in that order — the typing replay with only that `Conditions` flag false, everything else as the main pass, computed with shared inference (exact-input judgment cache per line, bit-identical to a fresh replay; prove it in `crates/eval/tests/ablation.rs` against a fresh replay on a fixture). Absent ⇒ no section.
- `--sweep --reference <file>` (Mitsume only; requires `--typing-split dev`, otherwise usage error exit 2 naming the rule; refuses `--latency-passes` other than 0 and `--compare`): stdout holds only: `command: fluentim-eval <the arguments in canonical order>`; `rule: largest threshold-nats on the grid whose dev hold rate <= the reference dev hold rate`; `reference <model label> (<file>): wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>` (read from the reference report's typing section; the reference must have `--typing-split dev` in its `args:`, the same `seed:` and `subset:`, else exit 1 with one error line); one line per `GAP_GRID` value `threshold-nats <x>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, feasible: yes|no`; `chosen: threshold-nats <x> (dev hold rate <h>% <= reference dev hold rate <r>%)` (or `chosen: none (…)` with exit 1 when no point is feasible). One replay with shared inference across grid points (`cutoff.rs` pattern). Deterministic, nothing timed, so a re-run reproduces it byte for byte.
- Keep every committed report reproducible: `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` and `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` stay `compare: identical`; `crates/eval/tests/report_determinism.rs` passes unchanged.
- Tests: `crates/eval/tests/slices.rs` (context-bearing count on a fixture with and without `context_text`; a zero-item slice prints `not exercised (0 items)`; line format and order), `crates/eval/tests/ablation.rs` (shared = fresh per condition; order and format), `crates/eval/tests/sweep.rs` (rule on a synthetic reference and grid; `--typing-split test` exit 2; reference with another seed exit 1; byte-identical second run; `command:` line round-trips through the argument parser).
- Task-local shape (no other task consumes it): `== mitsume ==` with `--adapter ime` adds `adapter: ime` and `english.dat: sha256 <64 lowercase hex>` | `english.dat: none`.
- `docs/evaluation.md`: `--adapter`, `--slices` (each membership rule), `--ablation`, `--sweep --reference` (rule, output, determinism), the new `== mitsume ==` lines.

## Interface contract

- Arguments (recorded in `args:` when given; absence reproduces earlier reports): `--adapter ime` (with `--engine mitsume` only); `--slices`; `--ablation`; `--sweep --reference <file>` (Mitsume, `--typing-split dev` only).
- `== slices ==` lines: `context-bearing exact match: <a>/<b> (<p>%)`, then `slice <name>: ajimee <a>/<b>, mozc <c>/<d>` or `slice <name>: not exercised (0 items)` for the fifteen names in Approach, in that order.
- `== ablation ==` lines: `<condition> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` for `homophones`, `reselected`, `disagreement`, `unknown_word`.
- `--sweep` stdout: first line `command: fluentim-eval <args>` (re-running `fluentim-eval <args>` reproduces the whole stdout), then `rule: …`, `reference …`, the grid lines `threshold-nats <x>: …, feasible: yes|no`, last line `chosen: threshold-nats <x> (dev hold rate <h>% <= reference dev hold rate <r>%)`.
- Crate `fluentim-mitsume` (lib `fluentim_mitsume`, `crates/mitsume`), depending on `mitsume-core` and `mitsume-ggml` (git `https://github.com/sizumita/mitsume-engine`, rev `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`), `fluentim-rule`, `anyhow`:
  - `pub const THREADS_ENV: &str = "MITSUME_GGML_THREADS";`, `pub const BUNDLE_FILES: [&str; 4] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors"];`
  - `pub fn ime_threads() -> usize` — `std::thread::available_parallelism()` clamped to `1..=8` (1 when unknown): the IME's Mitsume thread count.
  - `pub fn cpu_features() -> Vec<&'static str>` (as before).
  - `pub struct Mitsume` (`Send`): `pub fn open(dir: &std::path::Path, threads: usize) -> anyhow::Result<Mitsume>` (as before; `GgmlRuntime::open` loads the english.dat inside dir when present), `pub fn backend(&self) -> String`, `pub fn has_english(&self) -> bool`, `pub fn convert(&mut self, context: &str, reading: &str, k: usize) -> anyhow::Result<Converted>` (unchanged; the only conversion entry point).
  - `pub struct Converted { pub candidates: Vec<(String, f32)>, pub segments: Vec<MitsumeSegment>, pub dag: Vec<DagEdge> }`; `pub struct MitsumeSegment { pub start: usize, pub end: usize, pub surface: String, pub alternatives: Vec<(String, f32)>, pub unknown: Option<bool> }`; `pub struct DagEdge { pub start: usize, pub end: usize, pub surface: String, pub marginal: f32, pub attn_marginal: f32 }` (Clone, Debug, PartialEq).
  - `pub mod judge`: `MitsumeJudge` (`new(Mitsume)`, `take_calls`, `hasher`, `engine_mut`; `impl fluentim_rule::Judge`), `hash_call`, `segment_views`, `segment_views_by`, `trait Converter`, `ConvertJudge`, `MitsumeConfidence` — M006 behaviour and hash definition unchanged; `unknown` is not hashed.
- `fluentim-eval` argument `--quality-threads <n>` (`n >= 1`, Mitsume only; with `--engine zenz` a usage error, exit 2): Mitsume's thread count for the quality pass; absent ⇒ 1; in `args:` only when `n != 1`; `--compare` treats a recorded `args:` without it as 1.
- `fluentim_eval::mitsume` keeps `default_bundle_dir()`, `engine_commit()`, `model_revision()` and re-exports the crate's items; `fluentim_eval::mitsume_judge` re-exports `fluentim_mitsume::judge::*`.
- Installed bundle: `$out/share/fluentim/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}` — the four pinned files unmodified and `english.dat` byte-identical to `$(nix build .#mitsume-english-dat --print-out-paths)/english.dat`. Tests read it through `FLUENTIM_TEST_MITSUME_IME`; `FLUENTIM_TEST_MITSUME` stays the bundle without `english.dat` (`.#mitsume-v1-nano`).
- `fluentim_mitsume::ime::ImeJudge` (`Send`): `pub fn open(bundle: &std::path::Path, threads: usize) -> anyhow::Result<ImeJudge>`; `impl fluentim_rule::Judge` (`judge`, `draft`, `judge_spelled`); `pub fn take_calls(&mut self) -> u64` (conversions since the last take); `pub fn hasher(&self) -> u64` (running FNV-1a over every conversion, each added with `fluentim_mitsume::judge::hash_call(h, context, reading_converted, &converted)` in call order); `pub fn has_english(&self) -> bool`; `pub fn backend(&self) -> String`. Re-exported as `fluentim_mitsume::ImeJudge`.
- `ImeJudge` responses: `agree == true`, `homophone_gap == f64::INFINITY`, `unconstrained_differs == None` for every segment; `length_bound == true` instead of an error for an inadmissible reading; identical with or without `english.dat` in the bundle.

## Intent coverage

- None

## Acceptance criteria

1. `--adapter ime` evaluates `ImeJudge` on the installed bundle and reports `adapter: ime` and the `english.dat` hash; without it the M006 adapter runs; both reduced `--compare`s stay identical.
2. (E3, E4, N4, N6) `--slices` prints the context-bearing line and the fifteen slice lines; `--ablation` prints the four one-condition-off lines from shared inference, equal to fresh replays (`crates/eval/tests/ablation.rs`).
3. (E9, N8) `--sweep --reference` runs only on the dev split, prints the contracted lines and reproduces byte for byte; `crates/eval/tests/{slices,sweep}.rs` pass; `docs/evaluation.md` documents all four arguments.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && export FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true && nix develop -c cargo test --locked -p fluentim-eval --test slices --test ablation --test sweep --test report_determinism --test cutoff_curves && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt | grep -qx 'compare: identical' && t=$(mktemp -d) && unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset reduced --latency-passes 0 --slices --ablation > "$t/r.txt" && grep -qx '== slices ==' "$t/r.txt" && grep -Eq '^context-bearing exact match: [0-9]+/[0-9]+ \(' "$t/r.txt" && grep -Eq '^slice net_slang\.tsv: ' "$t/r.txt" && grep -qx '== ablation ==' "$t/r.txt" && grep -Eq '^unknown_word off: wrong-commit rate ' "$t/r.txt" && grep -Eq '^args: .*--adapter ime' "$t/r.txt" && grep -qx 'adapter: ime' "$t/r.txt" && grep -Eq '^english\.dat: sha256 [0-9a-f]{64}$' "$t/r.txt" && { "$ev/bin/fluentim-eval" --sweep --reference eval/baseline/own-x86_64-xsmall-dev-m006.txt --engine mitsume --adapter ime --typing-split test >/dev/null 2>&1; test $? -eq 2; } && { "$ev/bin/fluentim-eval" --engine zenz --adapter ime >/dev/null 2>&1; test $? -eq 2; } && grep -qF -- '--ablation' docs/evaluation.md && grep -qF -- '--sweep' docs/evaluation.md && grep -qF -- '--slices' docs/evaluation.md
```

Heavy: yes

## Log

- 2026-12-16 — created by planner
- 2026-12-16 — planner (build repair after C9/C10): dep on T004 dropped (T004 no longer edits `crates/eval/src/conversion.rs`); consumed T001 crate contract updated (no `convert_keys`); the `english.dat: sha256 …|none` line stays as bundle identification only (no count selection reads it).
