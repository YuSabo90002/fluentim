# Gap Review — 1: project Verify

Reviewed HEAD: 6940c6969c614b281a753c768aaa76badb460d37
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2, 3

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && test -z "$(git diff --name-only --diff-filter=MDRT f83a394 -- eval/baseline)" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && if test -e eval/calibration/m010-default-check.txt; then { "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-mitsume.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/calibration/m010-ime-marginal.txt > "$t/m.txt" || true; } && cmp "$t/m.txt" eval/calibration/m010-default-check.txt; fi && grep -Eq '^chosen: level [0-9.]+ rho ' eval/calibration/m010-marginal-params.txt && grep -Eq '^better: (marginal|margin) ' eval/calibration/m010-marginal-curves.txt && grep -Eqx 'default judgment: (marginal|margin)' docs/m010-marginal.md`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — 6940c6969c614b281a753c768aaa76badb460d37, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
