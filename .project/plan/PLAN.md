# Plan — fluentim own-runtime (program M005, branch gsd-path/M005)

<!-- Written by the planner role. Executed wave-by-wave by /gsd-path-build. -->

Project verify: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && test ! -e crates/zenz && test ! -e crates/cli && ! grep -nE 'crates/(zenz|cli)' Cargo.toml && ! grep -nE '^name = "[^"]*(sweet-zenz|sweet-cli|candle|onnxruntime|llama|ggml|tract)' Cargo.lock crates/*/Cargo.toml && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && h=$(grep -E '^score-dump hash: [0-9a-f]{16}$' eval/baseline/own-x86_64-xsmall-reduced.txt) && grep -qx "$h" eval/baseline/own-aarch64-xsmall-reduced-qemu.txt && unshare -rn "$ev/bin/fluentim-eval" --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt | grep -qx 'verdict: not worse'`

## Config

- max_review_cycles: 3
- wave_budget: none
- review_panel: off
- finding_skeptics: off

## Wave 1 — risk burn-down: deterministic own runtime, seam and golden hash

Goal: prove that fluentim's own runtime (new crate `crates/runtime`, written from the model definition) scores the pinned zenz-v3.1 weights with bit-identical results across repeated runs, scalar and SIMD kernels, thread counts, warm cache and cold prefill, and x86_64 versus qemu-aarch64 — shown by the evaluation command's golden score-dump hash — while it sits behind the `Judge` seam beside sweet-zenz (still the default, N5) and a prompt past 1024 tokens is a hold. If the hash differs across ISAs with `libm`, the build stops and the plan is revised for the own polynomial `exp`/`tanh` fallback (SYNTHESIS § Determinism). Latency is not measured in this wave (build plan repair, owner ruling 「計画を直して測定は後で（推奨）」).
Review depth: full

## Wave 2 — speed-up and first latency measurement

Goal: the own runtime's x86_64 path (AVX2 and shared code; the NEON kernel is left as it is) becomes fast enough that its judgment p95 is not higher than the old scorer's, without changing a single score bit (golden hash `bfceb4f8fd0daa2f` unchanged; int8 weights with f32 activations, fixed reduction order, no FMA, `libm`, thread-count independence); one qemu-aarch64 run of the `smoke` subset then re-proves SC1's cross-ISA hash at HEAD, and then the old scorer's latency is re-measured and the own runtime's p95 measured back to back on the quiet host with the owner's Windows VM stopped (E5, N6). If the own p95 is still higher, the build stops for the owner (int8-activation step with its own recalibration is a plan revision, N4) before any switch-in work.
Review depth: full

## Wave 3 — switch-in: comparison, score delta and default flip

Goal: the evaluation command compares the own runtime against the committed baseline (quality) and the re-measured old latency (p95) and prints the score-delta distribution against sweet-zenz; only when the comparison says not worse does the default scorer become the own runtime in the evaluation command and the IME, with sweet-zenz still selectable. If any metric is worse, the task stops for the owner before the flip (E7, N4, N6).
Review depth: full

## Wave 4 — deletion and docs

Goal: sweet-zenz (with `ZenzReranker`, `generate`, the GGUF loader and `sweet-zenz-pack`) and `sweet-cli` are deleted, together with the scorer selection (eval `--runtime`, `FLUENTIM_RUNTIME`, the score-delta mode); the IME installed from the Nix package converts through the own runtime only, every check passes, and the two ruled doc fixes (DOCS-AUDIT queue #4, #5) land.
Review depth: full

## Surface contract

### evaluation command — T003

Criteria: SC1
Entry: `ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" [--model xsmall|small] [--subset full|reduced|smoke] [--threads <n>] [--kernel auto|scalar] [--latency-passes <n>] [--compare <file>]`, and on x86_64 `ea=$(nix build .#eval-aarch64 --no-link --print-out-paths) && unshare -rn "$ea/bin/fluentim-eval-aarch64" …` (qemu-aarch64 user emulation). Until T005 flips the default the own runtime needs `--runtime own`; after T006 the flag no longer exists and the own runtime is the only scorer.
States: empty — `--assets` pointing at a directory without the model files prints one stderr line naming the missing file and exits 1, nothing on stdout; loading — progress lines on stderr only; error — an unknown option (after T006 also `--runtime`) prints usage on stderr and exits 2, a `--compare` mismatch prints the differing lines and exits 1; success — stdout holds the report: header with `feature path: avx2|neon|scalar` and `runtime: own`, the quality sections, `length-bound holds: <n>` at the end of `== typing ==`, a `== golden ==` section (`score calls`, `too-long calls`, `score-dump hash`, `cold-prefill hash`), and `== latency ==` last when latency passes run.
Walkthrough:
1. Build `.#eval`; run `unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > a.txt` twice (`a.txt`, `b.txt`); the parts after the header are byte-identical.
2. In `a.txt`, `score-dump hash` equals `cold-prefill hash`, and `feature path: avx2` (on an AVX2 machine).
3. Run again with `--kernel scalar` and with `--threads 1`: each report prints the same `score-dump hash:` line, and the scalar run's header says `feature path: scalar`.
4. Build `.#eval-aarch64` and run `unshare -rn "$ea/bin/fluentim-eval-aarch64" --subset reduced --latency-passes 0` (about an hour or more under qemu), or read the committed `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` that T003's verified run produced: `feature path: neon`, `emulation: qemu-aarch64`, and the same `score-dump hash:` line as step 1.
5. `unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt` prints `compare: identical`; `… --bogus` prints usage and exits 2.

### fcitx5 IME — T006

Criteria: SC3
Entry: the fcitx5 input method `fluentim` from `nix build .#fluentim` (`lib/fcitx5/fluentim.so`), with the default configuration (no `config.txt`, no environment overrides).
States: empty — with the assets missing the addon prints `fluentim: system.dict not found` or `fluentim: zenz model not found` and keys pass through; loading — the model loads off the main loop, keys typed meanwhile wait in the preedit; error — a model that cannot be loaded leaves one stderr line and the current model in use; success — fcitx5's log has `fluentim: zenz model loaded from <out>/share/fluentim/zenz-v3.1-xsmall (runtime: own, kernel: <label>; system.dict: …)`, typing romaji shows the preedit with held parts in 〔 〕, and confident leading segments commit implicitly through the own runtime.
Walkthrough:
1. `out=$(nix build .#fluentim --no-link --print-out-paths)` and run `FLUENTIM_RUNTIME=sweet-zenz nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"`: the harness passes, and its check that the load line names `runtime: own` passes although the old selector is set (the variable is no longer read; sweet-zenz is deleted).
2. Install the package as the daily IME (README install section), restart fcitx5, and in an editor type `kyouhaiitenkidesune` and keep typing: the preedit shows 〔 〕 around held parts, leading segments commit without Enter, Enter commits the rest.
3. Check the fcitx5 log for the load line above with `runtime: own`; `config.txt` offers no scorer key (crates/fcitx5/tests/config_txt.rs unchanged).

## Intent coverage

| Criterion | Task | Acceptance |
|-----------|------|------------|
| SC1 | T003 | AC1 |
| SC2 | T005 | AC1 |
| SC3 | T006 | AC1 |
| SC4 | T006 | AC2 |
| SC5 | T001 | AC1 |

## Held-out checks

| Edge | Task | Test |
|------|------|------|
| E1 | T003 | crates/eval/tests/golden_bits.rs |
| E8 | T001 | crates/runtime/tests/length_bound.rs |
| E9 | T001 | crates/runtime/tests/tokenizer.rs |

## Dependency notes

- Build plan repair (recovery base 330e321, owner ruling 「計画を直して測定は後で（推奨）」): T001 and T002 are landed and unchanged. T003 keeps its id with the latency runs removed (file renamed from `T003-eval-golden-hash-latency.md`; its coder starts from the preserved work at `refs/gsd-preserve/T003-wip`). The speed-up and the latency measurement become the new T004 in a new wave 2; the old T004 (switch-in) is now T005 in wave 3 and the old T005 (deletion) is now T006 in wave 4. The landed T002's contract still says "`SweetZenz` until T004 sets it to `Own`"; read that as T005 (the same switch-in task, renumbered); the pending tasks' copies say T005.
- T002 → T001: T002 consumes the `fluentim_runtime` API (`Runtime::load`, `score`, `Scored`, `Family`, `Options`, `Kernel`, `prompt`) from T001's Interface contract, and both edit `Cargo.toml`/`Cargo.lock` (file overlap). A reviewer sees `crates/rule/Cargo.toml` gain the `fluentim-runtime` path dependency.
- T003 → T002: T003 consumes `ScorerKind`, `Engine::load_with`, `Engine::kernel`, the score log (`ScoreCall`) and `Response.length_bound` from T002's contract, and edits files T002 also edits (`crates/eval/tests/support/mod.rs`, `Cargo.lock`). T003 no longer lists `crates/runtime/src`: the preserved cross-ISA run already gave the same hash with `libm`, so no runtime fix is expected; a fresh mismatch stops for a plan change.
- T004 → T003: T004 runs the evaluation command's `--runtime own`, `--kernel` and `== golden ==` from T003 to prove the speed-up keeps `score-dump hash: bfceb4f8fd0daa2f` (the value in T003's committed `eval/baseline/own-x86_64-xsmall-reduced.txt`), and both edit `docs/evaluation.md` and `Cargo.lock`. T004 is its own wave because it isolates a plan-invalidating risk: if the runtime cannot reach the old p95 within the settled numerics, the build stops before any switch-in work.
- SC1 at HEAD after the speed-up (second build plan repair, recovery base ee20c04, owner ruling 「1回・小さくする形で直す」, reason 「よく考えたら、これから使わんaarch64のためにはやくできないか検証するの無駄すぎるからなあ」; aarch64 leaves the program after M005 ships, M005 SC1 unchanged): T004 speeds up the x86_64 path only and leaves the NEON kernel code untouched. T004 `supersedes: [T003]` (they share `Cargo.lock` and `docs/evaluation.md`), so T003's Verify with its 2 h 29 min qemu reduced run is retired and does not run at the T004, T005 or T006 landings. T004's Verify replaces it: T003's x86_64 checks (eval tests incl. E1 `golden_bits.rs`, reduced hash `bfceb4f8fd0daa2f` with auto/scalar × threads 1/8 and warm = cold, `--compare` of the own and sweet-zenz reduced baselines, `runtime: own`, `length-bound holds:`, `== golden ==`, docs) plus one qemu-aarch64 run of the existing `smoke` subset whose `score-dump hash:` must equal the x86_64 smoke hash (`1fcb198368c457a5` at ee20c04, auto/scalar × threads 1/8, warm = cold); T004 produces and commits `eval/baseline/own-x86_64-xsmall-smoke.txt` and `eval/baseline/own-aarch64-xsmall-smoke-qemu.txt`. The smoke subset has 763 score calls against 2160 for `reduced` (57 s against 3 min 46 s on x86_64), so the qemu run is estimated at about 35–55 min before the speed-up and less after it. T001's Verify still runs at T004's landing (shared `crates/runtime/src`). T004's Verify runs again at T005's landing (shared `docs/evaluation.md`; T005 does not supersede T004), so the smoke qemu check runs at most twice; T006 supersedes T004 and checks the committed smoke reports without a qemu run.
- T005 → T004: T005 reads the committed `eval/baseline/own-x86_64-xsmall.txt` and `eval/baseline/x86_64-xsmall-remeasured.txt` that T004 measured, and edits `docs/evaluation.md`. T005 → T003: it extends the eval CLI/report files T003 changed (`cli.rs`, `lib.rs`, `main.rs`, `compare.rs`, `crates/eval/tests/golden.rs`), and flips `ScorerKind::DEFAULT` that T002 defined (`crates/rule/src/engine.rs`).
- T006 → T005: T006 deletes what T005's comparison needed (sweet-zenz and the score-delta mode) and must land after T005 has shown the comparison not worse and flipped the default (E7 ordering; prerequisite effect: `ScorerKind::DEFAULT == Own` and `eval/baseline/own-xsmall-score-delta.txt` committed). File overlap with T002–T005 throughout.
- T006 `supersedes: [T002, T003, T004, T005]`: INTENT E7 requires the scorer selection (`FLUENTIM_RUNTIME`, eval `--runtime`) and the old scorer to be deleted in this milestone; those tasks' Verifies run `--runtime`, `FLUENTIM_RUNTIME=own` or sweet-zenz comparisons that cannot pass afterwards. T006 shares `Cargo.lock` and `docs/evaluation.md` with T004. T006's Verify checks the replacement behaviour for all their files (workspace tests with assets including the runtime's determinism tests, D-Bus harness, own reduced and smoke baseline compares, the committed x86_64 and qemu-aarch64 smoke hashes equal, golden hash against the committed aarch64 reduced hash, `--against` verdict over T004's latency reports).
- Every wave is a single chain because each step consumes the previous step's landed code; no same-wave parallelism is possible without splitting the runtime seam across tasks that would share files.
- DOCS-AUDIT queue #4 (README small-model size, fix-doc) and #5 (docs/evaluation.md reading-sample description, fix-doc) are absorbed into T006; #1–#2 stay `planned: no` (M009).
- Latency: the old-scorer re-measure (E5) and the own runtime's first p95 are taken by T004 back to back on a quiet host after the speed-up and after the owner stops the unrelated Windows VM (T004 stops with NEEDS-ORCHESTRATOR to ask). T005 reuses those committed reports and needs no new latency run. T004 measures only xsmall (the switch is decided on xsmall; the small model's report in T005 has no latency passes).
