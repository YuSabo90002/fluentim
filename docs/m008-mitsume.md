# M008 の結果（Mitsume を既定の変換器にする）

M008 で確かめたことと、その結果をまとめる報告です。後のタスクがこの文書に節を足していきます。測った数はすべて評価コマンド `fluentim-eval`（`docs/evaluation.md`）かテストが出したもので、どこから写したかを書きます。

## Mitsume のクレート

固定した mitsume-engine（mitsume-core と mitsume-ggml、コミット `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`、`nix/mitsume.nix`）の包みは、新しいクレート `fluentim-mitsume`（`crates/mitsume`）にあります。M006 で評価の中に書いた実行の包み（`Mitsume`・`Converted`・`MitsumeSegment`・`DagEdge`・`cpu_features`・`THREADS_ENV`・`BUNDLE_FILES`）と判定器（`MitsumeJudge` ほか、`fluentim_mitsume::judge`）をそのまま移しました。`result hash` の定義は変えていません。評価は `fluentim_eval::mitsume` と `fluentim_eval::mitsume_judge` から同じ名前で使えます（ビルド時に埋める `default_bundle_dir`・`engine_commit`・`model_revision` だけが評価に残ります）。移した後も `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` と `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` です。

このクレートが呼ぶのは `GgmlRuntime::open` と、読みを変換する公開の `GgmlRuntime::convert` だけです。`open_keys`・`convert_live`・`record_input`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`commit` は呼びません（INTENT N2、C9）。この milestone のこのタスクでは IME・既定・Nix のファイルは何も変えていません。

## wave 1 の確かめ

### 英語の経路

English path (spellings as own segments, remaining reading by public convert): yes

オーナーの判断（INTENT C9、原文のまま）: 「fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。」

- 英語かどうかは fluentim の SCOWL の判定（M007）が決めます。綴り（`judge_spelled` の `spellings`）は打った大文字・小文字のまま 1 つの区切りとして出し、その前後のかなの区切りを 1 つずつ Mitsume で変換します。区切りの左の文脈は、要求の文脈にその区切りより前の表記（前のかなの区切りの 1 位と、打ったままの綴り）を足したものです（SYNTHESIS「Fixed spans」と同じ形）。
- 確かめたテスト: `crates/mitsume/tests/stretch.rs`。`kyouhatest`（読み `きょうはてすと`、`てすと` の上に綴り `test`）は `きょうは` を要求の文脈で変換して `test` をそのまま足す。`KeyBoard` が 2 つのかなの区切りの間にあるとき（`あたらしい`・`KeyBoard`・`をかいました`、要求の文脈 `私は`）、後の区切りを `私は` + 前の区切りの 1 位 + `KeyBoard` の文脈で変換する。綴りが先頭のとき（`GitHub` + `でこうかいしました`）は `GitHub` が文脈になる。どの呼び出しも成功し、候補が 1 つ以上あり、文節が区切りをちょうど覆って 1 位を綴る。同じ区切りを同じ広げた文脈で続けて変換すると、`Converted` が点数のビットまで同じ。
- 使った公開の項目（固定版のソース、`crates/mitsume-ggml/src/lib.rs` と `crates/mitsume-core/src/engine.rs`）: `GgmlRuntime::open`（lib.rs:843）、`GgmlRuntime::convert(context, reading, limit)`（lib.rs:1029、中で `engine.open(context, reading, limit)` と、あれば LM の融合 `run_three_tier` を呼ぶ）、公開のフィールド `GgmlRuntime.engine`（lib.rs:834）の `Engine::segment_candidates`（engine.rs:2262）と `Engine::user_lattice`（engine.rs:1296）、`Conversion` の `candidates`・`split`・`path_segments`・`edge_info`・`lattice_edge_info`・`text`・`pruned_dag`（engine.rs:360–427）。非公開の項目、手を入れたエンジン、`open_keys` はどれも要りませんでした。
- `open_keys` と `english.dat` は IME では使いません。`GgmlRuntime::open` は束に `english.dat` があれば読み込みます（lib.rs:913）が、それを読むのは `open_keys` だけで、このクレートは呼びません（`crates/mitsume/src` に `open_keys` はありません）。

### IME のスレッドの数での繰り返し

repeat at IME threads: identical

- IME の Mitsume のスレッドの数は `fluentim_mitsume::ime_threads()`: `std::thread::available_parallelism()` を `1..=8` に収めたもの（わからないときは 1）。この機械（16 CPU）では 8。
- 確かめたテスト: `crates/mitsume/tests/repeat.rs`。`ime_threads()` のスレッドで開いた新しいエンジンが、24 個の読み（左の文脈あり・なし、長い読み、ー・っ・小さいかな・句読点、`stretch.rs` の綴りの後の広げた文脈）を変換し、別の読みを 4 つ変換し、また同じ 24 個を変換すると、`Converted` が点数のビットまで同じ。最初のエンジンを捨ててから開いた 2 つ目の新しいエンジンも同じ結果を出す。このテストのエンジンは 1 つずつ順に動かし、2 つが同時に変換することはありません（M006 で、1 つのプロセスの中で 2 つの Mitsume が同時に変換すると繰り返しが同じにならないとわかったため。INTENT E6）。

### 品質の回のスレッドの数（1 と 8）

quality threads 1 vs 8 (reduced result hash): equal

- 1 スレッド: `eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` の `result hash: 0dfff88400b45175`（`--engine mitsume --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.7`、`quality threads: 1`）。
- 8 スレッド: 新しく足した `--quality-threads 8` で `fluentim-eval --engine mitsume --subset reduced --latency-passes 0 --threshold-nats 2.7 --quality-threads 8` を（ネットワークなしで）実行した `result hash: 0dfff88400b45175`。`== data ==` から `== mitsume ==` までで違う行は `quality threads: 8` の 1 行だけでした。
- 2 つが同じなので、後の報告の品質の回を IME のスレッドの数で回しても `reduced` の結果は 1 スレッドと変わりません（SYNTHESIS「Evaluation thread count」）。スレッドの数を変えても同じになることは INTENT E6 では求めておらず、ここに記録するだけです。

### 未知語の信号

unknown-word signal: yes

- 固定版の公開の API から読めます。`Engine::user_lattice(reading)`（engine.rs:1293–1300、公開）は `open` が変換するのと同じ格子（「`open` builds the same」）の辺を、変換の辺と同じ順で、それぞれの `kinds`（`lexicon::Edge.kinds`、lexicon.rs:40–49、公開）と利用者の語かどうかとともに返します。エンジン自身は `kinds == KIND_PASS`（lexicon.rs:29）で利用者の語でない辺を「純粋な素通しの予備の辺」（`pass_only`、engine.rs:317–319 と 1569–1571、非公開のフィールド）としています。`MitsumeSegment.unknown` はこれと同じ決まりを公開の項目で写したもので、文節の道のすべての辺が素通しの辺なら `Some(true)`、辞書・数・ラテン文字の辺が 1 つでもあれば `Some(false)` です。変換が格子の後に足した辺（記号など、`push_edge`、engine.rs:575–600）は素通しとして数えます。`user_lattice` の辺が変換の辺（`Conversion::lattice_edge_info`、engine.rs:387）と位置と表記で合わないときは `None` にします。
- `unknown` は `result hash` に入れません（`judge::hash_call`）。M006 の hash はそのままです。
- 確かめたテスト: `crates/mitsume/tests/engine.rs` の `unknown_word_signal`。M006 の 8 個の読みのすべての文節で `Some`、`とうきょう` の文節は `Some(false)`、`ゑゐゎ` の先頭の文節 `ゑ` は `Some(true)`。
- この信号を IME の保留の条件に使うかどうかは後のタスク（INTENT E4）で測って決めます。今の `MitsumeJudge` の `SegmentView.unknown` は M006 のまま `false` です。

## IME の Mitsume の判定（T005）

`converter = mitsume` の IME は `fluentim_mitsume::ImeJudge`（`crates/mitsume/src/ime.rs`）で判定します。既定の変換器は `sweet` のままです。

- 固定区間（編集モード）: 読みをすべての固定の終わりで分けます。表記の決まった区間（`surface: Some`）はそのまま 1 つの文節にし（確信度は無限大、候補はその表記だけ）、`surface: None` の区間は越えられない区切りとして扱います。ほかの区切りは 1 つずつ公開の `convert` で変換し、左の文脈は要求の文脈にその区切りより前の表記（決まった表記・打ったままの綴り・前の区切りの 1 位）を足したものです（SYNTHESIS「Fixed spans」）。文節の位置は読み全体のバイト位置に直します。
- 英語の綴り: SCOWL の判定（M007）が決めた綴り（`judge_spelled` の `spellings`）は `logic::check_spellings` で確かめ、固定の区切りをまたぐものと決まった区間に重なるものは使いません（`logic::usable_spellings`、`logic::truncate_spellings`）。使う綴りは打った大文字・小文字のまま 1 つの文節になり、候補の先頭は綴り、その後にその綴りのかなを同じ左の文脈で 1 つの区切りとして変換したときの Mitsume の候補が続きます（Ctrl+J で両方に読める語のかなも出る）。この文節の確信度は、その Mitsume の候補の 1 位と 2 位の点の差です（2 つ未満なら無限大）。ただし読みの最後にある綴り（終わりが読みの終わり、まだ打っている途中の英単語）の確信度はいつも 0.0 で、閾値で必ず保留され、Space・句読点・Enter で確定します（`homophone_gap` は無限大のまま）。オーナーの判断（2026-12-16、原文のまま）: 「末尾の英単語は保留 (推奨) — 読みの最後にある英単語（まだ打っている途中）は必ず未確定にし、Space などで確定させます。途中にある英単語は今の決め方のままです。直す範囲がいちばん狭く、打っている途中の語を勝手に確定しないという N5 の狙いにも合います。」これがないと、ハーネスの左の文脈では打つ途中の `KeyBoa`（読み `けyぼあ`）の確信度が 3.30 になって閾値 2.0 を超え、途中で確定して (29) の `KeyBoard` + Space が `家yboard ` になりました。確かめたテスト: `crates/mitsume/tests/ime.rs` の `trailing_spelling_is_held`。
- 保留の条件（SYNTHESIS「Hold conditions」）: すべての文節で `agree = true`、`unconstrained_differs = None`（不一致の条件は使わない）。同音の保留は継ぎます（オーナーの判断 2026-12-16、原文のまま: 「同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。…」）: 読みの最後の文節（終わりが読みの終わり）が `convert` した区切りから来たとき、その文節の読みだけを左の文脈なしで `Mitsume::convert("", 文節の読み, 10)` で変換し、その候補に `logic::homophone_gap` を掛けたものを `homophone_gap` にします（sweet の経路の「文節の読みだけで点を付ける」と同じ定義で、zenz の代わりに Mitsume の候補）。この変換も数えて hash に足します（区切りの変換の後）。ほかの文節、決まった区間、綴り、`length_bound` の応答の文節は無限大です。規則の `strong_nats` は `converter = mitsume` で行がなければ `MITSUME_STRONG_NATS`（仮に 1.39、今の IME と同じ値。T008 が合わせ直す）です。たとえば `KeyBoard` を打つ途中の読み `け` は、文脈なしの Mitsume の候補（`家` −22.18、`科` −22.19 …）から同音の差 0.015 になり、1.39 以下なので同音の条件で保留されます。`unknown` は `CARRY_UNKNOWN_WORD` が `true` のとき Mitsume の未知語の信号（`Some(true)`）をそのまま出します。T007 が E4 の決まりでこれを `false` にしました（下の「未知語の保留の持ち込み」）ので、今はいつも `false` です。
- 長さの上限: 束の `config.json` の `pruner.max_tokens`（256）から `<bos>`・`<sep>`・`<eos>` の 3 を引いた 253 文字が 1 つの区切りの上限です（左の文脈が先に縮む）。越える区切りがあれば何も変換せず、区切りごとにひらがなの文節を 1 つずつ返して `length_bound = true` にします（エラーにしない）。決まった区間と綴りはその表記のまま。`crates/mitsume/tests/ime.rs` の `length_bound_at_the_boundary` が 253 文字と 254 文字で確かめます。
- 呼ぶのは `Mitsume::convert`（固定版の公開の `GgmlRuntime::convert`）だけです。`open_keys`・`record_input`・`convert_live`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`remove_extra_dict`・`commit` は呼ばず、打った内容は要求の間で何も残しません（INTENT N2）。同じ要求を新しい判定器と、ほかの変換を何度もした後の判定器で判定すると、点数のビットまで同じ応答になります（`repeat_identity`）。
- 変換のたびに呼び出しの数を数え、`judge::hash_call(h, 文脈, 変換した読み, 結果)` を呼んだ順に FNV-1a に足します（`take_calls`、`hasher`）。

### 未知語の保留の持ち込み（T007、INTENT E4）

unknown_word on Mitsume: dropped

- 決まり（SYNTHESIS「Hold conditions」、E4）: 未知語の信号があり（上の `unknown-word signal: yes`）、dev の分割でこれを入れても誤確定率が上がらないとき（主の回の誤確定率 ≤ `unknown_word off` の行の誤確定率）に持ち込む。
- 測った報告: `eval/baseline/m008-mitsume-dev-ablation.txt`（`CARRY_UNKNOWN_WORD = true` のこのタスクの木から作った `.#eval` で、通信を切って 1 回動かした標準出力をそのまま。`args: --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --ablation`。品質だけで遅延は測っていません。`quality threads 1 vs 8` が `equal` なので `--quality-threads 8` は付けていません）。
- 主の回（未知語の保留あり）: `== typing ==` の `wrong-commit rate: 3.06%`（`hold rate: 64.85%`、`keystrokes until flush: mean 17.298`）。
- 外した回: `== ablation ==` の `unknown_word off: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298`。
- 3.06 % > 3.05 % なので持ち込みません。`crates/mitsume/src/ime.rs` の `CARRY_UNKNOWN_WORD` は `false` で、`SegmentView.unknown` はいつも `false` です。dev の分割だけで決め、テストの分割は使っていません。
- 同じ報告の `homophones off` の行（`wrong-commit rate 3.06%, hold rate 64.85%, keystrokes until flush mean 17.297`）は参考です。同音の保留はオーナーの判断で継ぎ、`strong_nats`（ここでは仮の 1.39）は T008 が合わせ直します。

### english.dat の扱い

english.dat in the IME: unused

- オーナーの判断（INTENT C9、原文のまま）: 「fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。」
- `english.dat` は束に入っていて `GgmlRuntime::open` が読み込みます（IME の読み込みの行は `english.dat: yes`）が、`ImeJudge` はそれを読みも参照もしません。読みの変換（`convert`）は english.dat を使いません（使うのは `open_keys` だけ、上の「英語の経路」）。
- 確かめたテスト: `crates/mitsume/tests/ime.rs` の `english_dat_is_unused`。入れた束（`FLUENTIM_TEST_MITSUME_IME`、`english.dat` あり）と `.#mitsume-v1-nano`（`FLUENTIM_TEST_MITSUME`、なし）で開いた `ImeJudge` が、決まった要求の一覧（文脈あり・なし、決まった固定区間と区切りだけの固定区間、入力機械が作った綴り `kyouhatest,`・`kyouhatest`・`KeyBoard,`・`Made`・`GitHub,`、ラテン文字を含む読み `usbめもりをかう`・`html5のぺーじ`）に、点数のビットまで同じ `Response` を返し、hash も同じです。

### N5: Mitsume で変わる場面

INTENT N5（判断）: 「silently change what the owner sees or commits while typing」をしないため、変換器を Mitsume にしたことで変えた D-Bus ハーネスとテストの場面と、その理由をここに書きます。既定の変換器（`sweet`）の場面はどれも変えていません。ハーネスは (10b) で `converter = mitsume` のまま編集モードの場面 (19)–(22) と英語の場面 (28)–(32) を同じ確かめでもう一度回します（ラベルの頭が `mitsume: `）。

| 場面 | 前の期待 | Mitsume での動き | 理由 |
|------|----------|------------------|------|
| (19)(20) 編集モード「nothing committed」「Escape commits nothing」「Enter commits nothing」 | フォーカスし直してから何も確定していない | `kyouhaamegafuru.` を打つ途中で、確信度の高い先頭の `今日` が暗黙の確定で先に出る（BackSpace の前）。編集モードは何も確定しない | Mitsume の確信度（1 位と 2 位の差）は先頭の `今日` で閾値 2.0 を超える。Mitsume の繰り返しでは BackSpace より後に確定したものだけを数える（`edit_commit()`）。編集モードを開く・戻す・Enter を食べることの確かめは同じ |
| (31)(32) 両方に読める語（`made`） | 綴りとかなのどちらで出るかは模型しだい（finding） | SCOWL で英語と決めた綴りは打ったまま 1 つの文節になるので、いつも綴り（`made `）で出る。Ctrl+J ではかなの候補も綴りの後に出る | INTENT C9: 綴りはそのままの区切りとして渡す。確かめ（綴りかかなのどちらか）は変えていない |
