# Gap Review — 1: project Verify

Reviewed HEAD: 772fef448f9f4ea3c30355103f6b695066390c55
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2, 3, 4, 5

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && nix develop -c bash scripts/check-inference-libs.sh "$out" && ed=$(nix build .#mitsume-english-dat --no-link --print-out-paths) && nix build .#mitsume-english-dat --rebuild --no-link && cmp "$ed/english.dat" "$out/share/fluentim/mitsume-v1-nano/english.dat" && grep -qx 'english.dat in the IME: unused' docs/m008-mitsume.md && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && ! git grep -nE 'sweet_engine::.*(Conversion|Converter|Dictionary|lattice|dict)' -- crates ':!crates/engine' && ! git grep -nE 'sweet[-_]dictc|crates/dictc' -- crates Cargo.toml nix flake.nix ':!crates/engine' && ! test -e crates/dictc && ! test -e crates/runtime && ! git grep -nE '(compounds|cost_adjustments|vrchat|tech_terms|net_slang|emoji)\.tsv|eval/(everyday|newwords)\.tsv' -- crates nix flake.nix ':!crates/engine' | grep -vE '^[^:]+:[0-9]+:[[:space:]]*(//|#|\*)' && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && grep -qx 'verdict: pass' "$t/d.txt" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$a" && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt && for n in homophones disagreement unknown_word reselected strong_nats numbers english-spellings long-vowels release-phrases greeting-phrases casual-phrases katakana katakana-names width special.rs compounds.tsv cost_adjustments.tsv vrchat.tsv tech_terms.tsv net_slang.tsv emoji.tsv eval/everyday.tsv eval/newwords.tsv; do grep -qF -- "- $n: carried — " docs/m008-mitsume.md || grep -qF -- "- $n: dropped — " docs/m008-mitsume.md || exit 1; done`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — 772fef448f9f4ea3c30355103f6b695066390c55, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
