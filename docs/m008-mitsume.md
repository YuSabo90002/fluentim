# M008 の結果（Mitsume を既定の変換器にする）

M008 で確かめたことと、その結果をまとめる報告です。後のタスクがこの文書に節を足していきます。測った数はすべて評価コマンド `fluentim-eval`（`docs/evaluation.md`）かテストが出したもので、どこから写したかを書きます。

## Mitsume のクレート

固定した mitsume-engine（mitsume-core と mitsume-ggml、コミット `2eb502377e1b4fcb04fdd3fa20f801dca2b86772`、`nix/mitsume.nix`）の包みは、新しいクレート `fluentim-mitsume`（`crates/mitsume`）にあります。M006 で評価の中に書いた実行の包み（`Mitsume`・`Converted`・`MitsumeSegment`・`DagEdge`・`cpu_features`・`THREADS_ENV`・`BUNDLE_FILES`）と判定器（`MitsumeJudge` ほか、`fluentim_mitsume::judge`）をそのまま移しました。`result hash` の定義は変えていません。評価は `fluentim_eval::mitsume` と `fluentim_eval::mitsume_judge` から同じ名前で使えます（ビルド時に埋める `default_bundle_dir`・`engine_commit`・`model_revision` だけが評価に残ります）。T001 の時点では、移した後も `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` と `--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` でした（T001 の時点の結果です）。M008 T011 からは `runtime: own` の報告を `--compare` が拒むので、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は拒まれます（終了コード 1、`crates/eval/src/compare.rs`）。

このクレートが呼ぶのは `GgmlRuntime::open` と、読みを変換する公開の `GgmlRuntime::convert` だけです。`open_keys`・`convert_live`・`record_input`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`commit` は呼びません（INTENT N2、C9）。この milestone のこのタスクでは IME・既定・Nix のファイルは何も変えていません。

注記（2026-12-26）: IME は、英単語の後に空白なしで続く日本語を書き分けるため、束の公式の `english.dat` と公開の `Engine::open_keys` を、英単語の場所を決めるのにだけ使うようになりました（所有者の判断、[english-mixing-plan.md](english-mixing-plan.md)）。下の INTENT C9 の「english.dat は IME では使わない」は、その時点の記録です。漢字への変換は今も `convert` だけで行います。2027-01-02 からは、`open_keys` の代わりに、文字のモデルで比べ直す公開の `GgmlRuntime::convert_keys` を使います（固定版のエンジンは 07084fa）。

注記（M008 の後）: この段落と下の「呼ぶのは `Mitsume::convert`（…）だけです」の項は、M008 の時点の記録です。後に IME は手元の学習のために、エンジンの `commit` と履歴の API（確定の履歴・入力履歴）を呼ぶようになりました（PR #5、[学習](learning.md)）。学習は手元の PC の中だけで行い、外へは何も送りません。この記録の本文は M008 のことだけを述べ、書き換えていません。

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

`converter = mitsume` の IME は `fluentim_mitsume::ImeJudge`（`crates/mitsume/src/ime.rs`）で判定します。T005 の時点では、既定の変換器は `sweet` のままでした（T010 で既定を Mitsume にし、T012 で前の変換器と `converter` の key を消しました。下の「N5: Mitsume で変わる場面」の T010・T012 の表）。

- 固定区間（編集モード）: 読みをすべての固定の終わりで分けます。表記の決まった区間（`surface: Some`）はそのまま 1 つの文節にし（確信度は無限大、候補はその表記だけ）、`surface: None` の区間は越えられない区切りとして扱います。ほかの区切りは 1 つずつ公開の `convert` で変換し、左の文脈は要求の文脈にその区切りより前の表記（決まった表記・打ったままの綴り・前の区切りの 1 位）を足したものです（SYNTHESIS「Fixed spans」）。文節の位置は読み全体のバイト位置に直します。
- 英語の綴り: SCOWL の判定（M007）が決めた綴り（`judge_spelled` の `spellings`）は `logic::check_spellings` で確かめ、固定の区切りをまたぐものと決まった区間に重なるものは使いません（`logic::usable_spellings`、`logic::truncate_spellings`）。使う綴りは打った大文字・小文字のまま 1 つの文節になり、候補の先頭は綴り、その後にその綴りのかなを同じ左の文脈で 1 つの区切りとして変換したときの Mitsume の候補が続きます（Ctrl+J で両方に読める語のかなも出る）。この文節の確信度は、その Mitsume の候補の 1 位と 2 位の点の差です（2 つ未満なら無限大）。ただし読みの最後にある綴り（終わりが読みの終わり、まだ打っている途中の英単語）の確信度はいつも 0.0 で、閾値で必ず保留され、Space・句読点・Enter で確定します（`homophone_gap` は無限大のまま）。オーナーの判断（2026-12-16、原文のまま）: 「末尾の英単語は保留 (推奨) — 読みの最後にある英単語（まだ打っている途中）は必ず未確定にし、Space などで確定させます。途中にある英単語は今の決め方のままです。直す範囲がいちばん狭く、打っている途中の語を勝手に確定しないという N5 の狙いにも合います。」これがないと、ハーネスの左の文脈では打つ途中の `KeyBoa`（読み `けyぼあ`）の確信度が 3.30 になって閾値 2.0 を超え、途中で確定して (29) の `KeyBoard` + Space が `家yboard ` になりました。確かめたテスト: `crates/mitsume/tests/ime.rs` の `trailing_spelling_is_held`。
- 保留の条件（SYNTHESIS「Hold conditions」）: すべての文節で `agree = true`、`unconstrained_differs = None`（不一致の条件は使わない）。同音の保留は継ぎます（オーナーの判断 2026-12-16、原文のまま: 「同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。…」）: 読みの最後の文節（終わりが読みの終わり）が `convert` した区切りから来たとき、その文節の読みだけを左の文脈なしで `Mitsume::convert("", 文節の読み, 10)` で変換し、その候補に `logic::homophone_gap` を掛けたものを `homophone_gap` にします（sweet の経路の「文節の読みだけで点を付ける」と同じ定義で、zenz の代わりに Mitsume の候補）。この変換も数えて hash に足します（区切りの変換の後）。ほかの文節、決まった区間、綴り、`length_bound` の応答の文節は無限大です。規則の `strong_nats` は `converter = mitsume` で行がなければ `MITSUME_STRONG_NATS`（T008 の dev の格子探索が選んだ 3.0、下の「閾値の合わせ直し」）です。たとえば `KeyBoard` を打つ途中の読み `け` は、文脈なしの Mitsume の候補（`家` −22.18、`科` −22.19 …）から同音の差 0.015 になり、3.0 以下なので同音の条件で保留されます。`unknown` は `CARRY_UNKNOWN_WORD` が `true` のとき Mitsume の未知語の信号（`Some(true)`）をそのまま出します。T007 が E4 の決まりでこれを `false` にしました（下の「未知語の保留の持ち込み」）ので、今はいつも `false` です。
- 長さの上限: 束の `config.json` の `pruner.max_tokens`（256）から `<bos>`・`<sep>`・`<eos>` の 3 を引いた 253 文字が 1 つの区切りの上限です（左の文脈が先に縮む）。越える区切りがあれば何も変換せず、区切りごとにひらがなの文節を 1 つずつ返して `length_bound = true` にします（エラーにしない）。決まった区間と綴りはその表記のまま。`crates/mitsume/tests/ime.rs` の `length_bound_at_the_boundary` が 253 文字と 254 文字で確かめます。
- 呼ぶのは `Mitsume::convert`（固定版の公開の `GgmlRuntime::convert`）だけです。`open_keys`・`record_input`・`convert_live`・`set_history_items`・`set_user_lexicon`・`add_extra_dict`・`remove_extra_dict`・`commit` は呼ばず、打った内容は要求の間で何も残しません（INTENT N2）。同じ要求を新しい判定器と、ほかの変換を何度もした後の判定器で判定すると、点数のビットまで同じ応答になります（`repeat_identity`）。
  - 注記（M008 の後）: 後に IME は学習のために `commit` と履歴の API を呼ぶようになりました。上の「Mitsume のクレート」の注記と[学習](learning.md)を見てください。
- 変換のたびに呼び出しの数を数え、`judge::hash_call(h, 文脈, 変換した読み, 結果)` を呼んだ順に FNV-1a に足します（`take_calls`、`hasher`）。

### 未知語の保留の持ち込み（T007、INTENT E4）

unknown_word on Mitsume: dropped

- 決まり（SYNTHESIS「Hold conditions」、E4）: 未知語の信号があり（上の `unknown-word signal: yes`）、dev の分割でこれを入れても誤確定率が上がらないとき（主の回の誤確定率 ≤ `unknown_word off` の行の誤確定率）に持ち込む。
- 測った報告: `eval/baseline/m008-mitsume-dev-ablation.txt`（`CARRY_UNKNOWN_WORD = true` のこのタスクの木から作った `.#eval` で、通信を切って 1 回動かした標準出力をそのまま。`args: --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --ablation`。品質だけで遅延は測っていません。`quality threads 1 vs 8` が `equal` なので `--quality-threads 8` は付けていません）。
- 主の回（未知語の保留あり）: `== typing ==` の `wrong-commit rate: 3.06%`（`hold rate: 64.85%`、`keystrokes until flush: mean 17.298`）。
- 外した回: `== ablation ==` の `unknown_word off: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298`。
- 3.06 % > 3.05 % なので持ち込みません。`crates/mitsume/src/ime.rs` の `CARRY_UNKNOWN_WORD` は `false` で、`SegmentView.unknown` はいつも `false` です。dev の分割だけで決め、テストの分割は使っていません。
- 同じ報告の `homophones off` の行（`wrong-commit rate 3.06%, hold rate 64.85%, keystrokes until flush mean 17.297`）は参考です。同音の保留はオーナーの判断で継ぎ、`strong_nats`（ここでは仮の 1.39）は T008 が合わせ直します。

### 閾値の合わせ直し（T008、INTENT SC6・E9・N8）

threshold_nats 1.0, strong_nats 3.0 (dev sweep chosen)

- オーナーの判断 C5（原文のまま）: 「開発分割で1コマンドの格子探索 (推奨)」。`strong_nats` も `threshold_nats` と一緒に探索して合わせ直します（オーナーの判断 2026-12-16、原文のまま: 「同音の保留を Mitsume で継ぐ (推奨) — 読みの最後の区切りについて、Mitsume の候補どうしの差から同音の差を作り、今の同音の保留をそのまま効かせます。E4 の「継ぐか落とすかを測って報告」の範囲内で、意図（INTENT）は変えません。計画と判断の文書の「同音は落とす」を「継ぐ」に直し、strong_nats も合わせ直しの対象に入れます。」）。SYNTHESIS の「`strong_nats` は探索しない（落とす、E4）」はこの判断で置き換わりました。
- 参照の報告: `eval/baseline/m008-previous-dev.txt`。前の既定（上流から引き継いだエンジン + zenz-v3.1-xsmall、`2.7 / 1.39`、`hold 3`、保留の条件はすべて入り）の dev の分割の品質だけの報告で、古い変換器の経路を消す前に、このタスクの木から作った `.#eval` で `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --typing-split dev --latency-passes 0` を通信を切って 1 回動かした標準出力をそのまま保存したものです（遅延は測っていません、LESSONS 005）。`== typing ==` は `wrong-commit rate: 6.19%`、`hold rate: 69.39%`、`keystrokes until flush: mean 35.747`。
- 探索の報告: `eval/baseline/m008-mitsume-dev-sweep.txt`。最後の構成（`CARRY_UNKNOWN_WORD = false`、T007。IME は入れた `english.dat` を使わない、INTENT C9）の `.#eval` で、通信を切って動かした標準出力をそのまま保存したものです。`quality threads 1 vs 8` が `equal` なので `--quality-threads 8` は付けていません。1 行目の `command:` の引数が、記録したコマンドです:

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 2.0 --strong-nats 1.39 --typing-split dev --sweep --reference eval/baseline/m008-previous-dev.txt
```

- 選び方（報告の `rule:` の行）: 「among grid points whose dev hold rate <= the reference dev hold rate, the lowest dev wrong-commit rate; ties: the larger threshold-nats, then the larger strong-nats」。`threshold_nats` は `cutoff::GAP_GRID` の 20 個、`strong_nats` は `sweep::STRONG_GRID` の 11 個の 220 個の組を dev の分割だけで試します。テストの分割は使っていません（INTENT N8）。
- 選んだ値（報告の最後の行）: `chosen: threshold-nats 1.0 strong-nats 3.0 (dev hold rate 47.68% <= reference dev hold rate 69.39%)`。その点の行は `threshold-nats 1.0 strong-nats 3.0: wrong-commit rate 2.94%, hold rate 47.68%, keystrokes until flush mean 16.000, feasible: yes` で、前の Mitsume の仮の値の行は `threshold-nats 2.0 strong-nats 1.39: wrong-commit rate 3.05%, hold rate 64.83%, keystrokes until flush mean 17.298, feasible: yes` です。同じ閾値 1.0 では `strong_nats` を変えても誤確定率と保留率は同じで（`strong-nats 1.39` の行も 2.94 % / 47.68 %）、決まりの同点の扱い（大きい方）で 3.0 になりました。
- `crates/fcitx5/src/config.rs` の `MITSUME_THRESHOLD_NATS` を 1.0、`MITSUME_STRONG_NATS` を 3.0 にしました（評価の `--adapter ime` の既定もこの定数を読みます）。`crates/fcitx5/tests/config_txt.rs` の `mitsume_defaults_are_the_dev_sweep_choice` が、探索の報告の `chosen:` の行とこの 2 つの定数が同じことを確かめます。`hold`（3）、zenz の既定（2.7 / 1.39）と既定の変換器は変えていません。
- 2 回動かした標準出力はバイト単位で同じでした（`cmp`。1 回目は定数を変える前の木、2 回目は `command:` の引数で定数を変えた後の木の `.#eval`。引数に閾値が書いてあるので定数の値によらない）。動かし直し方: `a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && unshare -rn "$ev/bin/fluentim-eval" $a | cmp - eval/baseline/m008-mitsume-dev-sweep.txt`。

### english.dat の扱い

english.dat in the IME: unused

- オーナーの判断（INTENT C9、原文のまま）: 「fluentim の英語判定を使う (推奨) — 今の IME と同じく、SCOWL で英語と決めた綴りをそのままの区切りとして渡し、残りの読みを Mitsume で変換します。エンジンには手を入れません。english.dat は作って同梱しますが「IME では使わない」と記録し、頻度を評価で選ぶ手順（E7）はやめます。」
- `english.dat` は束に入っていて `GgmlRuntime::open` が読み込みます（IME の読み込みの行は `english.dat: yes`）が、`ImeJudge` はそれを読みも参照もしません。読みの変換（`convert`）は english.dat を使いません（使うのは `open_keys` だけ、上の「英語の経路」）。
- 確かめたテスト: `crates/mitsume/tests/ime.rs` の `english_dat_is_unused`。入れた束（`FLUENTIM_TEST_MITSUME_IME`、`english.dat` あり）と `.#mitsume-v1-nano`（`FLUENTIM_TEST_MITSUME`、なし）で開いた `ImeJudge` が、決まった要求の一覧（文脈あり・なし、決まった固定区間と区切りだけの固定区間、入力機械が作った綴り `kyouhatest,`・`kyouhatest`・`KeyBoard,`・`Made`・`GitHub,`、ラテン文字を含む読み `usbめもりをかう`・`html5のぺーじ`）に、点数のビットまで同じ `Response` を返し、hash も同じです。

### N5: Mitsume で変わる場面

INTENT N5（判断）: 「silently change what the owner sees or commits while typing」をしないため、変換器を Mitsume にしたことで変えた D-Bus ハーネスとテストの場面と、その理由をここに書きます。T005 の時点では、既定の変換器（`sweet`）の場面はどれも変えていません（その後の T010・T012 で変えた場面は下の 2 つの表）。ハーネスは (10b) で `converter = mitsume` のまま編集モードの場面 (19)–(22) と英語の場面 (28)–(32) を同じ確かめでもう一度回します（ラベルの頭が `mitsume: `）。

| 場面 | 前の期待 | Mitsume での動き | 理由 |
|------|----------|------------------|------|
| (19)(20) 編集モード「nothing committed」「Escape commits nothing」「Enter commits nothing」 | フォーカスし直してから何も確定していない | `kyouhaamegafuru.` を打つ途中で、確信度の高い先頭の `今日` が暗黙の確定で先に出る（BackSpace の前）。編集モードは何も確定しない | Mitsume の確信度（1 位と 2 位の差）は先頭の `今日` で閾値（T005 のときの 2.0、T008 の合わせ直しの後は 1.0）を超える。Mitsume の繰り返しでは BackSpace より後に確定したものだけを数える（`edit_commit()`）。編集モードを開く・戻す・Enter を食べることの確かめは同じ |
| (31)(32) 両方に読める語（`made`） | 綴りとかなのどちらで出るかは模型しだい（finding） | SCOWL で英語と決めた綴りは打ったまま 1 つの文節になるので、いつも綴り（`made `）で出る。Ctrl+J ではかなの候補も綴りの後に出る | INTENT C9: 綴りはそのままの区切りとして渡す。確かめ（綴りかかなのどちらか）は変えていない |

T010 で既定の変換器を Mitsume にしたこと（`eval/baseline/m008-default-check.txt` の `verdict: pass` の後）で変えた確かめです。ハーネスの (2)–(32) は既定の Mitsume で回り、T005 の Mitsume の繰り返しは `converter = sweet` の繰り返し（ラベルの頭が `sweet: `、(10b)）になりました。sweet の経路を消す（T012）までの一時的なものです。

| 場面・テスト | 前の期待 | 新しい期待 | 理由 |
|--------------|----------|------------|------|
| ハーネス (1) 読み込みの行 | `fluentim: zenz model loaded from <pkg>/share/fluentim/zenz-v3.1-xsmall` | `fluentim: mitsume-v1-nano loaded from <pkg>/share/fluentim/mitsume-v1-nano (threads: <n>; english.dat: yes)` がちょうど 1 行 | 起動時の判定器は既定の変換器（Mitsume）のもの |
| ハーネス (1a) | 起動の行が `(runtime: own, kernel: ` を含む | 起動時に `fluentim: zenz model`・`fluentim: system.dict` の行がない。自前のランタイムの確かめは (10) の small の行（`small: the load line names the own runtime`）と (10a) の xsmall の行に移した | 起動時に zenz を読まない。zenz は `converter = sweet` のときだけ読む |
| ハーネス (1b) `DEFAULT_LINE`、`config_txt.rs` の `DEFAULT_SUMMARY` | `threshold_nats = 2.7, strong_nats = 1.39, … converter = sweet` | `threshold_nats = 1.0, strong_nats = 3.0, … converter = mitsume` | 既定の変換器と、その閾値（T008 の探索の `chosen:`） |
| ハーネス (14) `Escape: nothing committed` | フォーカスし直してから何も確定していない | `Ctrl+J` より後に確定したものがない | Mitsume は `kyouhaamegafuru` を打つ途中で確信度の高い先頭の `今日` を暗黙に確定する（(19)(20) と同じ）。Escape が何も確定しないことの確かめは同じ |
| ハーネス `edit_commit()`（(19)(20)） | 既定では全部、Mitsume の繰り返しでは BackSpace から | 既定（Mitsume）では BackSpace から、`sweet: ` の繰り返しでは全部 | 既定の変換器が入れ替わった。上の T005 の行と同じ理由 |
| ハーネス (10)・(10a)・(10b)・(10c) | (10) `zenz_model = small`、(10a) `converter = mitsume` の読み込み、(10b) `mitsume: ` の繰り返し、`converter = sweet` で戻る | (10) `converter = sweet` と `zenz_model = small`（small の行は自前のランタイム）、(10a) `converter = sweet` で xsmall を読み、設定の行が前の既定（2.7・1.39）、(10b) `sweet: ` の繰り返し、(10c) 空の config.txt で Mitsume を 1 回開き直す | 既定が Mitsume になり、`zenz_model` は `converter = sweet` のときだけ効く。確かめの中身（読み込み中も打鍵を失わない、ローマ字を残さない、1 行だけ読み込む）は同じ |
| ハーネス 入力ログの場面の前 | `zenz_model = small` を書く（使っている模型のまま） | 空の config.txt（既定の Mitsume のまま） | 使っている判定器を変えないため |
| `config_txt.rs` `e7_defaults_are_the_measured_values`、`converter_key_sits_right_before_zenz_model`、`invalid_converter_falls_back_to_mitsume_with_one_warning` | 既定は `2.7`・`1.39`・前の変換器の列挙子（今の名前は `Converter::Previous`。M009 で改名）、不正な `converter` は `sweet` に戻る | `MITSUME_THRESHOLD_NATS`・`MITSUME_STRONG_NATS`・`Converter::Mitsume`、不正な `converter` は `mitsume` に戻る | 既定の変換器 |
| `config_txt.rs` `ALL_SET`・`e6_invalid_value_resets_only_that_key_with_one_warning` | `converter = mitsume`（既定でない値）、不正な閾値は Mitsume の値に戻る | `converter = sweet`、不正な閾値は sweet の値（2.7・1.39）に戻る | 「既定でない値をすべての key に書く」の決まりを保つため |
| `config_txt.rs` 閾値の 2 つのテスト | 空の config.txt は 2.7・1.39 | 空の config.txt は Mitsume の値、`converter = sweet` は 2.7・1.39（不正な行の警告も 2.7・1.39 を名指す）。`converter = sweet` だけで前の既定に戻るテストを足した（T012 で消した） | `converter = sweet` だけで前の既定に戻ること |
| `worker.rs` `e6_judge_calls_never_overlap_across_a_replace` | `xsmall` から `mitsume` に入れ替える | `mitsume` から `xsmall`（`converter = sweet`）に入れ替える | 起動時の判定器が Mitsume。重ならないことの確かめは同じ |
| `golden.rs`・`hold_sweep.rs`・`report_determinism.rs`・`cutoff_curves.rs` | 引数なしが zenz、zenz の `args:` は `--model xsmall …` で始まる | zenz の場面は `--engine zenz` を付ける（数は同じ）。zenz の `args:` は `--engine zenz --model xsmall …` で始まる。`cutoff_curves.rs` の Mitsume の曲線は `--engine mitsume`（M006 の判定、`--adapter` なし）で、引数なしの `--curves` は使い方の誤り | 評価の既定が `--engine mitsume --adapter ime` になり、新しい報告の `args:` にはいつも `--engine` が入る |
| `mitsume_judge.rs` `mitsume_command_line_and_args` | 引数なしは `EngineChoice::Zenz` で `args:` に `--engine` がない。`--engine mitsume` の閾値は `ime_thresholds()`（2.7）。zenz だけのオプションは `--engine` なしで通る | 引数なしは `Mitsume` と `Adapter::Ime` で `args:` は `--engine mitsume --adapter ime ` で始まる。`--engine mitsume`（`--adapter` なし）は `Adapter::M006` で閾値は `default_thresholds(Mitsume, M006)`（2.7、`args:` の期待は同じ）。zenz だけのオプションは `--engine zenz` を付けて通る | 評価の既定が `--engine mitsume --adapter ime` になった |
| `mitsume_judge.rs` `quality_threads_is_mitsume_only_and_in_args_unless_one` | `--engine` なしの `--quality-threads 8` は使い方の誤り（既定が zenz） | 通る（既定が Mitsume）。`--engine zenz` とでは前のとおり誤り | 同上 |
| `slices.rs` `slices_and_ablation_flags_end_the_args` | `--slices --subset reduced` の `args:` が ` --strong-nats 1.39 --slices` で終わる | `--engine zenz` を付けて同じ期待 | このテストは zenz の `args:` を見るもの。既定はもう zenz でない |
| `sweep.rs` `sweep_arguments_and_usage_errors` | `--engine` なしの `--sweep` は「needs --engine mitsume」 | `--engine zenz` を付けて同じ期待 | 同上（`--engine` なしは Mitsume なので探索が通る） |
| ハーネス (18) 候補の区切り | 決めた文で候補を最後まで巡回すると auxDown（範囲）が 2 通り以上になる（`candidate cycle: two or more ranges in auxDown for one sentence`） | 既定の Mitsume では、`Ctrl+J` の後で右矢印が先頭の範囲を読み 1 文字伸ばし、左矢印が 1 文字縮める（auxDown の読み、候補が作り直され最初の候補を選ぶ、`Ctrl+J` から何も確定しない。ラベル `candidate range: Right`・`candidate range: Left`）。巡回の確かめは `sweet: ` の繰り返し（(10b)）だけに残す（T012 で消す） | Mitsume の候補はどれも文節と同じ範囲（`crates/mitsume/src/judge.rs:225`）なので、巡回で区切りは変わらない。区切りは方向キーで変える（オーナーの判断、原文のまま: 「そんな仕様知らんが。方向キーで区切り指定だで」、続けて「N5 に記録し文書も直す (推奨)」、INTENT C11）。README と walkthrough の「区切りの違う候補」の文も直した |
| ハーネス (28)・(L7) `kyouhatest` | 左の日本語の後に `test `、英語の断片は 5 文字 | 同じ（期待は変えていない） | T010 の最初の試みで Mitsume の既定で `今日hatest ` になった。原因は入力側の `english_tail`（INTENT C11）で、T013 が直した |

T012 で sweet の経路（上流から引き継いだエンジン の辞書・格子・zenz、`fluentim-runtime`、辞書を作るコマンド、`system.dict`、zenz のモデル、`converter` と zenz のモデルの key）を IME とパッケージから消したことで、消した・変えた確かめです。Mitsume だけになったので、上の T010 の表の `sweet: ` の繰り返しはすべてなくなりました。消した key は、書いてあっても何も変えず、key ごとに 1 行の警告（`config.txt:<行>: key "<key>" はもう使われないので無視しました（変換は Mitsume だけです）`）を出します。zenz のモデルの key の名前は、ソースでは 2 つに分けて書きます（`concat!("zenz", "_model")`、ハーネスでは `"zenz" + "_model"`。INTENT E8 の「ない」ことの確かめが crates の中でその名前を探すため）。

| 場面・テスト | 前の期待 | 新しい期待 | 理由 |
|--------------|----------|------------|------|
| ハーネス (1a) | 起動時に `fluentim: zenz model`・`fluentim: system.dict` の行がない（自前のランタイムの行は (10) で見る） | 同じ確かめ（注釈だけ変えた） | zenz と `system.dict` がパッケージからなくなった |
| ハーネス (1b) `DEFAULT_LINE`、`config_txt.rs` の `DEFAULT_SUMMARY` | `… stable_k = 1, converter = mitsume, zenz_model = xsmall` | `… stable_k = 1` で終わり、入力ログの key が続く | 2 つの key を消した |
| ハーネス (10)・(10a)・(10b)・(10c) | `converter = sweet` と zenz のモデルの key で small・xsmall を読み、`sweet: ` の繰り返し、空の config.txt で Mitsume に戻る | 消した。新しい (10)（ラベル `removed keys:`）: `converter = sweet` と zenz のモデルの key を書くと、key ごとに 1 行（ほかの警告なし）、設定の行は既定値、何も読み込まない（zenz・`system.dict`・2 回目の Mitsume の行がない）、打鍵を失わず Enter でローマ字のない文字列が確定する | 変換は Mitsume だけ。古い config.txt でも何も変わらないことを確かめる |
| ハーネス (18) `candidate cycle: two or more ranges in auxDown for one sentence`（`cycle_scene`、`sweet: ` の繰り返しだけ） | sweet の候補を巡回すると範囲が 2 通り以上 | 消した（方向キーの確かめ `candidate range: Right`・`Left` はそのまま） | sweet の経路がない。Mitsume の候補はどれも文節と同じ範囲（上の T010 の表の (18)） |
| ハーネス (19)–(22)・(28)–(32) の `sweet: ` の繰り返し、sweet と Mitsume のラベルの切り替え | 同じ確かめを sweet でもう一度 | 消した（Mitsume での 1 回は同じ確かめ）。`edit_commit()` はいつも BackSpace から | 同上 |
| ハーネス 入力ログの場面 (L3)・(L5) | config.txt に zenz のモデルの key（`small`）を書いてから `log_unknown_apps`・`log` を書く | その行を書かない（空の config.txt、`log_unknown_apps = on`、`log = off`、`log = on`） | key を消したので、書くと警告が出る。Mitsume のあいだは前から何も変えない行だった |
| `config_txt.rs` `ALL_SET`・`all_set()` | `converter = sweet` と zenz のモデルの key を含む 12 行 | 10 行（2 つの key なし）。警告の行番号は `config.txt:13:` から `config.txt:11:` | 2 つの key を消した |
| `config_txt.rs` `e7_defaults_are_the_measured_values` | 既定の zenz のモデルが xsmall | その確かめを消した（`Converter::Mitsume` と閾値は同じ） | 同上 |
| `config_txt.rs` `the_later_line_wins` | zenz のモデルの key を 2 回書く | `punct` を 2 回書く | 同上。後の行が勝つことの確かめは同じ |
| `config_txt.rs` `e6_invalid_value_resets_only_that_key_with_one_warning` | zenz のモデルの key と `converter` の不正な値、不正な閾値は sweet の値（2.7・1.39）に戻る | その 4 つの場合を消した。不正な閾値は既定（Mitsume の値）に戻る | 同上。`ALL_SET` に `converter = sweet` がなくなった |
| `config_txt.rs` `summary_names_every_key_and_value`・`m008_summary_has_the_five_keys_and_the_whole_list` | 要約に `zenz_model = xsmall` | 要約に `converter` も zenz のモデルの key もない。入力ログの key は `stable_k = 1` の後 | 同上 |
| `config_txt.rs` `m008_log_keys_follow_zenz_model_in_order` | 17 の key、入力ログの key が zenz のモデルの key の後 | `m008_log_keys_follow_stable_k_in_order`: 15 の key、入力ログの key が `stable_k` の後 | 同上 |
| `config_txt.rs` `e6_any_bytes_never_panic` | 部品に zenz のモデルの key | 部品に `converter` も足した | 消した key でも落ちないこと |
| `config_txt.rs` `converter_key_sits_right_before_zenz_model`・`converter` の 2 つの値を読むテスト・`invalid_converter_falls_back_to_mitsume_with_one_warning`・`converter = sweet` だけで前の既定に戻るテスト | `converter` の読み方と `sweet` の前の既定 | 消した。代わりに `removed_converter_and_zenz_keys_are_ignored_with_one_warning`（どの値でも key ごとに 1 行、設定は変わらない）と `converter_thresholds_name_both_converters`（評価の M006 の判定が読む 2.7・1.39 と Mitsume の値） | `converter` は key でない |
| `config_txt.rs` `mitsume_without_threshold_line_uses_the_mitsume_threshold`・`mitsume_without_strong_line_uses_the_mitsume_strong_nats` | `converter` の行の前後で閾値の行が勝つ、`converter = sweet` で 2.7・1.39 | 1 つの `without_threshold_or_strong_line_the_mitsume_values_hold` にした（行がなければ Mitsume の値、行が勝つ、不正な行は Mitsume の値を名指す。消した key を書いても Mitsume の値） | 同上 |
| `worker.rs` `zenz_model_names` | zenz のモデルの名前、`select_model`・`select_converter` の形 | 消した。`the_judge_is_mitsume`（`Settings::default().converter` が Mitsume）だけ残した | zenz のモデルと切り替えの入口を消した |
| `worker.rs` `small_model_loads_from_the_package_when_given` | `FLUENTIM_TEST_PKG` があれば small と `system.dict` を読む（所見だけ） | 消した | 同上 |
| `worker.rs` `e6_judge_calls_never_overlap_across_a_replace` | 説明が「Mitsume から `converter = sweet` へ」 | 説明だけ変えた（作業スレッドの入れ替えの確かめは同じ） | IME はもう入れ替えない。作業スレッドの入れ替えの仕組みとその確かめは残す |
| `crates/rule/tests/engine_model.rs`・`english_model.rs`・`length_hold.rs`・`scorer_seam.rs` | zenz の `Engine`（上流から引き継いだエンジン の候補と自前のランタイムの採点）の確かめ | ファイルごと消した | `crates/rule/src/engine.rs`（zenz の `Engine`）を消した。判定の継ぎ目（`judge.rs`）と規則の確かめ（`logic.rs`・`rule_core.rs` ほか）は残す |
| `crates/rule/tests/rule_core.rs` `engine_is_send` | `Engine` が `Send` | 消した | 同上 |
| `crates/runtime/tests/*`（`determinism.rs`・`length_bound.rs`・`scoring.rs`・`tokenizer.rs`）、`crates/dictc` | 自前のランタイムと辞書の作成の確かめ | クレートごと消した | `fluentim-runtime` と 辞書を作るコマンド を消した |

## 前の既定と Mitsume の続けての測定（T009、INTENT SC1・SC2・E1–E4）

オーナーの確認（原文のまま）: 「(a) 静か、測ってよい — 重い作業を止めてあり、1〜1.5 時間そのままにできる。」（LESSONS 005）。このタスクの木から作った `.#eval`（`/nix/store/5ziynb5fvv9lan0r2l3j0mi639bfly88-fluentim-eval-0.1.0`）で、通信を切って（`unshare -rn`）、同じ引数（変換器だけ違う）で続けて 1 回ずつ測りました。ほかの全体の実行はしていません。

| 報告 | コマンド | 時刻（JST） |
|------|----------|-------------|
| `eval/baseline/m008-previous.txt` | `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` | 2026-12-16 22:17:26–22:47:31 |
| `eval/baseline/m008-mitsume.txt` | `unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` | 2026-12-16 22:47:31–22:54:34 |
| `eval/baseline/m008-default-check.txt` | `"$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` | 測定の後（ファイルを読むだけ） |

標準出力はどれも手を加えずに保存しました。Mitsume の `args:` は `--threshold-nats 1.0 --strong-nats 3.0`（探索の `chosen:` の値、既定）です。`quality threads 1 vs 8` が `equal`（上の「品質の回のスレッドの数」）なので `--quality-threads 8` は付けていません。前の既定の `args:` は zenz の決まった形なので `--engine` が入りません（`--model xsmall … --threshold-nats 2.7 --strong-nats 1.39 --slices --ablation`）。

### 結果（SC1、E2、E3、N4）

`eval/baseline/m008-default-check.txt` の行（そのまま）:

```text
== default check ==
wrong-commit rate: mitsume 2.79% vs previous 6.83%: not higher: yes
wrong-commit rate: mitsume 2.79% vs baseline 6.88%: not higher: yes
ajimee exact match: mitsume 90.76% vs previous 73.37%: not lower: yes
ajimee exact match: mitsume 90.76% vs baseline 73.37%: not lower: yes
judgment p95: mitsume 13.98 ms vs previous 59.95 ms: not higher: yes
judgment p95: mitsume 13.98 ms vs baseline 65.96 ms: not higher: yes
context-bearing exact match: mitsume 77/89 (86.52%) vs previous 58/89 (65.17%): not lower: yes
hold rate: mitsume 52.73%, previous 72.62%, baseline 73.42%
keystrokes until flush mean: mitsume 16.019, previous 34.425, baseline 34.800
mozc regression accuracy: mitsume 68/87 (78.16%), previous 63/87 (72.41%), baseline 64/87 (73.56%)
peak resident memory: mitsume 316 MiB, previous 1513 MiB, baseline 757 MiB
verdict: pass
```

- 回ごとの p95: 前の既定 60.05 / 59.92 / 59.74 ms、Mitsume 13.97 / 13.96 / 14.01 ms（各報告の `pass <i> judgment p95:`）。
- 悪くなった数も書きます（N4）: Mitsume は誤確定のある行の割合が高くなりました（`lines with a wrong commit:` Mitsume 72/328 (21.95%)、前の既定 50/328 (15.24%)）。暗黙の確定の数が多い（`implicit flushes:` 2579 対 732）ので、確定 1 回あたりの誤確定率は下がっても、誤確定を含む行は増えています。判定の数も増えました（`judgments:` 16157 対 14295）。
- 前の既定の最大の常駐メモリ 1513 MiB は、記録した基準の 757 MiB より大きい値です（`--slices --ablation` 付きの同じ過程で測ったもの。判定はなし、報告するだけ）。

### 持ち込んだもの・捨てたものとその効果（SC2、E4、N6）

効果の数の出どころ: 落とした保留の条件は前の既定の報告の `== ablation ==` の `<条件> off` の行 − その `== typing ==` の主の行（誤確定率・保留率はポイント、確定までの打鍵は平均の差）。継いだ条件は Mitsume の報告の主の行 − その `<条件> off` の行。追加と表は両方の報告の `== slices ==` の `slice` の行で、Mitsume がその切り口で低くなければ carried、`not exercised (0 items)` は測れないので dropped としてそのまま書きます。`carried` の表は、Mitsume が表を読まずに自分の辞書で同じ項目を出せるという意味で、表はどれも fluentim の読み取りの経路から外します（Scope in）。

- homophones: carried — Mitsume main − `homophones off` (`eval/baseline/m008-mitsume.txt` `== typing ==` / `== ablation ==`): wrong-commit +0.04 pt (2.79% vs 2.75%), hold rate −0.21 pt (52.73% vs 52.94%), keystrokes until flush mean +0.007 (16.019 vs 16.012); owner ruling 2026-12-16 "同音の保留を Mitsume で継ぐ (推奨)"
- disagreement: dropped — previous `disagreement off` − previous main (`eval/baseline/m008-previous.txt`): wrong-commit +0.17 pt (7.00% vs 6.83%), hold rate −8.15 pt (64.47% vs 72.62%), keystrokes until flush mean +0.911 (35.336 vs 34.425); Mitsume has no second converter to disagree with
- unknown_word: dropped — previous `unknown_word off` − previous main (`eval/baseline/m008-previous.txt`): wrong-commit +0.00 pt (6.83% vs 6.83%), hold rate +0.00 pt (72.62% vs 72.62%), keystrokes until flush mean +0.000 (34.425 vs 34.425); dropped by T007 on the dev split
- reselected: carried — Mitsume main − `reselected off` (`eval/baseline/m008-mitsume.txt`): wrong-commit +0.00 pt (2.79% vs 2.79%), hold rate +0.00 pt (52.73% vs 52.73%), keystrokes until flush mean +0.000 (16.019 vs 16.019)
- strong_nats: carried — feeds only the homophones condition, so its effect is the homophones line above (wrong-commit +0.04 pt, hold rate −0.21 pt, keystrokes +0.007, `eval/baseline/m008-mitsume.txt`); value 3.0 from `chosen: threshold-nats 1.0 strong-nats 3.0` of `eval/baseline/m008-mitsume-dev-sweep.txt`
- numbers: carried — `slice numbers`: Mitsume ajimee 20/24, mozc 13/20 vs previous ajimee 16/24, mozc 8/20 (ajimee +4, mozc +5)
- english-spellings: carried — `slice english-spellings`: Mitsume ajimee 6/7, mozc 0/0 vs previous ajimee 4/7, mozc 0/0 (ajimee +2)
- long-vowels: carried — `slice long-vowels`: Mitsume ajimee 31/33, mozc 10/14 vs previous ajimee 21/33, mozc 9/14 (ajimee +10, mozc +1)
- release-phrases: dropped — `slice release-phrases: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- greeting-phrases: dropped — `slice greeting-phrases: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- casual-phrases: dropped — `slice casual-phrases: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- katakana: carried — `slice katakana`: Mitsume ajimee 63/68, mozc 28/31 vs previous ajimee 49/68, mozc 26/31 (ajimee +14, mozc +2)
- katakana-names: carried — `slice katakana-names`: Mitsume ajimee 1/1, mozc 0/0 vs previous ajimee 1/1, mozc 0/0 (equal)
- width: carried — `slice width`: Mitsume ajimee 13/17, mozc 0/0 vs previous ajimee 8/17, mozc 0/0 (ajimee +5)
- special.rs: dropped — effect 0: emoji/date/calculator candidates are not on fluentim's conversion path (static reason; no slice)
- compounds.tsv: carried — `slice compounds.tsv`: Mitsume ajimee 0/0, mozc 10/17 vs previous ajimee 0/0, mozc 3/17 (mozc +7); the table itself is not read
- cost_adjustments.tsv: carried — `slice cost_adjustments.tsv`: Mitsume ajimee 1/1, mozc 1/1 vs previous ajimee 1/1, mozc 0/1 (mozc +1); the table itself is not read
- vrchat.tsv: dropped — `slice vrchat.tsv: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- tech_terms.tsv: carried — `slice tech_terms.tsv`: Mitsume ajimee 0/0, mozc 0/1 vs previous ajimee 0/0, mozc 0/1 (equal); the table itself is not read
- net_slang.tsv: dropped — `slice net_slang.tsv: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- emoji.tsv: dropped — `slice emoji.tsv: not exercised (0 items)` in both reports (effect 0, not measurable on the pinned data)
- eval/everyday.tsv: dropped — effect 0: no reader in the evaluation or the IME (static reason; the file was deleted in M009, DOCS-AUDIT #1)
- eval/newwords.tsv: dropped — effect 0: no reader in the evaluation or the IME (static reason; the file was deleted in M009, DOCS-AUDIT #2)

注: 継いだ同音の保留は、この test の分割では誤確定率を 0.04 ポイント上げ、保留率を 0.21 ポイント下げました（Mitsume の報告の `homophones off` の行）。オーナーの判断で継いでいるので、ここでは数をそのまま書きます（N4）。
