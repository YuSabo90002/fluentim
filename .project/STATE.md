---
pipeline: gsd-path/v2
project: fluentim
milestone: marginal-cutoff
phase: shipped
                    # inspect only for brownfield; greenfield starts at define
                    # roadmap only in program flow (CHARTER.md exists)
status: done
branch: gsd-path/M010
                    # the router rebinds before any next-milestone file change
                    # the bound branch is never main; ship integrates it there
archive: .project/archive/010-marginal-cutoff
integration_default: direct
integration: direct
integration_source: default
default_branch: main # origin default branch; initialization records it once, nothing changes it
---

# Project State

One file, always current. The router reads this first; every phase updates
it on completion. If this file and the artifacts disagree, the artifacts win
— fix this file.

## Log

<!-- append one line per transition: date, phase, event -->
- 2026-12-04 — inspect — project initialized
- 2026-12-04 — inspect — router bound initial milestone
- 2026-12-04 — inspect — inspection artifacts passed
- 2026-12-04 — define — definition started
- 2026-12-04 — define — milestone intent approved
- 2026-12-04 — plan — planning started
- 2026-12-04 — plan — plan approved
- 2026-12-04 — build — build started
- 2026-12-04 — ship — build done; final review pending
- 2026-12-04 — ship — project Verify failed at 96125fc: check-privacy index check rejects tracked .project/build/verify-ledger.jsonl
- 2026-12-04 — plan — patch plan reopened
- 2026-12-04 — plan — patch plan approved
- 2026-12-04 — build — build started
- 2026-12-04 — ship — build done; final review pending
- 2026-12-04 — ship — final gate passed; shipping approval pending
- 2026-12-04 — shipped — archive preflight passed; shipment recorded
- 2026-12-04 — inspect — next milestone bound: gsd-path/M002 at base bede7d6810c15df0985d744bcd886ed2afa8f382; previous M001 archive .project/archive/001-rename-to-fluentim, ship 7441940, integration bede7d6810c15df0985d744bcd886ed2afa8f382
- 2026-12-04 — inspect — inspection artifacts passed
- 2026-12-04 — define — definition started
- 2026-12-04 — define — milestone intent approved
- 2026-12-04 — plan — planning started
- 2026-12-04 — plan — plan approved
- 2026-12-04 — build — build started
- 2026-12-04 — ship — build done; final review pending
- 2026-12-04 — ship — final gate passed; shipping approval pending
- 2026-12-04 — shipped — archive preflight passed; shipment recorded
- 2026-12-04 — inspect — next milestone bound: gsd-path/M003 at base 08441d362f1e1f6bd188b9cdd5ab9aad65920686; previous M002 archive .project/archive/002-fix-archived-ledger-privacy-check, ship 64e036b, integration 08441d3
- 2026-12-04 — inspect — inspection artifacts passed
- 2026-12-04 — define — definition started
- 2026-12-04 — define — milestone intent approved
- 2026-12-04 — plan — planning started
- 2026-12-04 — plan — plan approved
- 2026-12-04 — build — build started
- 2026-12-05 — ship — build done; final review pending
- 2026-12-05 — ship — final gate passed; shipping approval pending
- 2026-12-05 — shipped — archive preflight passed; shipment recorded
- 2026-12-05 — inspect — next milestone bound: gsd-path/M004 at base 256218083dbd0e742203af78133dd744c91d9b61; previous M003 archive .project/archive/003-pending-display-brackets, ship e49daf9, integration 2562180
- 2026-12-05 — inspect — inspection artifacts passed
- 2026-12-05 — define — definition started
- 2026-12-11 — define — program charter approved
- 2026-12-11 — research — research started
- 2026-12-11 — research — research complete: .project/research/RESEARCH.md; dispatched domain, stack, pitfalls, similar, capability-map; skipped none; 5 questions
- 2026-12-11 — decide — decision synthesis started
- 2026-12-11 — decide — program synthesis validated: .project/SYNTHESIS.md (18 decisions, 4 user rulings)
- 2026-12-11 — roadmap — roadmap started
- 2026-12-11 — roadmap — program roadmap approved
- 2026-12-11 — define — definition started
- 2026-12-11 — define — milestone intent approved
- 2026-12-11 — plan — planning started
- 2026-12-11 — plan — plan approved
- 2026-12-11 — build — build started
- 2026-12-11 — build — build blocked: owner ruling "待ち時間の節へ移す" moves resident memory out of the byte-identical sections (INTENT SC1 correction needed)
- 2026-12-11 — define — build intent corrections requested
- 2026-12-11 — define — build recovery: {"base": "322afabc4e570c6f103ca91044cc29a22f8c2c4f", "branch": "gsd-path/M004", "kind": "define", "source": "build"}
- 2026-12-11 — define — milestone intent approved
- 2026-12-11 — plan — planning started
- 2026-12-11 — plan — plan approved
- 2026-12-11 — build — build started
- 2026-12-12 — ship — build done; final review pending
- 2026-12-12 — ship — final gate passed; shipping approval pending
- 2026-12-12 — ship — owner ruling 「番号を +3 して出荷を続ける」: ROADMAP ids renumbered M001–M008 → M004–M011 to match bound branch numbers
- 2026-12-12 — shipped — archive preflight passed; shipment recorded
- 2026-12-12 — inspect — next milestone bound: gsd-path/M005 at base 0f6c977; previous M004 archive .project/archive/004-evaluation-baseline, ship a6b330f, integration 0f6c977
- 2026-12-12 — inspect — inspection artifacts passed
- 2026-12-12 — define — define started (milestone + brownfield)
- 2026-12-12 — define — milestone intent approved
- 2026-12-12 — plan — planning started
- 2026-12-12 — plan — plan approved
- 2026-12-12 — build — build started
- 2026-12-12 — build — T003 latency question: owner ruling 「計画を直して測定は後で（推奨）」 — move latency runs after a speed-up step via build plan repair; T003 WIP preserved at refs/gsd-preserve/T003-wip; next-boundary ruling: drop aarch64 from the program target
- 2026-12-12 — plan — build plan repair requested
- 2026-12-12 — plan — build recovery: {"base": "330e321f998ebeefe7e445583d90c09d24d48f08", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-12 — plan — plan approved
- 2026-12-12 — build — build started
- 2026-12-12 — build — owner ruling 「1回・小さくする形で直す」 (「よく考えたら、これから使わんaarch64のためにはやくできないか検証するの無駄すぎるからなあ」): T004 speeds up x86_64 only (NEON untouched), aarch64 hash proven once at the end on a small subset, T003's qemu Verify no longer rerun at later landings; build plan repair
- 2026-12-12 — plan — build plan repair requested
- 2026-12-12 — plan — build recovery: {"base": "ee20c04ee85c41859e95b9aea7094a04b97aa43d", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-12 — plan — plan approved
- 2026-12-12 — build — build started
- 2026-12-13 — build — T004 quiet-host p95 own 96.09 ms > sweet-zenz 66.80 ms: owner ruling 「計画を直し int8 化を入れる（推奨）」 — add the INTENT scope-in int8-activation step with its own recalibration via build plan repair; T004 WIP preserved at refs/gsd-preserve/T004-wip
- 2026-12-13 — plan — build plan repair requested
- 2026-12-13 — plan — build recovery: {"base": "ebf25b84479c898b3430ce4bf940db17155b1ba7", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-13 — plan — plan approved
- 2026-12-13 — build — build started
- 2026-12-13 — build — T004 int8 quality at 3.0/1.39 worse than baseline (wrong-commit 7.40% vs 6.88%, keystrokes 34.858 vs 34.800): owner ruling 「計画を直し精度＋しきい値（推奨）」 — plan repair for int8 accuracy work and recorded threshold re-fit; WIP at refs/gsd-preserve/T004-wip2
- 2026-12-13 — plan — build plan repair requested
- 2026-12-13 — plan — build recovery: {"base": "13b50680eb0ccce14f7fc2c961cce186839cbd71", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-13 — plan — plan approved
- 2026-12-13 — build — build started
- 2026-12-13 — build — T004 int8 at 3.0/1.39 fails only hold rate by 0.02 pt (73.44% vs 73.42%; wrong-commit 6.86%, keystrokes 34.711 better): owner ruling 「意図を直しわずかな差を許す（推奨）」 — build intent corrections; WIP at refs/gsd-preserve/T004-wip3
- 2026-12-13 — define — build intent corrections requested
- 2026-12-13 — define — build recovery: {"base": "41a37845b09da74424ef7e9167ece1e4d3595432", "branch": "gsd-path/M005", "kind": "define", "source": "build"}
- 2026-12-13 — define — milestone intent approved
- 2026-12-13 — plan — planning started
- 2026-12-13 — plan — plan approved
- 2026-12-13 — build — build started
- 2026-12-13 — build — T005 Verify fails only at crates/eval/tests/report_determinism.rs:156 (pins old default args) outside T005 files after the not-worse --against verdict and default flip: plan repair to add the file to T005 files; WIP at refs/gsd-preserve/T005-wip
- 2026-12-13 — plan — build plan repair requested
- 2026-12-13 — plan — build recovery: {"base": "22fb6ed3e25d2d4c7aea61a957d3a9b6d658e4c8", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-13 — plan — plan approved
- 2026-12-13 — build — build started
- 2026-12-13 — build — T006 Verify fails only at scripts/privacy-tsv-allowlist.tsv:5 (names deleted crates/cli/data/terms.tsv) outside T006 files: plan repair to add the file to T006 files; WIP at refs/gsd-preserve/T006-wip
- 2026-12-13 — plan — build plan repair requested
- 2026-12-13 — plan — build recovery: {"base": "be7d0b5f7d8a4900a0dfc87df1ac3b0129c69ba6", "branch": "gsd-path/M005", "kind": "plan", "source": "build"}
- 2026-12-13 — plan — plan approved
- 2026-12-13 — build — build started
- 2026-12-13 — ship — build done; final review pending
- 2026-12-13 — ship — final gate passed; shipping approval pending
- 2026-12-13 — shipped — archive preflight passed; shipment recorded
- 2026-12-14 — inspect — next milestone bound: base fc458b1f317db7b953cb7d4fac699ce9c2f36f06, previous archive .project/archive/005-own-runtime, ship 764df683511a8117dcfb5d02d7b9121464013ff2, integration fc458b1f317db7b953cb7d4fac699ce9c2f36f06, previous branch gsd-path/M005
- 2026-12-14 — inspect — inspection artifacts passed
- 2026-12-14 — define — define started (milestone, brownfield)
- 2026-12-15 — define — program roadmap re-slice approved
- 2026-12-15 — define — milestone intent approved
- 2026-12-15 — plan — planning started
- 2026-12-15 — plan — plan approved
- 2026-12-15 — build — build started
- 2026-12-15 — build — T001 landing Verify failed only at strict check-privacy tree check (uncommitted task patch): plan defect repair of T001 Verify to CHECK_PRIVACY_SCOPE=generated; attempt 1 patch preserved
- 2026-12-16 — ship — build done; final review pending
- 2026-12-16 — ship — final gate passed; shipping approval pending
- 2026-12-16 — shipped — archive preflight passed; shipment recorded
- 2026-12-16 — inspect — next milestone bound: base 383113d98543dc7050a73a52ee01f2f42142a2e1, previous archive .project/archive/006-prefix-cutoff, ship 4affcb884dfa63e5463b79cc0d7c847feb14600e, integration 383113d98543dc7050a73a52ee01f2f42142a2e1, previous branch gsd-path/M006
- 2026-12-16 — inspect — inspection artifacts passed
- 2026-12-16 — define — milestone define started
- 2026-12-16 — define — program roadmap re-slice approved
- 2026-12-16 — define — milestone intent approved
- 2026-12-16 — plan — planning started
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — build — T003 blocked: dropping the three tables changes GitHub+Space (GitHub → ぎてゅb), conflicting with SC3; owner ruling "変化を受け入れる (推奨)" changes SC3 — define corrections
- 2026-12-16 — define — build intent corrections requested
- 2026-12-16 — define — build recovery: {"base": "7d71b107181e8b26b484013b906c6041e9702a92", "branch": "gsd-path/M007", "kind": "define", "source": "build"}
- 2026-12-16 — define — milestone intent approved
- 2026-12-16 — plan — planning started
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — ship — build done; final review pending
- 2026-12-16 — ship — final gate passed; shipping approval pending
- 2026-12-16 — shipped — archive preflight passed; shipment recorded
- 2026-12-16 — inspect — next milestone bound: base 10d82a9cda5ae7de221c53fe7f2387d917b6439d, previous archive .project/archive/007-own-composer-english, ship 0e4c8bbe3a758d036892cce9fa8e68e81d6dc2a3, integration 10d82a9cda5ae7de221c53fe7f2387d917b6439d, previous branch gsd-path/M007
- 2026-12-16 — inspect — inspection artifacts passed
- 2026-12-16 — define — milestone define started
- 2026-12-16 — define — program roadmap re-slice approved
- 2026-12-16 — define — milestone intent approved
- 2026-12-16 — research — research started
- 2026-12-16 — research — research done: .project/research/RESEARCH.md; dispatched stack; skipped domain, pitfalls, similar; 1 question
- 2026-12-16 — decide — decision synthesis started
- 2026-12-16 — decide — decide done: .project/research/SYNTHESIS.md validated
- 2026-12-16 — plan — planning started
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — build — T001 blocked: the pinned mitsume-engine exposes open_keys with LM fusion only through host-supplied LM callbacks (ggml LM private); owner ruling "fluentim の英語判定を使う (推奨)" changes E7 — define corrections
- 2026-12-16 — define — build intent corrections requested
- 2026-12-16 — define — build recovery: {"base": "cb99076fc0cfb6841100c31ac4c7010fbd71e37f", "branch": "gsd-path/M008", "kind": "define", "source": "build"}
- 2026-12-16 — define — milestone intent approved
- 2026-12-16 — plan — planning started
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — build — T005 blocked: D-Bus scene (29) KeyBoard+Space commits 家yboard under Mitsume (homophone_gap fixed at infinity); owner ruling "同音の保留を Mitsume で継ぐ (推奨)" — plan repair (INTENT unchanged, E4)
- 2026-12-16 — plan — build plan repair requested
- 2026-12-16 — plan — build recovery: {"base": "f051f5f5c9753bbb5010209744f57c2f691c3f7d", "branch": "gsd-path/M008", "kind": "plan", "source": "build"}
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — build — T005 blocked on trailing spelling hold
- 2026-12-16 — plan — build plan repair requested
- 2026-12-16 — plan — build recovery: {"base": "308f5d634eb4fdf5194d7dab630cbd27bb7d366f", "branch": "gsd-path/M008", "kind": "plan", "source": "build"}
- 2026-12-16 — plan — plan approved
- 2026-12-16 — build — build started
- 2026-12-16 — build — T009 plan defect repaired: Verify identifies the previous default by model: line, not --engine zenz in args (owner ruling, no remeasurement); attempt preserved, task back to pending
- 2026-12-17 — build — T010 blocked: Mitsume default 1.0/3.0 fails D-Bus English+Space kyouhatest (28)/(L7) and scene (18); owner ruling: hold the flip and investigate the cause first; attempt preserved, task back to pending
- 2026-12-17 — build — T010 cause found (english_tail re-scans from a judge-decided boundary); owner ruling: fix the composer english_tail (needs INTENT E11 correction) and record scene (18) in N5 with docs fixed; build recovery to define
- 2026-12-17 — define — build intent corrections requested
- 2026-12-17 — define — build recovery: {"base": "bb8cb3a6b50e9792ae48072f4b7211a75ac6a30a", "branch": "gsd-path/M008", "kind": "define", "source": "build"}
- 2026-12-17 — define — milestone intent approved
- 2026-12-17 — plan — planning started
- 2026-12-17 — plan — plan approved
- 2026-12-17 — build — build started
- 2026-12-17 — build — T011 landing blocked: regression Verifies of T001, T003, T006, T010 rerun --compare on zenz reports that T011 removes by design; T011 lacks supersedes (plan defect); attempt preserved, task back to pending
- 2026-12-17 — plan — build plan repair requested
- 2026-12-17 — plan — build recovery: {"base": "5fd3a6825cdb96e9536a8ae3340ff90e010caee0", "branch": "gsd-path/M008", "kind": "plan", "source": "build"}
- 2026-12-17 — plan — plan approved
- 2026-12-17 — build — build started
- 2026-12-17 — ship — build done; final review pending
- 2026-12-17 — ship — final gate passed; shipping approval pending
- 2026-12-17 — shipped — archive preflight passed; shipment recorded
- 2026-12-17 — inspect — next milestone bound: gsd-path/M009 at base 40de13406a9d282a6f954d3af846cf8882450ea2; M008 integrated 40de13406a9d282a6f954d3af846cf8882450ea2 (ship 2e084bd1b1c721eb10ef899c031fa7e3b4602e54, archive .project/archive/008-mitsume-conversion, previous branch gsd-path/M008)
- 2026-12-17 — inspect — inspection artifacts passed
- 2026-12-17 — define — definition started
- 2026-12-17 — define — program roadmap re-slice approved
- 2026-12-17 — define — milestone intent approved
- 2026-12-17 — plan — planning started
- 2026-12-17 — plan — plan approved
- 2026-12-17 — build — build started
- 2026-12-17 — ship — build done; final review pending
- 2026-12-17 — ship — final gate passed; shipping approval pending
- 2026-12-17 — shipped — archive preflight passed; shipment recorded
- 2026-12-17 — inspect — next milestone bound: gsd-path/M010 at base f83a39452e25563cef27906045c810b0e4f30728; M009 integrated f83a39452e25563cef27906045c810b0e4f30728 (ship 137259d248bbc05e37eeef46059e5c2a0761098a, archive .project/archive/009-frontend-licence-flip, previous branch gsd-path/M009)
- 2026-12-17 — inspect — inspection artifacts passed
- 2026-12-17 — define — definition started
- 2026-12-17 — define — milestone intent approved
- 2026-12-17 — plan — planning started
- 2026-12-17 — plan — plan approved
- 2026-12-17 — build — build started
- 2026-12-18 — ship — build done; final review pending
- 2026-12-18 — ship — final gate passed; shipping approval pending
- 2026-12-18 — shipped — archive preflight passed; shipment recorded
