# Evidence — stack

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: stack
Questions assigned: Does Mitsume carry left-context conditioning equivalent to the conversion-context judgment (measured on the E3 items), or must fluentim keep zenz for it — and if not needed, do the zenz models, their notices and the `zenz_model` setting leave the installed package in M008?

Measurement setup (applies to every measured finding below). Sidecar checkout at HEAD `d044272` (the roadmap checkpoint; product code identical to `10d82a9`). Scratch probe `crates/eval/examples/ctxprobe.rs` (sidecar only, never committed). It loads the pinned AJIMEE items with `fluentim_eval::corpus::ajimee::load` and judges each typable item with `fluentim_eval::conversion::convert`, the same call `judge_ajimee` uses (left context = last 200 chars of `context_text`, nothing fixed, `cut = Some(len)`, `detect: false`, no spellings, `right_context` from the IME settings). Each context-bearing item is judged three ways: with its context (eval shape), with the context removed (`""`), and with only the last 40 chars. The previous default is `replay::load_engine(assets, Model::Xsmall, Options::default().runtime_options())` (sweet-engine + zenz-v3.1-xsmall on the own runtime, 8 threads, int8, auto kernel). Mitsume is `MitsumeJudge::new(Mitsume::open(bundle, 1))` (1 thread). Commands:

```
nix build .#fluentim .#mitsume-v1-nano --no-link --print-out-paths
# → /nix/store/3aixs23jnb4wwnvg8sqmygpw2r58kk3d-fluentim-0.1.0
# → /nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693
nix develop -c cargo build --release --example ctxprobe -p fluentim-eval
nix develop -c ./target/release/examples/ctxprobe \
  /nix/store/4r73d87768fbqvyay3a9fc0gw069f7ga-fluentim-eval-data \
  /nix/store/3aixs23jnb4wwnvg8sqmygpw2r58kk3d-fluentim-0.1.0/share/fluentim \
  /nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693 zenz|mitsume
```

Output (each run done twice; the second run's stdout was byte-identical to the first, `diff` empty):

```
ajimee items: 200, with context_text: 100
== zenz (previous default) ==
context items judged: 89; no-context items judged: 95
context items, with context (eval shape, last 200 chars): 58/89 (65.17%)
context items, context removed: 54/89 (60.67%)
context items, last 40 chars only: 58/89 (65.17%)
no-context items: 77/95 (81.05%)
all items (eval shape): 135/184 (73.37%)
flips with vs without context: 8   (6 gained by context: 1104 1431 1723 1990 2030 2084; 2 lost: 1405 1587)
== mitsume (mitsume-v1-nano, 1 thread) ==
context items judged: 89; no-context items judged: 95
context items, with context (eval shape, last 200 chars): 77/89 (86.52%)
context items, context removed: 71/89 (79.78%)
context items, last 40 chars only: 77/89 (86.52%)
no-context items: 90/95 (94.74%)
all items (eval shape): 167/184 (90.76%)
flips with vs without context: 12  (9 gained by context: 251 437 773 1011 1104 1161 1287 2100 2340; 3 lost: 167 1953 2108)
```

Paired comparison of the 89 context items with context (per-item verdicts written to stderr, joined with a python script): both correct 58, zenz-only correct 0, Mitsume-only correct 19, both wrong 12.

No latency was measured (host not confirmed quiet; LESSONS 005).

## Finding: On the 89 judged E3 items Mitsume scores 77/89 (86.52 %) against the previous default's 58/89 (65.17 %)

- **Claim**: With the eval's own request shape, exact-match accuracy on the AJIMEE items with a non-empty `context_text` (100 items, 89 typable) is 77/89 = 86.52 % for Mitsume and 58/89 = 65.17 % for sweet-engine + zenz-v3.1-xsmall; the whole-set totals (167/184 and 135/184) reproduce the committed baselines' `ajimee exact match` exactly, so the probe matches the eval.
- **Source**: scratch probe `crates/eval/examples/ctxprobe.rs` run as above; `crates/eval/src/conversion.rs:34-75,154-177` (`LEFT_CONTEXT_CHARS = 200`, `convert`, `judge_ajimee`); `eval/baseline/mitsume-v1-nano-x86_64.txt` / `eval/baseline/mitsume-v1-nano-dev.txt` line 68 `167/184 (90.76%)`, `eval/baseline/own-x86_64-xsmall-dev.txt` line 66 `135/184 (73.37%)`
- **Confidence**: high
- **Why it matters here**: SC2/E3 asks that the context-bearing accuracy on Mitsume be not lower than the previous default's with zero tolerance; on this data the margin is +21.35 points (+19 items), so SC2's context clause does not need zenz to pass. Caveat: 89 items is small, and the final number must still be printed by the evaluation command itself (E3).

## Finding: Mitsume is a strict superset of the previous default on the E3 items

- **Claim**: Of the 89 judged context items, no item is correct under zenz with context and wrong under Mitsume with context (zenz-only 0; both 58; Mitsume-only 19; both wrong 12).
- **Source**: per-item `VERDICT` lines from both probe runs joined in python (`/tmp/v-zenz.tsv`, `/tmp/v-mitsume.tsv` in the research session; reproducible with the probe)
- **Confidence**: high
- **Why it matters here**: There is no residual set of context items where zenz's context scoring would add accuracy on top of Mitsume, so a hybrid "Mitsume converts, zenz re-scores with context" has nothing to recover on E3.

## Finding: Mitsume uses left context measurably, at least as much as zenz does

- **Claim**: Removing the context costs Mitsume 6 items (77 → 71/89, 86.52 % → 79.78 %; 9 items gained by context, 3 lost) and costs zenz 4 items (58 → 54/89, 65.17 % → 60.67 %; 6 gained, 2 lost). The context-gained items are homophone choices (再審/最新, 仲/中, 復讐/復習, 注視/中止, 転校/転向, 輩出/排出, 保健科/保健課). Mitsume without any context (71/89) still beats zenz with context (58/89). Truncating to the last 40 chars changes neither converter's score.
- **Source**: probe output above (flip lists printed by the probe)
- **Confidence**: high
- **Why it matters here**: This answers "equivalent left-context conditioning" behaviourally, not just structurally: Mitsume's conditioning flips homophones the way the zenz conversion-context prompt is meant to. Caveat for the decider: context also hurts Mitsume on 3 items (167 numerals turned kanji/full-width by the context's style, 1953, 2108), so style fallback from context is a behaviour change to note under N5/E4 (number/width handling).

## Finding: Mitsume's left context enters three places — the char-LM forward prefix (120 chars), the pruner encoder (up to 120 chars), and bracket/style inference

- **Claim**: `GgmlRuntime::convert(context, reading, k)` passes `context` to `Engine::open` and to `run_three_tier`. In `Engine::usual` it seeds `BracketStack::from_context(context)` (closing-bracket inference), `style.with_context_fallback(context)` (full-width alnum when the context has only full-width alnum), and `make_inputs(vocab, context, reading, edges)`, which puts the last `min(MAX_CONTEXT=120, 256 − n − 3)` context chars before `<sep>` in the pruner's token sequence. The LM's `encode_forward_prefix` encodes `[<bos>] + tail(context, max_context) + [<sep>]` (bundle `lm.shared.max_context = 120`), and `ExactReversePlan::build` also reads `tail_context(context, rev_max_context)`. Input history is a separate feature (`self.config.input_history`) read only when the backend reads history; it is not the left context. zenz instead takes the last 40 chars (`fluentim_runtime::LEFT_CONTEXT_CHARS = 40`) in the prompt `[U+EE02 + context] U+EE00 + katakana reading + U+EE01`.
- **Source**: `/nix/store/1fgw42wn75qaspb3fmz942c81i7l90i4-mitsume-engine-2eb5023/crates/mitsume-ggml/src/lib.rs:1028-1067`, `crates/mitsume-core/src/engine.rs:1551-1600`, `crates/mitsume-core/src/features.rs:23-25,100-111`, `crates/mitsume-core/src/lm_plan.rs:98-120,985-1000`, `crates/mitsume-core/src/style.rs:57-75`, `docs/rust-api.md:80-86` (`max_context = 120`, `prefill_context`); fluentim `crates/runtime/src/lib.rs:118,505-534`; upstream https://github.com/sizumita/mitsume-engine (README mentions left context only for prefix-window promotion and "context KV prefill")
- **Confidence**: high
- **Why it matters here**: The IME already sends `left_context` = last 200 chars of its own commits (`crates/input/src/lib.rs:311-321`), the same shape the eval uses, so the Mitsume adapter gets context by passing `req.left_context` through, as `MitsumeJudge` already does (`crates/eval/src/mitsume_judge.rs`, `judge` → `convert(req.left_context, req.reading)`). Upstream documentation does not state a context-quality claim; the evidence is the source plus the measurement here.

## Finding: The conversion-context scoring is only one of three zenz uses in the IME's judgment; the other two feed hold conditions that E4 lets M008 carry or drop with measured effect

- **Claim**: In `fluentim_rule::Engine`, zenz (`Family::Context`) picks the top candidate and the segment margin (`threshold_nats`); `Family::Homophone` scores each segment reading context-free to produce `homophone_gap`, consumed only by the `Homophones` hold condition with `strong_nats` (`rule.rs:98`); `agree` (Disagreement condition) compares sweet-engine's draft with the zenz top. `unknown` is a sweet-engine dictionary lookup, not zenz. The unconstrained `detect` scoring is never requested by the IME (`JudgeTicket::request` sets `detect: false`). All four hold conditions are on by default.
- **Source**: `crates/rule/src/engine.rs:1-26,395-470,505-515,560-667`, `crates/rule/src/rule.rs:32-37,53-57,78-113`, `crates/input/src/lib.rs:311-321`
- **Confidence**: high
- **Why it matters here**: If context moves to Mitsume, the only remaining reasons to keep zenz are the homophone gap (`strong_nats`) and, in principle, disagreement — but disagreement is defined against sweet-engine's draft, which SC5 deletes, and the current Mitsume adapter already returns `homophone_gap = +inf`, `agree = true`, `unknown = false` (`crates/eval/src/mitsume_judge.rs:1-15,186-200`). E4 explicitly allows dropping these with measured effect; M006's comparison (wrong-commit 1.81 % vs 6.83 %) was already measured with them absent on the Mitsume side (`eval/baseline/mitsume-v1-nano-versus.txt`). Keeping the homophone condition via zenz would mean keeping a second model and inference path solely for `strong_nats`.

## Finding: What zenz occupies in the installed package, the IME configuration and the checks

- **Claim**: `.#fluentim` installs `share/fluentim/zenz-v3.1-xsmall/` and `zenz-v3.1-small/` (4 files each; small adds 173M per README) plus `licenses/zenz.txt` and `licenses/zenz-small.txt` (CC BY-SA 4.0) from `nix/package.nix:43-90,142-149`. The fcitx5 crate has `ZenzModel`, `model_paths` (`FLUENTIM_ZENZ`), `load_model`, `select_model` (`crates/fcitx5/src/lib.rs:80-200,256,408-410`) and the `zenz_model` config key (`crates/fcitx5/src/config.rs:20,53,152,173,203,261-288`); the C++ addon's warning names "the zenz model" (`cpp/engine.cpp:103`, `CMakeLists.txt:14`). `scripts/check-nix-output.sh:9-47,102-118` requires both model dirs and both notices with pinned SHA-256; `scripts/check-provenance.sh:53` requires the README to contain `zenz` and `CC BY-SA 4.0`; README.md:45-55,189-195 documents the models, `zenz_model` and the notices. `.#eval` bakes `FLUENTIM_EVAL_ASSETS_DIR = ${fluentim}/share/fluentim`, and the eval's zenz path loads `system.dict` and the zenz models from there (`nix/eval.nix:3`, `crates/eval/src/lib.rs:50-55`, `crates/eval/src/replay.rs:82-85`).
- **Source**: the files and lines named in the claim; `ls /nix/store/3aixs23jnb4wwnvg8sqmygpw2r58kk3d-fluentim-0.1.0/share/fluentim/{,licenses}` (shows both model dirs and `zenz.txt`, `zenz-small.txt`)
- **Confidence**: high
- **Why it matters here**: Removing zenz from the package is a coordinated change across `nix/package.nix`, the fcitx5 crate (`ZenzModel`/`select_model`/`zenz_model` key, unknown-key handling for existing config files), the addon message, `check-nix-output.sh`, `check-provenance.sh` and README — and it must come after E1's back-to-back measurement, because the eval's previous-default path reads the zenz models from `.#fluentim`. Removing `select_model` also removes the two-engines-at-once window flagged in the Risks/E6 (a Mitsume-only IME has no model switch unless one is added).

## Finding: `fluentim-runtime` is used only by the zenz path

- **Claim**: `fluentim-runtime` (own GPT-2 runtime) is called from `fluentim-rule`'s `Engine` (`Runtime::load`/`score`/`prompt`), from the fcitx5 crate's zenz model load (`crates/fcitx5/src/lib.rs:153`, `fluentim_runtime::Options::default()`) and from the eval's zenz path (`zenz_body` cold-prefill rescore, `cli::Options::runtime_options`); `MitsumeJudge` uses none of it.
- **Source**: `git grep -n fluentim_runtime crates/fcitx5 crates/rule crates/input` and `git grep -ln` over `crates/`; `crates/rule/src/engine.rs:5-11,34,232-240,302`, `crates/eval/src/lib.rs:297-321`, `crates/eval/src/cli.rs:489-491`, `crates/eval/src/mitsume_judge.rs`
- **Confidence**: medium
- **Why it matters here**: If zenz leaves the IME, the own runtime becomes eval-only (or dead) once the previous-default path is removed; whether to delete the crate in M008 or M009 is a scope choice the decider should make explicit (INTENT scope-out lists sweet-engine crate deletion for M009 but says nothing about `fluentim-runtime`). The grep found no use in `fluentim-input`; medium because only a textual search was run.

## Assigned questions — answers

- Does Mitsume carry left-context conditioning equivalent to the conversion-context judgment (measured on the E3 items), or must fluentim keep zenz for it — and if not needed, do the zenz models, their notices and the `zenz_model` setting leave the installed package in M008? → Yes, measured: on the 89 typable E3 items Mitsume with context scores 77/89 (86.52 %) against the previous default's 58/89 (65.17 %), with zero items where zenz is right and Mitsume wrong; Mitsume's context adds +6 items (zenz's +4), and Mitsume without context (71/89) still beats zenz with context. The conversion-context judgment therefore does not require zenz (sources: probe output above; mitsume-core `features.rs`, `lm_plan.rs`, `engine.rs`). The only remaining IME uses of zenz would be the homophone gap for `strong_nats` and the disagreement condition (defined against sweet-engine's draft, which SC5 deletes); `detect` is never requested by the IME. Options for the decider: (a) drop zenz entirely in M008 after E1's committed back-to-back reports — remove both model dirs, `zenz.txt`/`zenz-small.txt`, `ZenzModel`/`select_model`/the `zenz_model` key, and update `check-nix-output.sh`, `check-provenance.sh` and README, recording the homophone and disagreement conditions as dropped with measured effect (E4); (b) keep zenz-xsmall only for the homophone gap, which keeps a second model, its CC BY-SA notice, the own runtime and a model load in the IME solely for `strong_nats`; (c) drop zenz from the IME but keep the models built for `.#eval` until the old path is deleted. Whether the zenz removal belongs in M008 or is deferred is a decision, not settled by this evidence; INTENT SC4 lists the required notices without zenz and does not require zenz's removal.

## Dead ends

- Upstream README/docs for an accuracy claim about context — https://github.com/sizumita/mitsume-engine README only mentions left context for prefix-window promotion and "context KV prefill"; no published context-vs-no-context accuracy, so the measurement above is the only evidence.
- Distinguishing which Mitsume context path (LM prefix vs pruner vs style/bracket) causes each flip — not isolated; it would need patching mitsume-engine, which N9 forbids for the product and was not needed to answer the question.
- Latency of context use — not measured (host not confirmed quiet, LESSONS 005).
