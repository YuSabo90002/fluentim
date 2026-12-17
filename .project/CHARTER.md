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
- 2026-12-12: "ターゲットになんとなくつっこんだ俺のうっかりなのよこれは" — aarch64 is removed from the program target. Effect: Constraints, Full scope "Inference runtime", the GPU veto's target note, and Program success criteria 2 and 5 read x86_64-linux only; no milestone builds, runs or checks aarch64 (qemu or native).
- 2026-12-13: "接頭辞確率改造は後ろ倒し。というか、モデル再開発の方向性で良い方法が見つかったので、当面のマイルストーンは一旦sweet-imeなしで機能が動く状態にまず持っていき、その後にモデル開発(別レポジトリ)へ移行する" — Effect: the sweet-ime-free milestones (input pieces, dictionary, candidates, frontend/licence) come before the prefix-probability cut-off work; the Full scope item "Later, conditional: training a small model or head specialised for the cut-off judgment" leaves this program and moves to a separate model repository; the prefix-probability cut-off (Full scope "Cut-off judgment", Program success criterion 4's calibration) stays in scope after the sweet-ime-free milestones.
- 2026-12-14: "モデルの学習は挑戦したがうまくいかなかった上に同じアプローチの上位互換が見つかってしまったため、このIMEはそれの搭載を考えている" / "見つけた方式の搭載をある程度前倒しにしてコア機構を先に組成する" — the found method is Mitsume (mitsume-v1 weights and mitsume-engine), recorded in the owner's memo `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` (方針: "変換は Mitsume に任せ、fluentim は確定の判断に集中する").
- 2026-12-15: owner rulings at the M006 re-slice, each the selected option verbatim:
  - "評価だけ先に許可 (推奨) — M006 では mitsume-engine（ggml を含む）を fluentim-eval の中だけで固定版として使って測ります。IME 本体での使い方（そのまま組み込むか、自前のランタイムに移植するか）は結果を見てから決めます。" — Effect: the external-inference-library veto gains one exception: a pinned mitsume-engine (with its ggml) may be built and run inside the evaluation crate/command only. The veto still binds the IME, the C ABI and every installed run-time path. How Mitsume runs in the IME (embed the engine, which needs a further veto ruling, or port it to fluentim's own runtime) is an open NEEDS-USER question decided after the M006 measurement.
  - "M006 を Mitsume に差し替え (推奨) — M006 は次の 3 つを担当します：fluentim-eval で mitsume-v1-nano を zenz-xsmall と同じ条件で測る、文節ごとの周辺確率を試作して margin と比べる、hold を 1/2/3 で変えて測る。既定の切り替えはしません。旧 M006（作曲器・英語）は M007 に移します。" — Effect: M006 (slug `prefix-cutoff`) becomes the Mitsume measurement and per-segment-marginal core; the own composer/English milestone follows it.
  - "今すぐ Mitsume 移行に置き換える — M007・M008 を「Mitsume を既定の変換器にする」1 本のマイルストーンにまとめます。CHARTER の「自前の辞書・候補」の範囲も今直します。" — Effect: Full scope "Candidates and dictionary" now reads: Mitsume (its Mozc OSS + SudachiDict lexicon and lattice, pinned weights and engine) becomes the default converter in place of the sweet-engine dictionary, lattice/converter and zenz reranking, switched in only when the evaluation shows it not worse; fluentim no longer builds its own dictionary compiler or candidate generator. Full scope "Inference runtime" (own zenz runtime) is shipped (M005) and stays until Mitsume is default. Full scope "Cut-off judgment" and Program success criterion 4 now build the calibrated cut-off on Mitsume's per-segment marginal probabilities (computed in fluentim's evaluation and, once Mitsume is default, in the IME), replacing the fixed `hold` rule, instead of zenz prefix probability. Third-party data and licences gain Mitsume's: mitsume-engine and weights Apache-2.0, embedded Mozc BSD-3-Clause and Unicode License v3 tables, ggml MIT; `english.dat` is rebuilt from fluentim's SCOWL list. Program SYNTHESIS.md decisions "Candidate source", "Dictionary structure and compiler", "Cut-off judgment formulation", "Cut-off calibration" (zenz-specific parts) and "Replacement order" are superseded by this correction where they conflict.
- 2026-12-16: owner ruling at M008 define (the roadmap's NEEDS-USER "How does Mitsume run in the IME"), the selected option verbatim: "そのまま組み込む — 固定版の mitsume-engine（ggml を含む）を IME に入れます。最も速く、M006 で測った数字がそのまま使えます。ただし憲章の禁止に例外を足す訂正（成功条件 5 の書き換え）が必要です。" — Effect: the external-inference-library veto's exception (2026-12-15, evaluation only) is widened: the pinned mitsume-engine (mitsume-core, mitsume-ggml and its ggml, at the pinned revision) may also be built into and run by the IME's installed run-time path. Every other external inference library (e.g. onnxruntime, llama.cpp, candle, tract) and GPU inference stay vetoed everywhere. Program success criterion 5 now reads: "fluentim runs on x86_64-linux with CPU only and no external inference library other than the pinned mitsume-engine (with its ggml); `scripts/check-privacy.sh` and `scripts/check-provenance.sh` pass." Porting Mitsume's networks to fluentim's own runtime is not planned.
- 2026-12-17: owner ruling at M009 define (SC1 grep hits in committed evaluation records), the selected option verbatim: "報告は残し、除外を足す (推奨) — eval/baseline/ の報告は書き換えず、charter の SC1 の除外に `eval/baseline/` を足す直しを申し出ます（roadmap の直しの手順で行います）。コードの言い方と 2 つの tsv の先頭コメントは直します。" — Effect: Program success criterion 1's `git grep` gains the exclusion `':!eval/baseline'`; committed evaluation reports under `eval/baseline/` stay byte-unchanged as read-only records even where they name the previous sweet-zenz scorer. Every other path keeps the criterion unchanged (code, comments, `eval/everyday.tsv` and `eval/newwords.tsv` headers are rewritten).
