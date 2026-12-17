# Gap Review — 1: project Verify

Reviewed HEAD: d14c39e68d52d4cc79cd8d089a867c9adfb7d0d4
Gap verdict: pass
Risk: project Verify
Waves checked: 1, 2

## Checked evidence

- **Check**: `set -o pipefail; out=$(nix build .#fluentim --no-link --print-out-paths) && bash scripts/check-nix-output.sh "$out" && ! test -e "$out/share/fluentim/licenses/sweet-ime.txt" && nix develop -c bash scripts/check-inference-libs.sh "$out" && mn=$(nix build .#mitsume-v1-nano --no-link --print-out-paths) && FLUENTIM_TEST_ASSETS="$out/share/fluentim" FLUENTIM_TEST_MITSUME="$mn" FLUENTIM_TEST_MITSUME_IME="$out/share/fluentim/mitsume-v1-nano" CARGO_NET_OFFLINE=true nix develop -c cargo test --workspace --locked && nix develop -c sh -c 'test -n "$FLUENTIM_TEST_DBUS_CONFIG"' && nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out" && nix develop -c bash scripts/tests/check-privacy-test.sh && nix develop -c bash scripts/check-privacy.sh && bash scripts/check-provenance.sh && grep -qx 'Copyright (c) 2026 YuSabo90002' LICENSE && ! test -e crates/engine && git diff --quiet 40de134 -- eval/baseline && s=$(grep -n -x '### sweet-ime' README.md | cut -d: -f1) && test -n "$s" && e=$(awk -v s="$s" 'NR>s && /^#/ {print NR; exit}' README.md) && test -n "$e" && test "$(awk -v s="$s" 'NR<s && /^## /{t=$0} END{print t}' README.md)" = '## 出典とライセンス' && sed -n "${s},$((e-1))p" README.md | grep -qF 'Copyright (c) 2026 Sweet IME contributors' && { git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline' || true; git grep -n -E '\bSweet[A-Z]|Converter::Sweet|SWEET' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline' || true; } | awk -F: -v s="$s" -v e="$e" '!($1=="README.md" && $2>=s && $2<e) {print; n++} END{exit (n>0)}' && ! grep -i -E '^name = ".*sweet' Cargo.lock && pk=$(nix eval --json .#packages.x86_64-linux --apply builtins.attrNames) && ! grep -qi sweet <<<"$pk" && ev=$(nix build .#eval --no-link --print-out-paths) && t=$(mktemp -d) && "$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > "$t/d.txt" && cmp "$t/d.txt" eval/baseline/m008-default-check.txt && grep -qx 'verdict: pass' "$t/d.txt" && unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt | grep -qx 'compare: identical' && a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && test -n "$a" && unshare -rn "$ev/bin/fluentim-eval" $a > "$t/s.txt" && cmp "$t/s.txt" eval/baseline/m008-mitsume-dev-sweep.txt`
- **Observed**: Exit 0; exact stdout and stderr are in the command/commit ledger entry.
- **Reference**: .project/build/verify-ledger.jsonl — d14c39e68d52d4cc79cd8d089a867c9adfb7d0d4, command above

## Finding

- **Found**: Project Verify passed at the reviewed commit.
- **Fix direction**: none
