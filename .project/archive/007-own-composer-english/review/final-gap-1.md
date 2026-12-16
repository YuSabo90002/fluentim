# Gap Review — 1: project Verify

Reviewed HEAD: c0e61080ed8eae533c38566dbc368aad9809bbfe
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/check-ime-free.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! grep -nE '^name = "[^"]*(candle|onnxruntime|llama|tract)' Cargo.lock && ! grep -rn 'sweet_engine' crates/input crates/eval --include='*.rs' && ! grep -nE '^[[:space:]]*sweet-engine[[:space:]]*=' crates/input/Cargo.toml crates/eval/Cargo.toml && git show 85b2180:crates/engine/src/english_words.txt | cmp - crates/input/src/english_words.txt && ! test -e crates/engine/src/english_words.txt && grep -Eqx 'total: round-trip differs 0, reading differs 0, class differs [0-9]+, start differs [0-9]+, unexplained 0' eval/baseline/composer-equality.txt && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt | grep -qx 'compare: identical' && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt > "$t/v.txt" && cmp "$t/v.txt" eval/baseline/mitsume-v1-nano-versus.txt && "$ev/bin/fluentim-eval" --composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt > "$t/c.txt" && cmp "$t/c.txt" eval/baseline/own-x86_64-xsmall-m007-check.txt && grep -qx 'verdict: pass' "$t/c.txt"`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — c0e61080ed8eae533c38566dbc368aad9809bbfe, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
