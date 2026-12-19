# M010 の結果（周辺確率で切る判定の較正）

M010 で確かめたことと、その結果をまとめる報告です。数はすべて評価コマンド `fluentim-eval`（`docs/evaluation.md` の M010 の節）が出してリポジトリに置いたファイルから、変えずに写しています。

## 較正のコマンドとファイル

較正（T002）は次のコマンドの標準出力で、パラメータのファイル `eval/calibration/m010-marginal-params.txt` です。

```sh
unshare -rn "$ev/bin/fluentim-eval" --calibrate > eval/calibration/m010-marginal-params.txt
```

1 行目は `command: fluentim-eval --engine mitsume --adapter ime --subset full --seed 20261211 --threads 8 --latency-passes 0 --threshold-nats 1.0 --strong-nats 3.0 --calibrate` で、この引数で動かし直すとバイト単位で同じファイルになります（INTENT SC3。T002 の隔離した Verify で 1 回確かめました）。中身は、種付きで選んだ UD GSD train の 1000 行（`== selection ==`）、深さ（0・1・2・3 以上）ごとの単調な当てはめ（`== fit ==`・`== reliability ==`）、dev での ρ_d の選び（`== dev ==`）です。

test の分割の曲線の報告は `eval/calibration/m010-marginal-curves.txt` で、次のコマンドの標準出力です（`--latency-passes 0`、margin の既定）。

```sh
unshare -rn "$ev/bin/fluentim-eval" --latency-passes 0 --curves --calibration eval/calibration/m010-marginal-params.txt > eval/calibration/m010-marginal-curves.txt
```

## dev での選び

パラメータのファイルの最後の行（`chosen:`）です。

```text
chosen: level 0.95 rho 0.9821035861968994,0.9744698405265808,0.9727813601493835,0.9538576602935791 dev wrong-commit rate 2.76%, dev hold rate 83.99% (the lowest dev hold rate among levels with a dev wrong-commit rate <= the margin judgment's 2.94%)
```

dev の各点（`== dev ==` の節）:

```text
corpus: ud-gsd dev, lines: 284
level 0.5 rho 0.3295809328556061,0.227117121219635,0.26060909032821655,0.2465968281030655: wrong-commit rate 4.43%, hold rate 13.92%, keystrokes until flush mean 2.485, implicit flushes 5556, qualifies: no
level 0.6 rho 0.38165995478630066,0.30807751417160034,0.35290393233299255,0.42704251408576965: wrong-commit rate 4.43%, hold rate 18.07%, keystrokes until flush mean 2.500, implicit flushes 5351, qualifies: no
level 0.7 rho 0.38165995478630066,0.3809688687324524,0.41391849517822266,0.4920543432235718: wrong-commit rate 4.63%, hold rate 24.78%, keystrokes until flush mean 2.512, implicit flushes 5050, qualifies: no
level 0.8 rho 0.500304102897644,0.4968949854373932,0.4989969730377197,0.5103281140327454: wrong-commit rate 4.80%, hold rate 28.61%, keystrokes until flush mean 2.897, implicit flushes 4496, qualifies: no
level 0.85 rho 0.5650153160095215,0.5018277764320374,0.5047518014907837,0.6543663144111633: wrong-commit rate 5.04%, hold rate 44.62%, keystrokes until flush mean 2.913, implicit flushes 4009, qualifies: no
level 0.9 rho 0.8919129371643066,0.5262747406959534,0.5069217681884766,0.9246541857719421: wrong-commit rate 4.43%, hold rate 42.60%, keystrokes until flush mean 3.529, implicit flushes 3362, qualifies: no
level 0.92 rho 0.9407349824905396,0.7583144903182983,0.7474785447120667,0.9499309659004211: wrong-commit rate 4.71%, hold rate 73.59%, keystrokes until flush mean 3.829, implicit flushes 1509, qualifies: no
level 0.94 rho 0.9664320945739746,0.9519560933113098,0.9727813601493835,0.9522127509117126: wrong-commit rate 3.00%, hold rate 82.47%, keystrokes until flush mean 4.699, implicit flushes 832, qualifies: no
level 0.95 rho 0.9821035861968994,0.9744698405265808,0.9727813601493835,0.9538576602935791: wrong-commit rate 2.76%, hold rate 83.99%, keystrokes until flush mean 5.801, implicit flushes 689, qualifies: yes
level 0.96 rho 0.9942353963851929,0.993464469909668,0.9925845861434937,0.9741503000259399: wrong-commit rate 1.96%, hold rate 86.40%, keystrokes until flush mean 9.497, implicit flushes 511, qualifies: yes
level 0.97 rho 0.9946340918540955,0.9946088790893555,0.9957666397094727,0.9933722615242004: wrong-commit rate 1.05%, hold rate 90.81%, keystrokes until flush mean 7.620, implicit flushes 381, qualifies: yes
level 0.975 rho 0.9975427985191345,0.9956492781639099,0.9960232973098755,0.9933722615242004: wrong-commit rate 0.86%, hold rate 91.19%, keystrokes until flush mean 8.290, implicit flushes 347, qualifies: yes
level 0.98 rho 0.9979597926139832,0.9956492781639099,0.9960232973098755,0.9942108988761902: wrong-commit rate 0.89%, hold rate 91.51%, keystrokes until flush mean 8.077, implicit flushes 337, qualifies: yes
level 0.985 rho 0.9987596273422241,0.9956492781639099,0.997852087020874,0.9993512630462646: wrong-commit rate 0.99%, hold rate 92.65%, keystrokes until flush mean 6.126, implicit flushes 304, qualifies: yes
level 0.99 rho 2.0,0.9964809417724609,0.997852087020874,0.9993512630462646: wrong-commit rate 0.74%, hold rate 93.93%, keystrokes until flush mean 8.402, implicit flushes 271, qualifies: yes
level 0.9925 rho 2.0,2.0,2.0,2.0: wrong-commit rate 0.00%, hold rate 100.00%, keystrokes until flush mean 0.000, implicit flushes 0, qualifies: yes
level 0.995 rho 2.0,2.0,2.0,2.0: wrong-commit rate 0.00%, hold rate 100.00%, keystrokes until flush mean 0.000, implicit flushes 0, qualifies: yes
level 0.9975 rho 2.0,2.0,2.0,2.0: wrong-commit rate 0.00%, hold rate 100.00%, keystrokes until flush mean 0.000, implicit flushes 0, qualifies: yes
level 0.999 rho 2.0,2.0,2.0,2.0: wrong-commit rate 0.00%, hold rate 100.00%, keystrokes until flush mean 0.000, implicit flushes 0, qualifies: yes
level 1.0 rho 2.0,2.0,2.0,2.0: wrong-commit rate 0.00%, hold rate 100.00%, keystrokes until flush mean 0.000, implicit flushes 0, qualifies: yes
margin reference (threshold-nats 1.0 strong-nats 3.0 hold 3): wrong-commit rate 2.94%, hold rate 47.68%, keystrokes until flush mean 16.000, implicit flushes 2383
rule: among levels whose dev wrong-commit rate <= the margin judgment's dev wrong-commit rate, the lowest dev hold rate; ties: the higher level; when no level qualifies: the lowest dev wrong-commit rate, ties: the higher level
chosen: level 0.95 rho 0.9821035861968994,0.9744698405265808,0.9727813601493835,0.9538576602935791 dev wrong-commit rate 2.76%, dev hold rate 83.99% (the lowest dev hold rate among levels with a dev wrong-commit rate <= the margin judgment's 2.94%)
```

IME の `MARGINAL_RHO`（`crates/core/src/config.rs`。M010 のときは `crates/fcitx5/src/config.rs`）はこの `chosen:` の rho で、`crates/fcitx5/tests/config_txt.rs` がファイルを読んで確かめます。

## test での比べ

曲線の報告の `== curves ==` から写した行です。margin の既定（閾値 1.0）の点:

```text
margin 1.0: wrong-commit rate 2.79%, hold rate 52.73%, keystrokes until flush mean 16.019, implicit flushes 2579
```

dev で選んだ ρ_d の marginal の点:

```text
marginal chosen (rho 0.9821035861968994,0.9744698405265808,0.9727813601493835,0.9538576602935791): wrong-commit rate 2.60%, hold rate 85.24%, keystrokes until flush mean 6.136, implicit flushes 732
```

ablation（選んだ ρ_d に、gap の条件を足す・同音異義語の保留を切る・`stable_k = 2` にする）:

```text
marginal chosen + gap: wrong-commit rate 2.33%, hold rate 85.52%, keystrokes until flush mean 6.396, implicit flushes 686
marginal chosen homophones off: wrong-commit rate 2.60%, hold rate 85.24%, keystrokes until flush mean 6.136, implicit flushes 732
marginal chosen stable_k 2: wrong-commit rate 2.60%, hold rate 85.24%, keystrokes until flush mean 6.198, implicit flushes 730
```

周辺確率の出どころと、DAG の辺に合わなかった文節の数:

```text
marginal source: fused 91870/92674, attn fallback 804/92674
marginal unmatched: 0/643423
```

どちらの判定がよいか（margin の既定の test の保留率での誤確定率で比べ、同じなら margin）:

```text
better: margin (W(52.73%): marginal 4.51%, margin 2.73%, attn 5.08%; ties go to margin)
```

test の誤確定率は marginal が 2.60 %、margin の既定が 2.79 % で、marginal のほうが低いですが、保留率は 85.24 % と 52.73 %、暗黙の確定は 732 回と 2579 回です。同じ保留率で比べると margin のほうがよい（`better: margin`）です。

## 既定の判断

T003 の計画の道は B（test の marginal の誤確定率 2.60 % が `eval/baseline/m008-mitsume.txt` の 2.79 % より高くないので、道 A ではありません）です。道 B は、marginal を既定にするかを決める同じ機械の `--default-check` のために、静かな機械での遅延の測定を 1 回要ります。オーナーに確かめたところ、測らないと決めました（道 B-declined）。オーナーの言葉（そのまま）:

> 測らず margin を既定のまま (推奨) — 曲線の比べ（better: margin）と保留率 85 % から、marginal を既定にすると自動の確定が大きく減ります。測定（約 10〜15 分、静かな機械）を省き、「測らなかった」と記録して margin を既定に残します。judgment = marginal は設定で選べます。

遅延は測っていません（not measured）。`eval/calibration/m010-ime-marginal.txt` と `eval/calibration/m010-default-check.txt` は作っていないので、`verdict: pass` はありません。marginal を既定にする条件（INTENT SC2・N5）を満たさないので、結果は否定（E13）として扱います。margin の判断を既定のままにします。IME の既定（`DEFAULT_JUDGMENT`）は `Judgment::Margin` で、M008 と同じです。margin が既定のままなので、ファイルだけの `--default-check eval/baseline/m008-previous.txt --baseline eval/baseline/x86_64-xsmall.txt --report eval/baseline/m008-mitsume.txt` は `eval/baseline/m008-default-check.txt` をバイト単位で再現します（T003 の Verify）。

default judgment: margin

marginal の判定は config.txt の `judgment = marginal` で選べます。そのときは上の ρ_d で流し、決まった `hold` は使いません（`threshold_nats` と `hold` は書いてあっても使わず、ログにも出しません）。
