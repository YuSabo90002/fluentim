# Charter — fluentim own engine (脱 sweet-ime)

Review panel: off

## Vision

fluentim keeps its idea — implicit commit driven by two judgments — but stops depending on sweet-ime code. The program replaces every sweet-ime-derived part, inference first, with fluentim's own code designed around the two judgments: the cut-off judgment (切りはなし判断: whatever is typed to the right, the text left of this boundary will not change, so it may flush now) and the conversion-context judgment (変換文脈判断: choose a segment's surface from the committed left context and the reading visible to its right). The main goal is design freedom: internals shaped for these judgments instead of following upstream APIs and numbers. Each step is switched in only after a reproducible evaluation shows it is not worse, so fluentim stays usable every day.

## Full scope: in

- Evaluation: a reproducible, offline evaluation that replays typing of a public corpus (romaji keystrokes) through the input state machine and judge and reports wrong-commit rate, hold rate, keystrokes until flush, judgment latency (p50/p95), plus AJIMEE-Bench conversion accuracy; a baseline measured on the current sweet-ime-based engine before anything is replaced.
- Inference runtime: fluentim's own CPU runtime that runs the zenz weights (zenz-v3.1, CC BY-SA 4.0), with incremental computation reused across keystrokes, deterministic results on x86_64 and aarch64.
- Cut-off judgment: a new cut-off judgment computed in the inference — the user is considering prefix probability (接頭辞確率) in place of today's score margins — calibrated on the evaluation.
- Conversion-context judgment: carried over onto the new runtime at no lower quality ("変換文脈判断は今以上の工夫は難しいだろう"); not a focus for improvement.
- Candidates and dictionary: fluentim's own dictionary compiler and lookup reading the third-party Mozc OSS and SudachiDict data, and its own candidate generation (replacing the sweet-engine lattice/converter).
- Input pieces: fluentim's own romaji composer, English/Japanese word tables and handling (third-party SCOWL data kept), number/width/special handling currently in sweet-engine.
- Frontend: the fcitx5 C++ addon and C ABI rewritten or renamed so no sweet-ime code or naming remains; dev tools (sweet-cli, sweet-zenz-pack) replaced or removed.
- Licensing and docs: LICENSE, installed licenses, provenance checks and docs updated when sweet-ime code is gone.
- Later, conditional: training a small model or head specialised for the cut-off judgment on public corpora, if the evaluation shows the zenz weights cannot improve the cut-off judgment ("それでも実行部は自前にし、学習を後の里程標に（推奨）").

## Full scope: out (vetoes)

- Network access, learning from the user, user dictionaries, file writes outside the input log writer, own windows — carried privacy invariants (enforced by `scripts/check-privacy.sh`).
- GPU inference and external inference libraries (e.g. onnxruntime, llama.cpp) — "CPU だけ、x86_64 と aarch64（推奨）" (GPU と外の推論ライブラリには頼らない).
- A switch that makes judgment latency slower than the current engine — "今より遅くしない（推奨）".
- A big-bang replacement or a milestone that leaves fluentim unusable — "毎回使えるまま、数字で比べて入れ替える（推奨）".
- Rebuilding the third-party data itself (dictionary curation, word selection) beyond reading it with own tools — "sweet-ime のコードが 0（推奨）" was chosen over "データも作り直す".
- Network services or the user's input log as evaluation or training data — evaluation uses public corpora and AJIMEE-Bench only ("公開コーパスで再現（推奨）, AJIMEE-Bench も").

## Constraints

- Linux, fcitx5, Rust workspace plus C++ addon, built only through the Nix flake; x86_64-linux and aarch64-linux, CPU only.
- Every milestone ships a daily-usable fluentim: workspace tests, the D-Bus harness, Nix output, privacy and provenance checks pass.
- A replaced part is switched in only when the evaluation shows it is not worse than the part it replaces on the reported metrics, and judgment latency p95 is not higher on the same machine and corpus.
- The baseline is measured on the current engine (main 2562180 lineage) before the first replacement and kept in the repository.
- Third-party data keep their licenses and attribution: Mozc OSS dictionary, SudachiDict, zenz weights (CC BY-SA 4.0), SCOWL.
- Repository: origin github.com/YuSabo90002/fluentim; integration `direct` onto `main`.

## Program success criteria

1. No sweet-ime code remains: no workspace crate, file, symbol, C ABI name or environment variable derived from sweet-ime; `git grep -n -i -E 'sweet[-_ ]?(ime|engine|zenz|dictc|cli|fcitx5)|\bsweet_|SWEET_' -- . ':!.claude' ':!.gsd-path' ':!AGENTS.md' ':!WORKFLOW.md' ':!.project'` prints only lines in README.md's history section; the sweet-ime license notice is no longer installed or required.
2. One documented command reproduces the evaluation offline from the repository and pinned public data, and prints the same numbers on repeated runs and on x86_64 and aarch64.
3. Against the recorded baseline, the final engine's wrong-commit rate is not higher, AJIMEE-Bench accuracy is not lower, and judgment latency p95 is not higher on the same machine.
4. The cut-off judgment is computed by fluentim's own inference (not by score margins of sweet-zenz), and its calibration data and method are in the repository.
5. fluentim runs on x86_64-linux and aarch64-linux with CPU only and no external inference library; `scripts/check-privacy.sh` and `scripts/check-provenance.sh` pass.

## Open questions

- [RESEARCH] Which public Japanese corpora (license, size, reading annotations) can drive the typing replay, and how to turn them into romaji keystrokes? Can AJIMEE-Bench be vendored or pinned?
- [RESEARCH] How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions?
- [RESEARCH] Own CPU runtime for the zenz-v3.1 (GPT-2-style) weights: file format (safetensors/GGUF), incremental KV reuse across keystrokes, int8 or f32, determinism across x86_64/aarch64, staying within the current latency.
- [RESEARCH] Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict?
- [RESEARCH] Order of replacement that keeps every milestone usable and measurable.

## Corrections

- 2026-12-11: "概ね知見が溜ったので脱sweet-imeを狙いたい。そのためにはこのimeの特色を活かす切りはなし判断+変換文脈判断という2つの判断を活かせる推論エンジンを設計したい"
- 2026-12-11: "変換文脈判断は今以上の工夫は難しいだろう。切り離し判断は例えば接頭辞確率に変更するという工夫を検討している"
