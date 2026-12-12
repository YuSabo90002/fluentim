# Research Handoff

Phase: research
Status: complete
Intent: `.project/CHARTER.md`

## Dispatch

- `domain` — dispatched → `.project/research/evidence-domain.md` — public corpora and AJIMEE-Bench for the typing replay, and the theory of a prefix-probability cut-off judgment with autoregressive kana→kanji models
- `stack` — dispatched → `.project/research/evidence-stack.md` — own CPU runtime for the zenz-v3.1 weights (format, incremental KV reuse, int8/f32, determinism) and own dictionary/candidate generation stacks
- `pitfalls` — dispatched → `.project/research/evidence-pitfalls.md` — calibration, cross-ISA determinism, latency regressions and licence traps of replacing inference, candidates and data tools, checked against the mapped codebase
- `similar` — dispatched → `.project/research/evidence-similar.md` — comparable IMEs that run neural kana→kanji models or live conversion locally (e.g. azooKey/Zenzai, Mozc) and how they decide commits and candidates
- `capability-map` — dispatched → `.project/research/evidence-capability-map.md` — what of the current sweet-ime-derived code exists and is used, what must be built, and a replacement order that keeps every milestone usable and measurable

## Question assignments

- `[RESEARCH] Which public Japanese corpora (license, size, reading annotations) can drive the typing replay, and how to turn them into romaji keystrokes? Can AJIMEE-Bench be vendored or pinned?` → `domain`
- `[RESEARCH] How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions?` → `domain`, `similar`
- `[RESEARCH] Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency.` → `stack`, `pitfalls`
- `[RESEARCH] Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict?` → `stack`, `similar`
- `[RESEARCH] Order of replacement that keeps every milestone usable and measurable.` → `capability-map`, `pitfalls`
