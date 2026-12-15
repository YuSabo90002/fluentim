---
id: T006
title: mitsume-v1-nano と zenz-v3.1-xsmall を同じ機械・同じ条件で比べて結果を書く — 静かな機械で Mitsume の遅延とメモリ（zenz は M005 の記録を流用）、--versus で指標ごとの判定（許容幅 0）、数字の出所、M008 に要る証拠、評価の文書と帰属表示
wave: 3
deps: [T002, T003, T004, T005]
status: done
agent: build_T006
base: 7f9bfeece2e546c8d624b4f0c98d05359007c027
worktree: null
task_branch: null
files:
  - crates/eval/src/versus.rs
  - crates/eval/src/cli.rs
  - crates/eval/src/lib.rs
  - crates/eval/src/main.rs
  - crates/eval/tests/versus.rs
  - eval/baseline/mitsume-v1-nano-x86_64.txt
  - eval/baseline/mitsume-v1-nano-versus.txt
  - docs/evaluation.md
  - docs/m006-mitsume.md
---

# T006 — mitsume-v1-nano と zenz-v3.1-xsmall を同じ機械・同じ条件で比べて結果を書く — 静かな機械で Mitsume の遅延とメモリ（zenz は M005 の記録を流用）、--versus で指標ごとの判定（許容幅 0）、数字の出所、M008 に要る証拠、評価の文書と帰属表示

## Context

The milestone's report is the evidence for the M008 NEEDS-USER ruling on how Mitsume runs in the IME (embed the engine or port it to fluentim's own runtime; CHARTER correction 2026-12-15). SC2: a committed comparison produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory, with Mitsume at the E3 operating point T005 chose (`chosen:` line of `eval/baseline/mitsume-v1-nano-dev-sweep.txt`). SC5: the committed outcome report (`docs/m006-mitsume.md`, created by T002 and extended by T005) states per metric whether Mitsume is not worse than zenz under E4 (owner ruling "許容幅 0、数字をそのまま記録 (推奨)": zero tolerance on the reported values — percentages at two decimals, keystrokes at three, latency in ms at two; the verdict only informs M008, nothing is switched), the source of every number, and the evidence M008 needs (engine latency, memory, determinism, marginal exposure). Latency is measured only on the owner's quiet host after an explicit owner confirmation (LESSONS 005; INTENT Constraints); latency and RSS stay in the measured `== latency ==` section (LESSONS 004). Read INTENT.md (SC2, SC5, E1, E3, E4, N3) and the owner memo `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` (§ 2 author-published numbers, § 3 licences).

## Approach

- `--versus <zenz report> --report <mitsume report>` (`crates/eval/src/versus.rs`, like `--against`: reads files, runs nothing, loads no model). Both reports must be fluentim-eval reports of the same `subset`, `seed` and typing split; the first `runtime: own` (zenz), the second `runtime: mitsume`; both with a `== latency ==` section. Print the contract's lines; a missing line or mismatch is an error (exit 1). The verdict is informational: exit 0 whatever the verdicts are.
- Quiet-host gate (LESSONS 005): before any latency run, stop with NEEDS-ORCHESTRATOR asking the owner to confirm the host is quiet (Windows VM and other heavy work stopped) — readings: (a) confirmed quiet, proceed; (b) not now, wait. Do not measure on an unconfirmed host; a quick busy-host check run is allowed but never committed.
- zenz side: owner correction (verbatim, 2026-12-15): "zenz は記録を流用、測り直しは最小限で". Do not produce a new zenz full report. The zenz side of the comparison is the committed M005 report `eval/baseline/own-x86_64-xsmall.txt` (zenz-v3.1-xsmall, own runtime int8, full, test, seed 20261211, 2.7 / 1.39, hold 3, `--threads 8`, 3 latency passes, measured on this machine — `machine: AMD Ryzen 7 9800X3D 8-Core Processor` — on the quiet host with the owner's VM stopped: judgment p50 12.94 ms, p95 60.46 ms, peak resident memory 865 MiB). It is read, never edited or rerun (not in this task's files). Its quality sections stay valid for M006 code because the zenz path is unchanged (`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` identical in every Verify). It already has every line `--versus` reads (the ten metrics, `subset: full`, `seed:`, test split, `runtime: own`, `== latency ==`), so no field is missing and no zenz run is needed.
- After the confirmation, with networking disabled: Mitsume full test report at `--threshold-nats <chosen>` with `--threads 8` and 3 latency passes (the same thread count and pass count as the M005 zenz latency) → `eval/baseline/mitsume-v1-nano-x86_64.txt` (quality at 1 thread as T003 contracts; latency at 8; the seed must equal the M005 report's 20261211, the default). Stdout unedited. Then `--versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt` → `eval/baseline/mitsume-v1-nano-versus.txt`. Record the session (date, host state the owner confirmed, per-pass p95) in the Log. The outcome report states the zenz latency and memory source: the M005 quiet-host measurement in `eval/baseline/own-x86_64-xsmall.txt` (its date from that file's commit), not a run of this milestone, and that the two engines' latency was measured in different sessions on the same machine.
- Outcome report `docs/m006-mitsume.md` (Japanese; keep T002's and T005's sections): a comparison table with every SC2 metric from the versus file, its E4 verdict (`not worse: yes|no`) and its source file; a separate, clearly labelled table of author-published numbers (memo § 2: mitsume-v1-nano 90.0 % AJIMEE, 76.43 % on AJIMEE v2, Intel p50 8.1 ms — "作者の公表値", never mixed into the measured table); the conditions (same machine and its CPU line from the headers, corpora, subsets, seed, quality threads 1 for Mitsume, latency threads 8, Mitsume engine commit and model revision, ggml CPU features, `english.dat` not used, Mitsume's AJIMEE decontamination as author-reported); and a section for M008 naming the evidence it needs and what this milestone measured for each: engine latency (p50/p95 of judgment and how Mitsume's per-judgment cost splits, if available from `last_timing`, else say not measured), memory (peak RSS), determinism (`result hash` and `--compare` evidence at 1 thread; what was not checked, such as multi-thread identity), marginal exposure (`attn_marginal` via `Conversion::pruned_dag()` used here, `Conversion::fused_marginals()` also public at the pinned commit, the C API's `mitsume_conversion_pruned_dag` gives pruner CRF values), and the hold sweep and curves conclusions with their file names. N3 (judgment, the reviewer checks it): Must not — "present author-published numbers as fluentim measurements, or omit a metric where Mitsume is worse"; Detail — "The reviewer checks that every number's source is labelled and every SC2 metric appears with its verdict, including unfavourable ones." Write unfavourable verdicts as plainly as favourable ones; no adjectives that soften a `no`.
- `docs/evaluation.md`: document `--engine`, `--mitsume-assets`, the Mitsume header lines and `== mitsume ==` section, `--versus` and its lines, the new baseline files and how they were produced, and the Mitsume data and attribution in the data/licence section: mitsume-engine (Apache-2.0, commit), mitsume-v1-nano weights (Apache-2.0, revision), the engine's embedded Mozc table `single_kanji.tsv` (BSD-3-Clause) and Unicode tables `signs.tsv`/`emoji_versions.tsv` (Unicode License v3), ggml (MIT, submodule commit), `lexicon.dict` content from Mozc OSS and SudachiDict (Apache-2.0), `english.dat` not fetched or used; all evaluation-only, never installed with the IME. No aarch64/qemu text anywhere in `docs/` (SC7).
- Do not change any IME default, `RuleConfig`, `hold`, threshold or scorer (INTENT Scope out: "既定の切り替えはしません").
- `--versus` output format: `fluentim-eval --versus <zenz report> --report <mitsume report>` (only `--data`/`--assets` may accompany it; anything else is a usage error, exit 2) prints exactly `== versus ==`, then one line per metric in this order — `ajimee exact match`, `mozc oss accuracy`, `mozc regression accuracy`, `mozc accuracy`, `wrong-commit rate`, `hold rate`, `keystrokes until flush mean`, `judgment p50`, `judgment p95`, `peak resident memory` — each as `<metric>: mitsume <v><unit> vs zenz <w><unit>: not worse: yes|no` with the values exactly as printed in the reports (`%`, no unit for keystrokes, ` ms`, ` MiB`), then `mitsume-v1-nano not worse on every metric: yes|no`, then `source: measured by fluentim-eval (<zenz report args>) vs (<mitsume report args>)`. Not worse (E4, zero tolerance on the printed values): `>=` for the AJIMEE and Mozc percentages, `<=` for the rest. Exit 0 when both reports parse, 1 otherwise.

## Interface contract

- Mitsume bundle and test variable: flake output `packages.x86_64-linux.mitsume-v1-nano` is a store directory holding exactly `config.json`, `vocab.json`, `lexicon.dict` and `model.safetensors` of `sizumita/mitsume-v1-nano` at the pinned 40-hex revision, each from a fixed-output fetch and unmodified (no `english.dat`); `nix/mitsume.nix` holds the pins (engine commit as 40 hex, engine source hash, model revision as 40 hex, one hash per file); `.#eval` is fluentim-eval built with Mitsume and contains `bin/fluentim-eval` and `bin/fluentim-mitsume-probe`. The environment variable `FLUENTIM_TEST_MITSUME` names the bundle directory (`$(nix build .#mitsume-v1-nano --no-link --print-out-paths)`); a test that needs the model panics with a message naming the variable when it is unset.
- Mitsume CLI and report: `--engine zenz|mitsume` (default `zenz`; zenz `args:` and reports unchanged); `--mitsume-assets <dir>` (default `mitsume::default_bundle_dir()`, not in `args:`); with `--engine mitsume`, `--threshold-nats <x>` is the segment gap threshold (default the IME's `threshold_nats`) and `--kernel`, `--activations`, `--model`, `--strong-nats` are usage errors (exit 2). Mitsume canonical `args:`: `--engine mitsume --subset <s> --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x>` (`x` formatted with `{:?}` like the zenz thresholds), then ` --hold <h>` when `h != 3`, then ` --typing-split dev` for the dev split. Mitsume report: header lines in the zenz order with `feature path: <cpu_features joined by +>`, `runtime: mitsume`, `model: mitsume-v1-nano`, then `mitsume engine: <40-hex>`, `mitsume model revision: <40-hex>`, `mitsume backend: <backend()>`, then `seed:`, `subset:`, `args:`; sections `== data ==`, `== typing ==` (the zenz lines without `length-bound holds:`), `== conversion ==`, `== distributions ==` (margin = gap), `== mitsume ==` with exactly the lines `convert calls: <n>`, `english.dat: not used`, `quality threads: 1`, `result hash: <16 lowercase hex>`, then `== latency ==` last when latency passes run (the zenz format: passes, threads, cpus, judgments, judgment p50, judgment p95, per-pass p95, peak resident memory). The quality passes run Mitsume at 1 thread and the latency passes at `--threads`; everything after the header before `== latency ==` is byte-identical between runs with the same `args:`.
- Operating point record: `eval/baseline/mitsume-v1-nano-dev-sweep.txt` ends with exactly one line `chosen: threshold-nats <x> (dev hold rate <a>% <= zenz dev hold rate <b>%)`, `<x>` formatted as in `args:`; the Mitsume test reports run at `--threshold-nats <x>`.

## Intent coverage

- SC2
- SC5

## Acceptance criteria

1. (SC2, E3) The zenz side is the committed, unchanged M005 report `eval/baseline/own-x86_64-xsmall.txt` (zenz, full, test, IME defaults, `--threads 8`, 3 latency passes, `judgment p95: 60.46 ms`; no new zenz full report is made, owner correction "zenz は記録を流用、測り直しは最小限で"); `eval/baseline/mitsume-v1-nano-x86_64.txt` (Mitsume, full, test, `--threshold-nats` = the T005 `chosen:` value, `--threads 8`, 3 latency passes, `quality threads: 1`) comes from the same machine (same `machine:` line) and the owner-confirmed quiet session recorded in the Log; `eval/baseline/mitsume-v1-nano-versus.txt` is the unedited `--versus` output over the two and lists all ten metrics with both values.
2. (SC5, E4, N3) `docs/m006-mitsume.md` states for each of the ten metrics the E4 verdict from the versus file (including every `no`), labels the source of every number (measured by the command with its file, or author-published with the memo as source, in separate tables), states that the zenz numbers (quality, latency, memory) come from the committed M005 quiet-host report `eval/baseline/own-x86_64-xsmall.txt` and Mitsume's latency from this milestone's session, and names the M008 evidence — engine latency, memory, determinism, marginal exposure — with what this milestone measured for each; it keeps the hold (SC4) and curves (SC3) sections.
3. `crates/eval/tests/versus.rs` pins `--versus`: line order and format, the E4 comparison direction per metric and equality counting as not worse at printed precision (e.g. `6.83%` vs `6.83%` → yes, `6.84%` vs `6.83%` → no for wrong-commit), exit 1 on a missing line or on differing subset, seed or split, and exit 0 when Mitsume is worse.
4. The committed Mitsume full report passes `--compare` offline (sections before `== latency ==` reproduce byte for byte; SC1's full-subset evidence for Mitsume); zenz is not rerun in full — its exactness rests on `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` identical; `docs/evaluation.md` documents `--engine`, `--mitsume-assets`, `--versus` and the Mitsume attribution (Apache-2.0, BSD-3-Clause, Unicode License v3, MIT, english.dat not used); `docs/` has no aarch64/qemu text; no IME default changes.

## Verify

```bash
set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && test -f crates/eval/tests/versus.rs && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --locked -p fluentim-eval --test versus && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && x=$(grep -E '^chosen: threshold-nats ' eval/baseline/mitsume-v1-nano-dev-sweep.txt | sed -E 's/^chosen: threshold-nats ([0-9.]+) .*/\1/') && test -n "$x" && grep -Eq "^args: --engine mitsume --subset full --seed [0-9]+ --threads 8 --latency-passes 3 --threshold-nats $x$" eval/baseline/mitsume-v1-nano-x86_64.txt && grep -Eq '^args: --model xsmall --subset full --seed [0-9]+ --threads 8 --latency-passes 3 .*--threshold-nats 2\.7 --strong-nats 1\.39$' eval/baseline/own-x86_64-xsmall.txt && grep -qx 'judgment p95: 60.46 ms' eval/baseline/own-x86_64-xsmall.txt && grep -qx 'judgment p50: 12.94 ms' eval/baseline/own-x86_64-xsmall.txt && test "$(grep '^seed: ' eval/baseline/mitsume-v1-nano-x86_64.txt)" = "$(grep '^seed: ' eval/baseline/own-x86_64-xsmall.txt)" && test "$(grep '^machine: ' eval/baseline/mitsume-v1-nano-x86_64.txt)" = "$(grep '^machine: ' eval/baseline/own-x86_64-xsmall.txt)" && grep -qx 'quality threads: 1' eval/baseline/mitsume-v1-nano-x86_64.txt && "$ev/bin/fluentim-eval" --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt > "$t/v.txt" && cmp "$t/v.txt" eval/baseline/mitsume-v1-nano-versus.txt && cat "$t/v.txt" && for m in 'ajimee exact match' 'mozc oss accuracy' 'mozc regression accuracy' 'mozc accuracy' 'wrong-commit rate' 'hold rate' 'keystrokes until flush mean' 'judgment p50' 'judgment p95' 'peak resident memory'; do grep -Eq "^$m: mitsume .* vs zenz .*: not worse: (yes|no)$" "$t/v.txt" || exit 1; v=$(grep -E "^$m: " "$t/v.txt" | grep -oE '(yes|no)$') && grep -F "$m" docs/m006-mitsume.md | grep -q "$v" || { echo "outcome report lacks $m verdict $v"; exit 1; }; done && grep -Eq '^mitsume-v1-nano not worse on every metric: (yes|no)$' "$t/v.txt" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && for w in 'M008' '作者の公表値' 'own-x86_64-xsmall.txt' 'mitsume-v1-nano-versus.txt' 'result hash' 'fused_marginals' 'peak resident memory'; do grep -qF -- "$w" docs/m006-mitsume.md || { echo "docs/m006-mitsume.md lacks $w"; exit 1; }; done && for w in '--engine' '--mitsume-assets' '--versus' 'Apache-2.0' 'BSD-3-Clause' 'Unicode License v3' 'ggml' 'english.dat' 'mitsume-v1-nano-x86_64.txt'; do grep -qF -- "$w" docs/evaluation.md || { echo "docs/evaluation.md lacks $w"; exit 1; }; done && ! grep -rqiE 'aarch64|qemu' README.md docs/
```

Heavy: yes

## Log

- 2026-12-15 — created by planner
- 2026-12-15 — revised by planner for the owner correction "zenz は記録を流用、測り直しは最小限で": no new zenz full report (`own-x86_64-xsmall-m006.txt` dropped from files); `--versus` compares the Mitsume report against the committed M005 `eval/baseline/own-x86_64-xsmall.txt` (quality, latency p50 12.94 / p95 60.46 ms, RSS 865 MiB); Mitsume latency only, at 8 threads and 3 passes like M005; Verify's full zenz `--compare` replaced by the reduced one.
- 2026-12-16 — Orchestrator answer: quiet-host gate — the owner was asked on 2026-12-16 whether the machine can be kept quiet (Windows VM and other heavy work stopped) for the Mitsume latency run and selected verbatim: "静かにした、測ってよい (推奨) — zenz の遅延（M005）も同じ状態で測っているため、比べられる数字になります。実行中は重い作業を避けてください。" Reading (a) confirmed quiet, proceed. At dispatch `ps` showed no heavy process; at 05:11 JST `ps` top CPU was the desktop/browser (<3 % each).
- 2026-12-16 — coder build_T006: `crates/eval/src/versus.rs` (`compare`/`render`/`versus`/`run`; header `runtime:` own vs mitsume, `subset:`/`seed:` equal, split from `corpus: ud-gsd <split>,`, both need `== latency ==`; p50/p95/RSS read only from the latency section; E4 `>=` for AJIMEE/Mozc %, `<=` for the rest, on printed values); cli.rs (`--versus` + `--report`, only `--data`/`--assets` allowed, else exit 2; USAGE line); main.rs (exit 0 whatever the verdicts, 1 on error); lib.rs (`pub mod versus`); tests/versus.rs (6 tests: order/format, one-step-worse per metric incl. 6.84% vs 6.83% wrong-commit → no, equality → yes, missing line / subset / seed / split / runtime mismatch errors, parse rules, built command exit 0 when worse, 1 on bad report, 2 on usage). docs/evaluation.md (`--engine`, `--mitsume-assets`, Mitsume header lines, `### mitsume`, `## --versus`, `## M006 の Mitsume と zenz の比べ` with files and commands, Mitsume attribution table). docs/m006-mitsume.md (comparison table with all ten verdicts and sources, author-published table, conditions, M008 evidence section; hold and curves sections kept).
- 2026-12-16 — latency session: `.#eval` built from a throwaway clone of base 7f9bfee plus these changes (header `commit: 7f9bfee…-dirty`); nothing else heavy ran concurrently (cargo test of `--test versus`/`--test against` and the nix builds finished before the run). `unshare -rn fluentim-eval --engine mitsume --subset full --threads 8 --latency-passes 3 --threshold-nats 2.0` 2026-12-16 05:11:25–05:17:08 JST, exit 0, stdout unedited → eval/baseline/mitsume-v1-nano-x86_64.txt (`machine:` and `seed:` equal to own-x86_64-xsmall.txt; judgment p50 3.25 ms, p95 16.55 ms, per-pass p95 16.66 / 16.49 / 16.53 ms, peak RSS 308 MiB; wrong 1.81%, hold 71.64% = curves `gap 2.0`). `--versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt` exit 0 → eval/baseline/mitsume-v1-nano-versus.txt: all ten `not worse: yes`. Then `unshare -rn --compare eval/baseline/mitsume-v1-nano-x86_64.txt` → `compare: identical` (05:17:27–05:18:55) and `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` → `compare: identical`. zenz not rerun.
- 2026-12-16 — coder Verify (dispatch_driver.py verify --task-id T006): status pass, exit 0 (not evidence; landing reruns).
- 2026-12-15 — orchestrator Verify (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
- 2026-12-15 — orchestrator regression Verify of T001 (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
- 2026-12-15 — orchestrator regression Verify of T002 (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2160 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2160
  fluentim-eval: cold-prefill call 257/2160
  fluentim-eval: cold-prefill call 513/2160
  fluentim-eval: cold-prefill call 769/2160
  fluentim-eval: cold-prefill call 1025/2160
  fluentim-eval: cold-prefill call 1281/2160
  fluentim-eval: cold-prefill call 1537/2160
  fluentim-eval: cold-prefill call 1793/2160
  fluentim-eval: cold-prefill call 2049/2160
  fluentim-eval: cold-prefill call 2160/2160
  ```
- 2026-12-15 — orchestrator regression Verify of T003 (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
  fluentim-eval: Mozc row 93/100
  fluentim-eval: Mozc row 94/100
  fluentim-eval: Mozc row 95/100
  fluentim-eval: Mozc row 96/100
  fluentim-eval: Mozc row 97/100
  fluentim-eval: Mozc row 98/100
  fluentim-eval: Mozc row 99/100
  fluentim-eval: Mozc row 100/100
  fluentim-eval: re-scoring 2193 calls from a cold cache
  
  fluentim-eval: cold-prefill call 1/2193
  fluentim-eval: cold-prefill call 257/2193
  fluentim-eval: cold-prefill call 513/2193
  fluentim-eval: cold-prefill call 769/2193
  fluentim-eval: cold-prefill call 1025/2193
  fluentim-eval: cold-prefill call 1281/2193
  fluentim-eval: cold-prefill call 1537/2193
  fluentim-eval: cold-prefill call 1793/2193
  fluentim-eval: cold-prefill call 2049/2193
  fluentim-eval: cold-prefill call 2193/2193
  ```
- 2026-12-15 — orchestrator regression Verify of T004 (sidecar gsd-path-verify/task-t006-verify): pass, exit 0; output tail:
  ```
     --> crates/engine/src/english.rs:188:15
      |
  188 | pub(crate) fn has_bundled_part(text: &str) -> bool {
      |               ^^^^^^^^^^^^^^^^
  
  warning: function `display_romaji` is never used
     --> crates/engine/src/romaji.rs:382:15
      |
  382 | pub(crate) fn display_romaji(reading: &str) -> String {
      |               ^^^^^^^^^^^^^^
  
  warning: function `bracket_candidate` is never used
   --> crates/engine/src/special.rs:5:15
    |
  5 | pub(crate) fn bracket_candidate(reading: &str) -> Option<&'static str> {
    |               ^^^^^^^^^^^^^^^^^
  
  warning: `sweet-engine` (lib) generated 11 warnings
      Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
       Running tests/subset.rs (target/debug/deps/subset-4a0a324e7e36c8b4)
  ```
