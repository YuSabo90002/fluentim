# Evidence — domain

<!-- Written by one researcher role. Consumed by the decider. -->

Dimension: domain
Questions assigned: Which public Japanese corpora (license, size, reading annotations) can drive the typing replay, and how to turn them into romaji keystrokes? Can AJIMEE-Bench be vendored or pinned?; How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions?

## Finding: AJIMEE-Bench is one 132 KB JSON file at a fixed commit, CC BY-SA 3.0, with no tags or releases

- **Claim**: The data is the single file `JWTD_v2/v1/evaluation_items.json` (132,231 bytes, 200 items, 100 with non-empty `context_text`). Its fields are `index`, `context_text`, `input` (a katakana reading checked by hand), `expected_output` (a list of accepted surfaces), `original_text` and `splitted_input_for_limited_input_length`. The repository has 2 commits on main; the latest is `401666cd56d1a570c2021798b64b6da4396bfd45` (2025-01-13, "Rename Benchmark Name"). There are no tags or releases, and GitHub reports no LICENSE file (the license API returns 404). The README says the data follows its source and is under CC-BY-SA 3.0, while `utils.py` and `test_utils.py` are CC0 1.0. The file fetched from `raw.githubusercontent.com/azooKey/AJIMEE-Bench/401666cd…/JWTD_v2/v1/evaluation_items.json` has sha256 `e9eb668fd6aa14b1e26436f429b5550108af0a1dfd443b8cea0bcb3ab3028fca`.
- **Source**: https://github.com/azooKey/AJIMEE-Bench (README via `gh api repos/azooKey/AJIMEE-Bench/readme`; `gh api …/commits`; `gh api …/contents/JWTD_v2/v1`; `gh api …/license` → 404); sha256 and item counts taken from the file downloaded at that commit
- **Confidence**: high
- **Why it matters here**: Pinning is possible in either of two ways: a fixed-output fetch by commit URL plus sha256 (like the zenz weights in `nix/package.nix`), or a vendored copy with CC BY-SA 3.0 attribution. Charter SC2 needs "pinned public data". `crates/cli/src/ajimee.rs` already reads exactly this schema (`index`, `context_text`, `input`, `expected_output`, lines 9-15).

## Finding: AJIMEE-Bench and zenz training share Wikipedia as a source, so the conversion score may be optimistic

- **Claim**: AJIMEE-Bench takes 200 `kanji-conversion_a` items from the test split of the Japanese Wikipedia Typo Dataset v2. The zenz-v2.5 dataset's `train_wikipedia.jsonl` is built from a Japanese Wikipedia archive retrieved in February 2024. The Zenzai paper evaluates on the same JWTD-derived 200 items and estimates their readings "学習データと同様の方法で" (the same way as the training data), then corrects them by hand.
- **Source**: AJIMEE-Bench README (above); https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset; 三輪・高橋「ニューラルかな漢字変換システム Zenzai」NLP2025 P1-19, https://www.anlp.jp/proceedings/annual_meeting/2025/pdf_dir/P1-19.pdf (§4, evaluation)
- **Confidence**: medium
- **Why it matters here**: Item-level overlap was not checked. A relative comparison against the recorded baseline (charter SC3) is still valid, but the absolute AJIMEE accuracy may overstate quality on unseen text. This favours adding a second corpus that is not Wikipedia for the typing replay.

## Finding: Mozc's quality-regression TSVs are BSD-licensed, typed in hiragana, and in the format fluentim's eval files already use

- **Claim**: `src/data/test/quality_regression_test/` in google/mozc (commit `2b9916deb8204f121a91e6ddad7bf88f0567d706`) contains `oss.tsv` (500 data lines) and `regression.tsv` (183 data lines) with columns label, key (hiragana), value, command. Commands include `Conversion Expected`, `Conversion Match` (regex) and `Conversion Not Match`. The repository is BSD-3-Clause. fluentim's `eval/everyday.tsv` (171 data rows) and `eval/newwords.tsv` (49 rows) say they use "Mozc's evaluation.tsv" columns; they arrived with the sweet-ime import (`e9c02ca`).
- **Source**: `gh api repos/google/mozc/contents/src/data/test/quality_regression_test`; files fetched at that commit; mozc `LICENSE`; `/home/yuta/Documents/fluentim/eval/everyday.tsv:1-3`
- **Confidence**: high
- **Why it matters here**: These are typing-ready readings with accepted-variant regexes under a permissive license, but they are short phrases. They suit conversion and regression checks. They contain too little right context to exercise the multi-segment cut-off judgment.

## Finding: UD Japanese GSD has 8,100 hand-annotated sentences with readings, but no field gives the typed (orthographic) kana of an inflected word

- **Claim**: UD_Japanese-GSD at commit `33e7310b58308e85fd2b33a2fc3ef3e434f821c7` (tag r2.18/r2.19) has 7,050 train, 507 dev and 543 test sentences. Its LICENSE.txt is CC BY-SA 4.0. The README's legacy Google notice says Google claims no ownership of the underlying sentence text and provides it "AS IS". Each token's MISC field has `UnidicInfo` with lexeme reading (lForm), lemma, orth, orthBase and pron. The pron field is the surface pronunciation, with ー for long vowels and ワ for the particle は, e.g. `住民 → ジュウミン (lForm) / ジューミン (pron)` and `は → ハ / ワ`. For an inflected form such as `い` (居る), only the lexeme reading `イル` and pron `イ` are present.
- **Source**: https://github.com/UniversalDependencies/UD_Japanese-GSD (README "UniDicInfo" field list, LICENSE.txt, `ja_gsd-ud-test.conllu` lines 1-20, sentence counts by `grep -c '^# text'`)
- **Confidence**: medium
- **Why it matters here**: This is the largest permissively licensed, non-Wikipedia-derived corpus found with human readings, and it has bunsetsu labels (`BunsetuBILabel`), which could serve as segment ground truth. The typed reading must be rebuilt by rule: kana orth as is, lForm for uninflected words, lForm stem plus orth okurigana for inflected words, with pron as a check. These rules are untested here.

## Finding: JSUT basic5000 kana are pronunciation, not what a user types

- **Claim**: `jsut-label/text_kana/basic5000.yaml` (commit `1978271ca6212e1ea742da8f149160f5679e8971`, 5,000 entries, sha256 `9879f415…c8caef70`) writes 木曜日 as `もくよーび`, 上院議員は as `じょーいんぎーんわ` and 住民 as long-vowel `ー` forms. The licence is mixed: Wikipedia text CC BY-SA 3.0, Tanaka corpus CC BY 2.0, JSUT text CC BY-SA 4.0.
- **Source**: https://github.com/sarulab-speech/jsut-label (README, LICENCE.txt, `text_kana/basic5000.yaml` lines 1-40)
- **Confidence**: high
- **Why it matters here**: Converting ー back to う/い/お and わ back to は is ambiguous, so this corpus cannot feed romaji keystrokes directly. If used at all, its sentences need readings rebuilt by another method.

## Finding: the ITA corpus has inline orthographic ruby and is public domain, but it is tiny and unnatural

- **Claim**: mmorise/ita-corpus (commit `994844bcac6925c900fd4ab45beab11b0b9ea7bd`, Unlicense, "パブリックドメイン") has 424 sentences (324 recitation, 100 emotion). The `*_transcript_ruby_utf8.txt` files give per-word orthographic ruby, e.g. `旅行(りょこう)` and `宮殿(きゅうでん)`. A second column holds pronunciation (`リョコー`). The sentences are built for phoneme coverage (e.g. `ツァツォに旅行した`).
- **Source**: https://github.com/mmorise/ita-corpus (README; `recitation_transcript_ruby_utf8.txt` fetched at that commit)
- **Confidence**: high
- **Why it matters here**: It is a clean, freely vendorable reading-annotated set and works as a smoke test of the keystroke generator. It is too small and too unusual to measure wrong-commit rates on.

## Finding: the zenz-v2.5 dataset is large and reading-annotated, but it is zenz's own training data

- **Claim**: The dataset has `input` (katakana), `output` and `left_context` fields and about 190M pairs (36.5 GB of JSONL). It is CC BY-SA 4.0, with the llm-jp-corpus part under ODC-BY plus Common Crawl terms. Readings come from MeCab, ipadic-NEologd and jaconv. The card says reading accuracy was not prioritized. There is only a `train` split.
- **Source**: https://huggingface.co/datasets/Miwa-Keita/zenz-v2.5-dataset
- **Confidence**: high
- **Why it matters here**: Using it for evaluation would measure zenz on its training data. Its `*.jsonl` files cannot be tracked in the repository because `scripts/check-privacy.sh` check 2 bans tracked `*.jsonl` (lines 15-20, 151).

## Finding: KWDLC has readings but no licence; Tatoeba is CC BY 2.0 FR but has no pinned exports

- **Claim**: KWDLC (5,127 documents, 15,381 sentences, a per-morpheme reading field) states only that it is released for NLP research and that permission was not obtained from the copyright owners of the web documents. Tatoeba's downloads are CC BY 2.0 FR. They include a transcriptions export (sentence id, lang, script, username of last reviewer, transcription) that covers Japanese. These exports are rebuilt every Saturday, and the page offers no versioned URLs.
- **Source**: https://github.com/ku-nlp/KWDLC; https://tatoeba.org/en/downloads
- **Confidence**: medium
- **Why it matters here**: KWDLC cannot be vendored or pinned safely. Tatoeba could be used only by vendoring a dated snapshot, keeping just rows with a reviewer username, and adding attribution.

## Finding: fluentim already has a kana→romaji inverse, and it is sweet-ime-derived

- **Claim**: `crates/engine/src/romaji.rs:382` `pub(crate) fn display_romaji(reading)` inverts the built-in table (`BASE`, lines 11-62: Hepburn plus Kunrei variants, `nn`/`n'`/`xn` for ん, `-` for ー). It adds canonical Hepburn spellings (し→shi, ち→chi, じゃ→ja), emits `n'` for ん before a vowel, `n` or `y` and `n` otherwise, and doubles the next consonant for っ (`xtsu` when nothing follows). Its counterpart `to_hiragana` (line 377) is the forward composer. The file comes from the sweet-ime import.
- **Source**: `/home/yuta/Documents/fluentim/crates/engine/src/romaji.rs:1-12, 57-62, 377-440`
- **Confidence**: high
- **Why it matters here**: Keystroke generation is a solved inverse of the composer table. A deterministic generator can check that its output round-trips (`to_hiragana(keys) == reading`) for every corpus line. Because charter SC1 removes sweet-ime code, the replay generator must move to fluentim's own romaji composer when that is replaced.

## Finding: the privacy gate constrains where evaluation data and JSON readers may live

- **Claim**: `scripts/check-privacy.sh` bans tracked `*.jsonl` (check 2). Tracked `*.tsv` is allowed only when named in `scripts/privacy-tsv-allowlist.tsv`. JSON-reading functions (`serde_json::from_str/from_slice/from_reader/from_value`) are banned in `crates/fcitx5/src`, `crates/fcitx5/cpp`, `crates/input/src` and `crates/rule/src` (check 3c, lines 54-58).
- **Source**: `/home/yuta/Documents/fluentim/scripts/check-privacy.sh:10-62, 128-151`
- **Confidence**: high
- **Why it matters here**: The replay harness must read AJIMEE JSON outside the product crates, as `crates/cli/src/ajimee.rs` does today. Any vendored corpus has to be `.json`/`.tsv` with an allowlist entry, or fetched by Nix.

## Finding: today's cut-off judgment is five per-segment hold conditions plus a right-hand segment count

- **Claim**: A segment may flush when `hold_reasons` is empty and it has `hold` input segments to its right. The conditions (`crates/rule/src/rule.rs:74-107`) are:
  - `margin >= threshold_nats` (3.0);
  - not (`homophone_gap <= strong_nats` (1.39) with no segment to the right);
  - not reselected;
  - agreement with the lattice draft (`agree`);
  - no unknown dictionary word.

  The defaults are `RuleConfig::default` (rule.rs:53-58: threshold 3.0, strong 1.39, hold 3, right_context 3), and `flush_count` takes leading segments only (rule.rs:139-141).
  - `margin_i` (`crates/rule/src/logic.rs:193-210`) is the zenz score of the top candidate minus the best score of any candidate whose span i differs in surface or boundaries, with infinity when there is none.
  - `homophone_gap` (logic.rs:291-311) is the top-minus-second gap of segment-reading alternatives scored with no left context (`crates/rule/src/engine.rs:314-327`).
  - Candidates are the lattice n-best (10) plus per-segment insertions (engine.rs:264-311).
  - `stable_k` (`crates/rule/src/stable.rs:29-45`, default 1, `crates/fcitx5/src/config.rs:15-18`) can additionally require boundaries to survive K−1 judgments.
- **Source**: the files and lines above
- **Confidence**: high
- **Why it matters here**: This is the baseline the new judgment must not be worse than (charter SC3, SC4). The README (line 55) and `config.rs` call 3.0 and 1.39 measured values, but the measurement data is not in the repository.

## Finding: today's zenz score is a whole-sentence probability that includes EOS, conditioned on the reading typed so far as if it were complete

- **Claim**:
  - `Zenz::score` returns, for each candidate, the summed log-probability of its tokens plus the EOS token (`crates/zenz/src/lib.rs:172-176`, `cum[end] + log_prob(end, eos)` at line 281).
  - The prompt is `[EE02 context] EE00 reading-in-katakana EE01` (lib.rs:1-5, 82-104), so the model conditions on the reading as if it were the whole input.
  - The IME passes `cut: Some(self.reading.len())` (`crates/input/src/lib.rs:316-317`), so the truncated-reading cuts in `logic::cut_points` (logic.rs:244-249) are not used in the IME.
  - The same trie pass already computes the cumulative log-probability `cum[i]` at every intermediate node (lib.rs:272-276), which equals the output-prefix log-probability.
- **Source**: the files and lines above
- **Confidence**: high
- **Why it matters here**: `margin_i` is a max-versus-max gap between two complete hypotheses inside a finite candidate pool. It is not a probability that "the text left of the boundary will not change". A prefix probability P(output starts with y≤i | reading, context) is available with no extra forward passes: read `cum` at the segment end and leave out the EOS term.

## Finding: the zenz-v3.1 tokenizer is character-level, so character-boundary prefix probabilities are exact

- **Claim**: The `vocab.json` of zenz-v3.1-xsmall and zenz-v3.1-small are byte-identical (sha256 `67fd752abb091e649a9bb08bcb2b52b27cd6e3893ff5ee6e391e5555c0a90e0f`, 6,000 entries). Decoding them with the GPT-2 byte map gives 5,402 entries that are valid UTF-8, of which 5,398 are a single character and the other four are the special tokens `<s>`, `</s>`, `[PAD]` and `[UNK]`. The remaining entries are byte-fallback fragments. `merges.txt` merges bytes into characters. The Zenzai paper describes "Byte-Fallback 付き文字レベルトークナイザ … 語彙数は 6000".
- **Source**: https://huggingface.co/Miwa-Keita/zenz-v3.1-xsmall/resolve/main/vocab.json and the `-small` copy (decoded locally); NLP2025 P1-19 §4
- **Confidence**: high
- **Why it matters here**: For a segment boundary at a character position, P(prefix) is exactly the product of token probabilities up to that character. The "prompt boundary problem" of multi-character BPE (next finding) does not arise for zenz-v3.1 outputs. It would arise again if a future model used merged tokens.

## Finding: with multi-character tokens, a character prefix probability needs a sum over token coverings

- **Claim**: Vieira et al. show that token-level LMs are sensitive to where a prompt ends (the "prompt boundary problem"). A character-string prefix probability is the total probability of the set of token strings that cover it, which can be exponentially large. They give exact algorithms and a beam approximation that works with small beams.
- **Source**: Vieira, LeBrun, Giulianelli, Gastaldi, DuSell, Terilla, O'Donnell, Cotterell, "From Language Models over Tokens to Language Models over Characters", ICML 2025, https://arxiv.org/abs/2412.03719 (PDF text: "prompt boundary problem", "covering", "beam search" §2-3)
- **Confidence**: high
- **Why it matters here**: This bounds the design. With zenz-v3.1 the covering is a single path. A future own model or head with merged tokens would need this correction or would bias segment-boundary probabilities. Phan et al. (https://arxiv.org/abs/2406.16829) make the same point for sampling bias.

## Finding: zenz does not marginalise over future reading; the input-before-output format conditions on a finished reading

- **Claim**: The zenz-v3 format puts the whole katakana input before the output tag (`<context><input_katakana><output></s>`). zenz-v3.2 adds `` plus right context. The Zenzai paper trains with next-token cross-entropy over the whole sequence `S = [<boc>, c…, <boi>, i0…in, <boo>, o0…om, <eoo>]`, so the input tokens are also in the loss. That suggests zenz also models P(reading | context), but the v3/v3.1 training recipe is not published (the HF model card is empty).
- **Source**: https://github.com/azooKey/AzooKeyKanaKanjiConverter `Docs/zenzai.md` (develop @ `6da8174`, 用語 section); NLP2025 P1-19 §3.1; https://huggingface.co/Miwa-Keita/zenz-v3.1-small (empty README)
- **Confidence**: medium
- **Why it matters here**: The charter's quantity is the probability that the left text survives any continuation r′ of the reading: P(y≤i | r, c) = Σ_{r′} P(r′ | r, c) · P(y≤i | r r′, c). zenz gives the second factor directly. The first needs either sampled reading continuations (from zenz itself, if its loss covered the input, or from a kana model built from public corpora) or a proxy, such as today's requirement of `hold` typed segments to the right. Whether zenz-v3.1 scores katakana continuations sensibly can be checked empirically on the replay.

## Finding: sampling future source continuations works for simultaneous MT, but costs about n forward passes per step

- **Claim**: TAF (Ouyang et al., CMU and NVIDIA) samples n=10 source continuations of length l=10 with an LLM (top-k 10). It translates each, takes a majority vote over the next target token, and writes when the vote frequency is at least τ (swept 0.5–1.0). The gains saturate at l≥6, n≥4. Per-step time with a 0.2B MT model rose from 72 ms to 1067 ms (A6000 GPU). PsFuture (EMNLP 2024) instead appends pseudo-future tokens and compares output distributions, with no extra training.
- **Source**: https://arxiv.org/html/2410.22499v2 (§3, Table 1, hyper-parameter sweeps); https://aclanthology.org/2024.emnlp-main.111/
- **Confidence**: high
- **Why it matters here**: Monte Carlo marginalisation over reading continuations is the literature's way of estimating the charter's quantity, but its cost scales with n. Under the CPU-only veto and "今より遅くしない", n and l must be bounded and the continuations must share the prefix KV, or a cheaper proxy (a pseudo-future or a hold-based lookahead) is needed.

## Finding: LocalAgreement-n commits the longest common prefix of n consecutive outputs, and fluentim's stable_k is a boundary-only form of it

- **Claim**: LocalAgreement-n outputs "the longest common prefix of the model on n consecutive source chunks". Liu et al. (Interspeech 2020) introduced it, and Polák et al. (IWSLT 2022) found n=2 most effective against hold-n and wait-k. Whisper-Streaming uses LocalAgreement-2 and reports 3.3 s latency on long-form speech. Liu et al. report ASR latency cut by 83% to 0.8 s for +1% absolute WER. fluentim's `stable_k` counts a segment only after its boundaries survive K−1 reflected judgments (`crates/input/src/lib.rs:55-62`, `crates/rule/src/stable.rs:29-45`), with K=1 by default.
- **Source**: Macháček, Dabre, Bojar, "Turning Whisper into Real-Time Transcription System", https://arxiv.org/html/2307.14743 (§ policy); Liu, Spanakis, Niehues, https://arxiv.org/abs/2005.11185
- **Confidence**: high
- **Why it matters here**: Agreement across keystrokes is a model-free stability signal that already exists in the code (currently off). It can be combined with, or compared against, a prefix-probability threshold in the replay at no inference cost.

## Finding: an adaptive simultaneous-MT policy writes when the top-token probability exceeds a threshold that depends on lookahead

- **Claim**: Zheng et al. (ACL 2020) compose wait-k models. At lag k = |x| − |y| they WRITE when k ≥ k_max or (k ≥ k_min and p_top ≥ ρ_k), and READ otherwise. ρ_k decreases linearly from ρ_1 to ρ_10 (18 settings tested). They report up to +2 BLEU single-model and +4 BLEU with an ensemble over wait-k at equal latency.
- **Source**: Zheng, Liu, Zheng, Ma, Liu, Huang, "Simultaneous Translation Policies: From Fixed to Adaptive", ACL 2020 pp. 2847-2853, https://aclanthology.org/2020.acl-main.254 (Algorithm 1 and §4)
- **Confidence**: high
- **Why it matters here**: This maps directly onto fluentim: lag corresponds to the number of typed segments to the right (`hold`), and p_top to the segment prefix probability. A threshold per right-context depth replaces the single `threshold_nats` plus fixed `hold = 3`, and can be fit on the replay.

## Finding: STACL's wait-k trains prefix-to-prefix, which zenz is not documented to do

- **Claim**: STACL trains the model to generate the target concurrently with the source prefix, always k words behind, with implicit anticipation. The Zenzai paper describes training pairs built from whole sentences and does not mention truncated-input pairs.
- **Source**: Ma et al., "STACL: Simultaneous Translation with Implicit Anticipation and Controllable Latency using Prefix-to-Prefix Framework", https://arxiv.org/abs/1810.08398 (abstract); NLP2025 P1-19 §3-4
- **Confidence**: medium
- **Why it matters here**: Prefix probabilities from zenz on a mid-sentence reading are out of its training distribution. Raw probabilities may be miscalibrated there, which is why the charter asks for calibration on the replay. This also motivates the later conditional milestone (a head trained for the cut-off judgment).

## Finding: re-translation and streaming-ASR literature define flicker and stability metrics the replay can report

- **Claim**: Arivazhagan et al. define erasure E(i) = |o_{i−1}| − |LCP(o_i, o_{i−1})| and normalised erasure NE. They reduce it with mask-k (hide the last k target tokens while the source is incomplete) and biased beam search toward earlier outputs. Shangguan et al. define the unstable partial word ratio (UPWR) and the unstable partial segment ratio (UPSR) for streaming RNN-T, and show that model choices can raise instability by 40–90%.
- **Source**: Arivazhagan et al., "Re-translation Strategies for Long Form, Simultaneous, Spoken Language Translation", https://arxiv.org/abs/1912.03393 (§3.1, §4.2-4.3); Arivazhagan et al., "Re-translation versus Streaming", IWSLT 2020, https://arxiv.org/abs/2004.03643; Shangguan et al., Interspeech 2020, https://arxiv.org/abs/2006.01416 (§2)
- **Confidence**: high
- **Why it matters here**: A fluentim commit cannot be erased, so wrong-commit rate is the cost metric. The preedit display (judged surfaces shown before flush) is a re-translation view, and an erasure-style metric on the preedit would measure visible flicker. mask-k is the same idea as `hold`.

## Finding: calibration should be fit on held-out replay data, and the threshold chosen on a risk-coverage curve

- **Claim**:
  - Guo et al. (ICML 2017) find modern networks poorly calibrated. They recommend temperature scaling (a single scalar T on logits, the simplest extension of Platt scaling) and summarise miscalibration with Expected Calibration Error (ECE).
  - Geifman & El-Yaniv build a selective classifier on a trained network. It abstains to guarantee a user-set risk with high probability while keeping coverage as high as possible, e.g. 2% top-5 ImageNet error at about 60% coverage with probability 99.9%.
- **Source**: https://arxiv.org/abs/1706.04599 (PDF §3 ECE, §4.2 temperature scaling); https://arxiv.org/abs/1705.08500 (abstract and §1)
- **Confidence**: high
- **Why it matters here**: Wrong-commit rate is the risk and 1 − hold rate is the coverage. The replay gives labels per flush (does the flushed prefix equal the gold prefix?). A monotone mapping or temperature fit on one split, with a threshold chosen on another split for a target wrong-commit rate, makes the calibration data and method reproducible, as SC4 requires. Since temperature scaling does not reorder outputs, it changes only where the threshold falls.

## Finding: Zenzai verifies a lattice draft greedily and uses no probability threshold or partial commit

- **Claim**: Zenzai treats the statistical converter's best candidate as a speculative-decoding draft. Where a draft token is not zenz's argmax, it returns that token as a required-prefix constraint and re-converts. It caps inference at `inferenceLimit` (1 per keystroke on macOS), carries constraints across keystrokes, and reports about 40 ms per operation. It shows results as live-conversion candidates and does not discuss committing partial results.
- **Source**: https://zenn.dev/azookey/articles/ea15bacf81521e; NLP2025 P1-19 §3.2 and Algorithm 1; `Docs/zenzai.md` in AzooKeyKanaKanjiConverter
- **Confidence**: medium
- **Why it matters here**: The closest neural kana-kanji system has no cut-off judgment to borrow. Its argmax-agreement test is a zero-cost stability signal (is the top surface the greedy output?) that could feed the judgment, but the calibration has to be fluentim's own.

## Finding: upstream sweet-ime tunes its zenz margins per model size, so the probability scale depends on the model

- **Claim**: Upstream v1.4.1 `ZenzReranker::new` selects `(mix, generate_margin, generate_margin_long, generate_spelled_margin)` by `(n_layer, n_embd, vocab)`: (0.70, 1.0, 0.8, 0.8) for small (12, 768, 6000) and (0.70, 3.0, 3.0, 2.0) for xsmall (6, 512, 6000). It uses `override_margin` 0.35 nats, set to 0 mid-sentence.
- **Source**: `/tmp/claude-1000/s/310953196983/scratchpad/upstream/sweet-ime` (v1.4.1-10-g645f892) `crates/zenz/src/lib.rs:552-572, 764-780`
- **Confidence**: high
- **Why it matters here**: Upstream found it needed per-model nats thresholds. Any prefix-probability or margin threshold in fluentim must be calibrated per model (xsmall default, small selectable through `zenz_model`), and again after any kernel or numeric change of the new runtime.

## Assigned questions — answers

- Which public Japanese corpora (license, size, reading annotations) can drive the typing replay, and how to turn them into romaji keystrokes? Can AJIMEE-Bench be vendored or pinned? → Usable: AJIMEE-Bench (200 items, CC BY-SA 3.0, hand-checked katakana readings, Wikipedia-derived), Mozc `quality_regression_test` `oss.tsv`/`regression.tsv` (about 680 hiragana-keyed phrases, BSD-3, same format as fluentim's 220-row `eval/*.tsv`), UD Japanese GSD (8,100 sentences, CC BY-SA 4.0 annotations; typed readings must be rebuilt by rule from UniDic lForm/pron) and the ITA corpus (424 sentences, public domain, orthographic ruby, smoke test only); JSUT kana (pronunciation), the zenz-v2.5 dataset (zenz training data, jsonl banned from tracking), KWDLC (no licence) and Tatoeba (unversioned exports, needs a vendored snapshot) are rejected or limited. Keystrokes come from inverting the composer table — today `display_romaji` at `crates/engine/src/romaji.rs:382` (n' before vowels/n/y, doubled consonant for っ, Hepburn spellings) — with a `to_hiragana` round-trip check, rebuilt on fluentim's own composer for SC1. AJIMEE-Bench can be pinned by commit `401666cd56d1a570c2021798b64b6da4396bfd45` plus sha256 `e9eb668fd6aa14b1e26436f429b5550108af0a1dfd443b8cea0bcb3ab3028fca` (no tags or releases) or vendored with CC BY-SA 3.0 attribution, its JSON read outside the product crates.
- How to compute a prefix-probability cut-off judgment with an autoregressive kana→kanji model (marginalising over continuations of the reading, beam or sampling bounds, calibration), and how it compares with today's margin conditions? → Marginalising over output continuations for the reading typed so far is free under the chain rule: drop the EOS term and read the cumulative log-probability at the segment end, which fluentim's trie pass already computes (`crates/zenz/src/lib.rs:272-281`), exact at character boundaries because zenz-v3.1's tokenizer is character-level (multi-character tokens would need Vieira et al.'s covering or beam correction). Robustness to future reading, P(y≤i | r, c) = Σ_{r′} P(r′|r,c) P(y≤i | r r′, c), is not given by zenz, whose prompt treats the reading as complete; the literature estimates it by sampling n continuations and voting (TAF, n≈4–10, l≈6–10, roughly n× compute), pseudo-futures (PsFuture), a lag-dependent probability threshold (Zheng et al. ρ_k) or agreement across consecutive updates (LocalAgreement-2, which matches fluentim's `stable_k`); zenz may model readings since its loss covers input tokens (medium, unverified for v3.1). Calibration fits temperature or monotone scaling on replay labels and picks the threshold on the wrong-commit vs hold risk-coverage curve on a held-out split, per model. Today's `margin_i` (logic.rs:193-210) is a max-vs-max whole-sentence gap including EOS over a 10-best-plus-insertion pool, conditioned on the full typed reading, with threshold 3.0 nats, plus homophone gap ≤1.39 with no right segment, draft agreement, unknown word and `hold` 3 typed segments (rule.rs:53-107, 139-141); a prefix probability adds the mass of all completions and removes the dependence on the candidate pool, but still needs `hold`/lookahead or continuation sampling to cover future reading.

## Dead ends

- The zenz-v3.1-small Hugging Face model card is empty and gives no prompt format, training data or loss details; the Zenzai docs and the NLP2025 paper were used instead.
- The AJIMEE-Bench repository has no LICENSE file, tags or releases; the licence is stated only in the README.
- arXiv PDFs fetched through WebFetch came back as binary; text was extracted with pdftotext from the poppler-utils Nix store path instead.
- The arXiv abstract for Zheng et al. 2020 does not state the decision rule; the ACL Anthology PDF (Algorithm 1) does.
- No public typed-keystroke corpus (real romaji key logs) under an open licence was found; keystrokes must be synthesised from readings.
- No source documents whether zenz-v3.1 was trained on truncated (prefix) readings or whether its input-token predictions are usable as a reading language model.
- The BCCWJ and Kyoto University Text Corpus (Mainichi) need paid or restricted licences and were not pursued.
