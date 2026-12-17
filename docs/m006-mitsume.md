# M006 の結果（Mitsume の測定と確定の判断の芯）

M006 で測ったことと、その結果をまとめた報告です。測った数はすべて評価コマンド `fluentim-eval`（`docs/evaluation.md`）が出したもので、どのファイルから写したかを数ごとに書きます。Mitsume の作者が公表した数は「作者の公表値」として別の表にだけ書き、測った数の表には混ぜません。この milestone では IME の既定（変換器・採点器・閾値・`hold`）を何も変えていません。

## Mitsume と zenz の比べ

### 何を比べたか

mitsume-v1-nano（Mitsume）と zenz-v3.1-xsmall（M006 の時点の IME の変換器。M008 で Mitsume に替え、zenz の経路は消しました）を、同じ機械（`machine: AMD Ryzen 7 9800X3D 8-Core Processor`、両方の報告の header の行）・同じコーパス・同じ部分集合（`full`）・同じ種（`20261211`）・同じ打鍵の再生の分割（UD GSD test、328 行）で比べました。判定は `fluentim-eval --versus` が出したもので、`eval/baseline/mitsume-v1-nano-versus.txt` に標準出力をそのまま保存しています。

- **zenz の数（品質・遅延・メモリのすべて）**: M005 の基準 `eval/baseline/own-x86_64-xsmall.txt` から読んだものです（自前のランタイム int8、IME の既定 `2.7 / 1.39`、`hold 3`、`--threads 8`、遅延 3 回）。このファイルは M005 の T004（コミット `0f58828`、2026-12-13）で、オーナーが VM を止めた静かな機械で測ったもので、この milestone の実行ではありません（持ち主の訂正「zenz は記録を流用、測り直しは最小限で」）。zenz の経路は M006 で変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` でした（M006 の時点の結果。M008 の T011 で zenz の経路を消したので、今この報告は読むだけの記録で、`--compare` は終了状態 1 で断ります）。
- **Mitsume の数**: この milestone の T006 で測った `eval/baseline/mitsume-v1-nano-x86_64.txt` です（`--engine mitsume --subset full --seed 20261211 --threads 8 --latency-passes 3 --threshold-nats 2.0`）。動作点は INTENT E3 に従って dev で選んだ `gap` の閾値 `2.0`（`eval/baseline/mitsume-v1-nano-dev-sweep.txt` の `chosen:` の行、`hold = 3`）。品質の回は 1 スレッド（`quality threads: 1`）、遅延は zenz と同じ 8 スレッド・3 回です。遅延は、オーナーが 2026-12-16 に機械が静か（Windows の VM などの重い作業を止めた）と確かめた後に測りました。
- そのため、**2 つのエンジンの遅延とメモリは、同じ機械の別の日の回で測ったもの**です（zenz は 2026-12-13 ごろの M005、Mitsume は 2026-12-16）。

### 結果（測った数、`full`・test）

判定は INTENT E4（オーナーの判断「許容幅 0、数字をそのまま記録 (推奨)」）: 報告に出た値（百分率は小数 2 桁、打鍵の数は 3 桁、遅延はミリ秒の 2 桁、メモリは MiB の整数）をそのまま比べ、AJIMEE と Mozc は Mitsume が zenz 以上、ほかは zenz 以下なら「悪くない」（`not worse: yes`）とします。この判定は M008 の判断の材料で、何も切り替えていません。

| 指標 | Mitsume | zenz | 悪くない（E4） | 出典 |
|------|---------|------|----------------|------|
| `ajimee exact match` | 90.76 %（167/184） | 73.37 %（135/184） | `not worse: yes` | 測った数。`eval/baseline/mitsume-v1-nano-x86_64.txt` 対 `eval/baseline/own-x86_64-xsmall.txt` |
| `mozc oss accuracy` | 88.89 %（272/306） | 77.45 %（237/306） | `not worse: yes` | 同上 |
| `mozc regression accuracy` | 78.16 %（68/87） | 72.41 %（63/87） | `not worse: yes` | 同上 |
| `mozc accuracy` | 86.51 %（340/393） | 76.34 %（300/393） | `not worse: yes` | 同上 |
| `wrong-commit rate` | 1.81 % | 6.83 % | `not worse: yes` | 同上 |
| `hold rate` | 71.64 % | 72.62 % | `not worse: yes` | 同上 |
| `keystrokes until flush mean` | 16.040 | 34.425 | `not worse: yes` | 同上 |
| `judgment p50` | 3.25 ms | 12.94 ms | `not worse: yes` | 同上の `== latency ==`（Mitsume は 2026-12-16、zenz は M005 の回） |
| `judgment p95` | 16.55 ms | 60.46 ms | `not worse: yes` | 同上 |
| `peak resident memory` | 308 MiB | 865 MiB | `not worse: yes` | 同上 |

`--versus` の最後の行は `mitsume-v1-nano not worse on every metric: yes` です。この比べの 10 の指標のすべてで、Mitsume は zenz より悪くありませんでした。等しい指標はなく、どれも Mitsume のほうが良い値です。判定の表はすべて `eval/baseline/mitsume-v1-nano-versus.txt` から写しました。

読むときの注意（どれも数の出所と条件で、判定を変えるものではありません）:

- `hold rate` の差（71.64 % 対 72.62 %）は、E3 で保留率をそろえるために選んだ動作点から来るもので、Mitsume の閾値は dev の保留率が zenz 以下になるように選んであります。そろえた保留率での誤確定の差（1.81 % 対 6.83 %）が、この比べの主な結果です。
- `keystrokes until flush mean` は zenz の半分以下（16.040 対 34.425）ですが、Mitsume は文節を細かく切り（`segments: 120570`、zenz は `60852`）、暗黙の確定の回数も多い（`implicit flushes: 1495`、zenz は `732`）ので、早く小さく確定しています。
- AJIMEE の数は、どちらのエンジンでも実行どうしを比べるためのもので、絶対の精度ではありません。zenz の学習データと AJIMEE-Bench はどちらも Wikipedia を使います。Mitsume の作者は学習データから AJIMEE-Bench の項目を正解表記の 12 文字の一致で除いたと書いていますが（作者の記載、fluentim は確かめていません）、その学習データにも Wikipedia が入っています（報告の `ajimee caveat:` の行）。
- `peak resident memory` は、品質の回を終えた時点のこの実行の常駐メモリの最大（`VmHWM`）です。Mitsume は品質の回を 1 スレッドで、zenz は `--threads 8` で動かした後の値です。Mitsume は F16 の重みのまま（固定したコミットの既定、`mitsume backend:` の行の `f16`）、zenz は自前のランタイムの int8 の活性です。
- 遅延は、どちらも 8 スレッド（`cpus: 0-7`）・3 回を合わせたものです。Mitsume の回ごとの p95 は 16.66 / 16.49 / 16.53 ms、zenz（M005）は 60.52 / 60.29 / 60.63 ms でした。判定の数（`judgments`）は Mitsume 45213、zenz 42885 で、エンジンが違うので判定の回数も違います。

### 条件

- 機械: AMD Ryzen 7 9800X3D 8-Core Processor（x86_64）。Mitsume の `feature path: avx+avx2+f16c+fma`（ggml の CPU の機能）、zenz の `feature path: avx2`。
- コーパス: UD Japanese GSD（test、328 行）、AJIMEE-Bench（184 項目を判定）、Mozc の `oss.tsv`・`regression.tsv`（393 行を判定）。どれも Nix で固定したもの（`docs/evaluation.md` の「データの出典とライセンス」）。部分集合 `full`、種 `20261211`。
- スレッド: Mitsume の品質の回は 1 スレッド（INTENT E1）、遅延は 8 スレッド。zenz は品質も遅延も 8 スレッド（自前のランタイムはスレッドの数によらず同じ点数のビット）。
- Mitsume: エンジン `mitsume engine: 2eb502377e1b4fcb04fdd3fa20f801dca2b86772`、重み `mitsume model revision: 439969321d08f1a198bb0ce77cb933d98b35bd3f`、`mitsume backend: pruner(ggml-cpu(1t)+direct(avx2)) | lm.shared(bidir=false, direct-cpu(avx2-f16c,f16))`。`english.dat` は使っていません（`english.dat: not used`）。
- 通信を切って（`unshare -rn`）動かしました。Mitsume の報告は `--compare` でもう一度実行し、比べる部分（`== latency ==` の前まで）がバイト単位で同じでした（`compare: identical`）。

### 作者の公表値（測った数ではありません）

次の数は Mitsume の作者が公表したもので、fluentim が測ったものではありません。上の測った数の表とは条件（問題の版・機械・測り方）が違うので、比べに使っていません。出典はオーナーのメモ `/home/yuta/Documents/fluenz/docs/2026-12-15-model-choice.md` の § 2 です。

| モデル | 指標 | 値 | 出典 |
|--------|------|----|------|
| mitsume-v1-nano | AJIMEE（完全一致） | 90.0 % | 作者の公表値 |
| mitsume-v1-nano | AJIMEE v2（628 問） | 76.43 % | 作者の公表値 |
| mitsume-v1-nano | 遅延（Intel） | p50 8.1 ms | 作者の公表値 |

fluentim の測った `ajimee exact match` 90.76 %（184 項目）は、作者の 90.0 % と近い値ですが、別の測り方の数です。

## hold

### 何を測ったか

暗黙確定（`fluentim_rule::flush_count`）は、先頭の文節に保留の理由がなく（余裕が `threshold_nats` 以上など）、その右に決まった入力の文節が `hold` 個あるときにだけ、その文節を確定します。IME の `hold` は `3` です。M005 の閾値の試しでは、`threshold_nats` を 3.0 から 2.5 まで下げても保留率は 73.44 % から 71.31 % にしか動かず（`eval/baseline/own-x86_64-xsmall-test-sweep.txt`）、流れ方を決めているのは確率ではなく決まった規則ではないか、という疑いがありました。

そこで、今の変換器（zenz-v3.1-xsmall、自前のランタイム int8）・IME の既定の閾値 `2.7 / 1.39`・`full`・UD GSD のテストの分割（328 行）で、`hold` だけを 1・2・3 にして打鍵の再生をしました。遅延は測っていません。IME の `hold` は `3` のままです。

### 結果

| `hold` | `wrong-commit rate` | 誤確定のある行 | `hold rate` | `keystrokes until flush`（mean / p50 / p95） | `implicit flushes` | 出典 |
|--------|---------------------|----------------|-------------|----------------------------------------------|--------------------|------|
| 1 | 7.02 % | 67/328（20.43 %） | 61.76 % | 16.911 / 14.000 / 35.000 | 955 | `eval/baseline/own-x86_64-xsmall-hold1.txt`（`--subset full --latency-passes 0 --hold 1` で測った） |
| 2 | 7.24 % | 61/328（18.60 %） | 67.91 % | 25.565 / 23.000 / 43.000 | 842 | `eval/baseline/own-x86_64-xsmall-hold2.txt`（`--subset full --latency-passes 0 --hold 2` で測った） |
| 3 | 6.83 % | 50/328（15.24 %） | 72.62 % | 34.425 / 32.000 / 52.000 | 732 | `eval/baseline/own-x86_64-xsmall.txt`（M005 の基準。測り直さずに写した） |

3 つの行は `eval/baseline/own-x86_64-xsmall-hold-sweep.txt` にも 1 行ずつ写しています。`hold 3` の行は、持ち主の訂正「zenz は記録を流用、測り直しは最小限で」に従って、M005 の `eval/baseline/own-x86_64-xsmall.txt`（遅延の回の数のほかは同じ args）から写しました。zenz の経路は変わっておらず、`--compare eval/baseline/own-x86_64-xsmall-reduced.txt` は `compare: identical` のままでした（M006 の時点の結果。M008 の後は読むだけの記録です）。AJIMEE と Mozc の変換の行は `hold` を使わないので、3 つの報告で同じです（`ajimee exact match: 135/184`）。

### 決まった規則がどれだけ流れ方を決めているか

- **確定までの打鍵の数は、ほぼ `hold` だけで決まっています。** `keystrokes until flush` の平均は、`hold` 3 → 2 → 1 で 34.425 → 25.565 → 16.911 と、1 つ減らすごとに 8.6〜8.9 打鍵ずつ減り、`hold` 1 で `hold` 3 の約半分です。M005 で閾値を 3.0 から 2.5 にしたときの動きは 34.711 → 34.519（0.192 打鍵）でした。`hold` を 1 つ減らすことは、その 45〜46 倍動かします。
- **保留率も、閾値より `hold` で大きく動きます。** `hold rate` は `hold` 3 → 2 → 1 で 72.62 % → 67.91 % → 61.76 %（3 から 1 で 10.86 ポイント）。閾値 3.0 → 2.5 の 2.13 ポイントの約 5 倍です。それでも `hold` 1 で 6 割の判定は保留のままなので、残りは閾値（余裕）とほかの保留の理由が決めています。
- **その代わり、誤確定が増えます。** `wrong-commit rate` は `hold` 3 の 6.83 % が一番低く、`hold` 2 で 7.24 %、`hold` 1 で 7.02 % です（`hold` を減らすほど単調に増えるわけではありません）。誤確定のある行は 50 → 61 → 67 行（15.24 % → 18.60 % → 20.43 %）と、`hold` を減らすほど増えます。暗黙の確定の回数は 732 → 842 → 955 です。

まとめると、今の判定では、どこで確定するかの大半を決まった規則 `hold` が決めていて、余裕の閾値が動かせる幅は小さい、ということを数が示しています。`hold` を下げると早く確定しますが、`hold` 3 より誤確定は減りません。この milestone では `hold` を変えていません。

## Mitsume の打鍵の再生の動作点

### 決め方

持ち主の判断「保留率をそろえて誤確定を比べる (推奨)」（INTENT E3）に従い、Mitsume（mitsume-v1-nano）の打鍵の再生の動作点を、UD GSD の dev の分割だけで決めました。Mitsume の文節の確信度は、1 位と 2 位の文節の候補の点数の差（`gap`）で、`hold = 3` です。閾値 `--threshold-nats` は、Mitsume の dev の保留率が zenz-v3.1-xsmall の dev の保留率（IME の既定 `2.7 / 1.39`、`hold = 3`）より高くならない、格子の中で一番大きな値にしました（下から一番近い点）。test の分割の数は、決めた後にだけ出しています。

- 格子（コードに固定、`crates/eval/src/cutoff.rs` の `GAP_GRID`、dev でも test でも同じ）: `0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 2.5, 2.7, 3.0, 3.5, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0`。
- zenz の dev の基準: `hold rate 69.39%`、`wrong-commit rate 6.19%`、`keystrokes until flush mean 35.747`（`eval/baseline/own-x86_64-xsmall-dev-m006.txt`、`--subset full --typing-split dev --latency-passes 0`）。
- Mitsume の dev の掃引: 1 回の `--curves` の実行の `gap` の行（`eval/baseline/mitsume-v1-nano-dev-curves.txt`、`--engine mitsume --subset full --typing-split dev --latency-passes 0 --curves`）。点ごとの数と `feasible:` は `eval/baseline/mitsume-v1-nano-dev-sweep.txt` に写しました。
- **選んだ閾値: `2.0`**（dev の保留率 63.82 % ≤ zenz の 69.39 %。次の点 `2.25` は 70.41 % で zenz より高い）。`eval/baseline/mitsume-v1-nano-dev-sweep.txt` の最後の行が `chosen: threshold-nats 2.0 (dev hold rate 63.82% <= zenz dev hold rate 69.39%)` です。
- 選んだ点の dev の報告（`--curves` なし）は `eval/baseline/mitsume-v1-nano-dev.txt` で、`wrong-commit rate: 2.84%`・`hold rate: 63.82%` は dev の曲線の `gap 2.0:` の行と同じです（使い回した推論が、使い回しのない再生と同じ数を出すことを、全データで確かめたことになります）。

格子は dev を見る前に決め、dev を見た後も変えていません。

## 切りはなしの確信度の曲線

### 何を測ったか

UD GSD の test の分割（`full`、328 行）の打鍵の再生で、3 つの確信度それぞれについて、閾値の格子の点ごとに保留率（`hold rate`、横軸）と誤確定の率（`wrong-commit rate`、縦軸）をとった risk-coverage の曲線です。遅延は測っていません（`--latency-passes 0`）。

- `margin`: 今の zenz-v3.1-xsmall（自前のランタイム int8）の余裕。`eval/baseline/own-x86_64-xsmall-curves.txt`（IME の既定 `2.7 / 1.39`、`--subset full --latency-passes 0 --curves`）。
- `gap`: Mitsume の文節の 1 位と 2 位の候補の点数の差。`eval/baseline/mitsume-v1-nano-curves.txt`（選んだ閾値 `2.0`、`--engine mitsume --subset full --latency-passes 0 --threshold-nats 2.0 --curves`）。
- `marginal`: Mitsume の文節ごとの周辺確率。1 位の候補の文節と、始まり・終わり（読みの `char` の番号）・表記が同じ、枝刈りした DAG の最初の辺の `attn_marginal`。合う辺がない文節は 0（いつも保留）で数えます。同じファイル。

`gap` と `marginal` は同じエンジン（Mitsume）の 2 つの確信度ですが、`margin` は別のエンジン（zenz）のものです。そのため `margin` と Mitsume の曲線の差には、エンジンの違い（候補と文節の切り方）と確信度の違いが混ざっています。確信度だけの比べは `gap` と `marginal` の間だけです。

曲線の点は、持ち主の訂正「推論を使い回す形に直して」に従い、1 回の実行の中で格子の点どうしと同じエンジンの確信度どうしで推論を使い回して計算しました。どの点も、その点だけを最初から再生したときと同じ数です（`crates/eval/tests/cutoff_curves.rs`、使い回しの鍵と表の範囲は `docs/evaluation.md` の「M006 の切りはなしの確信度の曲線」）。どちらの報告でも、実行の閾値の行（`gap 2.0`、`margin 2.7`）は同じ報告の `== typing ==` の数と同じです（Mitsume 71.64 % / 1.81 %、zenz 72.62 % / 6.83 %）。

### 結果（test、`full`）

| 閾値 | `margin`（zenz）hold / wrong | 閾値 | `gap`（Mitsume）hold / wrong | 閾値 | `marginal`（Mitsume）hold / wrong |
|------|------------------------------|------|------------------------------|------|-----------------------------------|
| 0.0 | 65.48 % / 7.50 % | 0.0 | 28.70 % / 2.80 % | 0.05 | 34.64 % / 2.84 % |
| 0.5 | 66.36 % / 7.52 % | 0.5 | 36.87 % / 2.57 % | 0.1 | 39.67 % / 2.99 % |
| 1.0 | 67.71 % / 7.17 % | 1.0 | 51.88 % / 2.48 % | 0.2 | 46.62 % / 3.00 % |
| 1.5 | 69.44 % / 6.78 % | 1.5 | 64.88 % / 2.30 % | 0.3 | 52.58 % / 3.04 % |
| 2.0 | 70.44 % / 6.79 % | 1.75 | 67.96 % / 1.85 % | 0.4 | 56.48 % / 3.00 % |
| 2.5 | 71.31 % / 7.13 % | 2.0 | 71.64 % / 1.81 % | 0.5 | 63.06 % / 3.01 % |
| 2.7 | 72.62 % / 6.83 % | 2.25 | 74.18 % / 1.73 % | 0.6 | 70.10 % / 2.72 % |
| 3.0 | 73.44 % / 6.86 % | 2.5 | 75.83 % / 1.67 % | 0.7 | 75.60 % / 2.53 % |
| 3.5 | 74.28 % / 6.27 % | 3.0 | 80.31 % / 1.75 % | 0.8 | 80.59 % / 2.28 % |
| 4.0 | 77.40 % / 6.20 % | 4.0 | 85.47 % / 1.14 % | 0.9 | 86.02 % / 1.50 % |
| 5.0 | 80.81 % / 6.77 % | 5.0 | 89.85 % / 1.21 % | 0.95 | 89.78 % / 1.47 % |
| 6.0 | 85.05 % / 7.67 % | 6.0 | 92.57 % / 1.07 % | 0.98 | 94.15 % / 2.36 % |
| 8.0 | 90.53 % / 7.46 % | 8.0 | 96.56 % / 2.80 % | 0.99 | 96.18 % / 1.92 % |
| 10.0 | 93.01 % / 6.96 % | 10.0 | 98.08 % / 1.92 % | 1.0 | 99.84 % / 20.00 % |

表は一部の点を写したものです。すべての点（打鍵の数と暗黙の確定の回数を含む）は `eval/baseline/own-x86_64-xsmall-curves.txt` と `eval/baseline/mitsume-v1-nano-curves.txt` の `== curves ==` の節にあります。

`marginal` の `unmatched` はすべての点で 0 でした（たとえば `marginal 0.5` で `unmatched 0/112306`）。この test の再生では、1 位の候補の文節はどれも、同じ始まり・終わり・表記の DAG の辺を持っていました。

### 比べ方の決まり

曲線の点は閾値の順に並んでいても、保留率と誤確定の率がどちらも単調とは限りません（誤確定のある行は保留率の分母から外れるため）。そこで、どの曲線にも同じ次の決まりを使いました。

- 保留率 `H` での曲線の値 `W(H)` = その曲線の点のうち、保留率が `H` 以下の点の誤確定の率の最小（`H` 以下の点がなければ値なし）。E3 の動作点の決め方と同じく、「保留を `H` より増やさずに選べる点で、一番少ない誤確定」です。
- `H` は、zenz の今の動作点の保留率 72.62 %（`margin 2.7`）と、3 つの曲線がどれも点を持つ 70 %・80 %・90 % です。
- `W(H)` が低い曲線ほど、正しい確定と誤った確定をよく分けている、とします。すべての `H` で低いほうを「よく分ける」とします。

| `H` | `margin`（zenz） | `gap`（Mitsume） | `marginal`（Mitsume） |
|-----|------------------|------------------|-----------------------|
| 70 % | 6.78 % | 1.85 % | 2.84 % |
| 72.62 % | 6.78 % | 1.81 % | 2.72 % |
| 80 % | 6.20 % | 1.67 % | 2.53 % |
| 90 % | 6.20 % | 1.14 % | 1.47 % |

### 結論

- **3 つのうち、正しい確定と誤った確定を一番よく分けたのは Mitsume の `gap`（1 位と 2 位の文節の候補の点数の差）です。** 決まりのどの `H` でも `W(H)` が一番低く（72.62 % で 1.81 %）、`marginal`（2.72 %）と `margin`（6.78 %）より低くなりました。
- **試作した文節ごとの周辺確率 `marginal` は、同じ Mitsume の `gap` より悪い結果でした。** どの `H` でも `gap` より誤確定が多く（70 %: 2.84 % 対 1.85 %、90 %: 1.47 % 対 1.14 %）、この比べでは `gap` を上回りません。確信度だけの違いを比べられるのはこの 2 つの間だけなので、この milestone の数では、周辺確率は gap より良い確定の確信度だとは言えません。
- `marginal` は今の zenz の `margin` よりはどの `H` でも誤確定が少ないですが、これには Mitsume と zenz のエンジンの違いが混ざっています。`gap` も同じです。
- `margin`（zenz）の曲線は保留率 65〜93 % の間で誤確定の率が 6.20〜7.67 % とほとんど下がらず、閾値を上げても誤確定を減らせていません。M005 の閾値の試しと `hold` の節で見たことと同じく、今の余裕は正しい確定と誤った確定をあまり分けていません。

この milestone では IME の確信度・閾値・`hold` を何も変えていません。この数は M008（Mitsume を IME でどう動かすか）と M010（較正した切りはなしの判定）の判断の材料です。

### 周辺確率を出す口について（M008 へのメモ）

この試作は INTENT に従い `attn_marginal`（`PrunedDag.attn_marginals`、鋭い CRF の周辺確率）だけを使いました。mitsume-engine の Rust の API は、ほかに `Conversion::fused_marginals()`（言語モデルと合わせた周辺確率）も出しています。こちらは曲線に入れていません。M008 で周辺確率をどこから取るかを決めるときの材料です。

## M008 に要る証拠

M008 では、Mitsume を IME でどう動かすか（エンジンをそのまま組み込むか、fluentim の自前のランタイムに移植するか）を決めます（INTENT の NEEDS-USER、CHARTER の 2026-12-15 の訂正）。その判断に要る証拠と、この milestone で測ったものは次のとおりです。

| 証拠 | この milestone で測ったもの | 測っていないもの | 出典 |
|------|---------------------------|------------------|------|
| エンジンの遅延 | 判定 1 回の時間 `judgment p50` 3.25 ms・`judgment p95` 16.55 ms（8 スレッド、3 回、回ごとの p95 16.66 / 16.49 / 16.53 ms）。zenz は 12.94 / 60.46 ms | 判定 1 回の中の内訳（枝刈り・言語モデル・候補作り）。エンジンの `last_timing` は評価のコマンドで読んでいないので、測っていません。1 スレッドの遅延も測っていません | `eval/baseline/mitsume-v1-nano-x86_64.txt`、`eval/baseline/mitsume-v1-nano-versus.txt` |
| メモリ | `peak resident memory` 308 MiB（品質の回の後、評価のコマンド全体の `VmHWM`。コーパスと辞書を含む）。zenz は 865 MiB | IME の中での Mitsume だけの常駐メモリ | 同上 |
| 決定性 | 品質の回（1 スレッド）の `result hash: 6e2b304ff2bdd10d`。`--compare eval/baseline/mitsume-v1-nano-x86_64.txt` で 2 回目の実行の比べる部分がバイト単位で同じ（`compare: identical`）。1 つのプロセスで 2 つの Mitsume のエンジンを同時に変換させると結果が繰り返さないことを見つけたので、テストは 2 つのエンジンを順に動かしています | 複数のスレッド（8 スレッド）での結果が 1 スレッドと同じか。別の機械・別の CPU の機能で同じか | 同上と `crates/eval/tests/` |
| 周辺確率の出し口 | 枝刈りした DAG の辺の `attn_marginal`（`Conversion::pruned_dag()` で取ったもの）を文節に合わせた確信度を試作し、曲線を測った（上の「切りはなしの確信度の曲線」。結果は `gap` より悪い）。固定したコミットでは、Rust の API の `Conversion::fused_marginals()`（言語モデルと合わせた周辺確率）も公開されている。C API の `mitsume_conversion_pruned_dag` は Pruner の CRF の値を出す | `fused_marginals` の曲線 | `eval/baseline/mitsume-v1-nano-curves.txt` |

ほかに、この milestone の結論で M008 が使うもの:

- `hold` の掃引: 今の zenz の判定では、確定の場所の大半を決まった規則 `hold` が決めています（上の「hold」の節、`eval/baseline/own-x86_64-xsmall-hold-sweep.txt`）。
- 確信度の曲線: 3 つのうち Mitsume の `gap` が正しい確定と誤った確定を一番よく分け、試作した `marginal` は `gap` より悪い結果でした（上の「切りはなしの確信度の曲線」、`eval/baseline/mitsume-v1-nano-curves.txt`・`eval/baseline/own-x86_64-xsmall-curves.txt`）。
- 比べ: 10 の指標のすべてで Mitsume は zenz より悪くありませんでした（上の「Mitsume と zenz の比べ」、`eval/baseline/mitsume-v1-nano-versus.txt`）。
