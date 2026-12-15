# Gap Review — 1: project Verify

Reviewed HEAD: 2d3e4ae3e514252ab5447ae67b0d39b97411b301
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2, 3

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/check-ime-free.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! grep -nE '^name = "[^"]*(candle|onnxruntime|llama|tract)' Cargo.lock && fs=$(nix flake show 2>&1) && ! grep -qiE 'aarch64|qemu' <<<"$fs" && test -z "$(git ls-files eval/baseline | grep -iE 'aarch64|qemu')" && ! grep -rqiE 'aarch64|qemu' README.md docs/ && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt | grep -qx 'compare: identical' && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt > "$t/v.txt" && cmp "$t/v.txt" eval/baseline/mitsume-v1-nano-versus.txt`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — 2d3e4ae3e514252ab5447ae67b0d39b97411b301, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
