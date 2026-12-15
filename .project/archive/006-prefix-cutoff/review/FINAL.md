# Final Review — fluentim M006 prefix-cutoff (Mitsume measurement and cut-off core)

Reviewed HEAD: 2d3e4ae3e514252ab5447ae67b0d39b97411b301
Overall verdict: pass

## Success criteria

### SC1 — The evaluation command, run offline from the repository with networking disabled, builds the pinned mitsume-engine and loads the pinned mitsume-v1-nano files whose hashes match the Nix pins, and a second run on the same machine with the same arguments (Mitsume's quality pass at 1 thread) prints byte-identical non-latency sections for both engines.

- **Verdict**: met
- **Surface**: evaluation command
- **Check**: `Surface contract walkthrough (evaluation command) in the sidecar at 2d3e4ae: (1) ev=$(nix build .#eval --no-link --print-out-paths) -> /nix/store/91mi9p9wgwb6mnpzs8b9y16z2pwkxwwv-fluentim-eval-0.1.0; unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 0 > a.txt, same again > b.txt; cmp a.txt b.txt; header pins vs nix/mitsume.nix; sha256sum of the loaded bundle files vs nix/mitsume.nix modelHashes. (2) inspect a.txt lines. (3) unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt and --compare eval/baseline/own-x86_64-xsmall-reduced.txt. (4) --engine bogus; --engine mitsume --mitsume-assets <empty dir>`
- **Observed**: (1) both offline runs exit 0 (about 4 s each); `cmp a.txt b.txt` equal (whole file, header included; no latency section with 0 passes). Header: `runtime: mitsume`, `model: mitsume-v1-nano`, `mitsume engine: 2eb502377e1b4fcb04fdd3fa20f801dca2b86772` = `engineRev`, `mitsume model revision: 439969321d08f1a198bb0ce77cb933d98b35bd3f` = `modelRev` in nix/mitsume.nix; `feature path: avx+avx2+f16c+fma`. stderr `opening Mitsume (/nix/store/zyl35nlsx8baic1gg8vqzgzcdk5lrqdn-mitsume-v1-nano-4399693) at 1 thread`; sha256 of its config.json 4eb058eb…, vocab.json 14cc2904…, lexicon.dict d4bc2913…, model.safetensors 1033a602… all equal the pinned `modelHashes`. E1: quality pass 1 thread. E2/N1: runs inside `unshare -rn` (no network) succeed; all Mitsume inputs are fixed-output fetches (fetchgit engineHash, fetchurl sha256). (2) `== mitsume ==` has `convert calls: 714`, `english.dat: not used`, `quality threads: 1`, `result hash: 0dfff88400b45175` (16 hex); `== conversion ==` and `== distributions ==` keys equal the zenz reduced report's; `== typing ==` equals zenz's lines except `length-bound holds:`, which the T003 contract and docs/evaluation.md:150 exclude for Mitsume. (3) offline `--compare` prints `compare: identical` for mitsume-v1-nano-x86_64.txt (full, 89 s) and own-x86_64-xsmall-reduced.txt (zenz, 34 s) — both engines' non-latency sections repeat byte for byte. (4) `--engine bogus`: usage line on stderr, empty stdout, exit 2; empty `--mitsume-assets` dir: `error: Mitsume bundle … lacks config.json`, empty stdout, exit 1. Project Verify (gap 1, pass) independently ran both offline `--compare` checks.
- **Reference**: nix/mitsume.nix:22-33; eval/baseline/mitsume-v1-nano-x86_64.txt; eval/baseline/own-x86_64-xsmall-reduced.txt; docs/evaluation.md:150; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none

### SC2 — The committed comparison report produced by the evaluation command shows, for mitsume-v1-nano and zenz-v3.1-xsmall on the same machine, AJIMEE-Bench accuracy, Mozc regression accuracy, UD GSD replay wrong-commit rate, hold rate and keystrokes until flush, judgment latency p50/p95 and resident memory; Mitsume's replay operating point is the one stated in Edge coverage E3.

- **Verdict**: met
- **Check**: `read eval/baseline/mitsume-v1-nano-versus.txt, mitsume-v1-nano-x86_64.txt, own-x86_64-xsmall.txt, mitsume-v1-nano-dev-sweep.txt, own-x86_64-xsmall-dev-m006.txt; project Verify cmp of a fresh --versus output with the committed versus file`
- **Observed**: versus report lists ajimee exact match 90.76% vs 73.37%, mozc oss/regression/total accuracy (regression 78.16% vs 72.41%), wrong-commit rate 1.81% vs 6.83%, hold rate 71.64% vs 72.62%, keystrokes until flush mean 16.040 vs 34.425, judgment p50 3.25 vs 12.94 ms, p95 16.55 vs 60.46 ms, peak resident memory 308 vs 865 MiB; both inputs carry `machine: AMD Ryzen 7 9800X3D 8-Core Processor`, `--subset full --seed 20261211`. Values match the underlying reports (e.g. `ajimee exact match: 167/184 (90.76%)` vs `135/184 (73.37%)`). E3: zenz dev hold rate 69.39% (own-x86_64-xsmall-dev-m006.txt, `--typing-split dev`, 2.7/1.39); dev sweep `chosen: threshold-nats 2.0 (dev hold rate 63.82% <= zenz dev hold rate 69.39%)`, next grid point 2.25 infeasible (70.41%); Mitsume test report `args: --engine mitsume … --threshold-nats 2.0` with hold 3 (no `--hold`), gap judge. Project Verify reproduced the versus output byte-identical (`cmp` passed).
- **Reference**: eval/baseline/mitsume-v1-nano-versus.txt; eval/baseline/mitsume-v1-nano-dev-sweep.txt; docs/m006-mitsume.md「Mitsume と zenz の比べ」「Mitsume の打鍵の再生の動作点」
- **Finding**: none
- **Fix direction**: none

### SC3 — The evaluation command prints risk-coverage curves on the UD GSD replay for the per-segment marginal confidence, the top-1/top-2 score gap and today's margin, and the committed report states which separates correct from wrong flushes better.

- **Verdict**: met
- **Check**: `read == curves == in eval/baseline/mitsume-v1-nano-curves.txt and own-x86_64-xsmall-curves.txt; project Verify ledger stdout for crates/eval/tests/cutoff_marginal.rs (E5, E6); docs/m006-mitsume.md 結論`
- **Observed**: `margin` (zenz), `gap` and `marginal` (Mitsume) lines per threshold with hold rate / wrong-commit rate / keystrokes / implicit flushes; run-threshold lines equal the main sections (gap 2.0: 71.64%/1.81%; margin 2.7: 72.62%/6.83%). E5 (held-out): every `marginal` line prints the unmatched count (e.g. `marginal 0.5: … unmatched 0/112306`), and the held-out test `cutoff_marginal.rs::e5_unmatched_segment_gets_zero_and_is_counted ... ok` in the project Verify ledger at 2d3e4ae. E6 (held-out): `cutoff_marginal.rs::e6_spans_are_char_indices ... ok` in the same ledger entry. Report states the rule (W(H) = min wrong-commit rate over points with hold ≤ H) and the conclusion: `gap` separates best at every H (72.62%: 1.81% vs marginal 2.72% vs margin 6.78%), marginal worse than gap, with the engine-confound caveat for margin.
- **Reference**: eval/baseline/mitsume-v1-nano-curves.txt:100-133; eval/baseline/own-x86_64-xsmall-curves.txt:98-; crates/eval/tests/cutoff_marginal.rs:36,92; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry, commit 2d3e4ae); docs/m006-mitsume.md「切りはなしの確信度の曲線」
- **Finding**: none
- **Fix direction**: none

### SC4 — The evaluation command prints hold rate, keystrokes until flush and wrong-commit rate for `hold` = 1, 2 and 3 on the current engine at the shipped thresholds (2.7 / 1.39), and the committed report states how much the fixed rule drives flushing.

- **Verdict**: met
- **Check**: `read eval/baseline/own-x86_64-xsmall-hold1.txt, -hold2.txt, own-x86_64-xsmall.txt, own-x86_64-xsmall-hold-sweep.txt; docs/m006-mitsume.md「hold」`
- **Observed**: E7: args `--model xsmall --subset full … --activations int8 --threshold-nats 2.7 --strong-nats 1.39 --hold 1` / `--hold 2`, hold 3 = committed M005 report (same args, latency passes 3), UD GSD test split. hold 1: wrong 7.02%, hold 61.76%, keystrokes mean 16.911; hold 2: 7.24%, 67.91%, 25.565; hold 3: 6.83%, 72.62%, 34.425. Report states keystrokes drop 8.6–8.9 per hold step (45–46× the 3.0→2.5 threshold effect), hold rate 10.86 pt vs 2.13 pt, and that the fixed rule decides most flush placement.
- **Reference**: eval/baseline/own-x86_64-xsmall-hold-sweep.txt; docs/m006-mitsume.md「決まった規則がどれだけ流れ方を決めているか」
- **Finding**: none
- **Fix direction**: none

### SC5 — The committed outcome report states for each metric whether mitsume-v1-nano is not worse than zenz-v3.1-xsmall (rule in Edge coverage E4), states the source of every number (measured by the command, or author-published), and names the evidence the M008 NEEDS-USER ruling needs (engine latency, memory, determinism, marginal exposure).

- **Verdict**: met
- **Check**: `read docs/m006-mitsume.md against eval/baseline/mitsume-v1-nano-versus.txt and the source reports; judge prohibition N3`
- **Observed**: Result table has every SC2 metric (ajimee, mozc oss/regression/total, wrong-commit, hold, keystrokes, p50, p95, memory) with `not worse: yes` per E4 zero tolerance at the reported precision, and a 出典 column naming the measured files; all values match the versus file. N3 (judgment): author-published numbers (90.0 % AJIMEE, 76.43 % AJIMEE v2, p50 8.1 ms) are in a separate 「作者の公表値（測った数ではありません）」 table, labelled 作者の公表値 and excluded from comparison; reused zenz M005 numbers are labelled with their source and date; every SC2 metric appears with its verdict — no metric is unfavourable to Mitsume, so none could be omitted, and the doc states that marginal underperformed gap (an unfavourable prototype result) plainly. N3 satisfied. M008 evidence table covers engine latency, memory, determinism and marginal exposure (attn_marginal used; fused_marginals noted), each with measured vs not-measured columns.
- **Reference**: docs/m006-mitsume.md「結果」「作者の公表値」「M008 に要る証拠」; eval/baseline/mitsume-v1-nano-versus.txt
- **Finding**: none
- **Fix direction**: none

### SC6 — In the fcitx5 IME installed from the Nix package, typing with the default configuration behaves as before and the D-Bus harness passes; the installed package and the addon link no mitsume or ggml library or symbol (absence check in Edge coverage E9), and workspace tests, the Nix output, privacy and provenance checks pass.

- **Verdict**: met
- **Surface**: fcitx5 IME
- **Check**: `Surface contract walkthrough (fcitx5 IME) in the sidecar: (1) out=$(nix build .#fluentim --no-link --print-out-paths) -> /nix/store/23b8vmklh25lp3xii8b40g48mkcsxa7b-fluentim-0.1.0; nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" (re-run here; also in project Verify). (2) nix develop -c bash scripts/check-ime-free.sh "$out". (3) Interactive install as the daily IME and typing kyouhaiitenkidesune not performed (agent has no interactive desktop session); the D-Bus harness, which drives the installed addon in a real fcitx5 with the default configuration over D-Bus, stands in for it.`
- **Observed**: (1) sidecar re-run of the D-Bus harness against the installed package with the default configuration: exit 0, `ALL PASSED`, 218 `ok` checks and 0 failures (romaji typing, preedit with held parts, implicit/explicit commits, candidates, Ctrl+J, English + Space, IME off/on, former-name config untouched; `keystroke -> last preedit update over 1152 keys: median 0 ms, p95 34 ms`). (2) `check-ime-free: ok` — zero case-insensitive mitsume/ggml matches in `nix-store -qR`, `cargo tree -p sweet-fcitx5 -e normal`, and `nm -D`/`nm` of fluentim.so (E9; N2 holds). Project Verify ledger at 2d3e4ae (exit 0): `check-nix-output: ok`, `cargo test --workspace --locked` with FLUENTIM_TEST_ASSETS all `test result: ok`, D-Bus harness passed (`keystroke -> last preedit update over 1152 keys: median 0 ms, p95 31 ms`), `check-ime-free: ok`, `check-privacy-test: 55 件すべて期待どおり`, `check-privacy: すべて ok`, `check-provenance: ok`. No task changed IME defaults (PLAN "No default switch"). (3) Not performed interactively; judged met on the harness as the automated equivalent of typing with the default configuration.
- **Reference**: crates/fcitx5/tests/run-dbus-harness.sh; scripts/check-ime-free.sh; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md; /home/yuta/Documents/fluentim/.project/build/verify-ledger.jsonl (last entry)
- **Finding**: none
- **Fix direction**: none

### SC7 — `nix flake show` lists no aarch64-linux output and no `eval-aarch64` package or app, no tracked aarch64 baseline file remains, and README.md and docs/ name no aarch64 or qemu command (absence check in Edge coverage E10).

- **Verdict**: met
- **Check**: `nix flake show 2>&1 | grep -ciE 'aarch64|qemu'; git ls-files eval/baseline | grep -ciE 'aarch64|qemu'; grep -rniE 'aarch64|qemu' README.md docs/ | wc -l`
- **Observed**: 0, 0, 0 (E10 search space fully clean); flake show lists only x86_64-linux systems (apps.x86_64-linux.eval, devShells.x86_64-linux.default, …). Project Verify ran the same three absence checks and passed.
- **Reference**: flake.nix; /home/yuta/Documents/fluentim/.project/review/final-gap-1.md
- **Finding**: none
- **Fix direction**: none
