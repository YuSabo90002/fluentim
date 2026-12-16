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
