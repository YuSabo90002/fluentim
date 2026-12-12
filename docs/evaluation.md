# 評価コマンド（fluentim-eval）

fluentim-eval は、fluentim の暗黙確定の判定を、固定した公開コーパスで測るオフラインのコマンドです。IME と同じ `InputMachine` と今のエンジン（`fluentim_rule::Engine`）に打鍵を 1 つずつ渡し、打鍵ごとに同期で判定して、決まった形の報告を標準出力に出します。エンジンを替えるときは、この報告を基準と比べて「悪くなっていない」ことを数で確かめます。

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

aarch64 の品質の基準は、x86_64 の上で Nix の qemu-aarch64 のユーザーエミュレーションで動かします（遅延は測りません）。

```sh
nix run .#eval-aarch64 -- --subset reduced --latency-passes 0
```

`eval-aarch64` は `bin/fluentim-eval-aarch64` を持ち、同じオプション・同じデータ・同じ資産で動きます。報告の `emulation:` は `qemu-aarch64` になります。

進み具合は標準エラーにだけ出ます。標準出力は報告だけです。使い方の誤りは終了状態 2、実行時の誤りは 1 で、どちらも標準エラーに 1 行を出します。

## オプション

```text
fluentim-eval [--model xsmall|small] [--subset full|reduced|smoke] [--seed <u64>] [--threads <n>] [--latency-passes <n>] [--runtime own|sweet-zenz] [--kernel auto|scalar] [--data <dir>] [--assets <dir>] [--compare <file>]
```

| オプション | 既定 | 意味 |
|------------|------|------|
| `--model` | `xsmall` | zenz のモデル。`small` は判定の閾値を測ったモデルではないので、報告に `(uncalibrated)` と付く |
| `--subset` | `full` | 使うコーパスの部分（下の「部分集合」） |
| `--seed` | `20261211` | `reduced` の選び方と UD GSD の分け方の種 |
| `--threads` | `8` | 始めに、使ってよい CPU のうち先頭の n 個に CPU アフィニティを絞る。sweet-zenz の計算のスレッド数はこれに従う（上限 8）。自前のランタイムでは、そのまま計算のスレッドの数になる |
| `--latency-passes` | `3` | 遅延を測る回数。`0` で `== latency ==` の節を出さない |
| `--runtime` | `fluentim_rule::ScorerKind::DEFAULT`（今は `sweet-zenz`） | 候補を採点するもの。`own` は fluentim の自前のランタイム（`crates/runtime`）、`sweet-zenz` は今までの採点器。IME の環境変数 `FLUENTIM_RUNTIME` と同じ名前 |
| `--kernel` | `auto` | 自前のランタイムの内積の計算の経路。`auto` は x86_64 で AVX2 があれば `avx2`、aarch64 では `neon`、ほかは `scalar`。`scalar` は基準のスカラーの経路。どれを選んでも点数のビットは同じ。`--runtime sweet-zenz` と `--kernel scalar` を一緒に使うと使い方の誤り（終了状態 2） |
| `--data` | ビルド時に埋めた `eval-data` のストアパス | 評価データのディレクトリ |
| `--assets` | ビルド時に埋めた `.#fluentim` の `share/fluentim` | `system.dict` と `zenz-v3.1-{xsmall,small}/` |
| `--compare <file>` | なし | 前の報告と比べる（下の「基準との比べ方」） |

`--opt value` と `--opt=value` のどちらも使えます。同じオプションを 2 回書くと後のほうが効きます。`-h`・`--help` で使い方を出します。

## 部分集合

| 名前 | 打鍵の再生 | AJIMEE | Mozc |
|------|------------|--------|------|
| `full` | UD GSD test の除外されない文すべて | 200 項目すべて | 全行 |
| `reduced` | そのうち種で選んだ 15 文 | 種で選んだ 50 項目 | 種で選んだ 100 行 |
| `smoke` | ITA コーパスの recitation の先頭 10 文 | 先頭 5 項目 | 先頭 10 行 |

`reduced` の大きさは `crates/eval/src/subset.rs` の定数です。選び方は fluentim-eval 自身の splitmix64 で、コーパスごとに決まった salt を種に混ぜるので、同じ種ならどの機械でも同じ項目を選びます。選んだ項目はコーパスの並びのまま使います。`== data ==` の節は部分集合によらず、いつも全コーパスを数えます。

## 報告の形

UTF-8・LF です。節は `== <名前> ==` の行で始まり、`header`・`data`・`typing`・`conversion`・`distributions`・`golden`・`latency` の順に並びます。`golden` は自前のランタイム（`runtime: own`）の報告だけにあります。`latency` は最後で、`--latency-passes 0` のときはありません。報告には時刻もファイルのパスも出ません。

数の形: 率は小数 2 桁の百分率（`12.34%`、整数の計算で四捨五入）、分布の要約は小数 3 桁、数は整数、遅延はミリ秒の小数 2 桁です。

**比べる部分**は、`header` の節の後の行から `== latency ==` の行の前まで（`latency` がなければ最後まで）です。同じビルド・同じ機械・同じオプションなら、2 回の実行でこの部分はバイト単位で同じになります。違ってよいのは `header`（`commit:` など）と `latency`（遅延と常駐メモリ）だけです。

### header

| 行 | 意味 |
|----|------|
| `tool: fluentim-eval` | |
| `commit: <rev>` | ビルド時に埋めた flake の rev（`self.rev`、なければ `self.dirtyRev`、なければ `unknown`） |
| `machine: <CPU>` | `/proc/cpuinfo` の最初の `model name` |
| `isa: x86_64\|aarch64` | |
| `feature path: <経路>` | sweet-zenz では、sweet-zenz が使う行列計算の経路（AVX2 と FMA があれば `avx2+fma`、なければ `generic`）。自前のランタイムでは、読み込んだランタイムが選んだ経路（`Kernel::label()`）: `avx2`（x86_64 で AVX2 があり `--kernel auto`）、`neon`（aarch64 で `--kernel auto`）、`scalar`（`--kernel scalar`、または SIMD の経路がないとき） |
| `emulation: none\|qemu-aarch64` | 環境変数 `FLUENTIM_EVAL_EMULATION`（ないときは `none`） |
| `runtime: own\|sweet-zenz` | 採点に使ったもの（`--runtime`）。`emulation:` のすぐ後。M004 の基準にはこの行がなく、`sweet-zenz` を意味する |
| `model: zenz-v3.1-xsmall` または `model: zenz-v3.1-small (uncalibrated)` | |
| `seed: <u64>`・`subset: <名前>` | |
| `args: <オプション>` | この実行を再現するオプション（`--runtime`・`--data`・`--assets`・`--compare` を除き、決まった順に全部。最後が `--kernel <auto\|scalar>`。M004 の基準の `args:` には `--kernel` がなく、`auto` を意味する）。`--runtime` は `runtime:` の行が持つ |

### data

いつも全コーパスを数えます。

- `ud-gsd <train|dev|test> sentences: <n>`、`ud-gsd <split> excluded: <n>`: UD GSD の各分けの文の数と、読みを作り直せずに除いた文の数（読みが欠けている・数字・ラテン文字・記号・仮名でない読み・語幹の不一致・発音の不一致・打てない文字。理由ごとの数が `excluded by <理由>` の行に出る）。除いた文は一部だけ再生することはしない。
- `ud-gsd <split> bunsetsu: <n>`: 文節の数（正解の区切り）。
- `ita <recitation|emotion> lines: <n>, untypable: <n>`、`ajimee items: <n>, typable readings: <n>`、`mozc <oss|regression> rows: <n>`。
- `keystroke lines: <n>, round-trip failures: <n>`: 作ったローマ字の打鍵の行の数と、IME の composer に通して元の読みに戻らなかった行の数。
- `reading sample: <a>/<n> agree (<pct>%)`: 手で確かめた標本（`eval/ud-gsd-reading-sample.tsv`）の読みと、今の作り直しの読みが一致した数。

### typing

打鍵の再生です。1 行ずつ新しい `InputMachine`（IME の既定の設定）に打鍵を渡し、打鍵ごとに出た判定の依頼を同じスレッドでその場で判定して返し（IME の worker と同じ `judge_spelled` の呼び出し。依頼の形は `detect: false`、`cut: Some(reading.len())`）、最後に Enter を押します。判定が遅れることはないので、結果は機械の速さによりません。正解の文と確定した文は、両方を同じに畳んで（半角を全角に、句読点や記号を composer が出す文字に）比べます。

- `corpus: <名前>, lines: <n>`: 再生したコーパス（`ud-gsd test` か `ita recitation`）と行の数。
- `keystrokes: <n>, judgments: <n>, dropped: <n>`: 打鍵（Enter を含む）、判定、反映されなかった判定（0 のはず）の数。
- `implicit flushes: <n>`: 暗黙の確定（最後の Enter より前の打鍵で、空でない確定が出たこと）の数。
- `wrong-commit rate: <pct>%`: 暗黙の確定のうち、確定した文が正解の文の先頭と食い違った確定の割合。1 行で数えるのは最初の 1 回だけ。
- `lines with a wrong commit: <a>/<n> (<pct>%)`: 誤った確定のあった行の割合。
- `hold rate: <pct>%`: 誤った確定のない行で、正解の文字のうち暗黙に確定されずに最後の Enter まで残った文字の割合。
- `tokens flushed on a gold prefix: <a>/<n>`: 確定した文が正解の先頭のままで暗黙に確定された語の数と、全部の語の数。
- `keystrokes until flush: mean <x>, p50 <x>, p95 <x>`: その語ごとに、語の最後の打鍵の後、語の最後の文字までが確定されるまでに打った打鍵の数（その打鍵で確定されれば 0）。平均と、最近順位法の p50・p95。
- `length-bound holds: <n>`（自前のランタイムの報告だけ。節の最後の行）: 打鍵の再生の判定のうち、長さの上限で保留になった判定（`Response.length_bound` が真）の数。プロンプトのトークンと一番長い候補のトークンの和がモデルの `n_positions`（1024）を超えると、ランタイムは位置を詰めずに `Scored::TooLong` を返し、判定はすべての文節を `HoldReason::LengthBound` で保留にします。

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

ランタイムは、スレッドの数・`--kernel`・ISA（x86_64 と aarch64）・キャッシュの状態によらず同じ点数のビットを返すように作ってあります（`crates/runtime/src/lib.rs`）。そのため、同じモデル・同じ部分集合・同じ種なら、`score-dump hash` は 2 回の実行でも、`--kernel scalar` と `auto` でも、`--threads 1` と `8` でも、x86_64 と qemu-aarch64 でも同じで、`cold-prefill hash` とも同じです。点数のビットは `crates/eval/tests/golden_bits.rs` が、決まったプロンプトの組をスカラーと SIMD の経路、1 と 8 スレッドで採点して確かめています。

### latency

品質の節の後、別の回として測ります。始めに（エンジンを読む前に）CPU アフィニティを `--threads` 個の CPU に絞るので、sweet-zenz の計算のスレッドはその数になります（上限 8）。自前のランタイムは `--threads` 個のスレッドで計算します（`threads:` の行はその数）。回ごとにエンジンを新しく読み直し、打鍵の再生と同じ行を同じように再生して、`judge_spelled` の 1 回ずつを `Instant` で測ります。この節だけは実行ごとに違ってよく、比べません。

- `passes: <n>`、`threads: <n>`、`cpus: <CPU の番号の並び>`、`judgments: <n>`
- `judgment p50: <x.xx> ms`、`judgment p95: <x.xx> ms`: すべての回を合わせた判定の時間（最近順位法）。
- `pass <i> judgment p95: <x.xx> ms`: 回ごとの p95。
- `peak resident memory: <n> MiB`: 品質の節（IME と同じスレッドの数）を計算し終えた時点の、この実行の常駐メモリの最大（`/proc/self/status` の `VmHWM`、MiB 未満は切り捨て）。辞書やモデルを読み込んだページが OS のページキャッシュによって変わるので、1 スレッドでも実行ごとに数百 kB 違います。そのため比べる部分には入れず、この節に出します（オーナーの判断「待ち時間の節へ移す」）。`--latency-passes 0` のときはこの節ごと出ません。

## 基準との比べ方

```sh
nix run .#eval -- --compare baseline.txt
```

`--compare <file>` は、その報告の `header` の `args:` のオプションと `runtime:` の行が名指す採点器で（遅延の回なしで）もう一度実行し、両方の比べる部分（`header` を除き `== latency ==` の前まで）を比べます。同じなら `compare: identical` を出して終了状態 0、違えば違う行を `-`（前の報告）・`+`（今の実行）で出して終了状態 1 です。`--data`・`--assets` は今のコマンドラインのものを使い、それ以外のオプションは報告の `args:` に従います。`runtime:` の行がない報告（M004 の基準すべて）は `sweet-zenz` で実行し直します。数字が同じでないと困るのは、同じ ISA・同じモデル・同じ部分集合・同じ種どうしです。

## 基準（baseline）

今のエンジン（main 2562180 の系統で、エンジンに手を入れていないもの）を測った報告を `eval/baseline/` に入れています。どれもコマンドの標準出力をそのまま保存したもので、手で直していません。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/x86_64-xsmall.txt` | x86_64・xsmall・`full`。品質と遅延（3 回、8 スレッド） |
| `eval/baseline/x86_64-small.txt` | x86_64・small・`full`。品質と遅延（3 回、8 スレッド）。small は判定の閾値を測ったモデルではないので、`model: zenz-v3.1-small (uncalibrated)`（未較正）です |
| `eval/baseline/x86_64-xsmall-reduced.txt` | x86_64・xsmall・`reduced`。品質だけ（aarch64 と直接比べるため） |
| `eval/baseline/aarch64-xsmall-reduced-qemu.txt` | aarch64・xsmall・`reduced`。Nix の qemu-aarch64 のユーザーエミュレーションで動かしたもので、品質だけ（`emulation: qemu-aarch64`、遅延の節なし）。エミュレーションなので遅延は測りません |

測った環境: リポジトリのコミット `17a6e12`（wave 2 を入れた HEAD。報告の `commit:` は作業ツリーに `.project/` の変更があったため `17a6e12f39b3b6f2580d02b694e60377279fd7cb-dirty`。エンジンとコマンドのコードはこのコミットのまま）、機械は AMD Ryzen 7 9800X3D 8-Core Processor（x86_64、AVX2+FMA、`feature path: avx2+fma`）。通信を切って（`unshare -rn`）次のとおり動かしました。

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
a=$(nix build .#eval-aarch64 --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --model xsmall --subset full > eval/baseline/x86_64-xsmall.txt
unshare -rn "$ev/bin/fluentim-eval" --model small --subset full > eval/baseline/x86_64-small.txt
unshare -rn "$ev/bin/fluentim-eval" --model xsmall --subset reduced --latency-passes 0 > eval/baseline/x86_64-xsmall-reduced.txt
unshare -rn "$a/bin/fluentim-eval-aarch64" --model xsmall --subset reduced --latency-passes 0 > eval/baseline/aarch64-xsmall-reduced-qemu.txt
```

注意:

- 遅延（`== latency ==`）は x86_64 のこの機械だけのもので、回の数（`passes:`）とスレッド（`threads:`・`cpus:`）と一緒に記録しています。遅延と常駐メモリは実行ごとに違ってよく、比べる部分に入りません。遅延の p95 を比べるのは、同じ機械・同じコーパス・同じスレッドどうしだけです。
- aarch64 は qemu のエミュレーションなので、品質の数だけを基準にします。`full` の再生はエミュレーションでは遅すぎるので、決まった `reduced`（種 `20261211`）を使い、同じ部分集合を x86_64 でも測っています（`== data ==` の節は同じです）。
- aarch64 の報告の `machine:` は qemu が見せる CPU（`ARMv8 Processor rev 0 (v8l)`）で、`feature path:` は `generic` です。測った時点で、x86_64 の `reduced` と aarch64 の `reduced` の違いは `== distributions ==` の `margin:` の p10 の 1 行（`0.656` と `0.657`）だけでした。浮動小数点の計算の経路の違いによるもので、ISA ごとに基準を持つのはこのためです。
- AJIMEE-Bench と zenz の学習データはどちらも Wikipedia を使っているので、AJIMEE の数は実行どうしを比べるためのもので、絶対の精度ではありません。

基準と比べるときは、同じ ISA の基準のファイルに `--compare` を使います。

```sh
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/x86_64-xsmall.txt
unshare -rn "$a/bin/fluentim-eval-aarch64" --compare eval/baseline/aarch64-xsmall-reduced-qemu.txt
```

今のエンジンのままなら `compare: identical` が出ます。エンジンを替えたときは違う行が出るので、その数が悪くなっていないこと、遅延は別に遅延の回を付けて同じ機械で測り p95 が上がっていないことを確かめます。

### 自前のランタイムの基準

M005 で、自前のランタイム（`--runtime own`）の `reduced` の報告を足しました。どちらもコマンドの標準出力をそのまま保存したもので、手で直していません。遅延の回はなく（`--latency-passes 0`）、品質と `== golden ==` だけです。

| ファイル | 中身 |
|----------|------|
| `eval/baseline/own-x86_64-xsmall-reduced.txt` | 自前のランタイム・x86_64・xsmall・`reduced`（`--runtime own --subset reduced --latency-passes 0`、`feature path: avx2`） |
| `eval/baseline/own-aarch64-xsmall-reduced-qemu.txt` | 自前のランタイム・aarch64・xsmall・`reduced`。`.#eval-aarch64` を qemu-aarch64 で動かしたもの（`--runtime own --subset reduced --latency-passes 0`、`feature path: neon`、`emulation: qemu-aarch64`）。`score-dump hash` は x86_64 の `reduced` と同じです（自前のランタイムには ISA をまたいで同じ点数を求めます。旧採点器は ISA ごとの基準のまま） |

```sh
ev=$(nix build .#eval --no-link --print-out-paths)
a=$(nix build .#eval-aarch64 --no-link --print-out-paths)
unshare -rn "$ev/bin/fluentim-eval" --runtime own --subset reduced --latency-passes 0 > eval/baseline/own-x86_64-xsmall-reduced.txt
unshare -rn "$a/bin/fluentim-eval-aarch64" --runtime own --subset reduced --latency-passes 0 > eval/baseline/own-aarch64-xsmall-reduced-qemu.txt
```

自前のランタイムの報告と比べるときも `--compare` を使います（`runtime: own` の行があるので自前のランタイムで実行し直します）。

```sh
unshare -rn "$ev/bin/fluentim-eval" --compare eval/baseline/own-x86_64-xsmall-reduced.txt
unshare -rn "$a/bin/fluentim-eval-aarch64" --compare eval/baseline/own-aarch64-xsmall-reduced-qemu.txt
```

## データの出典とライセンス

評価データは `nix/eval-data.nix` が、コミットとハッシュを固定して取得します（`packages.<system>.eval-data`）。各データのライセンスのファイルはデータの隣に置きます。リポジトリにはデータを入れません。

| データ | 出典 | 固定したコミット | ライセンス | 使い道 |
|--------|------|------------------|------------|--------|
| UD Japanese GSD | <https://github.com/UniversalDependencies/UD_Japanese-GSD>（`ja_gsd-ud-{train,dev,test}.conllu`、`LICENSE.txt`） | `33e7310b58308e85fd2b33a2fc3ef3e434f821c7` | CC BY-SA 4.0 | 打鍵の再生（test）、読みの作り直し |
| AJIMEE-Bench | <https://github.com/azooKey/AJIMEE-Bench>（`JWTD_v2/v1/evaluation_items.json`。リポジトリに LICENSE がないので、ライセンスを書いた `README.md` を一緒に置く） | `401666cd56d1a570c2021798b64b6da4396bfd45` | CC BY-SA 3.0 | 変換の精度 |
| Mozc の回帰テストの TSV | <https://github.com/google/mozc> の `src/data/test/quality_regression_test`（`oss.tsv`・`regression.tsv`、`LICENSE`） | `2b9916deb8204f121a91e6ddad7bf88f0567d706` | BSD-3（BSD 3-Clause） | 変換の精度 |
| ITA コーパス | <https://github.com/mmorise/ita-corpus>（`*_transcript_ruby_utf8.txt`、`LICENCE.txt`） | `994844bcac6925c900fd4ab45beab11b0b9ea7bd` | Unlicense | 打鍵の生成器の確かめ（`smoke` の再生） |

リポジトリに入れている評価のファイルは `eval/ud-gsd-reading-sample.tsv` だけです。UD Japanese GSD の test の 50 文の `sent_id` と本文に、手で確かめた読みを足した標本で、ファイルの先頭の `#` の行に出典（URL とコミット）、ライセンス（CC BY-SA 4.0）、加えた変更、選び方、確かめた人を書いています。このファイルは CC BY-SA 4.0 で配布します。

評価のコード（`crates/eval`）は fluentim が書いたもので、sweet-ime・sweet-cli から写していません。ライセンスは fluentim と同じ MIT です。
