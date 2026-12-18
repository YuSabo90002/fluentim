# Gap Review — 1: project Verify

Reviewed HEAD: ff9694731c3e0c15cf67aea0bf1fc1a37059585c
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `set -o pipefail; t=$(mktemp -d) && w=$(nix build .#parity-probe-windows --no-link --print-out-paths) && bash scripts/check-windows-output.sh "$w" && bash scripts/tests/check-windows-output-test.sh "$w" && bash scripts/tests/windows-floor-guard-test.sh && bash scripts/tests/parity-compare-test.sh && bash scripts/tests/parity-format-test.sh && bash scripts/tests/vm-preflight-test.sh && out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && { nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" > "$t/harness.txt" 2>&1; cat "$t/harness.txt"; grep -qx 'ALL PASSED' "$t/harness.txt"; } && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — ff9694731c3e0c15cf67aea0bf1fc1a37059585c, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
