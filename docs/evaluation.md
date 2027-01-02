# 評価コマンド（fluentim-eval）

fluentim-eval は、fluentim の暗黙確定の判定を、固定した公開コーパスで測るオフラインのコマンドです。IME と同じ `InputMachine` と IME の変換器 Mitsume（`fluentim_mitsume::ImeJudge`。`--engine mitsume` を `--adapter` なしで付けたときは M006 の判定）に打鍵を 1 つずつ渡し、打鍵ごとに同期で判定して、決まった形の報告を標準出力に出します。エンジンを替えるときは、この報告を基準と比べて「悪くなっていない」ことを数で確かめます。

前の既定（上流から引き継いだエンジン の候補を自前のランタイムの zenz で採点する経路、`--engine zenz`）は M008 の T011 で評価から消しました。zenz の報告は読むだけの記録です（下の「M008 の zenz の経路の削除（T011）」）。

評価のデータは Nix の固定出力（コミットとハッシュを固定した取得）だけから来ます。コマンドは実行中に何も取得せず、何も送りません。入力ログも使いません。

## 実行

```sh
nix run .#eval -- --subset reduced          # 報告を標準出力に出す
nix run .#eval -- > report.txt               # 全部（既定）
```

通信を切って確かめるときは、先にビルドしてから `unshare -rn`（通信のない名前空間）の中で動かします。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --subset reduced > report.txt
```

評価は x86_64-linux だけで動かします。M005 では別の ISA の品質もエミュレーションで確かめていましたが、その対象は M006 で外しました（コマンドも基準のファイルもありません）。

進み具合は標準エラーにだけ出ます。標準出力は報告だけです。使い方の誤りは終了状態 2、実行時の誤りは 1 で、どちらも標準エラーに 1 行を出します。

## オプション

```text
fluentim-eval [--engine mitsume] [--adapter ime] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--latency-passes <n>] [--threshold-nats <x>] [--strong-nats <y>] [--judgment margin|marginal] [--rho <r0>,<r1>,<r2>,<r3>] [--hold <h>] [--typing-split test|dev] [--data <dir>] [--mitsume-assets <dir>] [--curves] [--calibration <params file>] [--slices] [--ablation] [--compare <file>]
fluentim-eval --calibrate [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--threshold-nats <x>] [--strong-nats <y>] [--hold <h>] [--data <dir>] [--mitsume-assets <dir>]
fluentim-eval --engine mitsume [--adapter ime] --subset full --typing-split dev --sweep --reference <dev report> [--seed <u64>] [--threads <n>] [--quality-threads <n>] [--hold <h>] [--data <dir>] [--mitsume-assets <dir>]
fluentim-eval --against <quality baseline> --latency-against <latency baseline> --report <report> [--data <dir>]
fluentim-eval --versus <zenz report> --report <mitsume report> [--data <dir>]
fluentim-eval --composer-check <previous report> --latency-old <old composer report> --report <own composer report>
fluentim-eval --default-check <previous default report> --baseline <recorded baseline> --report <mitsume report>
```

| オプション | 既定 | 意味 |
|------------|------|------|
| `--engine` | `mitsume`（`--adapter ime` と同じ。M008 T010 から） | 評価する変換器。値は `mitsume` だけで、固定した mitsume-engine と mitsume-v1-nano（IME の既定の変換器）。`--engine` を付けないときは `--engine mitsume --adapter ime` と同じで、IME の Mitsume の判定を IME の既定の閾値で回す（下の「M008 の既定の切り替え」）。`--engine mitsume` を `--adapter` なしで付けたときは M006 の判定（下の `--adapter ime`）。`--engine zenz`（IME の前の既定。上流から引き継いだエンジン の候補を自前のランタイムの zenz で採点）は M008 の T011 で消したので、使い方を標準エラーに出して終了状態 2（下の「M008 の zenz の経路の削除（T011）」）。`--threshold-nats` は文節の 1 位と 2 位の候補の点数の差（`gap`）の閾値。新しく書く報告の `args:` はいつも `--engine mitsume` で始まる |
| `--subset` | `full` | 使うコーパスの部分（下の「部分集合」） |
| `--seed` | `20261211` | `reduced` の選び方と UD GSD の分け方の種 |
| `--threads` | `8` | 始めに、使ってよい CPU のうち先頭の n 個に CPU アフィニティを絞る。遅延の回の Mitsume のスレッドの数にもなる |
| `--quality-threads <n>` | `1` | 品質の回（と `--curves`）を判定する Mitsume の ggml のスレッドの数。1 以上でなければ使い方の誤り（終了状態 2）。`1` のときは `args:` に入らず、`1` 以外のとき `--threshold-nats` の後に ` --quality-threads <n>` が付く。`--compare` は `args:` にこれがない報告（M008 T001 より前の Mitsume の報告すべて）を `1` で再実行する。`== mitsume ==` の `quality threads:` の行がこの値になる（M008 の評価は、1 と IME のスレッドの数で結果が違うとき IME のスレッドの数で品質の回を回す。`docs/m008-mitsume.md`） |
| `--latency-passes` | `3` | 遅延を測る回数。`0` で `== latency ==` の節を出さない |
| `--threshold-nats <x>` | `--adapter ime`（既定）は IME の既定（`fluentim_fcitx5::MITSUME_THRESHOLD_NATS`、今は `1.0`）。M006 の判定は前の既定の閾値（`fluentim_fcitx5::PREVIOUS_THRESHOLD_NATS`、`2.7`。M008 T010 より前の IME の既定で、それを選んでいた IME の `converter` の key は M008 T012 で消えました） | 打鍵の再生と遅延の回の判定の閾値 `threshold_nats`。有限で 0 以上（config.txt のキーと同じ決まり）でなければ使い方の誤り（終了状態 2）。AJIMEE と Mozc の変換は閾値を使わないので、動くのは `== typing ==` の数と分布だけ |
| `--strong-nats <y>` | `fluentim_fcitx5::MITSUME_STRONG_NATS`（今は `3.0`） | `--adapter ime` だけ（M006 の判定と使うと使い方の誤り、終了状態 2）。同じく `strong_nats`（Mitsume に引き継いだ同音の保留の閾値。差は Mitsume から作り、zenz は使わない）。決まりは `--threshold-nats` と同じ |
| `--hold <h>` | IME の既定（`fluentim_fcitx5::Settings::default()` の `hold`、今は `3`） | 打鍵の再生と遅延の回の `hold`（先頭の文節を暗黙に確定するのに、その右に要る決まった入力の文節の数）。`1` から `4`（`fluentim_rule::check_hold`、config.txt のキーと同じ決まり）でなければ使い方の誤り（終了状態 2）。AJIMEE と Mozc の変換は 1 回の判定なので `hold` を使わず、動くのは `== typing ==` の数と分布だけ。IME の `hold` は変えない（M006 の hold の掃引のためのもの。下の「M006 の hold の掃引」） |
| `--typing-split` | `test` | 打鍵の再生に使う UD GSD の分割。`dev` は除外しない dev の文を再生する（`corpus: ud-gsd dev, lines: <n>`）。AJIMEE と Mozc は変わらない。`dev` は `--subset full` とだけ使える（ほかは使い方の誤り、終了状態 2）。閾値を選び直すためのもの（下の「int8 化と再較正」） |
| `--data` | ビルド時に埋めた `eval-data` のストアパス | 評価データのディレクトリ |
| `--mitsume-assets <dir>` | ビルド時に埋めた `.#mitsume-v1-nano` のストアパス（`fluentim_eval::mitsume::default_bundle_dir()`）。`--adapter ime` のときはビルド時に埋めた `.#fluentim` の `share/fluentim/mitsume-v1-nano`（`FLUENTIM_EVAL_MITSUME_IME_DIR`、`fluentim_eval::mitsume::default_ime_bundle_dir()`。`english.dat` を含む、IME に入る束） | `--engine mitsume` の束（`config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors`）のディレクトリ。`args:` には入らない |
| `--adapter ime` | `--engine` なしでは `ime`（既定）。`--engine mitsume` を付けて `--adapter` を付けないときは M006 の判定 | 値は `ime` だけ。IME の Mitsume の判定 `fluentim_mitsume::ImeJudge`（固定区間・SCOWL で英語と決めた綴り・長さの上限・最後の文節の同音の差、M008 T005）で品質の回・`--slices`・`--ablation`・遅延の回を判定する。束は IME に入る束（上の `--mitsume-assets`）。`--engine mitsume` を付けて `--adapter` を付けないときは M006 の判定 `MitsumeJudge`（`english.dat` のない `.#mitsume-v1-nano`、同音の差はいつも無限大）で、それまでの報告をそのまま再現する（その `args:` には `--adapter` が入らない）。`--adapter ime` のときは `--strong-nats` が使え、閾値の既定は `fluentim_fcitx5::MITSUME_THRESHOLD_NATS`・`fluentim_fcitx5::MITSUME_STRONG_NATS`、`args:` は `--engine mitsume --adapter ime --subset <s> --seed <n> --threads <t> --latency-passes <l> --threshold-nats <x> --strong-nats <y>`（2 つの閾値をいつも書く）で始まる。`--curves` は `--calibration <params file>` がないと使い方の誤り（終了状態 2。下の「M010 の周辺確率の判断」）。`== typing ==` は `length-bound holds:` の行で終わり、`== mitsume ==` に `adapter: ime` と `english.dat:` の SHA-256 が出る（下の「mitsume」）。遅延の回は回ごとに新しく開いた `ImeJudge`（`--threads` のスレッド）で測る |
| `--curves` | なし | 値をとらないフラグ。品質の節の後に `== curves ==` の節（切りはなしの確信度の risk-coverage 曲線）を足す。M006 の判定では下の「M006 の切りはなしの確信度の曲線」。`--adapter ime`（既定）では `--calibration <params file>` が要り、`== curves ==` は M010 の 3 つの判断の曲線になる（下の「M010 の周辺確率の判断」）。`--typing-split dev` とも使える。`args:` の最後に ` --curves` が付く。ほかの節は付けないときとバイト単位で同じ |
| `--calibration <params file>` | なし | `--curves` と `--adapter ime` と一緒にだけ使う（`--curves` なし、または M006 の判定と使うと使い方の誤り、終了状態 2）。較正のパラメータのファイル（`--calibrate` の標準出力）。その当てはめと `chosen:` の行を読む。`args:` では ` --curves` の後に ` --calibration <file>`（ファイルは書いたとおり）が付く |
| `--judgment margin\|marginal` | IME の既定（`fluentim_fcitx5::Settings::default()` の `judgment`） | 打鍵の再生と遅延の回の切りはなしの判断。`margin` は今の差（gap）の決まり、`marginal` は深さごとの ρ_d の周辺確率の判断（下の「M010 の周辺確率の判断」）。`marginal` は `--adapter ime` とだけ使える（M006 の判定と使うと使い方の誤り、終了状態 2）。`marginal` のときだけ `args:` の `--strong-nats`・`--quality-threads` の後、`--hold`・`--typing-split` の前に ` --judgment marginal --rho <r0>,<r1>,<r2>,<r3>`（それぞれ Rust の `{:?}`）が付く。`args:` に `--judgment` がない報告は `margin` で記録したもの（`cli::RECORDED_JUDGMENT`）で、`--compare` は `margin` で再実行する |
| `--rho <r0>,<r1>,<r2>,<r3>` | IME の既定（`Settings::default()` の `rho`） | `--judgment marginal` の右の文脈の深さ 0・1・2・3 以上の閾値。有限で 0 以上の 4 つの数をカンマで分ける。1.0 より大きい値は「その深さでは確定しない」。`--judgment marginal` なしで使うと使い方の誤り（終了状態 2） |
| `--calibrate` | なし | 値をとらないフラグ。報告の代わりに、較正のパラメータのファイルを標準出力に出す（下の「M010 の周辺確率の判断」）。`--adapter ime`・`--subset full`・margin の判断で回る。`--typing-split`・`--curves`・`--calibration`・`--compare`・`--sweep`・`--reference`・`--slices`・`--ablation`・`--judgment`・`--rho`・`full` 以外の `--subset`・0 以外の `--latency-passes`・M006 の判定は使い方の誤り（終了状態 2。`--latency-passes` の既定はこのとき 0）。終了状態は 0、実行時の誤りは 1 |
| `--slices` | なし | 値をとらないフラグ。どちらの判定でも。品質の節の後に `== slices ==` の節（文脈つきの項目の完全一致と、文字の種類ごとの項目の切り出し。下の「M008 の評価の追加」）を足す。`args:` の `--curves` の位置の後に ` --slices` が付く。付けないときの報告は前と同じ |
| `--ablation` | なし | 値をとらないフラグ。どちらの判定でも。`== ablation ==` の節（保留の条件を 1 つずつ外した打鍵の再生。下の「M008 の評価の追加」）を足す。`args:` の最後（`--slices` の後）に ` --ablation` が付く。付けないときの報告は前と同じ |
| `--sweep`・`--reference <file>` | なし | 2 つ一緒に使う（片方だけは使い方の誤り、終了状態 2）。報告の代わりに、dev の分割で `threshold_nats` × `strong_nats` の格子を探す（下の「M008 の評価の追加」）。`--typing-split dev` がないと使い方の誤り（終了状態 2。テストの分割では閾値を選ばない）。`--compare`・`--curves`・`--slices`・`--ablation` と 0 以外の `--latency-passes` は使い方の誤り（終了状態 2。`--latency-passes` の既定はこのとき 0）。選べた点があれば終了状態 0、`chosen: none` と実行時の誤り（参照の報告の誤りも）は 1 |
| `--compare <file>` | なし | 前の報告と比べる（下の「基準との比べ方」） |
| `--against <file>`・`--latency-against <file>`・`--report <file>` | なし | 3 つ一緒に使い、3 つの報告の出力の行を比べるだけ（何も実行せず、モデルも読まない。下の「`--against`」）。3 つのどれかが欠けるか、`--data` 以外のオプションと一緒に使うと使い方の誤り（終了状態 2） |
| `--versus <file>`・`--report <file>` | なし | 2 つ一緒に使い、zenz の報告と Mitsume の報告の出力の行を指標ごとに比べるだけ（何も実行せず、モデルも読まない。下の「`--versus`」）。`--report` が欠けるか、`--data` 以外のオプションと一緒に使うと使い方の誤り（終了状態 2）。zenz の報告は読むだけなので、M008 の T011 の後も使える |
| `--composer-check <file>`・`--latency-old <file>`・`--report <file>` | なし | 3 つ一緒に使い、前の既定の報告・古い合成器の版の報告・自前の合成器の版の報告の出力の行を比べるだけ（何も実行せず、モデルも読まない。下の「`--composer-check`」）。3 つのどれかが欠けるか、ほかのオプション（`--data` も）と一緒に使うと使い方の誤り（終了状態 2） |

`--opt value` と `--opt=value` のどちらも使えます。同じオプションを 2 回書くと後のほうが効きます。`-h`・`--help` で使い方を出します。

旧採点器（M005 で消した、上流から引き継いだ zenz の採点器。以下「旧採点器」）と、それを選ぶ `--runtime`・`--score-delta` は M005 で消し、zenz とその自前のランタイムだけに使った `--model`・`--kernel`・`--activations`・`--assets`（`system.dict` と zenz のモデルのディレクトリ）は M008 の T011 で消したので、今は知らないオプション（使い方の誤り、終了状態 2）です。`--engine zenz` も使い方の誤り（終了状態 2）です。

## 部分集合

| 名前 | 打鍵の再生 | AJIMEE | Mozc |
|------|------------|--------|------|
| `full` | UD GSD test の除外されない文すべて | 200 項目すべて | 全行 |
| `reduced` | そのうち種で選んだ 15 文 | 種で選んだ 50 項目 | 種で選んだ 100 行 |
| `smoke` | ITA コーパスの recitation の先頭 10 文 | 先頭 5 項目 | 先頭 10 行 |

`reduced` の大きさは `crates/eval/src/subset.rs` の定数です。選び方は fluentim-eval 自身の splitmix64 で、コーパスごとに決まった salt を種に混ぜるので、同じ種ならどの機械でも同じ項目を選びます。選んだ項目はコーパスの並びのまま使います。`== data ==` の節は部分集合によらず、いつも全コーパスを数えます。

## 報告の形

UTF-8・LF です。節は `== <名前> ==` の行で始まり、`header`・`data`・`typing`・`conversion`・`distributions`・`golden`・`latency` の順に並びます。`--slices`・`--ablation` のときは `distributions` の後に `slices`・`ablation` がこの順に入り、`--curves` のときはその後に `curves` が入ります（どれも `golden`、Mitsume では `mitsume` の前。比べる部分に入ります）。`golden` は自前のランタイム（`runtime: own`、zenz）の報告にあり、M005 で消した旧採点器で記録した報告にはありません。M008 の T011 の後に作る報告はすべて Mitsume の報告（`runtime: mitsume`）で、`golden` はありません。下の `golden`・`header` の zenz の行の説明は、読むだけの記録の zenz の報告を読むためのものです。`latency` は最後で、`--latency-passes 0` のときはありません。報告には時刻もファイルのパスも出ません。

数の形: 率は小数 2 桁の百分率（`12.34%`、整数の計算で四捨五入）、分布の要約は小数 3 桁、数は整数、遅延はミリ秒の小数 2 桁です。

**比べる部分**は、`header` の節の後の行から `== latency ==` の行の前まで（`latency` がなければ最後まで）です。同じビルド・同じ機械・同じオプションなら、2 回の実行でこの部分はバイト単位で同じになります。違ってよいのは `header`（`commit:` など）と `latency`（遅延と常駐メモリ）だけです。

### header

| 行 | 意味 |
|----|------|
| `tool: fluentim-eval` | |
| `commit: <rev>` | ビルド時に埋めた flake の rev（`self.rev`、なければ `self.dirtyRev`、なければ `unknown`） |
| `machine: <CPU>` | `/proc/cpuinfo` の最初の `model name` |
| `isa: x86_64` | コンパイルの対象の ISA。今は x86_64 だけ |
| `feature path: <経路>` | 新しい報告（`runtime: mitsume`）では、ggml の CPU の機能を `+` でつないだもの（`mitsume::cpu_features()`、例 `avx+avx2+f16c+fma`）。zenz の読むだけの記録（`runtime: own`）では、そのとき読み込んだ自前のランタイムの選んだ経路（`Kernel::label()` の値で、`avx2` か `scalar`）という意味で、その意味はこの記録の中だけのもの。旧採点器で記録した報告では、旧採点器が使った行列計算の経路（`avx2+fma` か `generic`） |
| `emulation: none` | 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`）。M006 でエミュレーションの実行を外したので、今はいつも `none`。header は比べないので、行は残しています |
| `runtime: <名前>` | 採点に使ったもの。`emulation:` のすぐ後。新しい報告は `runtime: mitsume` と書く。`runtime: own` は zenz の読むだけの記録（M008 の T011 で消した、自前のランタイムの zenz の報告）であることを表す。`runtime:` の行に旧採点器の名前がある報告と、この行がない報告（M004 の基準）は、M005 で消した旧採点器で記録したもの |
| `model: zenz-v3.1-xsmall` または `model: zenz-v3.1-small (uncalibrated)` | |
| `seed: <u64>`・`subset: <名前>` | |
| `runtime: mitsume`・`model: mitsume-v1-nano` | `--engine mitsume` の報告。`feature path:` はそのときの ggml の CPU の機能を `+` でつないだもの（例 `avx+avx2+f16c+fma`）。`model:` の後に `mitsume engine: <40 桁の 16 進>`（mitsume-engine のコミット）、`mitsume model revision: <40 桁の 16 進>`（重みのリビジョン）、`mitsume backend: <エンジンの backend() の文字列>` が続き、そのあと `seed:`・`subset:`・`args:` |
| `args: <オプション>` | この実行を再現するオプション（`--data`・`--assets`・`--compare` を除き、決まった順に全部。`--kernel <auto\|scalar>` の後に ` --activations <int8\|f32>` が続く。閾値が `3.0 / 1.39` でないときは、その後に ` --threshold-nats <x> --strong-nats <y>`（Rust の `{:?}` の形、例えば `3.2`）が続き、`hold` が `3` でないときは、閾値の部分の後（閾値の部分がなければ `--activations` の後）に ` --hold <h>` が続き、`--typing-split dev` のときは最後に ` --typing-split dev` が付く。閾値が `3.0 / 1.39` のとき、`hold` が `3` のとき、分割が `test` のときは何も付かない（だから `--hold` を入れる前の報告の `args:` は変わらない）。M004 の基準の `args:` には `--kernel` がなく、`auto` を意味する。`int8` を入れる前の自前のランタイムの報告の `args:` には `--activations` がなく、`f32` を意味する。旧採点器で記録した報告の `args:` にも `--activations` はない） |

### data

いつも全コーパスを数えます。

- `ud-gsd <train|dev|test> sentences: <n>`、`ud-gsd <split> excluded: <n>`: UD GSD の各分けの文の数と、読みを作り直せずに除いた文の数（読みが欠けている・数字・ラテン文字・記号・仮名でない読み・語幹の不一致・発音の不一致・打てない文字。理由ごとの数が `excluded by <理由>` の行に出る）。除いた文は一部だけ再生することはしない。
- `ud-gsd <split> bunsetsu: <n>`: 文節の数（正解の区切り）。
- `ita <recitation|emotion> lines: <n>, untypable: <n>`、`ajimee items: <n>, typable readings: <n>`、`mozc <oss|regression> rows: <n>`。
- `keystroke lines: <n>, round-trip failures: <n>`: 作ったローマ字の打鍵の行の数と、IME の composer（M007 の T003 からは自前の `fluentim_input::kana::Composer`）に通して元の読みに戻らなかった行の数。
- `reading sample: <a>/<n> agree (<pct>%)`: 読みの標本（`eval/ud-gsd-reading-sample.tsv`。下の「データの出典とライセンス」）の確かめた読み（`checked`）と、今の作り直しの読みが一致した数。

### typing

打鍵の再生です。1 行ずつ新しい `InputMachine`（IME の既定の設定。判定の閾値だけは `--threshold-nats`・`--strong-nats` の値）に打鍵を渡し、打鍵ごとに出た判定の依頼を同じスレッドでその場で判定して返し（IME の worker と同じ `judge_spelled` の呼び出し。依頼の形は `detect: false`、`cut: Some(reading.len())`）、最後に Enter を押します。判定が遅れることはないので、結果は機械の速さによりません。正解の文と確定した文は、両方を同じに畳んで（半角を全角に、句読点や記号を composer が出す文字に）比べます。

- `corpus: <名前>, lines: <n>`: 再生したコーパス（`ud-gsd test`、`--typing-split dev` のときは `ud-gsd dev`、`smoke` では `ita recitation`）と行の数。
- `keystrokes: <n>, judgments: <n>, dropped: <n>`: 打鍵（Enter を含む）、判定、反映されなかった判定（0 のはず）の数。
- `implicit flushes: <n>`: 暗黙の確定（最後の Enter より前の打鍵で、空でない確定が出たこと）の数。
- `wrong-commit rate: <pct>%`: 暗黙の確定のうち、確定した文が正解の文の先頭と食い違った確定の割合。1 行で数えるのは最初の 1 回だけ。
- `lines with a wrong commit: <a>/<n> (<pct>%)`: 誤った確定のあった行の割合。
- `hold rate: <pct>%`: 誤った確定のない行で、正解の文字のうち暗黙に確定されずに最後の Enter まで残った文字の割合。
- `tokens flushed on a gold prefix: <a>/<n>`: 確定した文が正解の先頭のままで暗黙に確定された語の数と、全部の語の数。
- `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`: その語ごとに、語の最後の打鍵の後、語の最後の文字までが確定されるまでに打った打鍵の数（その打鍵で確定されれば 0）。平均と、最近順位法の p50・p95。
- `length-bound holds: <n>`（zenz の報告（自前のランタイム）と `--adapter ime` の報告にあり、M006 の判定の Mitsume の報告にはない。節の最後の行）: 打鍵の再生の判定のうち、長さの上限で保留になった判定（`Response.length_bound` が真）の数。`--adapter ime` では、`ImeJudge` が長さの上限を超える読みを変換せず保留にした判定の数です（下の「mitsume」）。zenz の報告では、プロンプトのトークンと一番長い候補のトークンの和がモデルの `n_positions`（1024）を超えると、ランタイムは位置を詰めずに `Scored::TooLong` を返し、判定はすべての文節を `HoldReason::LengthBound` で保留にします。

### conversion

AJIMEE-Bench と Mozc の回帰テストの項目を、IME の依頼の形で直接 1 回判定し、出た文節の表記をつなげたものを変換の出力とします。依頼は `left_context` = 文脈の最後の 200 文字（`InputMachine` が持つのと同じ長さ。Mozc は空）、読み全体、`fixed` なし、`right_context` は設定のとおり、`detect: false`、`cut: Some(reading.len())`、英語の綴りなしの `judge_spelled` です。打鍵の生成器で打てない読み（または打鍵が読みに戻らないもの）の項目は除いて数えます。

- `ajimee items: <n>, judged: <n>, untypable: <n>`
- `ajimee exact match: <a>/<n> (<pct>%)`: 出力が `expected_output` のどれかと同じ項目の割合。
- `ajimee MinCER: <pct>%`: 項目ごとに、`expected_output` のそれぞれとの文字の編集距離 ÷ その正解の文字数の最小をとり、判定した項目で平均したもの。
- `ajimee caveat: …`: AJIMEE-Bench と zenz の学習データはどちらも Wikipedia を使っているので、この数は実行どうしを比べるためのもので、絶対の精度ではない、という注記。
- `mozc rows: <n>, judged: <n>, untypable: <n>, other commands: <n>` と `mozc excluded command <command>: <n>`: 判定するのは `Conversion Expected`（出力が値と同じ）・`Conversion Match`（値の正規表現が出力全体に当たる）・`Conversion Not Match`（当たらない）の 3 つだけで、ほかの command（`Prediction Expected`・`Conversion Expected 9` など）の行は除いて command ごとに数える。正規表現は出力全体に当てる（`^(?:値)$`）。
- `mozc <file> <command>: <a>/<n> (<pct>%)`、`mozc <file> accuracy`、`mozc <command>`、`mozc accuracy`: ファイル（`oss`・`regression`）ごと・command ごと・全体の正解率。

### distributions

打鍵の再生のすべての判定の、すべての文節（`SegmentView`）の値の分布です。

- `segments: <n>`
- `margin: count <n>, min <x>, p10 <x>, p50 <x>, p90 <x>, max <x>`: 文節の確信度の差（nats）。有限の値だけを並べて最近順位法で要約する。
- `margin non-finite: <n> (+inf <a>, -inf <b>, nan <c>)`: 有限でない値の数。
- `homophone gap: …`・`homophone gap non-finite: …`: 同音の候補との差について同じもの。

### golden

自前のランタイム（`runtime: own`）の報告だけにあり、`distributions` の後、`latency` の前に出ます（比べる部分に入ります）。品質の節（打鍵の再生・AJIMEE・Mozc）のあいだ、エンジンの採点の記録（`Engine::set_score_log`）をオンにして、ランタイムを実際に呼んだ 1 回ずつ（メモに当たった呼び出しは入らない）を呼んだ順に記録します。

- `score calls: <n>`: 記録した採点の呼び出しの数。
- `too-long calls: <n>`: そのうち `Scored::TooLong`（長さの上限を超えた）の数。
- `score-dump hash: <16 桁の小文字の 16 進>`: 記録をすべて、呼んだ順に、次のバイト列にして、64 ビットの FNV-1a（offset basis `0xcbf29ce484222325`、prime `0x100000001b3`）をとったもの。1 件ごとに、族の 1 バイト（`Context` は 0、`Homophone` は 1）、プロンプトの UTF-8 のバイト数（u32 リトルエンディアン）とそのバイト、候補の数（u32 LE）、候補ごとに UTF-8 のバイト数（u32 LE）とそのバイト、そして `Scores` なら点数ごとの `f32::to_bits()`（u32 LE）、`TooLong` なら u32 の `0xFFFFFFFF` と `tokens`（u32 LE）。丸めた文字ではなく点数のビットそのものをとるので、どれか 1 つの点数の 1 ビットが変わってもハッシュは変わります。
- `cold-prefill hash: <16 桁の小文字の 16 進>`: 同じ記録を同じ順に、別に読み込んだ自前の `Runtime`（同じ `--threads`・`--kernel`）で、呼び出しのたびに `clear_cache()` してから採点し直し（キャッシュなしの冷たい前処理）、その結果で同じように作ったハッシュ。`score-dump hash` と同じなら、打鍵の再生のように前の打鍵の接頭辞のキャッシュを使った採点（温かい）と、キャッシュなしの採点（冷たい）が同じビットを返したことになります。

自前のランタイムは、スレッドの数・`--kernel`・キャッシュの状態によらず同じ点数のビットを返すように作ってありました（`crates/runtime/src/lib.rs`。`crates/runtime` は M008 で消しました）。そのため、同じモデル・同じ部分集合・同じ種なら、`score-dump hash` は 2 回の実行でも、`--kernel scalar` と `auto` でも、`--threads 1` と `8` でも同じで、`cold-prefill hash` とも同じでした（M005 では別の ISA をエミュレーションで動かしても同じでした。その対象は M006 で外しました）。点数のビットは `crates/eval/tests/golden_bits.rs` が、決まったプロンプトの組をスカラーと SIMD の経路、1 と 8 スレッドで採点して確かめていました（そのテストと `== golden ==` を出すコードは、zenz の経路と一緒に M008 の T011 で消しました）。

### mitsume

`--engine mitsume` の報告だけにあり、`== distributions ==`（`--curves` のときは `== curves ==`）の後、`== latency ==` の前に出ます。比べる部分に入ります。`== golden ==` はありません。`== typing ==` は zenz と同じ行で、`length-bound holds:` の行だけがありません。`== distributions ==` の `margin` は `gap`（1 位と 2 位の文節の候補の点数の差）です。

- `adapter: ime`: `--adapter ime` のときだけ、節の最初の行。M006 の判定の報告にはこの行がない。
- `convert calls: <n>`: 品質の回の Mitsume の変換の呼び出しの数（`--adapter ime` では `ImeJudge::take_calls`）。
- `english.dat: not used`: M006 の判定のとき。英語の表 `english.dat` は取得も使用もしない。
- `english.dat: sha256 <64 桁の小文字の 16 進>` または `english.dat: none`: `--adapter ime` のとき。束の `english.dat` の SHA-256（束にないときは `none`）。束を見分けるためだけの行で、`ImeJudge` は `english.dat` を使わない（INTENT E7、C9）。
- `quality threads: <n>`: 品質の回の Mitsume のスレッドの数。既定は 1（オーナーの判断「品質の回は 1 スレッドに固定 (推奨)」）で、`--quality-threads <n>` で変えられる（M008 T001）。遅延の回は `--threads` のスレッドの数。
- `result hash: <16 桁の小文字の 16 進>`: 品質の回の変換の結果のハッシュ（`--adapter ime` では `ImeJudge::hasher`）。同じ `args:` の 2 回の実行で同じになる（`--compare` で確かめる）。

`--adapter ime` の報告では `== typing ==` が `length-bound holds:` の行で終わります（`ImeJudge` は長さの上限を超える読みを変換せず保留にするため）。

### score delta（消した節）

`== score delta ==` の節（自前のランタイムと旧採点器の点数の差の分布）と、それを出す `--score-delta` は、旧採点器と一緒に M005 で消しました。記録として `eval/baseline/own-xsmall-score-delta.txt` だけが残っています（下の「切り替えの判定」）。

### latency

品質の節の後、別の回として測ります。始めに（エンジンを読む前に）CPU アフィニティを `--threads` 個の CPU に絞り、Mitsume は `--threads` 個のスレッドで計算します（`threads:` の行はその数。読むだけの記録の zenz の報告では、自前のランタイムが同じく `--threads` 個のスレッドで計算しました）。回ごとにエンジンを新しく読み直し、打鍵の再生と同じ行を同じように再生して、`judge_spelled` の 1 回ずつを `Instant` で測ります。この節だけは実行ごとに違ってよく、比べません。

- `passes: <n>`、`threads: <n>`、`cpus: <CPU の番号の並び>`、`judgments: <n>`
- `judgment p50: <x.xx> ms`、`judgment p95: <x.xx> ms`: すべての回を合わせた判定の時間（最近順位法）。
- `pass <i> judgment p95: <x.xx> ms`: 回ごとの p95。
- `peak resident memory: <n> MiB`: 品質の節（IME と同じスレッドの数）を計算し終えた時点の、この実行の常駐メモリの最大（`/proc/self/status` の `VmHWM`、MiB 未満は切り捨て）。辞書やモデルを読み込んだページが OS のページキャッシュによって変わるので、1 スレッドでも実行ごとに数百 kB 違います。そのため比べる部分には入れず、この節に出します（オーナーの判断「待ち時間の節へ移す」）。`--latency-passes 0` のときはこの節ごと出ません。

## 基準との比べ方

```sh
nix run .#eval -- --compare baseline.txt
```

`--compare <file>` は、その報告の `header` の `args:` のオプションで（遅延の回なしで）もう一度実行し、両方の比べる部分（`header` を除き `== latency ==` の前まで）を比べます。同じなら `compare: identical` を出して終了状態 0、違えば違う行を `-`（前の報告）・`+`（今の実行）で出して終了状態 1 です。`--data`・`--mitsume-assets` は今のコマンドラインのものを使い、それ以外のオプションは報告の `args:` に従います。実行し直せるのは `runtime: mitsume` の行がある報告だけです。`runtime: own` の報告（zenz の報告。`args:` に `--engine` がないか `--engine zenz`）は M008 の T011 から読むだけの記録で、zenz の経路を M008 で消したので実行し直せないと `fluentim-eval: error:` の 1 行を標準エラーに出して終了状態 1 です（下の「M008 の zenz の経路の削除（T011）」。この段落の以下の zenz の報告の決まりは T011 より前のもの）。`runtime: mitsume` の報告の `args:` に `--adapter` がなければ M006 の判定で実行し直します。`runtime: mitsume` の報告（`--engine mitsume` で作ったもの）は、記録した `args:`（使うオプションをすべて書いてある）と、今のコマンドラインの `--mitsume-assets` で実行し直します。どちらの行もない報告（M004 の基準すべてと、ほかの旧採点器で記録した報告）だけは、消した旧採点器で記録したと標準エラーに 1 行を出して終了状態 1 です。`args:` に `--activations` がない報告（`int8` を入れる前の自前のランタイムの報告すべて）は `--activations f32` で実行し直します。`args:` に `--threshold-nats`・`--strong-nats` がない報告は、今の既定が何であっても `3.0 / 1.39` で、`--typing-split` がない報告は `test` の分割で実行し直します（T004 より前の報告すべて）。`args:` に `--hold` がない報告は、今のコマンドラインや既定が何であっても `hold` `3` で実行し直します（M006 の T002 より前の報告すべて）。数字が同じでないと困るのは、同じ ISA・同じモデル・同じ部分集合・同じ種どうしです。

## `--against`

```sh
nix run .#eval -- --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt
```

`--against <品質の基準> --latency-against <遅延の基準> --report <報告>` は、3 つの報告のファイルに出ている行を読んで比べるだけで、何も実行せず、モデルも読みません。品質の 4 つは `--against` の報告と、`judgment p95` は `--latency-against` の報告と比べ、等しいときは「高くない」「低くない」とします。標準出力にちょうど次の行を出します（値はファイルに出ているとおり）。

```text
== against ==
wrong-commit rate: <報告>% vs <基準>%: not higher: yes|no
hold rate: <報告>% vs <基準>%: not higher: yes|no
keystrokes until flush mean: <報告> vs <基準>: not higher: yes|no
ajimee exact match: <報告>% vs <基準>%: not lower: yes|no
judgment p95: <報告> ms vs <遅延の基準> ms: not higher: yes|no
verdict: not worse|worse
```

`verdict: not worse` なら終了状態 0、`worse` なら 1 です。行が欠けている、または `model:`・`subset:` が報告どうしで違うときは、標準エラーに 1 行を出して終了状態 1 です。置き換えを入れるかどうかを決める、ずっと使うコマンドです（M006 でも使います）。

## `--versus`

```sh
nix run .#eval -- --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt
```

`--versus <zenz の報告> --report <Mitsume の報告>` は、2 つの報告のファイルに出ている行を読んで指標ごとに比べるだけで、何も実行せず、モデルも読みません（M006 の比べのためのもの）。1 つ目は `runtime: own`（zenz）、2 つ目は `runtime: mitsume` で、`subset:`・`seed:`・打鍵の再生の分割（`corpus: ud-gsd <分割>,`）が同じで、どちらにも `== latency ==` の節がなければいけません。標準出力にちょうど次の行を出します（値はファイルに出ているとおり。`judgment p50`・`judgment p95`・`peak resident memory` は `== latency ==` の節から読みます）。

```text
== versus ==
ajimee exact match: mitsume <v>% vs zenz <w>%: not worse: yes|no
mozc oss accuracy: mitsume <v>% vs zenz <w>%: not worse: yes|no
mozc regression accuracy: mitsume <v>% vs zenz <w>%: not worse: yes|no
mozc accuracy: mitsume <v>% vs zenz <w>%: not worse: yes|no
wrong-commit rate: mitsume <v>% vs zenz <w>%: not worse: yes|no
hold rate: mitsume <v>% vs zenz <w>%: not worse: yes|no
keystrokes until flush mean: mitsume <v> vs zenz <w>: not worse: yes|no
judgment p50: mitsume <v> ms vs zenz <w> ms: not worse: yes|no
judgment p95: mitsume <v> ms vs zenz <w> ms: not worse: yes|no
peak resident memory: mitsume <v> MiB vs zenz <w> MiB: not worse: yes|no
mitsume-v1-nano not worse on every metric: yes|no
source: measured by fluentim-eval (<zenz の報告の args>) vs (<Mitsume の報告の args>)
```

「悪くない」（INTENT E4、オーナーの判断「許容幅 0、数字をそのまま記録 (推奨)」）は、出ている値（百分率は小数 2 桁、打鍵の数は 3 桁、遅延はミリ秒の 2 桁、メモリは MiB の整数）をそのまま比べ、許容幅を置きません。AJIMEE と Mozc の百分率は `>=`、ほかは `<=` で、等しいときは「悪くない」です。判定は M008 の判断の材料で、何も切り替えません。そのため、判定が `no` でも終了状態は 0 です。行が欠けている、`runtime:` が違う、`subset:`・`seed:`・分割が報告どうしで違うときは、標準エラーに 1 行を出して終了状態 1 です。

## `--composer-check`

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
"$ev/bin/fluentim-eval" --composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt
```

`--composer-check <前の既定の報告> --latency-old <古い合成器の版の報告> --report <自前の合成器の版の報告>` は、M007 で入力の側を自前の合成器と SCOWL だけの英単語の判別に切り替えた版を確かめるためのもので（M007 の INTENT SC2、E6、E7、N4）、3 つの報告のファイルに出ている行を読んで比べるだけです。何も実行せず、モデルも読みません。使えるオプションはこの 3 つだけで、どれかが欠けるか、ほかのオプション（`--data` も）と一緒に使うと使い方の誤り（終了状態 2）です。

標準出力にちょうど次の行を、この順に出します（値はファイルに出ているとおり）。

```text
== composer check ==
non-latency sections: identical | non-latency sections: <n> differing lines（続けて違う行をすべて）
old composer non-latency sections: identical | old composer non-latency sections: <n> differing lines
wrong-commit rate: own <x>% vs previous <y>%: <+|-><d> pt (limit +0.10): ok|over
ajimee exact match: own <x>% vs previous <y>%: not lower: yes|no
judgment p95: own <a> ms vs old <b> ms: <+|-><p>% (limit +5.00%): ok|over
verdict: pass|fail
```

- 1 行目の比べは、前の既定の報告と自前の合成器の報告の比べる部分（`--compare` と同じ、`header` を除き `== latency ==` の前まで。`compare::comparable`）です。違えば `compare::diff` の行（`-` 前の既定、`+` 自前、行の位置ごと）をそのまま全部出し、`<n>` はその行の数です。悪くなった数を隠さないためです（N4）。
- 2 行目は、前の既定の報告と古い合成器の版の報告の比べる部分の比べです（違う行の数だけ出します）。古い版は前の既定と同じコードの入力の側なので、ここは `identical` でなければいけません。
- 誤確定率（`== typing ==` の `wrong-commit rate:`）は、前の既定より高くても 0.10 ポイントまで（E6、オーナーの判断「誤確定率だけ 0.1 ポイントまで許す」）。`<d>` は 自前 − 前の既定。
- AJIMEE の完全一致（`== conversion ==` の `ajimee exact match:` の百分率）は、前の既定より低くてはいけません（許容幅 0）。
- 判定の遅延 p95（`== latency ==` の中の `judgment p95:`。回ごとの `pass <i> judgment p95:` ではない）は、続けて測った古い合成器の版の p95 の 5 % 上まで（E7、オーナーの判断「続けて測り、5% まで許す」）。`<p>` は（自前 ÷ 古い − 1）× 100 を小数 2 桁へ +∞ の方へ切り上げたもので、上限をわずかに超えた値が `+5.00%` と出ることはありません。

値はどれも出ている小数 2 桁の数を整数の百分の一として計算します（浮動小数点の丸めはありません）。`verdict: pass` は、2 行目が `identical`、誤確定率が `ok`、AJIMEE が `yes`、p95 が `ok` のときだけです。`pass` なら終了状態 0、`fail` なら 1 です。ファイルがない、fluentim-eval の報告でない（`== header ==` で始まらない）、要る行がない、古い版か自前の版の報告に `== latency ==` の節がない、3 つの報告の `machine:`・`seed:`・`subset:`・`args:` の行が同じでないときは、標準エラーに `fluentim-eval: error:` の 1 行を出し、標準出力には何も出さず、終了状態 1 です。

## 基準（baseline）

`eval/baseline/` の報告は、どれもコマンドの標準出力をそのまま保存したもので、手で直していません。報告は採点器で 3 つに分かれます。

- **旧採点器の記録**（M005 で消した旧採点器で測ったもの。`runtime:` の行がないか、その行に旧採点器の名前がある）: `x86_64-xsmall.txt`・`x86_64-small.txt`・`x86_64-xsmall-reduced.txt`・`x86_64-xsmall-remeasured.txt`・`x86_64-xsmall-dev.txt`。もう実行し直せないので `--compare` は終了状態 1 で断りますが、`--against` の品質と遅延の基準としては読めます。`own-xsmall-score-delta.txt` も、消した `--score-delta` で作った記録です（`runtime: own` ですが `args:` の `--score-delta` が今は知らないオプションなので、`--compare` はできません）。
- **自前のランタイムの記録**（`runtime: own`）: `own-` で始まるほかのファイル（下の見出しのない要約を除く）。M008 の T011 で zenz の経路を消したので読むだけの記録で、`--compare` は終了状態 1 で断ります（下の「M008 の zenz の経路の削除（T011）」）。`--against` などの読むだけのコマンドでは読めます。
- **Mitsume の基準**（`runtime: mitsume`）: `mitsume-v1-nano-` で始まるファイル（下の見出しのない要約を除く）。`--compare` で実行し直して比べられます（記録した `args:` と、今のコマンドラインの `--mitsume-assets`）。

`== header ==` で始まらないファイルは報告ではなく、`--compare` もできません。掃引の要約（`*-sweep.txt`: `own-x86_64-xsmall-dev-sweep.txt`・`own-x86_64-xsmall-test-sweep.txt`・`own-x86_64-xsmall-hold-sweep.txt`・`mitsume-v1-nano-dev-sweep.txt`）、`--versus` の出力（`*-versus.txt`: `mitsume-v1-nano-versus.txt`）、M007 の T003 で消した `--equality` の出力（`composer-equality.txt`、下の「M007 の合成器と英単語の判別の等価の報告」）、`--composer-check` の出力（`own-x86_64-xsmall-m007-check.txt`、下の「M007 の自前の合成器の評価と遅延」）がそれです。M007 の `own-x86_64-xsmall-m007-old.txt`・`own-x86_64-xsmall-m007.txt` は自前のランタイムの報告（`runtime: own`）です。

下の M004 の節は、当時のエンジン（main 2562180 の系統で、エンジンに手を入れていないもの）を測った旧採点器の記録です。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/x86_64-xsmall.txt` | x86_64・xsmall・`full`。品質と遅延（3 回、8 スレッド） |
| `eval/baseline/x86_64-small.txt` | x86_64・small・`full`。品質と遅延（3 回、8 スレッド）。small は判定の閾値を測ったモデルではないので、`model: zenz-v3.1-small (uncalibrated)`（未較正）です |
| `eval/baseline/x86_64-xsmall-reduced.txt` | x86_64・xsmall・`reduced`。品質だけ（当時は別の ISA のエミュレーションの記録と比べるため。その記録は M006 で消しました） |

測った環境: リポジトリのコミット `17a6e12`（wave 2 を入れた HEAD。報告の `commit:` は作業ツリーに `.project/` の変更があったため `17a6e12f39b3b6f2580d02b694e60377279fd7cb-dirty`。エンジンとコマンドのコードはこのコミットのまま）、機械は AMD Ryzen 7 9800X3D 8-Core Processor（x86_64、AVX2+FMA、`feature path: avx2+fma`）。通信を切って（`unshare -rn`）次のとおり動かしました。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --model xsmall --subset full > eval/baseline/x86_64-xsmall.txt
unshare -rn "$ev/bin/fluentim-eval" --model small --subset full > eval/baseline/x86_64-small.txt
unshare -rn "$ev/bin/fluentim-eval" --model xsmall --subset reduced --latency-passes 0 > eval/baseline/x86_64-xsmall-reduced.txt
```

注意:

- 遅延（`== latency ==`）は x86_64 のこの機械だけのもので、回の数（`passes:`）とスレッド（`threads:`・`cpus:`）と一緒に記録しています。遅延と常駐メモリは実行ごとに違ってよく、比べる部分に入りません。遅延の p95 を比べるのは、同じ機械・同じコーパス・同じスレッドどうしだけです。
- `reduced`（種 `20261211`）の記録は、M005 で別の ISA をエミュレーションで動かしたとき（`full` の再生は遅すぎました）に同じ部分集合で比べるためのものでした。その ISA は M006 で外し、その記録も消しました。
- AJIMEE-Bench と zenz の学習データはどちらも Wikipedia を使っているので、AJIMEE の数は実行どうしを比べるためのもので、絶対の精度ではありません。

これらは旧採点器の記録なので、M005 で旧採点器を消した後は `--compare` で実行し直せません（終了状態 1）。品質と遅延を比べるときは、下の「切り替えの判定」のように `--against` の基準として使います。

### 自前のランタイムの基準

M005 で、自前のランタイムの `reduced` の報告を足しました（記録したときはまだ旧採点器があり、`--runtime own` を付けて動かしました。今はこのオプションはありません）。コマンドの標準出力をそのまま保存したもので、手で直していません。遅延の回はなく（`--latency-passes 0`）、品質と `== golden ==` だけです（M005 では別の ISA のエミュレーションの報告もありましたが、M006 で外しました）。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-reduced.txt` | 自前のランタイム・x86_64・xsmall・`reduced`（`--subset reduced --latency-passes 0`、`feature path: avx2`。`args:` に `--activations` がないので `f32`） |

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 --activations f32 --threshold-nats 3.0 --strong-nats 1.39 > eval/baseline/own-x86_64-xsmall-reduced.txt
```

当時（M005）の既定は int8 と `2.7 / 1.39` だったので、上のとおり f32 と `3.0 / 1.39` を付けると同じ比べる部分になりました（新しく作ると `args:` に ` --activations f32` が入りました）。M008 の T011 までは、自前のランタイムの報告と比べるときに下の `--compare` を使っていました。今は読むだけの記録なので、このコマンドは終了状態 1 で断ります（下の「M008 の zenz の経路の削除（T011）」）。

```sh
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt   # M008 T011 まで。今は終了状態 1
```

M005 の途中で、自前のランタイムを点数を 1 ビットも変えずに速くしました（`score-dump hash` は `reduced` で `bfceb4f8fd0daa2f`、`smoke` で `1fcb198368c457a5` のまま）。AVX2 の経路で行と列のタイルをまとめて計算し、各出力の足し算の順は基準のスカラーの経路と同じにしています。NEON の内積のコードは変えていません。そのあと活性を int8 にし（`--activations int8`、既定。下の「int8 化と再較正」）、判定の閾値を `2.7 / 1.39` に選び直しました。

### M005 の基準のファイル

どれもコマンドの標準出力をそのまま保存したもので、手で直していません。機械はどれも同じ AMD Ryzen 7 9800X3D です。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-smoke-f32.txt` | f32 の記録。速くした後のコードの自前のランタイム・x86_64・`smoke`（`--subset smoke --latency-passes 0`、`3.0 / 1.39`。`args:` に `--activations` がないので `f32`）。`score-dump hash: 1fcb198368c457a5` |
| `eval/baseline/own-x86_64-xsmall-f32.txt` | f32 の記録。自前のランタイム（f32）・`full`・`--threads 8 --latency-passes 3`。2026-12-13、持ち主が Windows の VM とほかの重い作業を止めた静かな機械で測った、別に測った f32 の段の遅延（`judgment p95: 96.09 ms`。旧採点器より高いので int8 を入れました） |
| `eval/baseline/x86_64-xsmall-remeasured.txt` | 旧採点器の記録。旧採点器の遅延の測り直し（記録したときは旧採点器を選ぶ `--runtime` と `--subset full --threads 8 --latency-passes 3`）。2026-12-12、同じ静かな条件（持ち主が Windows の VM とほかの重い作業を止めた、同じ機械、8 スレッド、3 回）。`judgment p95: 66.80 ms`。比べる部分は `eval/baseline/x86_64-xsmall.txt` と同じです。int8 の遅延と比べるときもこの値を使い、旧採点器の遅延はもう測り直しません |
| `eval/baseline/own-x86_64-xsmall-reduced-int8.txt` | int8 の基準。自前のランタイム・x86_64・`reduced`（`--subset reduced --latency-passes 0 --threshold-nats 2.7 --strong-nats 1.39`、`feature path: avx2`）。`score-dump hash: 4c396d84eb45a662`（`cold-prefill hash` と同じ。`--kernel auto`・`scalar` と `--threads 1`・`8` のどれでも同じ。f32 の `bfceb4f8fd0daa2f` とは違う） |
| `eval/baseline/own-x86_64-xsmall-smoke.txt` | int8 の基準。自前のランタイム・x86_64・`smoke`（`--subset smoke --latency-passes 0 --threshold-nats 2.7 --strong-nats 1.39`）。`score-dump hash: d5cbd696b3cc708f` |
| `eval/baseline/own-x86_64-xsmall-test-sweep.txt` | 閾値の細かい格子をテストの分割で試した記録（1 回の実行に 1 行、最後に `chosen: threshold_nats 2.7 strong_nats 1.39 (selected on the test split)`）。下の「int8 化と再較正」 |
| `eval/baseline/x86_64-xsmall-dev.txt` | 旧採点器の記録。参考の記録（うまくいかなかった dev での選び直し）。旧採点器の dev の分割の報告（記録したときは旧採点器を選ぶ `--runtime` と `--subset full --typing-split dev --latency-passes 0`） |
| `eval/baseline/own-x86_64-xsmall-dev.txt` | 参考の記録。dev で選んだ点（`2.5 / 1.39`）の自前の int8 の dev の報告 |
| `eval/baseline/own-x86_64-xsmall-dev-sweep.txt` | 参考の記録。dev の格子の全部の点の品質の行と、`feasible`・`min slack`・選んだ点 |
| `eval/baseline/own-x86_64-xsmall.txt` | int8 の基準。自前のランタイム（int8）・`full`・`--threads 8 --latency-passes 3 --threshold-nats 2.7 --strong-nats 1.39`。2026-12-13、持ち主が Windows の VM とほかの重い作業を止めた静かな機械で、同じ機械・8 スレッド・3 回で測りました。品質の 4 行は `eval/baseline/x86_64-xsmall.txt` より悪くなく（6.83 %・72.62 %・34.425・135/184）、`judgment p95: 60.46 ms`（3 回それぞれ 60.52・60.29・60.63 ms）は `eval/baseline/x86_64-xsmall-remeasured.txt` の旧採点器の 66.80 ms より高くありません。切り替え（T005）の閾値は、この報告の `args:` の ` --threshold-nats 2.7 --strong-nats 1.39` です |
| `eval/baseline/own-xsmall-score-delta.txt` | 記録（消した `--score-delta` の出力。`--compare` できない）。旧採点器との点数の差。自前のランタイム（int8）・x86_64・xsmall・`full`（記録したときは `--runtime own --score-delta --subset full --latency-passes 0`、切り替えの後の既定の閾値 `2.7 / 1.39`）。比べる部分は `== score delta ==` を除いて `eval/baseline/own-x86_64-xsmall.txt` と同じ（`score-dump hash: 9f1421d1cce4bf95`）。下の「切り替えの判定」 |
| `eval/baseline/own-x86_64-small.txt` | 自前のランタイム（int8）・x86_64・small・`full`（`--model small --subset full --latency-passes 0`）。閾値は xsmall で選んだものなので `model: zenz-v3.1-small (uncalibrated)` |

`smoke`（打鍵の再生 10 文、AJIMEE 5 項目、Mozc 10 行。採点の呼び出しは 763 回）は、`reduced`（2160 回）より短い時間で同じビットを確かめるための小さな部分集合です。M005 では、別の ISA をエミュレーションで動かしても同じビットが出ることを確かめるのに使いました（その ISA は M006 で外しました）。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
t="--threshold-nats 2.7 --strong-nats 1.39"
unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 $t > eval/baseline/own-x86_64-xsmall-reduced-int8.txt
unshare -rn "$ev/bin/fluentim-eval" --subset smoke --latency-passes 0 $t > eval/baseline/own-x86_64-xsmall-smoke.txt
unshare -rn "$ev/bin/fluentim-eval" --subset full --threads 8 --latency-passes 3 $t > eval/baseline/own-x86_64-xsmall.txt
```

### int8 化と再較正

M005 の T004 で、自前のランタイムの重みの行列に入る活性を int8 にしました（`--activations int8`、既定）。f32 の経路（`--activations f32`）は残してあり、点数は 1 ビットも変わっていません（`reduced` で `bfceb4f8fd0daa2f`、`smoke` で `1fcb198368c457a5`）。

数の上で変えたこと（最後の形）:

- 注意の QKV、MLP の上りと下り、語彙への射影に入る活性を、行の中の連続する 8 個ずつの組（`INT8_GROUP = 8`）ごとに量子化します。尺度はその組の絶対値の最大 ÷ 127 だけから決め（ほかの行やほかの組を見ない）、値は `x ÷ 尺度` を 0 の方へ切り捨て、端数が ±0.5 に届けば 0 から遠い方へ 1 進め、−127..=127 に収めます（−128 は出しません）。
- 各組の int8 の積は int32 で正確に足し、`p = (和 as f32) × 組の尺度` を組の順に足して（掛け算と足し算は別々。FMA なし）、最後に `和 × 列の尺度 + バイアス` とします。
- 注意の出力の射影だけは f32 の活性のまま（f32 の経路と同じ計算）です。どの射影を f32 にするかはモデルごとに決まっていて、ISA や経路によりません。
- 注意・softmax・層正規化・`gelu_new`・log-sum-exp は f32 と `libm` のままです。
- AVX-512 VNNI がある CPU では、重みを読み込み時に 16 列 × 4 バイトの塊に並べ替えて（ファイルには書きません）、512 ビットの `vpdpbusd` の 1 レーンが 1 列の組の和を正確に持つようにしています。ほかの x86_64 では AVX-VNNI か AVX2 の `vpmaddubsw`、スカラーと NEON の経路では整数の基準のコードで同じ整数を出し、浮動小数点の手順は同じなので、点数のビットは経路によりません。NEON の内積のコードは変えていません。

精度の手当て（段階ごとに測ったもの）: f32 の経路で UD GSD の dev の分割（`--typing-split dev`、284 行）を再生したときの採点の呼び出し（33410 回、候補 497172 個）を一度記録し、同じ呼び出しを int8 の各案で採点して、候補ごとの |int8 − f32|（nats）の平均・p99・最大と、最良の候補が f32 と違った呼び出しの数を測りました（正解のラベルは使いません。記録と採点はリポジトリに入れていない使い捨てのプログラム）。速さは `--subset smoke --latency-passes 0 --threads 1` のコマンド全体の時間と、`--subset smoke --threads 8 --latency-passes 1` の自前の int8 と旧採点器を続けて動かした p95（目安。コミットしない）です。決まりは「p99 の誤差を下げる手当てだけを残し、同じ読みで smoke の p95 が旧採点器より高くならない案のうち p99 の誤差が一番小さいものを選ぶ」で、テストの分割の品質は使っていません。

| 案 | 平均 | p99 | 最大 | 最良が違った呼び出し | 1 スレッドの smoke | smoke の p95（自前 int8 と旧採点器） |
|----|------|-----|------|----------------------|--------------------|------------------------------------------|
| 行ごと（最初の int8） | 0.30029 | 1.52126 | 15.34055 | 1364 | 32.44 s | 27.01 と 32.45 ms |
| g128 | 0.16829 | 0.83300 | 6.68212 | 777 | 32.84 s | 26.43 と 32.06 ms |
| g64 | 0.13037 | 0.61082 | 4.46436 | 571 | 33.13 s | 27.46 と 31.49 ms |
| g32 | 0.10330 | 0.49674 | 2.55086 | 469 | 34.05 s | 27.90 と 31.99 ms |
| g16 | 0.07947 | 0.37365 | 3.07257 | 389 | 36.50 s | 29.49 と 32.29 ms |
| g8 | 0.05993 | 0.27914 | 2.20426 | 288 | 40.41 s（内積を詰めた後 37.27 s） | 32.34 と 32.50 ms（詰めた後 30.32 と 32.20 ms） |
| g4 | 0.04424 | 0.20806 | 1.08086 | 180 | 77.35 s | 56.86 と 31.28 ms — 高い |
| g64 + QKV を f32 | 0.10782 | 0.49226 | 2.38377 | 490 | 41.05 s | 31.28 と 31.81 ms |
| g64 + MLP の上りを f32 | 0.11432 | 0.54618 | 4.83342 | 509 | 43.73 s | 33.19 と 31.60 ms — 高い |
| g64 + 注意の出力を f32 | 0.11985 | 0.57357 | 4.14568 | 566 | 35.56 s | 28.28 と 32.71 ms |
| g64 + MLP の下りを f32 | 0.11572 | 0.56813 | 5.40814 | 505 | 42.88 s | 33.23 と 33.48 ms |
| g64 + 語彙への射影を f32 | 0.12528 | 0.59795 | 4.41714 | 504 | 37.63 s | 30.18 と 33.22 ms |
| g32 + QKV を f32 | 0.08582 | 0.39543 | 1.92898 | 430 | 41.68 s | 32.22 と 33.47 ms |
| g8 + QKV を f32 | 0.05186 | 0.23281 | 1.39204 | 200 | 46.68 s | 35.75 と 31.79 ms — 高い |
| g4 + QKV を f32 | 0.03774 | 0.16717 | 0.86922 | 184 | 77.95 s | 55.70 と 31.91 ms — 高い |
| **g8 + 注意の出力を f32**（選んだ案） | 0.05385 | 0.24904 | 1.60529 | 259 | 39.61 s | 31.47 と 33.00 ms |

「gN」は、行の中の連続する N 個ずつの組ごとに尺度を持つ量子化です。「… を f32」は、その射影だけ f32 の活性のままにした案です。誤差の単位は nats です。どの細かい組も、どの f32 の射影も p99 の誤差を下げました。層正規化の出力が入る射影（QKV、MLP の上り、語彙への射影）が誤差に効きますが、そこを f32 にすると時間が一番かかります。尺度の丸めや切り詰めは試していません。決まりで選んだのは **g8 + 注意の出力を f32** です（これより p99 が小さい g8 + QKV を f32、g4、g4 + QKV を f32 は、smoke の p95 が旧採点器より高くなりました）。


閾値の再較正: 閾値 3.0 / 1.39 がどう決まったかはリポジトリに残っていません（アーカイブ 004: 旧採点器の数を見て手で選んだもの）。T004 の決まりは、(1) 最後の int8 の形で、テストの分割（`--subset full`）の品質の 4 行を `eval/baseline/x86_64-xsmall.txt` と比べ（`wrong-commit rate`・`hold rate`・`keystrokes until flush: mean` が高くならない、`ajimee exact match` が低くならない）、全部通れば 3.0 / 1.39 のまま、(2) 通らなければ、dev の分割で閾値を選び直し（テストの分割は使わない）、選んだ点をテストの分割で一度だけ確かめる、です。格子と選び方は、どの点も動かす前に決めてありました。

- 段 1: `threshold_nats` ∈ {2.6, 2.8, 3.0, 3.2, 3.4, 3.6, 3.8, 4.0}、`strong_nats` 1.39。
- 段 2: `strong_nats` ∈ {0.99, 1.19, 1.59, 1.79} を、段 1 で最小の余裕が大きい 2 つの `threshold_nats` で。
- 段 3: それまでで一番よい可能な点の `threshold_nats` ± 0.1（その `strong_nats` で）。
- 可能な点: dev の `wrong-commit rate`・`hold rate`・`keystrokes until flush: mean` が、どれも旧採点器の dev の基準（`eval/baseline/x86_64-xsmall-dev.txt`、旧採点器自身の 3.0 / 1.39）より高くない点。最小の余裕は、その 3 行の (基準 − 点) ÷ 基準 の一番小さいもの。
- 選び方: 可能な点のうち最小の余裕が一番大きいもの（同じなら |x − 3.0| + |y − 1.39| が小さい方、それも同じなら dev の打鍵数が少ない方）。

結果（品質の 4 行と分布。どれも `--subset full`、テストの分割、`--threads 8 --latency-passes 0`。基準は `eval/baseline/x86_64-xsmall.txt`。高くない・低くないものが「通る」）:

| 実行 | `wrong-commit rate` | `hold rate` | `keystrokes until flush: mean` | `ajimee exact match` | margin p10/p50/p90 | homophone gap p10/p50/p90 |
|------|---------------------|-------------|--------------------------------|----------------------|--------------------|---------------------------|
| 基準（旧採点器、`3.0 / 1.39`） | 6.88 % | 73.42 % | 34.800 | 135/184 (73.37 %) | 0.778/4.650/10.512 | 0.328/2.196/6.758 |
| 自前 f32（`3.0 / 1.39`） | 6.86 % | 73.27 % | 34.806 — 高い | 135/184 | 0.776/4.652/10.522 | 0.323/2.196/6.758 |
| 最初の int8（行ごと、`3.0 / 1.39`） | 7.40 % — 高い | 72.64 % | 34.858 — 高い | 136/184 (73.91 %) | 0.779/4.683/10.524 | 0.296/2.197/6.785 |
| 最後の int8（`3.0 / 1.39`） | 6.86 % | 73.44 % — 高い | 34.711 | 135/184 | 0.776/4.658/10.517 | 0.323/2.199/6.760 |
| 最後の int8（dev で選んだ `2.5 / 1.39`） | 7.13 % — 高い | 71.31 % | 34.519 | 135/184 | 0.760/4.659/10.406 | 0.320/2.186/6.778 |
| 最後の int8（選んだ `2.7 / 1.39`） | 6.83 % | 72.62 % | 34.425 | 135/184 | 0.765/4.654/10.479 | 0.320/2.185/6.760 |

dev での選び直し: 旧採点器の dev の基準は 6.13 % / 70.27 % / 36.223（284 行）。可能な点は `threshold_nats` 2.5（最小の余裕 0.018）、2.6（0.003）、3.0（0.001）だけで（2.6 と 3.0 はどの `strong_nats` でも同じ行）、決まりで `2.5 / 1.39` を選びました（自前の dev の実行は 18 回、上限 18）。ところがテストの分割で一度だけ確かめると、`wrong-commit rate` が 7.13 % で基準の 6.88 % より高く、通りませんでした。dev の余裕が小さく（0.3 ポイントより小さい差）、dev とテストで誤確定の増え方が同じでなかったためです。dev の 3 つのファイルは、うまくいかなかった記録として残しています。

持ち主の判断: 「うーん。現状で実用できるので正直検証を打ち切りたい」「大変面倒くさい言い方だが、gsdの手続き回避のために無駄な時間を使うのは大変もったいないなあ」。これを受けて、閾値を 3.0 の近くで細かく試すことにしました（INTENT の「数が変わったための、別に記録した再較正」、N4）。

細かい格子の決まり（どの点も動かす前に決めたもの）: `strong_nats` は 1.39 のまま、`threshold_nats` を 2.95、2.90、2.85、2.80、2.75、2.70、2.65、2.60、2.55 の順に 1 点ずつテストの分割で動かし、品質の 4 行が基準より悪くない最初の点（3.0 に一番近い点）で止めます。格子の外の点や、通った点より後の点は試しません。**選んだのはテストの分割の上でです（selected on the test split）。** 同じテストの分割で「悪くない」も確かめているので、選ぶのに使わなかったデータで確かめる（held-out）より弱い確かめ方です。そのことをここに書いておきます。

テストの分割での試し（`eval/baseline/own-x86_64-xsmall-test-sweep.txt`。3.0 と 2.5 は上の実行）:

| `threshold_nats` | `wrong-commit rate` | `hold rate` | `keystrokes until flush: mean` | `ajimee exact match` | 通る |
|------------------|---------------------|-------------|--------------------------------|----------------------|------|
| 3.0 | 6.86 % | 73.44 % | 34.711 | 135/184 | いいえ（保留率） |
| 2.95 | 6.94 % | 73.31 % | 34.672 | 135/184 | いいえ（誤確定） |
| 2.9 | 7.02 % | 73.14 % | 34.577 | 135/184 | いいえ（誤確定） |
| 2.85 | 7.09 % | 73.10 % | 34.532 | 135/184 | いいえ（誤確定） |
| 2.8 | 7.04 % | 73.10 % | 34.503 | 135/184 | いいえ（誤確定） |
| 2.75 | 6.91 % | 72.88 % | 34.459 | 135/184 | いいえ（誤確定） |
| **2.7** | 6.83 % | 72.62 % | 34.425 | 135/184 | **はい** |
| 2.5 | 7.13 % | 71.31 % | 34.519 | 135/184 | いいえ（誤確定） |

2.65、2.60、2.55 は、2.7 が通ったので動かしていません（2.65 は 2.7 と並べて動かし始めたものを、結果を読まずに止めました）。

決めたこと: **`2.7 / 1.39` に選び直し、T005 で切り替える（re-fit to 2.7 / 1.39, switched in by T005）。** この作業では IME の既定の閾値（`fluentim_fcitx5::Settings::default()`）、判定の統計、呼び出しの順は変えていません。選んだ値は `eval/baseline/own-x86_64-xsmall.txt` の `args:` が持ち、T005 が採点器の切り替えと一緒に IME の既定をこの値にします。

## M006 の hold の掃引

M006 の T002 で、暗黙確定の決まった規則 `hold` がどれだけ流れ方を決めているかを測りました。今の変換器（zenz-v3.1-xsmall、自前のランタイム int8）・IME の既定の閾値 `2.7 / 1.39`・`full`・UD GSD のテストの分割で、`hold` を 1・2・3 にしました。遅延は測っていません（`--latency-passes 0`）。IME の `hold` は `3` のまま変えていません。結果と読み方は `docs/m006-mitsume.md` の「hold」の節です。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-hold1.txt` | 自前のランタイム（int8）・x86_64・xsmall・`full`（`--subset full --latency-passes 0 --hold 1`、`args:` の最後は ` --threshold-nats 2.7 --strong-nats 1.39 --hold 1`）。標準出力をそのまま保存したもの |
| `eval/baseline/own-x86_64-xsmall-hold2.txt` | 同じく `--hold 2`（`args:` の最後は ` --threshold-nats 2.7 --strong-nats 1.39 --hold 2`） |
| `eval/baseline/own-x86_64-xsmall-hold-sweep.txt` | 1 つの `hold` に 1 行（`hold <h> threshold_nats 2.7 strong_nats 1.39: wrong-commit rate …, hold rate …, keystrokes until flush mean …, p50 …, p95 …, implicit flushes …, source <報告のファイル>`）。数は報告に出たとおりに写したもの。`hold 3` の行は測り直さず、M005 の `eval/baseline/own-x86_64-xsmall.txt`（遅延の回の数のほかは同じ args）の品質の部分から写しました（持ち主の訂正「zenz は記録を流用、測り直しは最小限で」）。zenz の経路は変わっていないので、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` のままでした（M006 の時点。M008 の T011 の後は読むだけの記録です） |

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --subset full --latency-passes 0 --hold 1 > eval/baseline/own-x86_64-xsmall-hold1.txt
unshare -rn "$ev/bin/fluentim-eval" --subset full --latency-passes 0 --hold 2 > eval/baseline/own-x86_64-xsmall-hold2.txt
```

## M006 の切りはなしの確信度の曲線（`--curves`）

M006 の T005 で、切りはなしの確信度の試作を打鍵の再生で比べるために足しました。結果と読み方は `docs/m006-mitsume.md` の「動作点」と「確信度の曲線」の節です。

`--curves` を付けると、品質の節の後（`== distributions ==` の後、zenz では `== golden ==`、Mitsume では `== mitsume ==` の前）に `== curves ==` の節が出ます。確信度ごと、閾値の格子の点ごとに 1 行で、打鍵の再生だけを、その実行の `InputConfig` の `threshold_nats` だけを格子の値にして再生した結果です（AJIMEE と Mozc は使いません）。

```text
<確信度> <閾値>: hold rate <x>%, wrong-commit rate <y>%, keystrokes until flush mean <m>, implicit flushes <n>
marginal <閾値>: hold rate <x>%, wrong-commit rate <y>%, keystrokes until flush mean <m>, implicit flushes <n>, unmatched <u>/<s>
```

- 確信度: zenz は `margin`（今の余裕、nats）。Mitsume は `gap`（文節の 1 位と 2 位の候補の点数の差。`--engine mitsume` の `SegmentView.margin` と同じ）のあと `marginal`（下の決まり）。
- 閾値は格子の昇順で、`args:` の閾値と同じく `{:?}` の形（`2.7`、`0.0`）。率・打鍵の数の形と定義は `== typing ==` と同じ。
- 格子はコードに固定（`crates/eval/src/cutoff.rs`）: `margin` は `0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 2.7, 3.0, 3.5, 4.0, 5.0, 6.0, 8.0, 10.0`（IME の `2.7` を含む）、`gap` は `0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.7, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0`（0 と選んだ動作点を含む。dev でも test でも同じ格子）、`marginal` は `0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.95, 0.98, 0.99, 1.0`（どれも 0 より大きく 1 以下なので、確信度 0 の文節はいつも保留）。
- `unmatched <u>/<s>`: その点の再生で判定した文節の数 `s` のうち、合う DAG の辺がなかった文節の数 `u`。

**周辺確率の合わせ方（`marginal`）。** Mitsume の変換の 1 位の候補の文節ごとに、枝刈りした DAG の辺のうち、始まり・終わり・表記が文節と同じ最初の辺（DAG の並びの順）の `attn_marginal` を確信度にします（`fluentim_eval::cutoff::match_marginals`）。始まりと終わりは読みの Unicode のスカラー値（Rust の `char`）の番号で比べ、バイトの位置では比べません。合う辺がない文節の確信度は 0 で（いつも保留）、`unmatched` に数えます。`--engine mitsume` の判定の写し方（バイトの範囲、候補、`agree` など）は `margin` に入れる値のほかは変えません。

**推論の使い回し。** 曲線の点ごとに打鍵の再生を最初からやり直すと、推論の回数が点の数だけ増えます。そこで 1 回の実行の中で、格子の点どうしと、同じエンジンの確信度どうし（Mitsume の `gap` と `marginal`）で推論の結果を使い回します。

- 再生は 1 行ずつです。打鍵の 1 行を、そのエンジンのすべての（確信度、格子の点）について、毎回新しい `InputMachine` で再生し、点ごとの合計を行の順に足します。1 行を終えるたびに使い回しの表を空にします。表に入るのは、多くて 1 行ぶんの（すべての点とすべての確信度を合わせた）違う呼び出しだけです。
- 鍵は呼び出しの入力のすべてです。zenz は判定の呼び出し（`fluentim_eval::cutoff::JudgeCache`）で、呼び方（`judge`・`judge_spelled`・`draft`）、確定した左の文（`left_context`）、読み、`fixed`、`right_context`、`detect`、`cut`、英語の綴り（`spellings`）。Mitsume は確信度へ写す手前の変換の呼び出し（`fluentim_eval::cutoff::ConvertCache`）で、`(context, reading, k)`。鍵は全体を等しいかで比べ、ハッシュだけでは比べません。どれか 1 つでも違う呼び出し（たとえば別の点で別のところが確定した後の呼び出し）は表に当たらず、実際に推論します。Mitsume は変換の結果をそのまま持ち、点ごと・確信度ごとに毎回 `SegmentView` へ写すので、`gap` と `marginal` は 1 組の変換の呼び出しを分け合います。
- どの点の数も、その点だけを最初から再生したときとビット単位で同じです（`crates/eval/tests/cutoff_curves.rs` が、使い回すときと使い回さないときで点の行と合計が同じことを確かめます）。報告では、実行の閾値の行（Mitsume は `gap <x>`、zenz は `margin 2.7`）が、同じ報告の `== typing ==`（使い回しのない主の回）の `hold rate:`・`wrong-commit rate:` と同じになります。
- 実際の推論の数と使い回した数は標準エラーにだけ出ます（`fluentim-eval: curves: <n> inference calls, <h> reused`）。標準出力には出ません。
- 主の回（品質の節）は `--curves` がないときとまったく同じに、使い回しのない判定で動きます。zenz は曲線の前に採点の記録を取り出して止めるので `== golden ==` は主の回だけのもの、Mitsume の `== mitsume ==` の `convert calls`・`result hash` も曲線の前に取るので主の回だけのものです。`== distributions ==` も主の回だけです。
- 遅延の回は、使い回しの層を通りません。回ごとにエンジンを新しく読み直し、そのまま `latency::pass` に渡すので、遅延は実際の推論の時間です。曲線の報告は `--latency-passes 0` で記録し、常駐メモリは測る節（`== latency ==`）にだけ出ます。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-dev-m006.txt` | zenz（自前のランタイム int8）・`full`・UD GSD dev・IME の既定 `2.7 / 1.39`（`--subset full --typing-split dev --latency-passes 0`）。Mitsume の動作点を選ぶための zenz の dev の保留率 |
| `eval/baseline/mitsume-v1-nano-dev-curves.txt` | Mitsume・`full`・dev・`--curves`（`--engine mitsume --subset full --typing-split dev --latency-passes 0 --curves`）。`gap` の行が dev の掃引 |
| `eval/baseline/mitsume-v1-nano-dev-sweep.txt` | 1 行目が zenz の dev の基準、続いて `gap` の格子の点ごとに 1 行（`threshold-nats <x>: wrong-commit rate …, hold rate …, keystrokes until flush mean …, feasible: yes\|no`。数は dev の曲線の `gap <x>:` の行から写したもの）、最後に `chosen:` の行 |
| `eval/baseline/mitsume-v1-nano-dev.txt` | 選んだ閾値での Mitsume の dev の報告（`--curves` なし）。`wrong-commit rate:`・`hold rate:` は dev の曲線の `gap <x>:` の行と同じ |
| `eval/baseline/mitsume-v1-nano-curves.txt` | Mitsume・`full`・test・選んだ閾値・`--curves`・遅延なし |
| `eval/baseline/own-x86_64-xsmall-curves.txt` | zenz・`full`・test・IME の既定・`--curves`・遅延なし |
| `eval/baseline/mitsume-v1-nano-curves-reduced.txt` | Mitsume・`reduced`・選んだ閾値・`--curves`・遅延なし。`--compare` で速く確かめるためのもの |

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --subset full --typing-split dev --latency-passes 0 > eval/baseline/own-x86_64-xsmall-dev-m006.txt
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset full --typing-split dev --latency-passes 0 --curves > eval/baseline/mitsume-v1-nano-dev-curves.txt
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset full --typing-split dev --latency-passes 0 --threshold-nats <x> > eval/baseline/mitsume-v1-nano-dev.txt
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset full --latency-passes 0 --threshold-nats <x> --curves > eval/baseline/mitsume-v1-nano-curves.txt
unshare -rn "$ev/bin/fluentim-eval" --subset full --latency-passes 0 --curves > eval/baseline/own-x86_64-xsmall-curves.txt
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset reduced --latency-passes 0 --threshold-nats <x> --curves > eval/baseline/mitsume-v1-nano-curves-reduced.txt
```

`<x>` は `eval/baseline/mitsume-v1-nano-dev-sweep.txt` の `chosen:` の閾値です。

## M006 の Mitsume と zenz の比べ

M006 の T006 で、mitsume-v1-nano と zenz-v3.1-xsmall を同じ機械・同じ条件で比べました。結果と読み方は `docs/m006-mitsume.md` の「Mitsume と zenz の比べ」の節です。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/mitsume-v1-nano-x86_64.txt` | Mitsume・`full`・UD GSD test・`--threshold-nats` は `eval/baseline/mitsume-v1-nano-dev-sweep.txt` の `chosen:` の値・品質の回は 1 スレッド（`quality threads: 1`）・遅延は 8 スレッドで 3 回（`--engine mitsume --subset full --threads 8 --latency-passes 3 --threshold-nats <x>`）。オーナーが静かだと確かめた機械で測り、標準出力をそのまま保存したもの |
| `eval/baseline/mitsume-v1-nano-versus.txt` | `--versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt` の標準出力をそのまま保存したもの |

zenz の側は測り直さず、M005 の `eval/baseline/own-x86_64-xsmall.txt`（zenz-v3.1-xsmall、自前のランタイム int8、`full`、test、IME の既定 `2.7 / 1.39`、`hold 3`、8 スレッドで 3 回の遅延、同じ機械で静かなときに測ったもの）をそのまま使います（持ち主の訂正「zenz は記録を流用、測り直しは最小限で」）。zenz の経路は M006 で変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` のままでした（M006 の時点。M008 の T011 の後は読むだけの記録です）。そのため 2 つのエンジンの遅延は、同じ機械の別の日の回で測ったものです。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --subset full --threads 8 --latency-passes 3 --threshold-nats <x> > eval/baseline/mitsume-v1-nano-x86_64.txt
"$ev/bin/fluentim-eval" --versus eval/baseline/own-x86_64-xsmall.txt --report eval/baseline/mitsume-v1-nano-x86_64.txt > eval/baseline/mitsume-v1-nano-versus.txt
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64.txt
```

`<x>` は `chosen:` の閾値（`2.0`）です。遅延はオーナーが機械が静か（Windows の VM などの重い作業を止めた）と確かめてから測ります。

## M007 の合成器と英単語の判別の等価の報告（`composer-equality.txt`）

`--equality` のモードは、M007 の T003 で古い合成器（上流から引き継いだエンジン の `romaji::Composer`）と一緒に消しました。今の `fluentim-eval` に `--equality` を渡すと、知らないオプションとして使い方の誤り（終了状態 2）になります。T003 からは IME（`InputMachine`）と `fluentim_input::{classify, english_word}`、評価の打鍵の生成（`keys::{compose, round_trip}`）が自前の `fluentim_input::kana::Composer` と SCOWL の表だけを読む `fluentim_input::words` で動き、`fluentim-input` と `fluentim-eval` は 上流から引き継いだエンジン に直接は依存しません。

比べた記録は、コミットした `eval/baseline/composer-equality.txt` です。これは T002 のコミット（3ea86c5、古い import を外す前の木）で `.#eval` を作り、次のコマンドの標準出力をそのまま保存したもので、T003 では変えていません。以下はそのときのモードの説明です（T003 より前の木でだけ動きます）。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --equality > eval/baseline/composer-equality.txt
```

`--equality` は、古いローマ字の合成器と英単語の判別（上流から引き継いだエンジン の `romaji::Composer` と、今の IME が使う `fluentim_input::{classify, english_word}`）と、自前のもの（`fluentim_input::kana::Composer` と、SCOWL の表だけを読む `fluentim_input::own_english::{classify, english_word}`。T003 で `own_english` は `fluentim_input::{classify, english_word}` そのものになりました）を 1 つのプロセスで並べて比べます（M007 の INTENT SC1、E1〜E5）。モデル・アセット・Mitsume の束は読まず、何も取りに行かず、固定した評価データのディレクトリ（`--data`、なければビルド時に埋めたもの）だけを読みます。`--data` のほかのオプションと一緒に使うと使い方の誤り（終了状態 2）です。報告を書けば中身が何であれ終了状態 0、実行時の誤りは 1 です。標準出力は報告だけで、コミット・機械・時間の行はなく、同じデータからはバイト単位で同じになります（進み具合とかかった時間は標準エラー）。

比べるもの:

- **コーパスの行**: `== data ==` の節が数える打鍵の行（UD GSD の train・dev・test の除いていない行、ITA の両方のファイルの打てる行、AJIMEE の読み）と、`judge_mozc` が確かめる Mozc の行の読み（判定するコマンドの行の `keys::normalize` を同じように打鍵の行にしたもの）。どの行を使うか（行の集合）は今までどおり古い合成器の往復（`keys::round_trip`、変えていない）で決まり、往復の結果が 2 つの合成器で違う行を数えます。その集合の行では、読みを行の最後で比べます（キーを 1 つずつ入れて `flush` した後の `kana()`。E1）。
- **英単語の単位**（E2）: その集合の行の打鍵の頭の部分すべてについて、`InputMachine::english_tail` が渡す末尾の連なり（英字・数字・`-` の最も長い末尾を、最初の英字から。判定で決まった文節の切れ目はモデルにしていません）を、`english_word` で古いものと自前のもので比べます。有無か種類が違えば `class differs`、始まりだけが違えば `start differs` です。違いは、捨てた `english.tsv`・`tech_terms.tsv`・`vrchat.tsv` の綴り（大文字小文字を区別せず、` `・`.`・`-`・`_` は省いてよい）が古いものか自前のものの始まりからの末尾と同じとき、またはその綴りの英字を古い合成器で打った読みが連なりの古い読みの中にあるときに、その綴りで説明がつくとし、説明する `<表>:<綴り>` をすべて並べます。説明のつかないものは `unexplained` です。
- **3 表の綴り**（E3）: 3 つの表の ASCII の綴りすべてを、その英字・数字・`-` を打鍵として `english_word` で比べ、表ごとに分けて出します（コーパスの結果とは別）。
- **合成器の隅**（E5）: コーパスが打たない打鍵（`5.5`・`1,000`・`5.`・全角の数字・`z` の行・`zz` など）の、打った後と `flush` した後の `kana()|pending()` を、古いものと自前のもので並べます。

節は `== composer equality ==`（比べるものの説明）、`== corpora ==`（コーパスごとに `<corpus>: lines <n>, round-trip old <a>, round-trip own <b>, round-trip differs <d>, reading differs <r>, runs <k>, class differs <x>, start differs <y>`、最後に `total: round-trip differs <d>, reading differs <r>, class differs <x>, start differs <y>, unexplained <z>`）、`== corpus differences ==`（`by table: english.tsv <a>, tech_terms.tsv <b>, vrchat.tsv <c>, unexplained <z>` と、違いごとにタブ区切りの `<corpus> <run> old <none|Class@start> own <none|Class@start> <表:綴り,…|unexplained> <数>`）、`== table spellings ==`（表ごとに `<table>: spellings <n>, class differs <x>, start differs <y>` と、違う綴りの `<spelling> <keys> old … own …`）、`== composer corner cases ==`（打鍵ごとに `<keys> old <kana>|<pending> own <kana>|<pending> <same|differs>`、`flush` した後は `<keys> flush` の行）の順です。

`eval/baseline/composer-equality.txt` は報告ではないので `--compare` はできません。このモードは 上流から引き継いだエンジン の合成器が要るため、IME と評価を自前のものに切り替えた M007 の T003 で一緒に消しました。ファイルは比べた記録としてそのまま残します。

### 捨てた表のために変えたテストとハーネスの確かめ（M007 の T003）

`english.tsv`・`tech_terms.tsv`・`vrchat.tsv` を英単語の判別から外したので、`GitHub` は SCOWL にない綴りになり、`GitHub` + Space は `GitHub ` でなく `ぎてゅb ` を確定するようになりました（INTENT の C13）。それを決めた報告の行は `== table spellings ==` の `tech_terms.tsv` の行です（タブ区切り）。

```text
GitHub	GitHub	old English@0	own English@5
```

`GitHub` を確かめていたテストとハーネスの確かめは、目的（大文字を含む語が打ったとおりの大文字小文字で確定する）をそのままにして、SCOWL の語 `keyboard` を大文字まじりで打つ `KeyBoard` に替えました。`keyboard` は報告の `== table spellings ==` にも `== corpus differences ==` にも出ず、替えた確かめは T003 の `base`（cb6151a、古い合成器と 上流から引き継いだエンジン の英単語の判別）でも自前の合成器でも通ります。ほかの確かめは変えていません。

| ファイル | テストまたは確かめ | 前 → 後 |
|----------|--------------------|---------|
| `crates/input/tests/english_space.rs` | `held_segments_left_of_the_word_flush_first` | `GitHub` → `KeyBoard` |
| `crates/input/tests/english_space.rs` | `case_is_restored_and_not_used` | `GitHub`・`gitHUB` → `KeyBoard`・`keyBOARD` |
| `crates/input/tests/english_space.rs` | `period_and_enter_flush_the_word_without_a_space` | `GitHub.` → `KeyBoard.` |
| `crates/input/tests/log_events.rs` | `english_word_and_space`（打ったとおりの大文字小文字の断片） | `GitHub` → `KeyBoard` |
| `crates/input/tests/log_events.rs` | `english_word_before_period_and_enter` | `GitHub.` → `KeyBoard.` |
| `crates/fcitx5/tests/dbus_harness.py` | 確かめ (29) とモジュールの説明 | `GitHub` → `KeyBoard` |

## M007 の自前の合成器の評価と遅延

M007 の T004 で、古い合成器（上流から引き継いだエンジン の `romaji::Composer` と、`english.tsv`・`tech_terms.tsv`・`vrchat.tsv` も読む英単語の判別）の版と、自前の合成器（`fluentim_input::kana::Composer` と SCOWL だけを読む `fluentim_input::words`）の版を、同じ機械・同じ引数・同じスレッドの数で、続けて全体を測りました（M007 の INTENT SC2、E6、E7）。前の既定は M005 の `eval/baseline/own-x86_64-xsmall.txt`（zenz-v3.1-xsmall、自前のランタイム int8、`full`、test、種 `20261211`、`2.7 / 1.39`、`hold 3`、8 スレッドで 3 回の遅延）で、測り直していません（オーナーの訂正「測り直しは最小限で」）。品質の節はこの報告とファイルどうしで比べ、遅延だけは同じ日に続けて測った古い合成器の版と比べます。`--compare` の別の全体の実行はしていません。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-m007-old.txt` | 古い合成器の版。T003 の `base`（`cb6151a0a475bd313193852c8c60a614e4643e75`、切り替えを入れる前の木）のきれいなチェックアウトから作った `.#eval`（`nix build "git+file://<リポジトリ>?rev=cb6151a0a475bd313193852c8c60a614e4643e75#eval"`。報告の `commit:` はその SHA）を、オプションなし（前の既定と同じ引数）で動かした標準出力をそのまま保存したもの |
| `eval/baseline/own-x86_64-xsmall-m007.txt` | 自前の合成器の版。T004 の木の `.#eval` を、オプションなしで動かした標準出力をそのまま保存したもの |
| `eval/baseline/own-x86_64-xsmall-m007-check.txt` | `--composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt` の標準出力をそのまま保存したもの（見出しのない要約。報告ではない） |

測り方: オーナーが機械が静か（Windows の VM とほかの重い作業を止めた）と確かめ、そのまま静かにしておけると答えてから、通信を切って（`unshare -rn`）古い版、続けて自前の版を動かしました（LESSONS 005）。オプションなしの既定は前の既定の引数（`--model xsmall --subset full --seed 20261211 --threads 8 --latency-passes 3 --kernel auto --activations int8 --threshold-nats 2.7 --strong-nats 1.39`）と同じです。

```sh
old=$(nix build "git+file://$PWD?rev=cb6151a0a475bd313193852c8c60a614e4643e75#eval" --no-link --print-out-paths)
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$old/bin/fluentim-eval" > eval/baseline/own-x86_64-xsmall-m007-old.txt
unshare -rn "$ev/bin/fluentim-eval" > eval/baseline/own-x86_64-xsmall-m007.txt
"$ev/bin/fluentim-eval" --composer-check eval/baseline/own-x86_64-xsmall.txt --latency-old eval/baseline/own-x86_64-xsmall-m007-old.txt --report eval/baseline/own-x86_64-xsmall-m007.txt > eval/baseline/own-x86_64-xsmall-m007-check.txt
```

### 結果

2026-12-16、オーナーの「静かにした、測ってよい (推奨) — 今から 1〜1.5 時間、重い作業をしない。これが最後の重い実行で、終われば波 2 のレビューと出荷に進める」（10:05 JST）の後に、古い版を 10:06:36〜10:31:25、続けて自前の版を 10:31:25〜10:56:14（JST）に動かしました（どちらも終了状態 0）。機械は前の既定と同じ AMD Ryzen 7 9800X3D 8-Core Processor、8 スレッド（`cpus: 0-7`）、3 回です。自前の版の報告の `commit:` は `1c9538e99c108c5045e09f703c6f731f145e907f-dirty`（T003 を入れた HEAD に T004 の変更を足した木）です。

`eval/baseline/own-x86_64-xsmall-m007-check.txt`（終了状態 0）:

```text
== composer check ==
non-latency sections: 4 differing lines
-score-dump hash: 9f1421d1cce4bf95
+score-dump hash: 69fabefe03c6c067
-cold-prefill hash: 9f1421d1cce4bf95
+cold-prefill hash: 69fabefe03c6c067
old composer non-latency sections: identical
wrong-commit rate: own 6.83% vs previous 6.83%: +0.00 pt (limit +0.10): ok
ajimee exact match: own 73.37% vs previous 73.37%: not lower: yes
judgment p95: own 59.95 ms vs old 59.86 ms: +0.16% (limit +5.00%): ok
verdict: pass
```

- 古い合成器の版の比べる部分は、前の既定の報告とバイト単位で同じでした。
- 自前の合成器の版で前の既定と違ったのは `== golden ==` の 2 つのハッシュだけです。`score calls: 39855` は同じで、`== data ==`・`== typing ==`・`== conversion ==`・`== distributions ==` の行（誤確定率・hold rate・打鍵の数・AJIMEE・Mozc・分布）はすべて同じです。採点の呼び出しの数は同じで、どれかの呼び出しのプロンプトか候補が変わった（捨てた表で英単語の切れ目が変わり、採点に渡る文字が変わった）ことだけが、ハッシュに出ています。`score-dump hash` と `cold-prefill hash` は自前の版でも互いに同じです。
- 判定の遅延 p95 は、古い版 59.86 ms（回ごとに 59.93・59.86・59.86 ms、p50 12.79 ms）、自前の版 59.95 ms（回ごとに 59.59・60.02・60.41 ms、p50 12.83 ms）で、+0.16 % です（上限 +5.00 %）。常駐メモリの最大は古い版 1461 MiB、自前の版 1499 MiB です（測った量で、比べる部分にも判定にも入りません）。

### 捨てた表の影響

`eval/baseline/composer-equality.txt` の `== corpora ==` では、読みはどのコーパスでも違わず（`reading differs 0`、往復の結果の違いも 0）、違ったのは英単語の単位だけです。評価の品質の節が使うコーパスでは:

| コーパス（評価の節） | class differs | start differs | 表ごと（`== corpus differences ==` の数） |
|----------------------|---------------|---------------|-------------------------------------------|
| ud-gsd test（`== typing ==`） | 0 | 76 | english.tsv 73、tech_terms.tsv 19 |
| ajimee（`== conversion ==`） | 0 | 34 | english.tsv 34、tech_terms.tsv 12 |
| mozc（`== conversion ==`） | 1 | 19 | english.tsv 20、tech_terms.tsv 10 |

全体（train・dev・ITA も含む）は `class differs 5`、`start differs 1280`、`unexplained 0`、表ごとに `english.tsv 1236`、`tech_terms.tsv 381`、`vrchat.tsv 0` です（1 つの違いを 2 つの表の綴りが説明することがあるので、表ごとの数の和は違いの数より多くなります）。3 表の綴りを打った `== table spellings ==` では、`english.tsv` 287 個のうち class 25・start 18、`tech_terms.tsv` 189 個のうち class 18・start 17、`vrchat.tsv` 34 個のうち class 2・start 5 が変わりました。評価の行では、上の「結果」のとおり品質の数（誤確定率・hold rate・打鍵の数・AJIMEE・Mozc・分布）は 1 つも変わらず、変わったのは採点の呼び出しの中身のハッシュ（`== golden ==` の `score-dump hash`・`cold-prefill hash`）だけでした。

## 切り替えの判定

M005 の T005 で、自前のランタイムを既定にしました（IME と評価コマンドの既定）。同じ変更で、IME の既定の閾値（`fluentim_fcitx5::Settings::default()`）を、`eval/baseline/own-x86_64-xsmall.txt` の `args:` が持つ再較正の値 `2.7 / 1.39` にしました（評価コマンドの既定の閾値もこれに従います）。config.txt の key と `fluentim_rule::RuleConfig::default()` は変えていません。そのあと T006 で、旧採点器（`crates/zenz`）と上流から引き継いだコマンドラインのツール（`crates/cli`）、それを選ぶ評価の `--runtime`・`--score-delta` と IME の環境変数を消しました。今の採点器は自前のランタイムだけです。

切り替えの前に動かした `--against`（`nix run .#eval -- --against eval/baseline/x86_64-xsmall.txt --latency-against eval/baseline/x86_64-xsmall-remeasured.txt --report eval/baseline/own-x86_64-xsmall.txt`、終了状態 0）:

```text
== against ==
wrong-commit rate: 6.83% vs 6.88%: not higher: yes
hold rate: 72.62% vs 73.42%: not higher: yes
keystrokes until flush mean: 34.425 vs 34.800: not higher: yes
ajimee exact match: 73.37% vs 73.37%: not lower: yes
judgment p95: 60.46 ms vs 66.80 ms: not higher: yes
verdict: not worse
```

旧採点器との点数の差（`eval/baseline/own-xsmall-score-delta.txt` の `== score delta ==`。`<旧採点器>` は、報告では旧採点器の名前のままです）:

```text
scored candidates: 598461
nonzero deltas: 598460
delta (own - <旧採点器>): min -5.257, p10 -0.085, p50 0.000, p90 0.083, max 4.216
abs delta: p50 0.038, p95 0.156, max 5.257
```

差はほぼすべての候補で 0 でなく（int8 の活性と決まった足し算の順のため）、半分は 0.038 nats 以内、95 % は 0.156 nats 以内です。差の大きさで切り替えを決めることはせず、決めたのは上の `--against` の品質と遅延の行です。

## M008 の評価の追加（`--adapter ime`・`--slices`・`--ablation`・`--sweep`）

M008 の T006 で足しました。どれも引数を付けたときだけ動き、付けないときの報告は前とバイト単位で同じです（T006 の時点で、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` と `--compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt` は `compare: identical` のまま）。`own-x86_64-xsmall-reduced.txt` の比べは、T011 で zenz の経路を消した後は読むだけの記録として断られ（終了状態 1）、もう実行しません。

### `--adapter ime`

上の表のとおりです。`args:` に `--adapter ime` がない Mitsume の報告は M006 の判定のもので、`--compare` はそのまま M006 の判定で再実行します（`crates/eval/src/compare.rs`）。

### `--slices`（INTENT E3・E4・N6）

`== slices ==` の数はすべて品質の回の判定そのもの（`ajimee exact match` と Mozc の合否に数えた同じ判定、`crates/eval/src/conversion.rs` の項目ごとの結果）から数え、変換し直しません。

- `context-bearing exact match: <a>/<b> (<p>%)`: 判定した（打てる）AJIMEE の項目のうち `context_text` が空でないもの `<b>` 個と、そのうち完全一致の `<a>` 個。
- `slice <名前>: ajimee <a>/<b>, mozc <c>/<d>`: 期待する出力（AJIMEE は `expected_output` のどれか）が切り出しに入る判定した AJIMEE の項目 `<b>` 個とそのうち完全一致の `<a>` 個、`value` が切り出しに入る判定した Mozc の `Conversion Expected` の行 `<d>` 個とそのうち合格の `<c>` 個。`Conversion Match` と `Conversion Not Match` の `value` は期待する出力ではなく型なので数えない。`<b>` と `<d>` がどちらも 0 のときは `slice <名前>: not exercised (0 items)`。

名前はこの順で 15 個でした（M008 の T009 の報告 `eval/baseline/m008-previous.txt`・`eval/baseline/m008-mitsume.txt`）。M008 の T011 からは文字の種類の 5 個（`numbers`・`english-spellings`・`long-vowels`・`katakana`・`width`）だけです（下の表の後）。入るかどうかは期待する出力だけで決めます（部分文字列で探す。表の `#` の行と空の行は飛ばす）。

| 名前 | 期待する出力に…を含むと入る |
|------|------|
| `numbers` | ASCII の数字、全角の数字（０-９）、漢数字（〇一二三四五六七八九十百千万億兆）のどれか |
| `english-spellings` | ASCII か全角のラテン文字 |
| `long-vowels` | 長音の記号 ー |
| `release-phrases` | `crates/engine/src/converter/release_phrase.rs` の `SURFACE`（出たね） |
| `greeting-phrases` | `crates/engine/src/converter/extras.rs` の `greeting_extra` の標準の表記（こんにちは・こんばんは） |
| `casual-phrases` | `crates/engine/src/converter/extras.rs` の `casual_phrase` が打ったまま残す読み（もうそろ・あーね・りょ） |
| `katakana` | カタカナの文字（U+30A1–U+30FA。ー は含まない） |
| `katakana-names` | `crates/engine/src/english.tsv` の行のカタカナの候補（2 列目が空でないもの。アマゾン など） |
| `width` | 全角の英数字（０-９・Ａ-Ｚ・ａ-ｚ） |
| `compounds.tsv` | `crates/dictc/src/compounds.tsv` の行の表記をつないだ複合語（変換精度 など） |
| `cost_adjustments.tsv` | `crates/dictc/src/cost_adjustments.tsv` の行の表記（2 列目） |
| `vrchat.tsv` | `crates/engine/src/vrchat.tsv` の行の表記（2 列目） |
| `tech_terms.tsv` | `crates/engine/src/tech_terms.tsv` の行の表記（2 列目） |
| `net_slang.tsv` | `crates/engine/src/net_slang.tsv` の行の表記（2 列目） |
| `emoji.tsv` | `crates/engine/src/emoji.tsv` の行の絵文字か顔文字（2 列目を空白で分けたもの） |

表とリストはビルド時に固定したファイルを `include_str!` で読んでいました。この読み込みは M008 の測定のためだけのもので、M008 の T011 で古い変換器の経路と一緒に消しました（INTENT E8、計画の解釈 (g)）。今の `== slices ==` は `context-bearing exact match:` の行と、`numbers`・`english-spellings`・`long-vowels`・`katakana`・`width` の 5 行です。上流から引き継いだエンジン のデータを読む 10 個（`release-phrases`・`greeting-phrases`・`casual-phrases`・`katakana-names` と捨てた 6 つの表）の行は、T009 の報告に記録として残るだけです。率は整数の計算です。

### `--ablation`（INTENT E4）

`== ablation ==` は `homophones`・`reselected`・`disagreement`・`unknown_word` の順に 1 行ずつ、`<条件> off: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>` です。主の回と同じ打鍵の再生を、その `Conditions` の 1 つだけを false にして（ほかは主の回のまま）回した結果です。数の形と定義は `== typing ==` と同じです。`--adapter ime` では `homophones off` が、Mitsume に引き継いだ同音の保留（最後の文節の候補の差、M008 T005）の効き目になります。

4 つの再生は推論を使い回します（オーナーの訂正「推論を使い回す形に直して」、`--curves` と同じ形）。行を 1 つずつ、4 つの条件で続けて再生し、判定の入力がすべて同じ呼び出しには行ごとの記録から同じ答えを返します（`crates/eval/src/cutoff.rs` の `JudgeCache`、`cutoff::replay_configs`）。判定は条件によらないので、結果は条件ごとに一から再生したものとビットまで同じです（`crates/eval/tests/ablation.rs`）。主の回の判定・`== distributions ==`・`== golden ==`・`== mitsume ==` の数は、この再生の前に取ります。

### `--sweep --reference <file>`（INTENT E9・N8、オーナーの判断 C5「開発分割で1コマンドの格子探索 (推奨)」）

dev の分割だけで、Mitsume の `threshold_nats`（`cutoff::GAP_GRID` の 20 個）と `strong_nats`（`sweep::STRONG_GRID` の 11 個 `0.25, 0.5, 0.75, 1.0, 1.25, 1.39, 1.5, 1.75, 2.0, 2.5, 3.0`。昇順・すべて正なので引き継いだ同音の保留は切れない・今の 1.39 を含む）の 220 個の組を 1 つのコマンドで試します。2026-12-16 のオーナーの判断「同音の保留を Mitsume で継ぐ (推奨)」で `strong_nats` も合わせ直しの対象です。`--adapter ime` で使います（付けない M006 の判定では同音の差がいつも無限大なので `strong_nats` は効きません）。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset full --typing-split dev --sweep --reference <前の既定の dev の報告>
```

標準出力はこの行だけです。

1. `command: fluentim-eval <引数>`: 決まった順の引数（`args:` と同じもの、続けて `--sweep --reference <file>`。`--data`・`--mitsume-assets` は入らない）。`fluentim-eval <引数>` をもう一度動かすと標準出力全体が同じになる。
2. `rule: among grid points whose dev hold rate <= the reference dev hold rate, the lowest dev wrong-commit rate; ties: the larger threshold-nats, then the larger strong-nats`: 選び方。率は出力した形（小数 2 桁、百分の一の単位）で比べる。
3. `reference <model> (<file>): wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>`: 参照の報告の `model:` と `== typing ==` の数。参照の報告は `args:` に `--typing-split dev` があり、`seed:`・`subset:` が掃引と同じでなければならない（違うと標準エラーに 1 行を出して終了状態 1）。
4. 格子の点ごとに 1 行（閾値の昇順、同じ閾値では strong の昇順）: `threshold-nats <x> strong-nats <y>: wrong-commit rate <w>%, hold rate <h>%, keystrokes until flush mean <k>, feasible: yes|no`。`feasible` は dev の hold rate が参照の hold rate 以下かどうか。
5. `chosen: threshold-nats <x> strong-nats <y> (dev hold rate <h>% <= reference dev hold rate <r>%)`。どの点も `feasible: no` のときは `chosen: none (no grid point has a dev hold rate <= reference dev hold rate <r>%)` で終了状態 1。

220 個の点の再生は推論を使い回します（`--ablation` と同じ行ごとの記録。判定は閾値によらないので、1 組の判定がすべての点に効く）。何も時間を測らず、時刻もパスの解決も出さないので、同じビルドで動かし直すと標準出力はバイト単位で同じです（`crates/eval/tests/sweep.rs`）。テストの分割は最後の報告だけに使います（INTENT N8）。

### M008 の閾値の合わせ直しの報告（T008）

| ファイル | 中身 |
|----------|------|
| `eval/baseline/m008-previous-dev.txt` | 前の既定（zenz-v3.1-xsmall、`2.7 / 1.39`、`hold 3`）の dev の分割の品質だけの報告。古い変換器の経路を消す前に `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --typing-split dev --latency-passes 0` の標準出力をそのまま保存したもの。`--sweep` の参照 |
| `eval/baseline/m008-mitsume-dev-sweep.txt` | Mitsume（`--adapter ime`）の dev の分割だけの `threshold_nats` × `strong_nats` の格子探索の標準出力をそのまま保存したもの。`chosen:` の値が IME と評価の Mitsume の既定（`MITSUME_THRESHOLD_NATS`、`MITSUME_STRONG_NATS`）。詳しくは `docs/m008-mitsume.md` の「閾値の合わせ直し」 |

探索の報告の 1 行目 `command:` の引数で動かし直すと、標準出力がバイト単位で同じになります（参照の報告はコミットしたファイルを読むだけなので、古い経路を消した後も動かし直せます）:

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
a=$(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt) && unshare -rn "$ev/bin/fluentim-eval" $a | cmp - eval/baseline/m008-mitsume-dev-sweep.txt
```

## `--default-check`（M008 の INTENT SC1・SC2・E1・E2・E3・N4）

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
"$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt > eval/baseline/m008-default-check.txt
```

`--default-check <前の既定の報告> --baseline <記録した基準> --report <Mitsume の報告>` は、Mitsume を既定にしてよいかを確かめるもので、3 つの報告のファイルの行を読んで比べるだけです。何も実行せず、モデルも読みません。古い変換器の経路を消した後も同じ出力になります（E1）。使えるオプションはこの 3 つだけで、どれかが欠けるか、ほかのオプション（`--data` も）と一緒に使うと使い方の誤り（終了状態 2）です。

標準出力にちょうど次の行を、この順に出します（値はファイルに出ているとおり）。

```text
== default check ==
wrong-commit rate: mitsume <x>% vs previous <y>%: not higher: yes|no
wrong-commit rate: mitsume <x>% vs baseline <z>%: not higher: yes|no
ajimee exact match: mitsume <x>% vs previous <y>%: not lower: yes|no
ajimee exact match: mitsume <x>% vs baseline <z>%: not lower: yes|no
judgment p95: mitsume <x> ms vs previous <y> ms: not higher: yes|no
judgment p95: mitsume <x> ms vs baseline <z> ms: not higher: yes|no
context-bearing exact match: mitsume <a>/<b> (<p>%) vs previous <c>/<d> (<q>%): not lower: yes|no
hold rate: mitsume <x>%, previous <y>%, baseline <z>%
keystrokes until flush mean: mitsume <x>, previous <y>, baseline <z>
mozc regression accuracy: mitsume <a>/<b> (<p>%), previous ..., baseline ...
peak resident memory: mitsume <x> MiB, previous <y> MiB, baseline <z> MiB
verdict: pass|fail
```

- 誤確定率は `== typing ==` の `wrong-commit rate:`、AJIMEE は `== conversion ==` の `ajimee exact match:` の百分率、判定の遅延 p95 は `== latency ==` の中の `judgment p95:`（回ごとの `pass <i> judgment p95:` ではない）です（LESSONS 004）。どれも前の既定と記録した基準の両方に対して、許容幅 0 で比べます（E2）。
- `context-bearing exact match` は `== slices ==` の行で、`context_text` が空でない AJIMEE の項目の完全一致です（E3）。前の既定より低くてはいけません（許容幅 0）。記録した基準にはこの行がないので比べません。
- 保留率・確定までの打鍵の平均（`keystrokes until flush: mean`）・Mozc の回帰の正解率・最大の常駐メモリ（`== latency ==` の `peak resident memory:`）は判定なしで 3 つのファイルの値を出します。ファイルにその行がなければ `n/a` です（N4）。
- 値はどれも出ている小数 2 桁の数を整数の百分の一として比べます（浮動小数点の丸めはありません）。

`verdict: pass` は `yes|no` の行がすべて `yes` のときだけです。`pass` なら終了状態 0、`fail` なら 1 です。ファイルがない、fluentim-eval の報告でない（`== header ==` で始まらない）、要る行や `== latency ==` の節がない、3 つの報告の `seed:`・`subset:`・打鍵の分割（`args:` の `--typing-split`。ないときは test）が同じでないときは、標準エラーに `fluentim-eval: error:` の 1 行を出し、標準出力には何も出さず、終了状態 1 です。`machine:`・`model:`・`args:` のほかの部分は違ってかまいません。記録した基準 `eval/baseline/x86_64-xsmall.txt`（M004、`runtime:` の行がなく、`model: zenz-v3.1-xsmall`）もそのまま読めます。テストは `crates/eval/tests/default_check.rs` です。

### M008 の続けての測定の報告（T009）

| ファイル | 中身 |
|----------|------|
| `eval/baseline/m008-previous.txt` | 前の既定（上流から引き継いだエンジン + zenz-v3.1-xsmall、今の閾値）の報告。オーナーが静かなことを確かめた機械で、古い変換器の経路を消す前に `unshare -rn "$ev/bin/fluentim-eval" --engine zenz --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` の標準出力をそのまま保存したもの（E1） |
| `eval/baseline/m008-mitsume.txt` | 続けて同じ引数（変換器だけ違う）で測った Mitsume の最後の構成の報告。`unshare -rn "$ev/bin/fluentim-eval" --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 3 --slices --ablation` の標準出力をそのまま。閾値は探索で選んだ既定で、`args:` に出ます |
| `eval/baseline/m008-default-check.txt` | 上の `--default-check` の標準出力をそのまま。同じコマンドでバイト単位で同じになります |

（測定の時刻と結果は `docs/m008-mitsume.md` の「前の既定と Mitsume の続けての測定」に書きます。）

## M008 の既定の切り替え（T010）

`eval/baseline/m008-default-check.txt` が `verdict: pass` で終わったので、M008 の T010 で IME と評価の既定の変換器を Mitsume にしました。

- IME: T010 の時点では、`config.txt` に何も書かないときは `converter = mitsume`、`threshold_nats = 1.0`・`strong_nats = 3.0`（`fluentim_fcitx5::MITSUME_THRESHOLD_NATS`・`MITSUME_STRONG_NATS`、探索の `chosen:` の値）でした。当時の `converter = sweet` は前の既定（上流から引き継いだエンジンと zenz、閾値 2.7・1.39）を選ぶ値でした。評価の側は M008 の T011 で、IME の側は T012 でその経路と `converter` の key を消したので、今の IME に変換器を選ぶ key はありません（書いてあっても key ごとに警告 1 行で無視します。閾値の既定は今も 1.0・3.0）。
- 評価: `--engine` を付けないときは `--engine mitsume --adapter ime` で、閾値の既定は上の IME の値です。新しく書く報告の `args:` にはいつも `--engine` が入り、Mitsume の IME の判定では `--adapter ime` も入ります（既定のままでも）。上の節の再生成のコマンドのうち `--engine` のないもの（と `--engine zenz` のもの）は zenz の報告のもので、M008 の T011 からは動きません（下の「M008 の zenz の経路の削除（T011）」）。コミットした報告の `args:` は書き換えず、`--engine mitsume` で `--adapter` のないものは M006 の判定として `--compare` が実行し直します。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/m008-mitsume-reduced.txt` | 新しい既定の `reduced` の報告。このタスクの木から作った `.#eval` で `unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0` を通信を切って 1 回動かした標準出力をそのまま保存したもの。`args:` は `--engine mitsume --adapter ime --subset reduced --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0`。古い変換器の経路を消した後の `--compare` の相手（プロジェクトの Verify）です。遅延は測っていません |

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --subset reduced --latency-passes 0 > eval/baseline/m008-mitsume-reduced.txt
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt    # compare: identical
```

既定の切り替えで変わったテストとハーネスの確かめは `docs/m008-mitsume.md` の「N5: Mitsume で変わる場面」にあります。

## M008 の zenz の経路の削除（T011）

M008 の T011 で、評価から前の既定（上流から引き継いだエンジン の候補を自前のランタイムの zenz で採点する経路）を消しました。zenz の報告はすべてその前にコミットしてあり（INTENT E1）、その後の比べはコミットした報告を読むだけです。

消したもの:

- `--engine zenz`（使い方を標準エラーに出して終了状態 2）と、zenz とその辞書だけに使ったオプション `--model`・`--kernel`・`--activations`・`--assets`（知らないオプション、終了状態 2）。`--strong-nats` は残します（`--adapter ime` の同音の保留の閾値で、差は Mitsume から作り zenz は使わない。M006 の判定では前と同じく使い方の誤り）。
- zenz の判定のコード（`fluentim_rule::Engine` の読み込み、辞書、`== golden ==` の節と冷たい前処理の採点し直し、`--curves` の zenz の `margin` の曲線）と、`fluentim-eval` の自前のランタイムへの依存。`.#eval` に埋めていた `FLUENTIM_EVAL_ASSETS_DIR` も消しました（`FLUENTIM_EVAL_MITSUME_IME_DIR` と M006 の束は残す）。
- `--slices` のうち 上流から引き継いだエンジン のデータを読む 10 行（上の「`--slices`」）。

**読むだけの記録**（read-only。M004–M008 の zenz の報告で、M008 の後は再現できません）: `header` に `runtime: own` の行がある報告すべて — `eval/baseline/own-x86_64-*.txt`、`own-xsmall-score-delta.txt`、`m008-previous.txt`、`m008-previous-dev.txt` — と、`runtime:` の行がないか、その行に旧採点器の名前がある報告（`x86_64-*.txt`。M005 からすでに再現できない）。これらに `--compare` を使うと、zenz の経路を M008 で消した読むだけの記録だと `fluentim-eval: error:` の 1 行を標準エラーに出して終了状態 1 です。`runtime:` の行がないか旧採点器の名前がある報告の行は、M009 で `the report was recorded with the deleted upstream zenz scorer and cannot be rerun; the zenz path was removed in M008 and the report is a read-only record` に言い換えました（上流の名前がコードから消えたため、M009。断ることと終了状態 1 は同じ）。また、表と句の切り出しの行を含む `eval/baseline/m008-mitsume.txt`（`--slices`）も、その 10 行が今のコマンドで出ないので `--compare` では一致しない記録です（数は `--default-check` が読みます）。

**読むだけの記録を読むコマンド**（何も実行せず、モデルも読まないので、そのまま使えます）: `--against`、`--versus`、`--composer-check`、`--default-check`、`--sweep --reference <zenz の dev の報告>`（参照の報告は読むだけ）。

**今も再現するもの**:

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/m008-mitsume-reduced.txt            # compare: identical
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/mitsume-v1-nano-x86_64-reduced.txt  # compare: identical（M006 の判定）
"$ev/bin/fluentim-eval" --default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt   # = eval/baseline/m008-default-check.txt
unshare -rn "$ev/bin/fluentim-eval" $(sed -n '1s/^command: fluentim-eval //p' eval/baseline/m008-mitsume-dev-sweep.txt)   # = eval/baseline/m008-mitsume-dev-sweep.txt
```

ほかの M006 の Mitsume の報告（`mitsume-v1-nano-*.txt`）と、`--slices` のない M008 の Mitsume の報告（`m008-mitsume-dev-ablation.txt` など）も、記録した `args:` で `--compare` が実行し直します。

## M010 の周辺確率の判断（`--judgment`・`--rho`・`--calibrate`・`--curves --calibration`）

M010 で、切りはなしの判断を 2 つから選べるようにしました（INTENT SC1・SC3）。どちらも IME と打鍵の再生で同じ規則（`fluentim_rule`、`InputMachine::apply_judgment`）を通ります。

- `margin`（今の既定）: 文節の 1 位と 2 位の候補の差が `threshold_nats` 以上で、右に `hold` 個の文節があれば先頭から確定する。
- `marginal`: 文節ごとの周辺確率（Mitsume の `fused_marginals` の、始まり・終わり・表記が同じ枝の値。ないときは `attn_marginal` に戻し、その数を数える。合う枝がない文節は 0 で、unmatched として数える）が、右の文脈の深さ d（`right_counts(n, Counting::Eng)`、今打っている一番右の文節は数えない）の閾値 `rho[min(d, 3)]` 以上なら条件を満たし、先頭から続けて満たした文節を `hold` なしに確定する。最後の文節は暗黙には確定しない。同音の保留・英語の綴りの保留・決まった区間はどちらの判断でも同じに効く。

`--judgment marginal --rho <r0>,<r1>,<r2>,<r3>` で `marginal` の判断を再生し、`== mitsume ==` の `result hash:` の後に `marginal source: fused <f>/<c>, attn fallback <a>/<c>` と `marginal unmatched: <u>/<s>` の 2 行が付きます。`margin` の報告は M008 とバイト単位で同じです（周辺確率は `result hash` に入れません。INTENT E4）。

### 較正（`--calibrate`、INTENT SC3・E6・E7・E8・E9・N1・N3）

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --calibrate > eval/calibration/m010-marginal-params.txt
# 再現の確かめ: ファイルの 1 行目の引数で動かし直すと、バイト単位で同じになる
unshare -rn "$ev/bin/fluentim-eval" $(sed -n '1s/^command: fluentim-eval //p' eval/calibration/m010-marginal-params.txt) | cmp - eval/calibration/m010-marginal-params.txt
```

標準出力がそのままパラメータのファイル `eval/calibration/m010-marginal-params.txt` です。どの行にもコミット・機械・時刻・データのパスは入らないので、別のコミットで動かし直しても同じバイトになります。`--adapter ime` の Mitsume を `--quality-threads`（既定 1）で 1 つだけ開き、決まった順（train の標本、次に dev を 1 行ずつ、設定は決まった順）に変換します（`fused_marginals` の最後の桁は変換の履歴で変わることがあるため。M010 T001）。

1. `command: fluentim-eval <引数> --calibrate`: 決まった順の引数（`args:` と同じ形、`--latency-passes 0`、margin の判断）。
2. `== selection ==`（E8）: UD GSD の train のうち打てる行（コーパスの順、打鍵が往復できる行。約 3972 行）から、`--seed`（既定 `20261211`）と専用の salt `0x43414c545241494e` の xor を種にした `subset::seeded_sample` で 1000 行を選ぶ。種、打てる行の数、選んだ 1000 行の sent_id を標本の順（コーパスの順）に `line: <sent_id>` で出す。
3. `== labels ==`: 標本を IME の既定の `InputConfig`（margin、`threshold_nats 1.0`、`strong_nats 3.0`、`hold 3`）で、`replay::replay_keys` と同じ `InputMachine` の道で再生する。反映した判定のうち長さの上限に当たらないものごとに、`attach_punct` を機械と同じにかけた後の文節 i（最後の文節を除く）で、それより前（確定済みの文字列、先頭の句読点、文節 0..i の表記）が正解の接頭辞（`typing::fold` で比べる）であるものを 1 つの標本とする。標本は（`right_counts(n, Counting::Eng)[i]` の深さの区分 0・1・2・3 以上、その文節の周辺確率、正しい = 文節 i までの文字列がまだ正解の接頭辞）。判定の数、`marginal source:`・`marginal unmatched:`、区分ごとの標本と正しい数を出す。
4. `== fit ==`（E7）: 区分ごとに、周辺確率から P(正しい) への単調非減少の当てはめ（pool-adjacent-violators。同じ値は 1 つにまとめ、比べは整数で正確に）。段ごとに `bucket <d> step <i>: statistic <lo> to <hi>, count <n>, correct <k>, fitted <k/n>`（値の範囲は Rust の `{:?}` で正確に、率は小数 6 桁）。
5. `== reliability ==`: 区分ごとに幅 0.1 の 10 個の区間で、数・周辺確率の平均・観測した率・当てはめた率（小数 4 桁）。これが較正の曲線です。
6. `== dev ==`（E9・N1）: `calibrate::LEVEL_GRID` の水準 q（昇順、(0, 1] の 20 個）ごとに、ρ_d(q) = 区分 d の当てはめが q に届く一番小さい train の周辺確率（届かないときは 2.0、その深さでは確定しない）。dev の分割全体を水準ごとに `marginal` で 1 回ずつ、margin の既定（参照）で 1 回、推論を使い回して再生し（`cutoff::replay_configs`）、`level <q> rho <r0>,<r1>,<r2>,<r3>: wrong-commit rate …, qualifies: yes|no`、`margin reference (…): …`、`rule:` の行、最後に `chosen:` の行を出す。

選び方（`rule:` の行）: `rule: among levels whose dev wrong-commit rate <= the margin judgment's dev wrong-commit rate, the lowest dev hold rate; ties: the higher level; when no level qualifies: the lowest dev wrong-commit rate, ties: the higher level`。率は出力した形（小数 2 桁、百分の一の単位）で比べ、許容の幅はありません（E5）。最後の行は `chosen: level <q> rho <r0>,<r1>,<r2>,<r3> dev wrong-commit rate <w>%, dev hold rate <h>% (<理由>)` で、4 つの `rho` は Rust の `{:?}` の f64（読み直すと同じ値）なので、そのまま `--rho` に使えます。どの水準も margin 以下にならないときは、理由がそのことを書き、誤確定の一番低い水準を名指しします。test の分割は較正では読みも出しもしません（N1）。

### IME の曲線（`--curves --calibration <file>`、INTENT SC1・E1・E2・E3・C7・C11）

```sh
unshare -rn "$ev/bin/fluentim-eval" --latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt > eval/calibration/m010-marginal-curves.txt
```

`--adapter ime`（既定）の品質だけの報告（test の分割、margin の既定）に、品質の節の後、`== mitsume ==` の前に `== curves ==` を足します。`--calibration` のファイルの当てはめと `chosen:` の行を読みます（`chosen:` の `rho` が当てはめのその水準の ρ_d と違うと実行時の誤り）。どの点の行も `<名前>: wrong-commit rate <x>%, hold rate <y>%, keystrokes until flush mean <z>, implicit flushes <n>`（`== typing ==` と同じ数の形）です。

- `margin <t>:`: IME の既定の `threshold_nats` だけを `cutoff::GAP_GRID` の値にしたもの（`hold 3`）。
- `marginal <q>:`: `LEVEL_GRID` の水準ごとに、ファイルの当てはめから求めた ρ_d(q) と `fused_marginals` の周辺確率。
- `attn <t>:`: 較正しない `attn_marginal`（`MarginalSource::Attn`）で、どの深さにも同じ `t` を使う（`cutoff::MARGINAL_GRID`）。
- `marginal chosen (rho <r0>,<r1>,<r2>,<r3>):`: ファイルの `chosen:` の ρ_d。続けて ablation の 3 行 `marginal chosen + gap:`（`threshold_nats 1.0` の差の条件も重ねる）、`marginal chosen homophones off:`（同音の保留を外す）、`marginal chosen stable_k 2:`（今の `stable_k = 2` を重ねる、C11）。
- `marginal source: fused <f>/<c>, attn fallback <a>/<c>` と `marginal unmatched: <u>/<s>`: fused の曲線の再生の変換で数えたもの（E2・E3）。
- 最後に `better: <marginal|margin> (W(<H>%): marginal <a>%, margin <b>%, attn <c>%; ties go to margin)`。

比べ方は M006 の決まり（`docs/m006-mitsume.md` の「比べ方の決まり」）と同じ W(H) です。W(H) = その曲線の点のうち保留率が H 以下の点の誤確定の率の最小（H 以下の点がなければ `none` で、その曲線は勝てない）。H は `margin 1.0`（margin の既定）の点の test の保留率です。`marginal` の W(H) が `margin` より厳しく低いときだけ `better: marginal` で、等しいときは `margin`（E1）。率は出力した形で比べます。`attn` は並べて出すだけで、勝ち負けには入りません。

曲線の再生は推論を使い回します（`--sweep` と同じ行ごとの `JudgeCache`）。記録の鍵に周辺確率の出どころが入らないので、`attn` の曲線は別の記録で再生します。`== typing ==` などほかの節は `--curves` なしの報告と同じです。

| ファイル | 中身 |
|----------|------|
| `eval/calibration/m010-marginal-params.txt` | `--calibrate` の標準出力。1 行目の `command:` の引数で動かし直すとバイト単位で同じになる（SC3。タスクの隔離した Verify で 1 回だけ確かめる） |
| `eval/calibration/m010-marginal-curves.txt` | `--latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt` の報告（test の分割、margin の既定）。`args:` は ` --curves --calibration eval/calibration/m010-marginal-params.txt` で終わる。既存の `eval/baseline/` のファイルは変えず、新しいファイルとして足した |

## データの出典とライセンス

評価データは `nix/eval-data.nix` が、コミットとハッシュを固定して取得します（`packages.<system>.eval-data`）。各データのライセンスのファイルはデータの隣に置きます。リポジトリにはデータを入れません。

| データ | 出典 | 固定したコミット | ライセンス | 使い道 |
|--------|------|------------------|------------|--------|
| UD Japanese GSD | <https://github.com/UniversalDependencies/UD_Japanese-GSD>（`ja_gsd-ud-{train,dev,test}.conllu`、`LICENSE.txt`） | `33e7310b58308e85fd2b33a2fc3ef3e434f821c7` | CC BY-SA 4.0 | 打鍵の再生（test）、読みの作り直し |
| AJIMEE-Bench | <https://github.com/azooKey/AJIMEE-Bench>（`JWTD_v2/v1/evaluation_items.json`。リポジトリに LICENSE がないので、ライセンスを書いた `README.md` を一緒に置く） | `401666cd56d1a570c2021798b64b6da4396bfd45` | CC BY-SA 3.0 | 変換の精度 |
| Mozc の回帰テストの TSV | <https://github.com/google/mozc> の `src/data/test/quality_regression_test`（`oss.tsv`・`regression.tsv`、`LICENSE`） | `2b9916deb8204f121a91e6ddad7bf88f0567d706` | BSD-3（BSD 3-Clause） | 変換の精度 |
| ITA コーパス | <https://github.com/mmorise/ita-corpus>（`*_transcript_ruby_utf8.txt`、`LICENCE.txt`） | `994844bcac6925c900fd4ab45beab11b0b9ea7bd` | Unlicense | 打鍵の生成器の確かめ（`smoke` の再生） |

リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです。UD Japanese GSD の test の 50 文の `sent_id` と本文に、読みを足した標本です。ファイルの先頭の `#` の行のとおり、確かめた読み（`checked`）は、GSD Path のコーダーのエージェント `build_t001`（Claude）が 2026-12-11 に本文だけから書いたもの（作り直しの読み `rebuilt` を写していない）で、リポジトリの持ち主が出荷の前に行を抜き取って確かめます。人がすべての行を手で確かめたものではありません。先頭の `#` の行には、ほかに出典（URL とコミット）、ライセンス（CC BY-SA 4.0）、加えた変更、選び方も書いています。このファイルは CC BY-SA 4.0 で配布します。

### Mitsume（IME と評価）

Mitsume の部品は `nix/mitsume.nix` が、コミットとハッシュを固定して取得します（エンジンは `fetchgit`、重みはファイルごとの `fetchurl`）。M008 から、mitsume-engine（ggml を含む）は IME の `fluentim.so` に静的に組み込み、mitsume-v1-nano の束と `english.dat` は `.#fluentim` の `share/fluentim/mitsume-v1-nano` に入ります（README の「出典とライセンス」）。評価の `--adapter ime` はこの IME に入る束を、M006 の判定（`--adapter` なしの `--engine mitsume`）は `english.dat` のない `.#mitsume-v1-nano` を使います。

| 部品 | 出典 | 固定したもの | ライセンス |
|------|------|--------------|------------|
| mitsume-engine | <https://github.com/sizumita/mitsume-engine> | コミット `07084fafe6afe64b7d0ac4af793977c7281d8c94` | Apache-2.0 |
| エンジンに組み込まれた Mozc の表 `single_kanji.tsv` | mitsume-engine の中 | 同じコミット | BSD-3-Clause（Mozc） |
| エンジンに組み込まれた記号の表 `signs.tsv`・`emoji_versions.tsv`（Unicode のデータと Mozc の読みから） | mitsume-engine の中 | 同じコミット | Unicode License v3 と BSD-3-Clause（Mozc） |
| ggml | <https://github.com/ggml-org/ggml>（mitsume-engine の `third_party/ggml` のサブモジュール） | コミット `4b326040f9303c302abf1ab9703261be2286b167` | MIT |
| mitsume-v1-nano の重み（`config.json`・`vocab.json`・`model.safetensors`） | <https://huggingface.co/sizumita/mitsume-v1-nano> | リビジョン `439969321d08f1a198bb0ce77cb933d98b35bd3f`、ファイルごとの SHA-256 | Apache-2.0 |
| `lexicon.dict` | 同じリビジョン。中身は Mozc OSS の辞書と SudachiDict（Apache-2.0）から | 同じ | Mozc OSS の辞書の条件と Apache-2.0 |
| `english.dat` | fluentim が Nix のビルドで作る（SCOWL の英単語の表から、固定した mitsume-engine の `mitsume-english` で。README の「english.dat」）。IME は使わない。M006 の判定は使わない（`english.dat: not used`） | 同じコミットと `nix/mitsume.nix` の `englishCount` | SCOWL の許諾条件 |

重みは F16 のまま（固定したコミットの既定）で動かします。Mitsume の作者は、学習データから AJIMEE-Bench の項目を正解表記の 12 文字の一致で除いたと書いています（作者の記載。fluentim は確かめていません）。

評価のコード（`crates/eval`）は fluentim が書いたもので、土台にした上流の IME（README の「出典とライセンス」）とそのコマンドラインのツールから写していません。ライセンスは fluentim と同じ MIT です。
