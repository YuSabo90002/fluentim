# Synthesis — M009 frontend-licence-flip (no sweet-ime code, naming or notice remains)

<!-- Milestone mode: Settled-only, written by /gsd-path-plan from the program
     SYNTHESIS.md, CHARTER.md (with Corrections through 2026-12-17), ROADMAP.md
     M009 (re-slice approved 2026-12-17, checkpoint 3661759) and INTENT.md. No
     new decisions; research and decide were skipped because M009 lists no
     open questions. -->

## Settled

- Program authority — CHARTER.md Corrections 2026-12-12 (aarch64 removed), 2026-12-13, 2026-12-14, 2026-12-15, 2026-12-16 (Mitsume embedded in the IME) and 2026-12-17 (`':!eval/baseline'` added to program SC1) outrank program SYNTHESIS.md where they conflict (CHARTER.md § Corrections)
- Hardware — CPU only, x86_64-linux only; no aarch64 build, run or check (CHARTER.md § Corrections 2026-12-12)
- External inference libraries — vetoed everywhere except the pinned mitsume-engine (mitsume-core, mitsume-ggml with its ggml) in the evaluation and the IME's installed run-time path; `scripts/check-inference-libs.sh` stays the check (CHARTER.md § Corrections 2026-12-15, 2026-12-16; INTENT.md SC5)
- Program SC1 — `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project' ':!eval/baseline'` prints only lines in README.md's `### sweet-ime` subsection under `## 出典とライセンス`; plus the symbol grep `\bSweet[A-Z]|Converter::Sweet|SWEET` over the same space, `crates/engine` absent, no `sweet` Cargo member/package or Nix attribute (CHARTER.md program SC1 and § Corrections 2026-12-17; ROADMAP.md M009 SC1; INTENT.md SC1, E1–E4, C1, C3, C11)
- Own code, not copied — no replacement copies sweet-ime or sweet-engine source; `paths` is rewritten in `fluentim-paths` from its XDG definition (program SYNTHESIS.md § For the planner, SC1; INTENT.md Scope in)
- Names — crate `fluentim-fcitx5`, library `libfluentim_fcitx5.a`, C ABI prefix `fluentim_`, header `cpp/fluentim.h`, types `FluentimContext` etc., environment variable `FLUENTIM_TEST_DBUS_CONFIG`, `Converter::Sweet` → `Converter::Previous` with values 2.7 / 1.39 (INTENT.md C2, C6, E6)
- Per-user paths — `config.txt` at `$XDG_CONFIG_HOME/fluentim/config.txt` (default `~/.config/fluentim/config.txt`), data at `$XDG_DATA_HOME/fluentim`, input log at `$XDG_STATE_HOME/fluentim/log` (default `~/.local/state/fluentim/log`) — unchanged and pinned by a test; `romaji.tsv` read/write and `zenz_file` deleted (INTENT.md SC3, E7, C5, C12)
- Removed-key compatibility — `converter = sweet` and `zenz_model` keep loading with one warning per key (INTENT.md E8, C7)
- Behaviour-neutral — evaluation output apart from latency byte-identical to M008 (`--compare eval/baseline/m008-mitsume-reduced.txt` identical, dev sweep reproduced, `--default-check` output equals `m008-default-check.txt`); no quiet-host session; no committed report edited (ROADMAP.md M009 Scope out; INTENT.md SC2, E5, C3, C9)
- Licences — LICENSE MIT `Copyright (c) 2026 YuSabo90002`; installed `licenses/sweet-ime.txt` dropped; the other eight notices stay; upstream MIT notice in README's history section (INTENT.md SC4, N1, C4)
- Gate scripts — `scripts/check-provenance.sh`, `scripts/check-nix-output.sh`, `scripts/check-privacy.sh` (and `scripts/tests/check-privacy-test.sh`, `scripts/privacy-tsv-allowlist.tsv`) rewritten with the licence change; no privacy rule loosened beyond the `fluentim-paths` allowance (INTENT.md N4; ROADMAP.md M009 Risks)
- Privacy — `scripts/check-privacy.sh` keeps passing; task Verifies use `CHECK_PRIVACY_SCOPE=generated`, the strict tree check runs in the project Verify against a tree that tracks `.project/` (program SYNTHESIS.md § Settled Privacy; LESSONS.md 001, 006)
- Data — `eval/everyday.tsv` and `eval/newwords.tsv` deleted (DOCS-AUDIT #1, #2; INTENT.md C10); no third-party data rebuilt (CHARTER.md vetoes)
- Docs — README and docs updated; DOCS-AUDIT fix-doc #12–#22; walkthrough steps 3 and 6 (side-by-side sweet-ime) deleted; README line 7's sweet-ime sentence moved into the history section (INTENT.md C1, C8)
- Integration — `direct` onto `main` of github.com/YuSabo90002/fluentim (CHARTER.md § Constraints)

## For the planner

- **Walking skeleton**: the renamed frontend end to end — `fluentim-fcitx5` crate, `libfluentim_fcitx5.a`, `fluentim_*` C ABI and `cpp/fluentim.h` linked by the CMake/C++ addon, built by `.#fluentim`, loaded by the D-Bus harness with `FLUENTIM_TEST_DBUS_CONFIG`, with `paths` served by `fluentim-paths` — then delete `crates/engine` and flip LICENSE/notices/checks/docs.
- **Wave-1 blockers**: a C ABI or library rename that CMake or C++ misses fails the addon load silently (ROADMAP.md Risks) — the harness load line must prove the renamed addon loads; the rename must not change any byte of the evaluation output (crate/type names printed in reports?).
- **Pitfalls → tasks**: grep every test, script, allowlist, template, Nix file and doc for each old name and path at plan time and declare them in the owning task's files (LESSONS 005); `check-privacy-test.sh` writes fixtures into `crates/engine/src/`; `privacy-tsv-allowlist.tsv` rows name engine files; `fst`/`memmap2` become unused when the engine goes; `check-provenance.sh` requires the sweet-ime import, LICENSE line and README word — rewrite it in the same task as LICENSE and README; renamed and new files need `git add -N` before Nix sees them.
