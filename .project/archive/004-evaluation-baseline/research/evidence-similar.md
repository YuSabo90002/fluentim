# Evidence — similar

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: similar
Questions assigned: How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions?; Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict?

## Finding: Zenzai keeps a dictionary lattice as the draft and the neural model only verifies or corrects it

- **Claim**: Zenzai (the published zenz system) runs speculative decoding with the statistical, dictionary-based AzooKeyKanaKanjiConverter as the draft model. The draft proposes a conversion of the whole input. The zenz model checks with greedy decoding whether every draft token is its argmax. On the first mismatch it emits the argmax token as a prefix constraint `C`, and the dictionary lattice is searched again under that constraint. The loop stops when the draft passes, or after the inference limit `L`. The authors say they chose a draft with dictionary lookup because an end-to-end model "辞書モジュールを陽に持たないため、ユーザ入力への忠実性を保証しづらい" (has no explicit dictionary module, so its faithfulness to the user's input is hard to guarantee). Forcing every correction through the draft ties the output to dictionary entries, so unfaithful generations can be detected and rejected.
- **Source**: Miwa & Takahashi, 「ニューラルかな漢字変換システム Zenzai」, NLP2025 P1-19, §3.2 and Algorithm 1, https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf
- **Confidence**: high
- **Why it matters here**: This is the closest product that uses the same zenz weights. Its design answers Q2: a lattice plus dictionary is kept for faithfulness and speed, and the model decides between candidates instead of generating them freely. That supports keeping fluentim's own lattice and dictionary, which the charter already scopes.

## Finding: Without the lattice, pure generation loops on repeats; with it, words missing from the dictionary are lost

- **Claim**: Table 2 of the Zenzai paper reports, for the small model: no speculative decoding (-SD), Acc@1 80.5, CER 3.4, 9.8 ms/char; +SD with L=∞, 80.0, 2.6, 6.0 ms/char; +SD with L=1, 69.5, 3.9, 4.2 ms/char. For the medium model, -SD takes 26.4 ms/char and +SD L=∞ takes 6.9 ms/char at the same Acc@1 of 86.5. For xsmall, SD is slower (3.5 → 6.1 ms/char). The worse CER without SD came from generations stuck in repetition. The 0.5-point Acc@1 loss with SD came from the draft rejecting 夜駆け (ヨガケ), because "駆け=ガケ" is not in its dictionary. Pure generation also gave 戦後は蛇行一貫から where SD stayed faithful to the reading.
- **Source**: NLP2025 P1-19, §5.2 and Table 2, https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf
- **Confidence**: high
- **Why it matters here**: These numbers quantify the trade-off behind Q2. Generation alone risks degenerate output and costs more per character for 91M-class models. A dictionary-constrained search caps coverage at the dictionary's vocabulary. Caveat: the times come from llama.cpp on an Apple M2 Pro GPU with Q5_K_M weights, not fluentim's CPU-only runtime.

## Finding: azooKey's candidate evaluator turns per-token argmax checks into prefix constraints and alternative candidates

- **Claim**: In the current azooKey source, `ZenzCandidateEvaluator` returns one of four results. `.pass(score, alternativeConstraints)` means every candidate token is the model's argmax. `.fixRequired(prefixConstraint)` carries the text up to the first non-argmax token, plus the argmax token. `.wholeResult(String)` means EOS was the argmax early. `.error` means the evaluation failed. The comparison uses raw logits, since "softmaxの正規化項は両辺で相殺される" (the softmax normaliser cancels). The score stored is a sum of unnormalised max logits, "順位付けには使われない" (not used for ranking). Alternatives are kept as `probabilityRatioToMaxProb = exp(logit − maxLogit)`. `zenzai.swift` adds a lattice candidate that satisfies an alternative constraint when the ratio is above 0.25. When none exists and the ratio is above 0.5, it re-runs the lattice with that constraint (N_best 3). `inferenceLimit` defaults to 1 in the docs, or about 5 for higher accuracy.
- **Source**: github.com/azooKey/AzooKeyKanaKanjiConverter at main 6da817432df43103904332a237a424a1ff015d14: `Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/Zenz/ZenzCandidateEvaluator.swift` (lines 6-16, 360-445), `.../Zenzai/zenzai.swift` (lines 446-490), `Docs/zenzai.md`
- **Confidence**: high
- **Why it matters here**: This is a working pattern for candidate generation driven by the model on top of a lattice: per-token probability ratios against the argmax, not whole-sentence score margins. The same per-token ratios are a direct ingredient for a per-segment prefix-confidence signal in the cut-off judgment.

## Finding: azooKey pins a prefix candidate while its reading stays at the head of the input, which is the closest product analogue to a cut-off

- **Claim**: `ZenzaiCache.prefixCandidate(remainingIn:)` keeps a chosen prefix candidate only while the new input's katakana still starts with that candidate's reading. `fixingPrefix` then turns its surface into a `FixedPrefix` (byte count and ruby count) of the constraint for later conversions. The constraint carried from the previous result (`getReplaceableConstraint`) keeps only the words whose reading is still a prefix of the new input. So azooKey reuses the previous surface as a constraint across keystrokes, but that prefix stays "replaceable" by the model unless the user fixed it.
- **Source**: github.com/azooKey/AzooKeyKanaKanjiConverter at main 6da8174, `Sources/KanaKanjiConverterModule/ConversionAlgorithms/Zenzai/zenzai.swift` lines 46-131
- **Confidence**: high
- **Why it matters here**: azooKey has no automatic commit decision in this code. It carries a prefix forward but does not prove the prefix will not change. fluentim's cut-off judgment has no direct upstream equivalent to copy. Reusing the previous prefix as a constraint is still a fit for incremental reuse of the KV cache and the lattice.

## Finding: Upstream sweet-ime v1.4.1 has no cut-off judgment; its live path only refines the displayed surface

- **Claim**: In sweet-ime (v1.4.1-10-g645f892), `crates/engine/src/live.rs` is a background worker that keeps only the latest request, with a default debounce of 0 and cancellation when a request is replaced. `session/live.rs::apply_live` replaces the live surface only if the reading is unchanged. `live_commit_request` re-converts only when the user confirms. `Reranker::choose` picks one lattice candidate. `generate_spelled` produces a zenz greedy generation, drafted from the lattice best via `generate_with_draft`, and accepts it only within a reading-length window. It rejects any generation whose hiragana does not appear in the reading in order ("Guard against hallucination"), and requires the generation to beat the lattice best by a margin that depends on length (`generate_margin` or `generate_margin_long`).
- **Source**: /tmp/claude-1000/s/310953196983/scratchpad/upstream/sweet-ime `crates/engine/src/live.rs` lines 1-80, `crates/engine/src/session/live.rs` lines 40-80, `crates/engine/src/converter/rerank.rs` lines 1-50, `crates/zenz/src/lib.rs` lines 160-260 and 794-900
- **Confidence**: high
- **Why it matters here**: fluentim's margins, hold, and stable-K rule are fluentim's own work (`crates/rule`), not upstream. Upstream's generation path needs a faithfulness guard and a margin against the lattice, which is independent evidence for Q2 that model generation alone is not trusted.

## Finding: Today's fluentim margin is a max-approximation over lattice N-best under the current reading only

- **Claim**: `crates/rule/src/logic.rs::margin` computes margin_i as the top candidate's zenz score minus the best score among candidates whose span i differs in surface or boundaries, or ∞ when there is none. The candidates are the lattice N-best plus segment insertions (`engine.rs::decide`), scored with `Zenz::score` on the full reading typed so far. `rule.rs::hold_reasons` holds a segment when margin < `threshold_nats` (3.0), on a strong homophone (gap ≤ 1.39) with no right context, on reselection, on disagreement with the lattice draft, or on an unknown word. `flush_count` flushes from the left while a segment is ready and has at least `hold` (3) completed segments to its right. `stable:K` counts a right segment only after its boundaries survive K−1 judgments.
- **Source**: /home/yuta/Documents/fluentim `crates/rule/src/logic.rs` lines 191-210, `crates/rule/src/rule.rs` lines 40-140, `crates/rule/src/engine.rs` lines 1-15 and 263-310, `crates/rule/src/stable.rs` lines 1-40
- **Confidence**: high
- **Why it matters here**: This is the baseline the prefix-probability judgment must beat. The margin conditions on the reading typed so far and is a top-versus-rival gap (a Viterbi-style approximation), not a probability that sums over rivals or over future readings. Future reading is approximated only by the fixed hold count and the boundary-stability count.

## Finding: An autoregressive model gives output-prefix probability exactly; only the reading side must be marginalised

- **Claim**: zenz is trained as a causal language model over the whole sequence `[<boi>, i0…in, <boo>, o0…om, <eoo>]` (zenz-v3 puts the context first), with next-token cross-entropy over that sequence and a character-level tokenizer with byte fallback (6000 tokens). By the chain rule, P(output prefix | context, reading) is the product of the per-token conditionals up to the prefix, with no sum over output completions. The text left of a boundary is fixed "whatever is typed to the right" only if the prefix stays the top output under continuations of the reading. The reading sits in the prompt before the output tag, so that requires marginalising or bounding over reading continuations: P(prefix | c, r≤n) = Σ_r′ P(r′ | c, r≤n) · P(prefix | c, r≤n r′). Because the training loss covers the input tokens, zenz in principle also scores reading continuations P(r′ | c, r≤n). That makes a sampled or beam estimate of this sum possible with the same weights.
- **Source**: NLP2025 P1-19 §3.1 and §4 ("このトークン列における次トークン予測の交差エントロピー損失", tokenizer "Byte-Fallback 付き文字レベルトークナイザ…語彙数は 6000"), https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf; prompt format `[\u{EE02}<left context>]\u{EE00}<reading in katakana>\u{EE01}<output></s>` in upstream `crates/zenz/src/lib.rs` lines 1-5; azooKey `Docs/zenzai.md`
- **Confidence**: medium
- **Why it matters here**: This answers how to compute the prefix probability in Q1. The output side is cheap teacher forcing, which fluentim already does for truncated readings. The open cost is the marginalisation over reading continuations. Caveat: the paper does not say whether the loss on input tokens was masked, and zenz-v3.1 has no model card. Whether zenz is a usable model of reading continuations must be checked on the evaluation before relying on it.

## Finding: Monotonic kana–kanji alignment allows commits at word boundaries without anticipation

- **Claim**: Sarhangzadeh & Watanabe (ACL Findings 2024) argue that the alignment between kana and kanji is monotonic and many-to-one, so word boundaries are enough to align intermediate outputs, giving "anticipation-free" conversion. Their policy reads until a predicted word boundary, then writes. It uses an online boundary classifier ĉ(0) plus a wait-k classifier ĉ(1) that also sees future input. When the two disagree, it backtracks and corrects the outputs that attended to the mismatched position. Measured on BCCWJ: re-translation (full re-conversion on every input) has the best final quality but higher revision-aware lag. The original wait-k has the lowest lag but poor quality, due to anticipation. The alignment policy sits between them.
- **Source**: Sarhangzadeh & Watanabe, "Alignment-Based Decoding Policy for Low-Latency and Anticipation-Free Neural Japanese Input Method Editors", Findings of ACL 2024, pp. 8043-8054, §3.1-3.2 and §4.2-4.3, https://aclanthology.org/2024.findings-acl.479.pdf
- **Confidence**: high
- **Why it matters here**: This is the nearest published commit policy for incremental kana→kanji. It supports judging cut-off at segment boundaries, and it shows that a lookahead of k right-side characters (as in fluentim's hold count) is what makes boundary decisions reliable. Caveat: it trains its own encoder-decoder with boundary heads; zenz has no such head, which matches the charter's conditional later "small model or head" item.

## Finding: The commit rule of streaming ASR (LocalAgreement-n) is the agreement analogue of fluentim's stable-K

- **Claim**: Whisper-Streaming uses LocalAgreement-2: it outputs "the longest common prefix of the model on n consecutive source chunks". Text once confirmed is never revised ("Changes to the transcription in the confirmed portion are disregarded"). The paper cites the CUNI-KIT IWSLT 2022 comparison, which found LocalAgreement with n = 2 more effective than hold-n and wait-k.
- **Source**: Macháček, Dabre & Bojar, "Turning Whisper into Real-Time Transcription System", arXiv:2307.14743, §2-3, https://arxiv.org/pdf/2307.14743
- **Confidence**: high
- **Why it matters here**: fluentim's `stable:K`, which counts boundaries that survived K−1 judgments, is a LocalAgreement-style rule applied to boundaries. A prefix-probability judgment would replace "agreement observed over time" with "agreement expected over continuations". The evaluation can compare both under the same replay.

## Finding: Re-translation research gives a flicker metric and two stabilisers (mask-k, biased beam) that map to wrong commits

- **Claim**: Arivazhagan et al. define erasure as E(i) = |o_{i−1}| − |LCP(o_i, o_{i−1})|, with normalised erasure NE = (Σ E(i)) / |o_I|. They reduce flicker with mask-k, which hides the last k target tokens while the source is still a prefix. They also use biased beam search: p′(y_j) = (1−β)·p(y_j | y<j, x≤i) + β·δ(y_j, y′_j), applied only while the beam follows the previous output.
- **Source**: Arivazhagan et al., "Re-translation Strategies for Long Form, Simultaneous, Spoken Language Translation", arXiv:1912.03393, §3.3, §4.2-4.3, https://arxiv.org/pdf/1912.03393
- **Confidence**: high
- **Why it matters here**: In fluentim a commit cannot be revised, so a wrong commit is the erasure that a re-translation system would have shown. Replaying with LCP against the final conversion gives exactly the per-flush label needed to measure and calibrate the cut-off judgment. Mask-k corresponds to the current hold. A biased prior toward the previous prefix is a cheap way to make judgments stable across keystrokes.

## Finding: A product's stability score is a calibrated per-chunk probability that the guess will not change

- **Claim**: Google Cloud Speech-to-Text attaches `stability` to streaming interim results: an estimate from 0.0 (unstable) to 1.0 (stable) that the recognizer will not change its guess, set only when `isFinal` is false. The documentation shows a high-stability first portion that is unlikely to change and a low-stability tail that is likely to.
- **Source**: Google Cloud Speech-to-Text v2 `StreamingRecognitionResult` reference, https://docs.cloud.google.com/speech-to-text/docs/reference/rest/v2/StreamingRecognitionResult (found via search; field text as quoted by the search result)
- **Confidence**: medium
- **Why it matters here**: Only a commercial streaming system publishes such a "will not change" signal, and it is the same quantity as fluentim's cut-off judgment. It is exposed as a probability that can be thresholded, which supports a calibrated probability over a raw nats margin. Caveat: Google does not publish how the value is computed.

## Finding: Turning token probabilities into exact prefix probabilities requires summing over token coverings

- **Claim**: Vieira et al. (ICML 2025) give exact and approximate algorithms that convert a token-level language model into a character-level one. The method works with the set of token strings that cover a character prefix, because a prefix that ends inside a token has no single token-sequence probability.
- **Source**: Vieira et al., "From Language Models over Tokens to Language Models over Characters", arXiv:2412.03719, https://arxiv.org/abs/2412.03719
- **Confidence**: medium
- **Why it matters here**: zenz uses a character-level tokenizer with byte fallback, so prefixes at character boundaries mostly align with token boundaries and the issue is small. A segment boundary that falls inside a multi-character or byte-fallback token still needs the covering sum, or the prefix probability is biased. Caveat: only the abstract was read.

## Finding: Mozc stores its dictionary as two LOUDS tries plus a token array, and a sparse connection matrix

- **Claim**: In Mozc, a dictionary entry is (reading, word, POS id, cost), with POS id and cost as 16-bit integers. Readings and words are stored in two independent LOUDS tries (2n+1 bits per n-node tree). A token array holds the POS id, the cost, and the word-trie leaf id, which allows common-prefix, predictive, and reverse lookup. LOUDS cut the dictionary from 59.1 MB of plain text to 20.5 MB, and to 13.3 MB for 1,345,900 words with all heuristics. The class bigram matrix (about 3000 lexicalised classes, over 80% zero transitions) is compressed with a succinct 8-ary bit tree.
- **Source**: Kudo et al., "Efficient dictionary and language model compression for input method editors", WTIM 2011, §3.3-3.4, §4.1, https://aclanthology.org/W11-3503.pdf; Mozc `src/dictionary/system/` (system_dictionary.cc, codec.cc) at github.com/google/mozc
- **Confidence**: high
- **Why it matters here**: This is the reference design for a compiler of Mozc OSS data. fluentim today uses an `fst` map from readings to 12-byte entries and a dense i16 dim×dim matrix (`crates/engine/src/dict.rs` header). Either is viable. LOUDS or a reverse index matters only if reverse lookup or prediction is needed, which the two judgments do not obviously need.

## Finding: The Mozc OSS sources are plain TSV with id.def, a dense connection matrix and bunsetsu rule files

- **Claim**: `src/data/dictionary_oss/` holds `dictionary00.txt`…`dictionary09.txt`, with lines of reading, left id, right id, cost and surface (e.g. `ああると	1851	1851	7132	アアルト`). It also holds `id.def` (2672 lines at master 2b9916d), `connection_single_column.txt` (about 36 MB, a dimension header then dim² values), `suggestion_filter.txt`, `collocation.txt` and other files. Bunsetsu grouping rules are separate, in `src/data/rules/segmenter.def` (pairs of POS regexes with true/false) and `boundary.def` (PREFIX/SUFFIX penalties). The dictionary is mostly IPAdic 2.7.0 plus the Okinawa dictionary, under the IPAdic/ICOT notices.
- **Source**: github.com/google/mozc master 2b9916deb8204f121a91e6ddad7bf88f0567d706: `src/data/dictionary_oss/` (listing, `README.txt`, `dictionary00.txt`, `id.def`), `src/data/rules/segmenter.def`, `src/data/rules/boundary.def`
- **Confidence**: high
- **Why it matters here**: An own compiler needs only these plain files, which the current `sweet-dictc` already parses (id.def density check, connection matrix size check). Mozc's segmenter.def and boundary.def are a published, data-driven source of bunsetsu boundaries. The current lattice instead uses hand-coded PosClass rules (`crates/engine/src/converter/lattice.rs:885-910`), and segment boundaries are the unit of the cut-off judgment.

## Finding: SudachiDict needs a mapping layer because its POS system and costs differ from Mozc's

- **Claim**: SudachiDict, under Apache-2.0, publishes raw CSV lexicons (small, core, notcore) on S3. Core requires the small and core files; Full requires all three. fluentim's current compiler maps a fixed set of Sudachi POS triples to Mozc features and assigns fixed costs per lexicon (7500, 7800, 8100), because "Sudachi's costs are for morphological analysis and do not follow how often a word is used". It skips names, spelling variants and readings Mozc already has.
- **Source**: github.com/WorksApplications/SudachiDict `README.md` (raw source link, licence section); /home/yuta/Documents/fluentim `crates/dictc/src/sudachi.rs` lines 1-40; `nix/package.nix` lines 26-30 (sudachidict-raw v1 20261015)
- **Confidence**: high
- **Why it matters here**: A rewritten compiler must keep this policy layer (POS map, costs, filters) or replace it with an equivalent one, or AJIMEE-Bench accuracy may move. The charter forbids rebuilding the data itself, so these mapping rules are the only lever for SudachiDict.

## Finding: azooKey shards its LOUDS dictionary by first reading character

- **Claim**: azooKey's dictionary tests use per-first-character LOUDS files (`シ.louds`, `シ.loudschars2`, `シ0.loudstxt3` … `シ13.loudstxt3`) plus a `charID.chid` map, loaded by `DictionaryManagement/DataStructure/LOUDS.swift`.
- **Source**: github.com/azooKey/AzooKeyKanaKanjiConverter main 6da8174, tree `Tests/KanaKanjiConverterModuleTests/DictionaryMock/louds/` and `Sources/KanaKanjiConverterModule/DictionaryManagement/DataStructure/LOUDS.swift`
- **Confidence**: medium
- **Why it matters here**: A second product confirms LOUDS for an IME that runs zenz. Sharding by first character keeps lookups memory-mapped and partial, a possible alternative to one large FST. Caveat: only the file layout was inspected, not the code.

## Assigned questions — answers

- How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions? → On the output side, zenz gives P(surface prefix | context, reading) exactly by the chain rule, through teacher forcing of the prefix tokens. Only character prefixes that cut a token need a covering sum (Vieira et al. 2024). The reading sits in the prompt, so "unchanged whatever is typed to the right" needs a sum or bound over reading continuations r′. Since zenz is trained on the whole sequence including the input tokens (Zenzai paper §3.1), it can in principle propose and score r′ for a sampled or top-k beam estimate. Whether that works for zenz-v3.1 is unverified. Published systems use cheaper proxies instead: agreement over time (LocalAgreement-2 in Whisper-Streaming, the same idea as fluentim's stable:K), fixed lookahead (wait-k or mask-k, as in fluentim's hold = 3), boundary-aligned writes with a wait-k correction (Sarhangzadeh & Watanabe 2024), and per-token probability ratios against the argmax (azooKey `probabilityRatioToMaxProb`). For calibration, Google's streaming `stability` (0.0-1.0) shows the product form. Re-translation's LCP-based erasure gives per-flush labels: a flush is wrong if its prefix differs from the final conversion, which the typing replay can produce. Compared with today: fluentim's margin is a gap in nats between the top and the best rival from lattice N-best on the current reading only. It sums no probability mass over rivals and none over future readings. Future reading is handled only by hold and stable-K. A prefix probability would replace these with one calibrated "will not change" estimate. No product publishes a prefix-probability commit rule for kana→kanji, so this design is fluentim's own.
- Is a lattice plus dictionary still needed for candidates, or can the model's generation supply candidates? What dictionary format and compiler fit Mozc OSS and SudachiDict? → The comparable systems keep the lattice. Zenzai uses the dictionary lattice as the speculative draft and forces every model correction back through it as a prefix constraint, for faithfulness and speed. Pure generation hit repetition failures (worse CER), and was 9.8 versus 6.0 ms/char for small and 26.4 versus 6.9 for medium (NLP2025 P1-19). The cost is losing words the dictionary lacks (夜駆け). sweet-ime's generation path likewise needs a guard that the hiragana appear in the reading, plus a margin against the lattice. azooKey shows the middle path: model-driven candidates are prefix constraints from per-token alternatives with ratio above 0.25, realised by a constrained lattice search (N_best 3 when the ratio is above 0.5). On format, Mozc's own design is two LOUDS tries plus a token array with 16-bit POS and cost, and a succinctly compressed sparse connection matrix (Kudo et al. 2011). azooKey also uses LOUDS, sharded by first character. fluentim's current `fst` map plus dense i16 matrix already reads the plain Mozc OSS TSV, id.def and connection files, and the SudachiDict raw CSV through a POS/cost mapping layer. An own compiler can reuse that input contract. Mozc's segmenter.def and boundary.def are an available, data-driven source for the bunsetsu boundaries the cut-off judgment works on.

## Dead ends

- Apple/Microsoft/Google live conversion commit rules — no official public description found. Apple's support search turned up only third-party articles, and the fetched Apple page was about Live Captions, not ライブ変換.
- Mozc live or realtime conversion commit logic — not pursued. Mozc's realtime conversion is a prediction feature, with no published implicit-commit rule.
- zenz-v3.1 / v3.2 Hugging Face model cards — README empty; prompt format (including right context `` in v3.2) is documented only in azooKey `Docs/zenzai.md`.
- WebFetch on arXiv/ACL PDFs returned binary; text extracted locally with poppler `pdftotext` instead.
- libkkc / anthy — not researched; they have no neural model and no implicit commit, so they are less relevant than Mozc and azooKey for both judgments.
