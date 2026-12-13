# Gap Review — 1: project Verify

Reviewed HEAD: f4ba8d88e32e4999927457b73d4bca2a26bda4a4
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2, 3, 4

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && FLUENTIM_TEST_ASSETS="$out/share/fluentim" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && test ! -e crates/zenz && test ! -e crates/cli && ! grep -nE 'crates/(zenz|cli)' Cargo.toml && ! grep -nE '^name = "[^"]*(sweet-zenz|sweet-cli|candle|onnxruntime|llama|ggml|tract)' Cargo.lock crates/*/Cargo.toml && ev=$(nix build .#eval --no-link --print-out-paths) && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt | grep -qx 'compare: identical' && h=$(grep -E '^score-dump hash: [0-9a-f]{16}$' eval/baseline/own-x86_64-xsmall-reduced.txt) && grep -qx "$h" eval/baseline/own-aarch64-xsmall-reduced-qemu.txt && unshare -rn "$ev/bin/fluentim-eval" --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt | grep -qx 'verdict: not worse'`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — f4ba8d88e32e4999927457b73d4bca2a26bda4a4, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
