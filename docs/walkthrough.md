# fluentim の確認手順書

fluentim が作者の機で動くことを確かめる手順です。導入、暗黙確定、経路ごとの操作体系と表示（候補表示中・編集モード・強制確定・候補窓）、config.txt の設定（読点の扱いを含む）、英日の判別、入力ログ、学習を扱います。項目は 2 種類あります。

- **機械で確かめる項目**: コマンドの終了コードで合否が決まります（「機械で確かめる部分」）。
- **人が見て確かめる項目**: 画面を見て判断し、結果を「記録欄」に書きます（「導入」の後半、経路ごとの 4 つの節「text-input-v3（GTK4・Qt 6・Firefox）」「text-input-v1（Chromium）」「IM モジュール」「XIM」、「config.txt」の後半、「候補窓」、「英日の判別」、「入力ログ」、「学習」）。作者の機の画面でしか見えないので、エージェントや機械の確認では代わりになりません。

## 確認に使う文

すべての節で同じ文を使います。打つときは変換キーも確定キーも押しません。

| 名前 | 文 | 打鍵列（ローマ字） |
|------|----|--------------------|
| 一文 | 今日は、駅前の本屋で新しい辞書を買いました。 | `kyouha,ekimaenohonnyadeatarashiijishowokaimashita.` |
| 短い文（2 文節） | 雨が降る | `amegafuru` |
| 保留の表示 | 構成を頼む | `kouseiwotanomu` |
| 長い文（句点で終わる） | 長い文の後に「。」 | 長い文の打鍵列の後に `.` |
| 長い文（句点なし） | 私は明日の朝六時に起きて駅まで歩いて授業に間に合うのだろうかと思いながら今夜の予定を考えている | `watashihaashitanoasaharokujiniokiteekimadearuitejugyounimaniaunodaroukatoomoinagarakonnyanoyoteiwokangaeteiru` |

- `,` は「、」、`.` は「。」になります。
- `n` は次の打鍵で決まるまで未変換です（`honnya`・`konnya` のように「ん」の後に母音か `y` が続くときは `nn` と打ちます）。

## 導入

ここでの目的は、作者の機に fluentim を入れ、fcitx5 で `fluentim` を有効にすることです。

### 1. 作る（機械で確かめる）

clean な checkout から始めます。辞書とモデルはリポジトリにありません。

```sh
git ls-files | grep -E '\.(dict|dic|safetensors|swz|gguf)$'   # 何も出なければよい
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"                       # exit 0 ならよい
ls -R "$out"
```

`ls -R` の出力で次を見ます。

- 名前がすべて `fluentim` であること。対象は `lib/fcitx5/fluentim.so`、`share/fcitx5/addon/fluentim.conf`、`share/fcitx5/inputmethod/fluentim.conf`、`share/icons/hicolor/*/apps/fluentim.svg`、`share/fluentim/` です。
- `share/fluentim/mitsume-v1-nano/` に `config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors`・`english.dat` があること。`system.dict` と `zenz-v3.1-*` がないこと（M008 で消しました）。
- `bin/` がないこと。

初回のビルドでは、固定出力の取得に通信が要ります。取得するのは mitsume-engine（ggml を含む）、mitsume-v1-nano、Mozc OSS の使用許諾の表示、crate です。辞書は Mitsume の `lexicon.dict` をそのまま入れ、fluentim は辞書を作りません。かかった時間は記録欄に書きます。

### 2. 入れる

**NixOS（推奨）**: fluentim の flake を input にして、fcitx5 の addon に足します。

```nix
# flake.nix
{
  inputs.fluentim.url = "github:YuSabo90002/fluentim";
  # 手元の checkout を使うときは: inputs.fluentim.url = "path:/home/<user>/src/fluentim";

  outputs = { nixpkgs, fluentim, ... }: {
    nixosConfigurations.<host> = nixpkgs.lib.nixosSystem {
      modules = [
        ({ pkgs, ... }: {
          i18n.inputMethod = {
            enable = true;
            type = "fcitx5";
            fcitx5.addons = [
              fluentim.packages.${pkgs.stdenv.hostPlatform.system}.fluentim
            ];
          };
        })
      ];
    };
  };
}
```

```sh
sudo nixos-rebuild switch --flake .#<host>
```

**nix profile**: NixOS の設定を変えずに試すときに使います。

```sh
nix profile install github:YuSabo90002/fluentim     # 手元の checkout なら: nix profile install .#default
```

この場合、fcitx5 がプロファイルの addon を読むように、fcitx5 を起動する環境に次を足します。

```sh
export FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}"
export XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
```

### 3. fcitx5 を再起動してログを見る

```sh
fcitx5 -rd 2>&1 | tee /tmp/fcitx5-fluentim.log
```

`nix profile` で入れたときは、2. の `FCITX_ADDON_DIRS`（`$HOME/.nix-profile/lib/fcitx5` を含む）と `XDG_DATA_DIRS` を付けたまま起動します。付けずに起動すると、ログに `Could not locate library fluentim.so` が出て `fluentim` が読まれません。

```sh
FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}" XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}" fcitx5 -rd 2>&1 | tee /tmp/fcitx5-fluentim.log
```

ログに次の行が出ることを見ます。`<out>` は 1. の `$out` で、NixOS では system の closure の中の同じストアパスです。

```text
fluentim: mitsume-v1-nano loaded from <out>/share/fluentim/mitsume-v1-nano (threads: <数>; english.dat: yes)
```

この行が出れば、Mitsume のモデルと辞書はリポジトリでなく、導入済みの addon の出力から読まれています。`threads:` は Mitsume を開いたスレッド数（`min(CPU 数, 8)`）、`english.dat:` は同梱の `english.dat` があったかです（IME は使いません）。変換は Mitsume だけで、zenz のモデルや `system.dict` の行は出ません。

### 4. fluentim を有効にする

次のどちらかで、入力メソッドの一覧に `fluentim` を足します。

- `fcitx5-configtool` を使う。
- `~/.config/fcitx5/profile` の `[Groups/0/Items/N]` に `Name=fluentim` を足し、fcitx5 を再起動する。

一覧で次を見ます。

- `fluentim` を選べること。

## 経路ごとの確認の決まり

fluentim はアプリと 4 つの経路でつながります。経路ごとに、下の 4 つの節の手順を作者が自分の機（Hyprland の Wayland と XWayland）で行い、結果を「記録欄」の経路ごとの書式で残します。

- **人が見て確かめる項目です。** 画面に何が描かれたかは、機械の確認（「機械で確かめる部分」の D-Bus の確認と単体テスト）では見えません。機械の確認が全部 `ok` でも、経路ごとの手で見る確認の代わりにはなりません。各経路の SC の根拠は、その経路のアプリで作者が見た記録欄の行です。
- **前提**: 「導入」の 3. で `fcitx5 -rd` を端末で動かし、入力メソッドを `fluentim` にしておきます。fcitx5 の `classicui`（候補窓を描く）・`waylandim`・`xim` の addon は有効のままにします。config.txt は消しておくか、既定値だけにします（「config.txt」の節）。
- **作者の機にないアプリ・繋がらない経路・描かれない書式**: そのアプリや経路を黙って省きません。記録欄のその経路の行に「機にない」「繋がらない（繋がった方式: …）」「下線が描かれない」「強調が描かれない」などと観察を書きます。その行は最終レビューで `NEEDS-USER` として作者が裁定します。
- **打った文を記録欄に写すとき**: 手順書の「確認に使う文」だけを打ち、ほかの私的な文は打ちません。
- **起動の行**: 各節の起動の行は `setsid -f env … <コマンド>` の形です。アプリが入っていないときは `setsid -f env … nix shell nixpkgs#<パッケージ> -c <コマンド> …` の形の行を使います。末尾の `&` で後ろに回すと、端末を閉じたときや、エージェントの `!` などの一度きりのシェルから起動したときにアプリが殺されるので、`setsid -f` で端末から切り離します。

### 共通の手順（キーと見えるはずのもの）

各経路の節は、この手順の番号で指します。文は「確認に使う文」の表のものを使います。変換キー（`Henkan`）が `Ctrl+J` と同じに動くことは、日本語キーボードがあれば `Ctrl+J` の代わりに変換キーを少なくとも 1 回押して手で見ます。日本語キーボードがないときは、機械の確認で認める（単体テスト `crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan（keysym 0xFF23）の場面、「機械で確かめる部分」）ことにし、記録欄の変換キーの行にそう書きます。機械の確認で認めるのは変換キーの行だけで、ほかの手順は手で見ます。

1. **preedit が空のとき**: 文字を何も打たずに、`Ctrl+J`・変換・`Ctrl+K`・`Esc`・左右上下の矢印・`Home`・`End`・`Tab`・`BackSpace`・`Enter`・`Space` を 1 回ずつ押します。どれもアプリの普段の動き（`Ctrl+J`・`Ctrl+K` はアプリのその機能、矢印はカーソルの移動、`Enter` は改行など）になり、fluentim は何も出さないことを見ます。
2. **普段の入力**: 一文の打鍵列を `,` の手前まで（`kyouha`）打ちます。
   - preedit が全体に下線つきで出る。どの部分も、今 `Enter` で全部流したときに本文に入る表記で出る。決定済みで右の文脈を待っている文節は囲みなしの漢字かな交じりで出る。決定の条件を満たさない保留中の文節は、判定の 1 番目の表記（漢字かな交じり）が「〔 〕」で囲まれて出る（例 `〔今日は〕`）。続いている保留中の部分は 1 組の「〔 〕」にまとまる。色はなく、「〔 〕」のほかの印の文字（`▽`・`▼`・`[ ]` など）もない。
   - 打鍵の直後は、まだ判定されていない読みがひらがなで「〔 〕」の中に出て、判定が戻るとその文節の表記に変わる。入力は止まらない。打ちかけのローマ字（例 `k`）は「〕」の後ろの末尾に英字のまま出る。
   - `Enter` で流してから、「確認に使う文」の「保留の表示」（`kouseiwotanomu`）を打ちます。保留中の文節が漢字かな交じりで「〔 〕」の中に出る（例 `〔構成を頼む〕`）。`Enter` を押すと、preedit に見えていた表記が「〔」「〕」を除いてそのまま本文に入り、「〔」「〕」は本文に入らない。どの文節が保留になるかはモデルに依るので、漢字かな交じりの「〔 〕」が出なかったときは、見えた preedit を記録欄の「気づいた点」に書きます（D-Bus の確認の `pending display:` の場面が同じことを機械で見ます）。
3. **候補表示中**: 一文を最初から `kyouha,ekimaenohonnya` まで打ち、`Ctrl+J` を押します。
   - fcitx5 の候補窓が出て、下の欄（`setAuxDown`）に選んでいる候補の範囲の読み（ひらがな）、縦に候補が並ぶ。preedit では先頭の文節（選んでいる候補の表記）の区間だけが強調され、ほかの区間は下線だけ。カーソルは preedit の先頭。
   - 最初の `Ctrl+J` で、候補窓が先頭の文節（強調の区間）の下に出る。preedit の末尾（`Ctrl+J` の前のカーソルの位置）の下に残らない。
   - `Ctrl+J`（と変換）で次の候補、上矢印で前の候補に移る。最後の候補で `Ctrl+J` を押すと最初に、最初の候補で上矢印を押すと最後に戻る。巡回しても下の欄の範囲は変わらない（既定の Mitsume の候補はどれも文節と同じ範囲）。区切りは次の 4. のとおり左右の矢印で変える。
   - 判定が戻る前に `Ctrl+J` を押したときは、範囲のひらがなだけの候補で出て、判定が戻ると候補が増える。
4. **候補表示中の範囲と戻し**（3. の続き）:
   - 左矢印で先頭の文節を 1 文字縮め、右矢印で 1 文字伸ばす。そのたびに下の欄の範囲と候補が作り直され、選択が最初の候補に戻る。先頭の文節が読み 1 文字のときの左と、preedit の残り全部のときの右は、何も変えない。
   - `Esc` で、`Ctrl+J` を押す直前の preedit（区切りと表記）に戻り、候補窓が消える。
   - もう一度 `Ctrl+J` で候補を出し、数字（例 `1`）を打つと、選んでいる候補が本文に流れ、数字が preedit の末尾に入り、候補窓が消える（候補の番号選びにはならない）。文字（例 `a`）でも同じに、選んでいる候補が本文に流れて文字が preedit の末尾に入る。`Space` でも同じに、選んでいる候補が本文に流れ、全角の空白が preedit の末尾に入る。
   - もう一度 `Ctrl+J` で候補を出して `BackSpace` を押すと、既定（`edit = off`）では `Esc` と同じに `Ctrl+J` の前の preedit に戻る。
   - config.txt に `edit = on` と書いてから、`Ctrl+J` で候補を出し、`Ctrl+J` で別の候補を選んでから `BackSpace` を押すと、選んでいる候補の範囲が読み（ひらがな）に戻って編集モードに入る。そこで `Esc` を押すと、`BackSpace` の直前の候補表示中（選んでいた候補のまま、候補窓も出る）に戻る。もう一度 `Esc` で `Ctrl+J` の前の preedit に戻る。
5. **強制確定**:
   - 候補表示中の `Ctrl+K`: 選んでいる候補が本文に流れ、次の文節の候補が出る。下矢印でも同じ。
   - 普段の入力中の `Ctrl+K`: preedit の先頭の文節がその場で本文に流れ、残りは preedit に残る。
   - 候補表示中の `Enter`: preedit の全部が本文に流れ（選んでいる候補の表記で）、改行が入る。
6. **BackSpace と編集モード**: 一文を最後の `.` まで打ちます（「。」までが漢字かな交じりになる）。
   - `BackSpace` を押すと「。」が消え、普段の入力のまま（強調なし、本文には何も入らない）。続けて押すと、読みの最後から 1 音ずつ消える（「きゃ」は 1 回で消える。かなになる前のローマ字があれば、それを 1 打鍵消す）。
   - config.txt に `edit = on` と書き、一文を打ち直してから `Ctrl+J`、`BackSpace` を押す。何も消えず、先頭の文節が読み（例「ねこが」）に戻って強調され、カーソルがその末尾にある。ほかの文節の表記は変わらない。句点までが決定済みなので「〔 〕」はなく、ほかの印の文字も色もない。
   - 左右の矢印でカーソルが 1 文字ずつ動く。文節の端を越えると、隣の文節が読みになり、抜けた文節は変換し直されて漢字かな交じりに戻る。
   - 文字はカーソルの位置に入る。かなになる前のローマ字はそのまま見え、かなになったらそこに入る。`BackSpace` はカーソルの左の 1 文字を消す。
   - `Enter` で普段の入力に戻り、本文には何も入らず、改行も入らない。
   - もう一度 `Ctrl+J`・`BackSpace` で入り、`Esc` を押すと、`BackSpace` の直前の候補表示中（選んでいた候補のまま）に戻る（4. の手順）。
   - もう一度入り、`Ctrl+J` を押すと、編集が終わって先頭の文節の候補が出る。`Esc` で戻す。
   - もう一度入り、左矢印を押し続ける。preedit の先頭を左に越えたとき、preedit の全部が本文に流れ、左矢印がアプリに渡る（本文のカーソルが 1 つ左へ動く）。
   - 一文を打ち直して入り、右矢印で preedit の末尾を右に越えると、普段の入力に戻る（カーソルが preedit の末尾）。
   - 終わったら config.txt の `edit = on` を消す。
7. **移動キー・クリック・フォーカス移動**: 一文を途中まで（`kyouha,ekimae`）打った状態で、次のそれぞれを試します（1 回ごとに打ち直します）。
   - 左右上下の矢印・`Home`・`End`・`Tab`・`Esc`: preedit の全部が本文に流れ、そのあとキーがアプリに渡る（カーソルが動く、タブが入る、など）。
   - 本文の別の位置をマウスでクリック: preedit の全部が本文に流れ、カーソルがクリックした位置へ動く。
   - 別の窓にフォーカスを移して戻る: preedit の全部が本文に流れている。
   - 左の文脈（確定ログ）は、秘匿のため画面にもログにも出ません。上の操作で確定ログが無効になること自体は単体テスト（`crates/input/tests/forced.rs`・`crates/input/tests/edit_mode.rs`）が固定しています。手では、操作の直後に短い文 `amegafuru` を打ち、打った文字が失われず、前に流れた文が書き換わらない（fluentim は流した文に触れない）ことを見ます。変換の結果が `Enter` の後と違うかは所見として書きます（合否にしません）。
8. **句点まで延びる長い文**: 「長い文（句点で終わる）」を最後の `.` まで打ちます。
   - 打っている間、preedit が消えずに出続け、「。」を打った後も全部が preedit に出ている（上限 4000 バイトの手前なので、左から流れることはあっても、preedit が見えなくなることはない）。
   - 自動で流れた回数はモデルに依るので、所見として書きます。`Enter` で全部が流れ、打った文字が失われていないことを見ます。
   - 自動の流れを止めて全部が preedit に残る様子を見たいときは、config.txt に `stable_k = 50` を書いて保存してから打ちます（終わったら消します）。

## text-input-v3（GTK4・Qt 6・Firefox）

Hyprland のネイティブ Wayland のアプリが、fcitx5 の `waylandim` と text-input-v3 でつながる経路です。

- **アプリ**: GTK4 の GNOME Text Editor、Qt 6 のアプリ（例 KWrite）、Firefox の 3 つです。`GTK_IM_MODULE` と `QT_IM_MODULE` を外して起動するので、IM モジュールでなく text-input-v3 を通ります。

  ```sh
  setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor
  # 入っていなければ: setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor
  setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE QT_QPA_PLATFORM=wayland kwrite
  # 入っていなければ（KWrite は nixpkgs の kdePackages.kate に入っている）: setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE QT_QPA_PLATFORM=wayland nix shell nixpkgs#kdePackages.kate -c kwrite
  setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<textarea cols=80 rows=10></textarea>"
  # 入っていなければ: setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "data:text/html,<textarea cols=80 rows=10></textarea>"
  ```

  Firefox は一時プロファイルで開き、アドレス欄でなくページの入力欄（`data:text/html,<textarea cols=80 rows=10></textarea>` を開いた欄）で打ちます。

- **繋がった方式の確かめ方**: アプリを `WAYLAND_DEBUG=1` で起動すると、使った Wayland のプロトコルの名前が分かります。次の関数は、プロトコルの名前だけを抜き出して出します（打った文字は出しません）。`zwp_text_input_manager_v3` が出れば text-input-v3 です。

  ```sh
  tiproto() { WAYLAND_DEBUG=1 "$@" 2>&1 >/dev/null | grep --line-buffered -oE 'zwp_text_input_manager_v[0-9]+|zwp_input_method_context_v1' | awk '!seen[$0]++'; }
  env -u GTK_IM_MODULE -u QT_IM_MODULE tiproto gnome-text-editor
  ```

  `tiproto` はシェルの関数なので、`nix shell nixpkgs#<パッケージ> -c` の後には直接書けません。入っていないアプリでは、`nix shell nixpkgs#<パッケージ>` で入ったシェルの中で関数を定義して `tiproto <コマンド>` を使うか、「text-input-v1（Chromium）」の節のように `sh -c` の中に同じ抜き出しを書きます。

  Qt 6 のアプリで `zwp_text_input_manager_v3` が出ず、preedit が出ないときは、その旨（出た名前）を記録欄に書きます。

### 手順と見えるはずのもの

アプリごとに（GNOME Text Editor・Qt 6 のアプリ・Firefox の順に）次を行います。

1. 上の起動の行でアプリを開き、`tiproto` で繋がった方式を確かめて記録欄に書きます。
2. 「共通の手順」の 1.〜8. を行い、各キーが表どおりに動き、表どおりに見えることを見ます。候補表示中は fcitx5 の候補窓に範囲と候補が出ることを見ます（候補窓の見え方の細部は「候補窓」の節）。
3. **最初の Ctrl+J の候補窓の位置**: 一文を途中まで打って最初の `Ctrl+J` を押すと、候補窓が先頭の文節（強調の区間）の下に出ることを見ます。preedit の末尾（`Ctrl+J` の前のカーソルの位置）の下に残ったら `ng` です。fluentim は、候補表示中に入った最初の更新の約 100 ms 後に、同じ preedit を一度だけ空にしてすぐ送り直し、アプリにカーソルの位置（先頭）を送り直させます（GTK の text-input-v3 は preedit の文字が変わったときにだけカーソルの位置を送るため）。そのため、`Ctrl+J` の直後に preedit が一瞬ちらつくことがあります。ちらつきは所見として書きます。
   - **Firefox で見ること**: 最初の `Ctrl+J` の後に、(a) 候補窓が先頭の文節の下に移るか、(b) preedit が消えたまま戻らない・二重に出る・本文に何かが入るなど、一瞬の空の preedit で表記が変わらないか、(c) その後の `Ctrl+J`・上矢印・`Esc`・`Ctrl+K` が「共通の手順」どおりに動くか、を見ます。(b) が起きたら `ng` として、見えた様子を記録欄の「気づいた点」に書きます。
4. preedit の区間の下線や先頭の強調が描かれないアプリでは、その旨を記録欄に書きます。範囲は候補窓の下の欄に必ず出るので、範囲の確認は候補窓で行います。
5. 結果を記録欄の「text-input-v3」の書式で、アプリごとに残します。

## text-input-v1（Chromium）

Chromium が text-input-v1 でつながる経路です。手順は text-input-v3 と同じです。

- **アプリ**: Chromium を、Wayland で IME を使い text-input-v1 を選ぶ引数で起動します。一時プロファイルを使います。

  ```sh
  setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE chromium --ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir="$(mktemp -d)" "data:text/html,<textarea cols=80 rows=10></textarea>"
  # 入っていなければ: setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#chromium -c chromium --ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir="$(mktemp -d)" "data:text/html,<textarea cols=80 rows=10></textarea>"
  ```

- **text-input-v1 で繋がったことの確かめ方**: 2 つを見て、両方の出力を記録欄の `text-input-v1 の繋がりの証拠` の行にそのまま貼ります。この行が埋まっていない「Chromium ok」は、text-input-v1 の経路の証拠になりません（起動の引数だけでは、Chromium が text-input-v1 で繋がったことは分かりません）。
  1. 確認に使う Chromium の窓で、新しいタブに `chrome://version` を開き、「コマンドライン」の行をそのまま写します。`--enable-wayland-ime` と `--wayland-text-input-version=1` があることを見ます。
  2. プロトコルの名前の出力。次の行で Chromium を起動し、ページの入力欄をクリックして 1 文字打ってから、出力のファイルを見ます。`zwp_text_input_manager_v1` が出れば text-input-v1 で繋がっています（`zwp_text_input_manager_v3` だけが出たら、text-input-v1 では繋がっていません）。ファイルにはプロトコルの名前だけが入り、打った文字は入りません（`grep -o` で名前だけを抜き出しています）。`nix shell` の中から起動するので、関数 `tiproto` でなく、同じ抜き出しを `sh -c` の中に書いています。入っている Chromium を使うときは、`nix shell nixpkgs#chromium -c` を外します。

     ```sh
     out="$(mktemp)"
     setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#chromium -c sh -c 'WAYLAND_DEBUG=1 chromium --ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1 --user-data-dir="$(mktemp -d)" "data:text/html,<textarea cols=80 rows=10></textarea>" 2>&1 >/dev/null | grep --line-buffered -oE "zwp_text_input_manager_v[0-9]+|zwp_input_method_context_v1" > "$1"' sh "$out"
     # 入力欄で 1 文字打ってから:
     sort -u "$out"
     ```

- Chromium が機にない、text-input-v1 で繋がらない、preedit が出ないときは、その旨と出たプロトコルの名前を記録欄に書きます。

### 手順と見えるはずのもの

1. 上の確かめ方の 2. の行で Chromium を開き、`chrome://version` の「コマンドライン」の行とプロトコルの名前の出力を、記録欄の `text-input-v1 の繋がりの証拠` の行に貼ります。
2. 同じ Chromium の窓のページの入力欄（`data:text/html,<textarea cols=80 rows=10></textarea>`）で、「共通の手順」の 1.〜8. を行います。各キーが表どおりに動き、候補表示中は候補窓に範囲と候補が出ることを見ます。text-input-v1 の繋がりを確かめた窓とは別の起動で手順を行ったときは、その起動でも繋がりを確かめ直します。
3. 結果を記録欄の「text-input-v1」の書式で残します。

## IM モジュール

XWayland の上の GTK のアプリが、fcitx5 の GTK の IM モジュールでつながる経路です。

- **アプリ**: mousepad（GTK3）を X11 に固定して起動します。ネイティブ Wayland で動かないように `GDK_BACKEND=x11` を付けます。

  ```sh
  setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad
  # 入っていなければ: setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad
  ```

- **IM モジュールで繋がったことの確かめ方**: preedit がアプリの本文の中（カーソルの位置）に、アプリの字で描かれることを見ます。fcitx5 の小さな窓に preedit が出るときは IM モジュールでなく XIM などで繋がっています。その旨を記録欄に書きます。

### 手順と見えるはずのもの

1. 上の起動の行で mousepad を開きます。
2. **決定済みと保留中の見分け方**: 「共通の手順」の 2. のとおり一文を `kyouha,ekimaenohonnyade` まで打ちます。
   - 決定済みの文節は囲みなしの漢字かな交じり、保留中の文節とまだ判定されていない読みは確定するときの表記で「〔 〕」の中に出る。区別は「〔 〕」で見て、色では見ない（色はなく、「〔 〕」のほかの印の文字もない）。
   - 下線が区間ごとに付く（区間の境で下線が切れて見えるか、一続きに見えるかを記録欄に書く）。
3. **候補表示中の強調**: `Ctrl+J` を押し、先頭の文節の区間だけが強調され（反転など）、ほかの区間は下線だけであること、候補窓に範囲と候補が出ることを見ます。
4. 「共通の手順」の 1. と 3.〜8. を行い、同じに動くことを見ます。
5. 結果を記録欄の「IM モジュール」の書式で残します。

## XIM

XWayland の上の X11 のアプリが、fcitx5 の `xim` でつながる経路です。

- **アプリ**: xterm を使います。fcitx5 の XIM の既定の preedit の方式は over-the-spot です（xim.conf の `UseOnTheSpot` の既定はオフ）。確認はこの既定の over-the-spot で行います。over-the-spot での観察を XIM の経路の証拠に認めます。xterm には preedit の方式（`preeditType`）を指定しません。

  ```sh
  setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 xterm -fa 'Noto Sans Mono CJK JP' -fs 12
  # 入っていなければ: setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12
  ```

  fcitx5 の既定のまま（`UseOnTheSpot` がオフ）で xterm に `-xrm 'XTerm*preeditType: OnTheSpot'` を付けて on-the-spot だけを求めると、方式が合わず、IM がまったく効きません（打った英字がそのまま入る）。主の確認ではこの指定を付けません。

- **preedit の方式の確かめ方**: 2 つを見て、記録欄に書きます。
  1. fcitx5 の XIM の設定（`fcitx5-configtool` の「アドオン」→「XIM Frontend」、またはファイル `~/.config/fcitx5/conf/xim.conf`）の「On The Spot スタイルを使う」（`UseOnTheSpot`）の値。ファイルがないか行がないときは既定値です。

     ```sh
     cat ~/.config/fcitx5/conf/xim.conf 2>/dev/null || echo "xim.conf なし（既定値）"
     ```

  2. 打ったときの見え方。既定の **over-the-spot** では、preedit が xterm の行の中でなく、fcitx5 の描く小さな窓（カーソルの近く）に出ます。**on-the-spot** なら、preedit が xterm の行の中のカーソルの位置に xterm の字で描かれます。**root** なら、preedit が画面の端などの別の欄に出ます。見えた方式を記録欄に書きます。
- **on-the-spot を試したいとき（任意）**: 主の確認（既定の over-the-spot）の後に、次の手順で試せます。終わったら xim.conf を元に戻し、fcitx5 を再起動します。
  1. 作者の fcitx5 の XIM の設定ファイル `~/.config/fcitx5/conf/xim.conf` に `UseOnTheSpot=True` の 1 行を書きます（`fcitx5-configtool` の「アドオン」→「XIM Frontend」の「On The Spot スタイルを使う」をオンにしても同じです）。
  2. fcitx5 を再起動します（「導入」の 3. の行）。
  3. xterm を `preeditType` 付きで起動します。

     ```sh
     setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12 -xrm 'XTerm*preeditType: OnTheSpot'
     ```

  4. 結果は、記録欄に over-the-spot とは別の「XIM」の表として残します。
- 区間の書式（下線・強調）が描かれないときは、その旨と見えた様子（繋がった方式）を記録欄に書きます。その行は最終レビューで `NEEDS-USER` として裁定します。黙って省きません。

### 手順と見えるはずのもの

1. 上の起動の行（`preeditType` なし）で xterm を開き、preedit の方式（既定の over-the-spot）を確かめて記録欄に書きます。
2. 「共通の手順」の 1.〜8. を行い、各キーが表どおりに動くことを見ます。xterm での見え方の違い（`Home`・`End`・矢印はシェルの行の編集になる、クリックでは preedit が流れないことがある、など）は観察として書きます。
3. **区間の下線と先頭の強調**: 一文を途中まで打ち、区間ごとに下線が付くことを見ます。`Ctrl+J` を押し、先頭の文節の区間だけが強調され（反転など）、fcitx5 の候補窓に範囲と候補が出ることを見ます。
4. **フォーカス移動**: 末尾を打ちかけの `n` にした状態（例 `kyouhan`）で別の窓にフォーカスを移して戻り、preedit の全部が本文に入り、末尾の `n` が「ん」になっていることを見ます。末尾を打ちかけの `k` にして（例 `kyouhak`）同じようにすると、`k` が英字のまま入り、打った文字が失われていないことを見ます。
5. 結果を記録欄の「XIM」の書式で残します。

## config.txt

fluentim の設定は `$XDG_CONFIG_HOME/fluentim/config.txt`（既定は `~/.config/fluentim/config.txt`）の 1 ファイルだけです。設定画面はありません。ファイルは作者がエディタで書きます。fluentim はこのファイルを読むだけで、書きません。

### 書き方

- 1 行に `key = value` を 1 つ書きます。最初の `=` で key と value に分け、前後の空白は除きます。
- `#` から行末までは注釈です。空行は飛ばします。
- 同じ key を 2 回書いたときは、後の行が勝ちます。
- 書かなかった key は既定値になります。

```text
# ~/.config/fluentim/config.txt の例
hold = 1          # 右に 1 文節そろえば流す
stable_k = 3      # 区切りが 3 回の判定を生き延びた文節だけを数える
punct = attach
comma = attach    # 「、」「，」の扱い（period にすると句点と同じに流す）
```

### key・値の範囲・既定値

| key | 値の範囲 | 既定値 | 意味 |
|-----|----------|--------|------|
| `judgment` | `margin`・`marginal` | `margin`（[M010 の記録](m010-marginal.md)） | 切り時の判定。`margin` は文節の確信度（1 番目と 2 番目の差、nats）が `threshold_nats` 以上で、右に `hold` 個の文節がそろえば流す。`marginal` は文節ごとの周辺確率を、右の文脈の深さ（0・1・2・3 以上）ごとに較正した閾値（`eval/calibration/m010-marginal-params.txt` の `chosen:` の rho）と比べて流し、決まった `hold` は使わない。`marginal` のときも `threshold_nats` と `hold` は書いてよく、使わず、ログにも出さない |
| `threshold_nats` | 有限で 0 以上の数 | `1.0`（Mitsume の dev の格子探索が選んだ値） | 文節の確信度の閾値（nats） |
| `strong_nats` | 有限で 0 以上の数 | `3.0`（同じ格子探索が選んだ値） | 同音異義語の差がこれ以下なら強い同音異義語として保留する（nats） |
| `hold` | 1〜4 の整数 | `3`（測定で決めた値） | 文節を流すのに右に要る入力の文節の数 |
| `homophones` | `true`・`false` | `true` | 保留条件: 同音異義語 |
| `reselected` | `true`・`false` | `true` | 保留条件: 選び直された文節 |
| `disagreement` | `true`・`false` | `true` | 保留条件: 制約あり・なしの不一致 |
| `unknown_word` | `true`・`false` | `true` | 保留条件: 辞書にない語 |
| `punct` | `attach`・`count` | `attach` | 句読点（「、」「。」「，」「．」「？」「！」）の扱い。`attach` は前の文節に付けて一緒に流し、文節として数えない。`count` は今までどおり 1 つの文節として数える |
| `comma` | `attach`・`period` | `attach` | 読点（「、」「，」）の扱い。`attach` は上の `punct` のとおり（`punct = attach` なら前の文節に付けて一緒に流し、数えない）。`period` は句点と同じに扱い、読点までをすべて決定済みにして、次の打鍵（文字か Space）で読点まで流す。`punct = count` と組み合わせたときも `comma = period` が優先する |
| `stable_k` | 1 以上の整数 | `1`（測定で決めた値） | 区切りの安定 K。流す文節の右の文節のうち、区切りが K 回の判定（主ループに反映された判定）を生き延びたものだけを数える。`1` は数え方 `eng`（いちばん右の入力中を除いた右のエンジン文節の数） |
| `learn` | `on`・`off`・`true`・`false` | `on` | 確定した結果を手元で覚え、変換に使うか。`off` の間は覚えず、覚えたものも使わない。学習は手元の PC の中だけで行い、外へは何も送らない（[学習](learning.md)、下の「学習」の節） |

`stable_k` と `hold` の既定値（`stable_k = 1`・`hold = 3`）は、測定で決めた値です。入力ログの key（`log`・`log_xim`・`log_unknown_apps`・`log_english`・`log_exclude`）は[設定](configuration.md)の「入力ログの key」と[入力ログ](input-log.md)にあります。すべての key の一覧は[設定](configuration.md)です。`right_context` は key ではありません（書くと知らない key になります）。前の版の `converter` と `zenz_model` は M008 で消しました。書いてあっても何も変えず、key ごとにログに 1 行出ます（例 `fluentim: config.txt:1: key "converter" はもう使われないので無視しました（変換は Mitsume だけです）`）。

### 再読込のきっかけとログ

- fluentim は、打鍵のたびに config.txt の更新時刻（mtime）を前に読んだときと比べ、違えば読み直します。保存しただけでは読みません。**保存の後の次の打鍵**で読み直し、その打鍵から新しい値が効きます。fcitx5 の再起動は要りません。最初の打鍵でも 1 回読みます。
- ファイルを消すと、次の打鍵で既定値に戻ります。
- 入力の文脈（アプリの入力欄）ごとに読み直します。別のアプリに移ったときは、そのアプリでの次の打鍵で読み直します。
- 読み直すたびに、fcitx5 のログ（`fcitx5 -rd` の端末）に、効いている値の 1 行が出ます。打った文字はログに出ません。

```text
fluentim: config: judgment = margin, threshold_nats = 1.0, strong_nats = 3.0, hold = 3, homophones = true, reselected = true, disagreement = true, unknown_word = true, punct = attach, comma = attach, stable_k = 1, learn = on, log = off, log_xim = off, log_unknown_apps = off, log_english = off, log_exclude = foot,footclient,kitty,alacritty,wezterm,wezterm-gui,org.wezfurlong.wezterm,konsole,org.kde.konsole,gnome-terminal,gnome-terminal-server,org.gnome.terminal,org.gnome.console,kgx,xterm,uxterm,urxvt,rxvt,ghostty,com.mitchellh.ghostty,xfce4-terminal,tilix,com.gexperts.tilix,terminator,terminology,contour,blackbox,com.raggesilver.blackbox,ptyxis,org.gnome.ptyxis,keepassxc,org.keepassxc.keepassxc,keepass,keepass2,bitwarden,1password,seahorse,org.gnome.seahorse.application,kwalletmanager5,kwalletmanager,enpass,proton-pass,windowsterminal,wt,openconsole,conhost,cmd,powershell,powershell_ise,pwsh,mintty,putty,conemu,conemu64,cmder,tabby,mobaxterm,ttermpro,securecrt,dashlane,nordpass,roboform,lastpass,keeperpasswordmanager,pwsafe,credentialuibroker, pending = color
```

### 書き間違えたとき

どの場合も IME は落ちず、打った文字は失われません。

- config.txt がない、または空（注釈だけを含む）のときは、上の表の既定値で動きます。
- 知らない key は無視し、ログに 1 行出します。例 `fluentim: config.txt:2: 知らない key "foo" を無視しました`
- 値が不正な key は、その key だけ既定値に戻し、ログに 1 行出します。ほかの key は書いた値のままです。例 `fluentim: config.txt:3: key "hold" の値が不正なので既定値 3 にしました: hold は 1 以上 4 以下でなければなりません（9）`、`fluentim: config.txt:1: key "comma" の値が不正なので既定値 attach にしました: attach か period でなければなりません（"both"）`
- `=` のない行は飛ばし、ログに 1 行出します。
- 読めないファイル（権限がないなど）は既定値で動き、ログに 1 行出します。

### 打っている途中で書き換えたとき

preedit が空でないときに config.txt を書き換えて保存しても、いまの preedit は流れも消えもしません。次の打鍵で読み直し、その次に反映される判定から新しい値が効きます。読み直しの前に走っていた判定の結果は捨てられ、今の読みで判定し直します。

### 作者が導入済みの fluentim で確かめる手順

機械の確認（下の「機械で確かめる部分」）では、導入済みの fluentim での流れ方の違いは見えません。次を自分の機で見て、結果を「記録欄」の「config.txt」の書式で残します。上の「導入」で入れた fluentim を使い、`fcitx5 -rd` を端末で起動しておきます。

1. この節の key の一覧・値の範囲・既定値が書かれていることを見る。
2. config.txt を消した状態（`mv ~/.config/fluentim/config.txt ~/.config/fluentim/config.txt.bak` など）で fcitx5 を起動し、1 文字打って、ログに効いている値の 1 行（`stable_k = 1`・`hold = 3` を含む）が出ることを見る。
3. text-input-v3 のアプリで「一文」を打ち、流れ方を記録欄に残す。次に config.txt に `hold = 1` を書いて保存し、同じ一文を打って、前より早く左から流れることを見る。
4. `stable_k = 3` を書いて保存し、同じ一文で流れが遅くなる（区切りが 3 回の判定を生き延びるまで流れない）ことを見る。`punct = count` と `punct = attach` を切り替え、「今日は、」のあとで「、」が preedit に単独で残るか、前の文節と一緒に流れるかが変わることを見る。
5. 文を打っている途中（preedit が空でない）で config.txt を書き換えて保存し、いまの preedit が流れも消えもしないこと、次の打鍵から新しい値で流れることを見る。
6. `comma = period` を書いて保存し、一文の `kyouha,` まで打って、「今日は、」までが漢字かな交じり（決定済み）になり、次の文字（例 `e`）で「、」までが本文に流れることを見る。`comma = attach` に戻すと、次の文字で「、」までが流れないことを見る。`comma = both`（不正な値）を書くと、ログに 1 行出て `comma = attach` で動くことを見る。
7. 前の版の `converter = sweet` を書いて保存し、次の打鍵でログに `converter` を無視した 1 行が出て、何も読み込まず、入力が止まらないことを見る。`foo = 1`（知らない key）と `hold = 9`（不正な値）を書き、ログにそれぞれ 1 行出て、IME が動き続けることを見る。
8. 見た結果（日付・アプリ名・書いた値・流れ方の違い・気づいた点）を記録欄の「config.txt」の書式で残す。

終わったら config.txt を元に戻します（`mv ~/.config/fluentim/config.txt.bak ~/.config/fluentim/config.txt` など）。

## 候補窓

候補表示中（Ctrl+J か変換キーを押した後）の候補は、fcitx5 の候補窓（classicui が描く `CommonCandidateList`）に出ます。fluentim は独自の窓を作りません。

- **アプリ**: GNOME Text Editor（GTK4、text-input-v3）を使います。起動の仕方は「text-input-v3（GTK4・Qt 6・Firefox）」と同じです。ほかの経路の候補窓は、各経路の節の手順で見ます。
- **前提**: 「導入」で入れた fluentim を有効にして、`fcitx5 -rd` を端末で起動しておきます。fcitx5 の `classicui` は有効のままにします。

### 手順と見えるはずのもの

1. **自動の部分**: 下の「機械で確かめる部分」の `run-dbus-harness.sh` を走らせ、候補窓の場面がすべて `ok` で終わることを見ます。これは補助の証拠で、下の 2.〜6. の代わりにはなりません。
2. GNOME Text Editor で一文の打鍵列を打ち、`Ctrl+J` を押します。
3. fcitx5 の候補窓が出ることを見ます。見えるはずのものは次のとおりです。
   - 候補窓の下の欄（`setAuxDown`）に、選んでいる候補の範囲の読み（ひらがな、印なし）が出る。
   - 候補が縦に並ぶ。同じ範囲の別表記が並ぶ。`Ctrl+J`（と変換キー）で次の候補、上矢印で前の候補に移っても、下の欄の読み（範囲）は変わらない。区切りは 4. の左右の矢印で変える。
   - 選んでいる候補の行に、fcitx5 の classicui が強調（反転や色の帯など、テーマに依る）をつける。この強調がここで言う「印」です。fluentim は選んでいる位置（`setGlobalCursorIndex`、`crates/fcitx5/cpp/engine.cpp`）を渡すだけで、強調は classicui が描きます。`Ctrl+J`・上矢印で巡回すると、強調が選んでいる候補の行へ移ることを見ます。候補に番号のラベルは出ない（数字は文字として打たれます）。
   - preedit では、先頭の文節（選んでいる候補の表記）だけが強調され、ほかの区間は下線だけ。
   - 最初の `Ctrl+J` で、候補窓が先頭の文節（強調の区間）の下に出る。
4. 左右の矢印で範囲を縮める・伸ばし、下の欄の読みと候補が作り直されることを見ます。候補をマウスでクリックすると、その候補が選ばれるだけで、本文には流れないことを見ます。
5. fcitx5 の候補窓のほかに fluentim の窓がどこにも出ていないことを見ます。`bash scripts/check-privacy.sh` の出力で、`code: crates/ のソースに窓を作る API（GTK・Qt・Wayland の surface・layer shell・xcb・Xlib）はない` と `code: crates/fcitx5/cpp の候補は CommonCandidateList だけを通り、ほかの候補の列と fcitx::UserInterface の継承はない` の 2 行が `ok` であることを見ます。
6. 見た結果を「記録欄」の「候補窓」の書式で残します。

- 判定が戻る前に `Ctrl+J` を押したときは、範囲のひらがなだけの候補で出て、判定が戻ると候補が作り直されます。
- 候補が 1 つだけのときは、その 1 つと範囲だけが出て、巡回しても変わりません。
- fcitx5 の classicui が候補窓を描かない環境では、その旨を記録欄に書きます（独自の窓には切り替えません）。

## 英日の判別

日本語の中に英単語を混ぜて打ったときの判別を、text-input-v3 の GNOME Text Editor と、IM モジュールの mousepad の 2 つで作者が手で見て確かめます（XIM の経路での英日の判別の確認は範囲外です）。

- **前提**: 「導入」の 3. のとおり、`fcitx5 -rd` を端末で動かし、入力メソッドを `fluentim` にしておきます。`nix profile` で入れたときは、`FCITX_ADDON_DIRS` に `$HOME/.nix-profile/lib/fcitx5` を含めて fcitx5 を起動します（付けないと `fluentim` が読まれません）。config.txt は消しておくか、既定値だけにします。
- **判別のきまり**: ローマ字の変換の後に英字が残る綴り（`test`・`KeyBoard`・`is` など）は英語、英単語の表にあってローマ字でも英字を残さず読める語（`made`・`kite`・`hello`）は「両方に読める語」、それ以外は日本語です。分類は打鍵の英字の並びで行い、大文字小文字は区別しません。英単語の後に空白なしで日本語が続くとき（`googletokeiyakusuru`）は、英単語の場所を変換モデルの英単語の一覧（`english.dat`、固定版のエンジンの `convert_keys`）で決めます（[english-mixing-plan.md](english-mixing-plan.md)）。流す綴りは、全部小文字で打ったときは一覧の書き方（`google` → `Google`）、大文字を含めて打ったときは打鍵のとおりです。英語の後の Space は半角の空白（U+0020）を付けて英単語ごとその場で流し、左の保留中の文節をすべて決定して先に流します。両方に読める語の後の Space は全角の空白として preedit に入り、語は保留中の文節のまま右の文脈を待ちます。
- **実物のモデルでの両方に読める語**: wave 1 の所見では、実物のモデルは両方に読める語をたいてい日本語（仮名や漢字）に決めます。英語の綴りにしたいときは、保留中に `Ctrl+J` で候補窓を出し、英語の綴りの候補を選びます（誤判別の直し方は候補窓です）。どちらに決まったかは合否にせず、記録欄に表記を書きます。
- **確認に使う文**: 下の打鍵列だけを使います（作った中立の文です。ほかの私的な文は打ちません）。

| 名前 | 打鍵列 | 見えるはずのもの |
|------|--------|------------------|
| 日本語の途中の英単語＋Space | `kyouhatest` の後に Space、続けて `wotukau` | Space を押した時点で「きょうは」（判定が戻っていれば「今日は」）が本文に流れ、続けて `test ` （後ろに半角の空白 1 つ）が本文に入り、preedit が空になる。その後の `wotukau` は新しい preedit になる |
| 日本語の後で間を置いた英単語＋Space | `kyouha` を打って判定が戻るのを待ち、`test` の後に Space | 上と同じに、左の保留が先に流れ、`test ` が本文に入り、preedit が空になる |
| 大文字を含む英単語 | `KeyBoard` の後に Space | 本文に打鍵のとおりの `KeyBoard ` が入る |
| 大文字で始めたローマ字 | `MsaizunoTshatsu` の後に Enter、続けて `Kyou` の後に Enter | 「MサイズのTシャツ」が本文に流れ（漢字の選び方は問わない。英字は `M` と `T` だけ）、続けて `Kyou` が英字のまま流れる |
| 日本語の後の Space | `kyouha` の後に Space | preedit に全角の空白が入り、何も流れない |
| 句点の直前の英単語 | `kyouhatest.` の後に `a` | `a` を打った時点で「きょうはtest。」（判定が戻っていれば「今日はtest。」）が本文に流れる（`test` の後に空白は付かない） |
| Enter の直前の英単語 | `kyouhatest` の後に Enter | 「きょうはtest」（または「今日はtest」）が本文に流れ（空白は付かない）、改行が入る |
| 英単語の後に空白なしで日本語 | `googletokeiyakusuru` の後に Enter | 「Googleと契約する」（判定が戻る前ならかなの部分はひらがな）が本文に流れ、改行が入る。`google` は英字のまま（`Google`）で、かなにならない |
| 英単語・日本語・英単語 | `githubnipush` の後に Space | 「GitHubにpush 」（`push` の後ろに半角の空白 1 つ）が本文に入り、preedit が空になる |
| 両方に読める語＋Space、右の文脈が日本語 | `made` の後に Space、続けて `arukimasu.` と `a` | Space の時点では何も流れず、preedit に判定の 1 番目の表記（英字の `made` か仮名・漢字）と全角の空白が残る。右の文脈を打つ間は、流す条件がそろうまで保留のまま表示が変わってよい。流れたら、流れた表記（英字か仮名か）を記録する。英語の綴りに決まったときは後ろの空白が半角になる。流れた後に本文が書き換わらない |
| 両方に読める語＋Space、右の文脈が英語 | `made` の後に Space、続けて `with` と Space | `with` の後の Space で、左の `made`（判定の表記で）が先に流れ、続けて `with ` が本文に入る |
| 保留中の Ctrl+J | `Made` を打ち、保留中に `Ctrl+J`、確かめたら `Esc` | 候補窓に、英語の綴り（打鍵のとおりの `Made`）と仮名の候補が並ぶ。`Esc` で `Ctrl+J` の前に戻る |

- **打鍵が失われないこと**: どの場面でも、打った英字が本文か preedit に英字か仮名で残ることを見ます。英字が消えたら `ng` です。
- **機械の確認は記録の代わりになりません**: 「機械で確かめる部分」の D-Bus の確認（英日の判別の場面）と単体テストは補助の証拠です。英日の判別の証拠は、下の 2 つの小節の手順で作者が記録欄に残した経路ごとの記録です。
- **起動の行は 1 回走らせて記録する**: 下の小節の起動の行は、作者が最終レビューの前に自分の機で 1 回走らせ、実際に使った行と繋がった方式を記録欄に残します。

### text-input-v3（GNOME Text Editor）

Hyprland のネイティブ Wayland の GNOME Text Editor（GTK4）が、text-input-v3 でつながる経路です。

1. **起動の行**: `GTK_IM_MODULE` と `QT_IM_MODULE` を外して起動します。

   ```sh
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor
   # 入っていなければ:
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor
   ```

2. **繋がった方式の確かめ方**: 「text-input-v3（GTK4・Qt 6・Firefox）」の節の `tiproto` で起動し、`zwp_text_input_manager_v3` が出ることを見ます。出た名前を記録欄の「繋がった方式」に書きます。

   ```sh
   env -u GTK_IM_MODULE -u QT_IM_MODULE tiproto gnome-text-editor
   ```

3. **英単語＋Space**: 上の表の「日本語の途中の英単語＋Space」と「日本語の後で間を置いた英単語＋Space」を打ちます。Space を押した時点で左の保留がすべて決定して本文に流れ、続けて `test` と半角の空白が本文に入り、英単語の右の preedit に何も残らないことを見ます。判定が戻る前に Space を押したときは、左の読みがひらがなで流れ、打鍵は失われません。
4. **大文字小文字**: 「大文字を含む英単語」で本文に `KeyBoard ` が入ること、「大文字で始めたローマ字」で、大文字 1 文字の後ろが日本語に戻ることと、大文字で始めた `Kyou` が英字のまま流れることを見ます。
5. **Space・句点・Enter**: 「日本語の後の Space」で全角の空白が preedit に入ること、「句点の直前の英単語」と「Enter の直前の英単語」で英単語が空白なしで英語として流れること（Enter では改行も入る）を見ます。
6. 両方に読める語の 2 つの場面と「保留中の Ctrl+J」も同じに打ち、見えたものを記録します（主な確認は次の小節の mousepad です）。
7. 結果を記録欄の書式「### YYYY-MM-DD 英日の判別 <経路> <アプリ名>」（`<経路>` は `text-input-v3`、`<アプリ名>` は `GNOME Text Editor`）で残します。GNOME Text Editor が機にない、text-input-v3 で繋がらないときは、その旨と観察を書きます（黙って省きません。最終レビューで `NEEDS-USER` として裁定します）。

### IM モジュール（mousepad）

XWayland の上の mousepad（GTK3）が、fcitx5 の GTK の IM モジュールでつながる経路です。

1. **起動の行**: X11 に固定し、IM モジュールを指定して起動します。

   ```sh
   setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad
   # 入っていなければ:
   setsid -f env GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx nix shell nixpkgs#xfce.mousepad -c mousepad
   ```

2. **繋がった方式の確かめ方**: 「IM モジュール」の節のとおり、preedit がアプリの本文の中（カーソルの位置）に、アプリの字で描かれることを見ます。fcitx5 の小さな窓に preedit が出るときは IM モジュールでなく XIM などで繋がっているので、その旨を記録欄に書きます。
3. **両方に読める語の保留**: 上の表の「両方に読める語＋Space、右の文脈が日本語」を打ちます。Space の時点では本文に何も流れず、`made` が preedit に保留中の文節（判定の 1 番目の表記。英字か仮名・漢字）として残ることを見ます。判定が戻るまではひらがなで、判定が戻ると判定の 1 番目の表記で出ます（保留中のあいだは、どちらも「〔 〕」の中に出ます）。右の文脈を打つと、流す条件がそろったところでその語が流れます。流れた表記（英字か仮名か）を記録し、流れた後に本文の表記が書き換わらないことを見ます。
4. **右の文脈が英語**: 「両方に読める語＋Space、右の文脈が英語」を打ち、`with` の後の Space で左の語が先に流れ、続けて `with ` が入ることを見ます。
5. **保留中の Ctrl+J**: 「保留中の Ctrl+J」を打ち、候補窓に英語の綴り（打鍵のとおりの `Made`）と仮名の候補が並ぶことを見ます。英語の綴りを選んで `Ctrl+K` で流すと、本文に `Made` が入ることも見ます。
6. 英単語＋Space・大文字小文字・句点と Enter の場面（上の表の残り）も同じに打ち、結果を記録します。
7. 結果を記録欄の書式「### YYYY-MM-DD 英日の判別 <経路> <アプリ名>」（`<経路>` は `IM モジュール`、`<アプリ名>` は `mousepad`）で残します。mousepad が機にない、IM モジュールで繋がらないときは、その旨と観察を書きます。両方に読める語が Space の時点で流れてしまう、打鍵が消えるときは `ng` です。

## 入力ログ

fluentim が入力の事象を手元の置き場（`$XDG_STATE_HOME/fluentim/log/`、既定 `~/.local/state/fluentim/log/`）にだけ記録し、記録してはいけない場面では何も書かず、config.txt の `log = off` で止まることを、作者が導入済みの fluentim で手で見て確かめます。ログの形・記録しない場面・既定の除外リスト・key の意味は[入力ログ](input-log.md)にあります。

- **機械の確認は記録の代わりになりません**: 「機械で確かめる部分」の D-Bus の確認（入力ログの場面）と単体テストは補助の証拠です。入力ログの証拠は、下の 3 つの小節の手順で作者が記録欄に残した場面ごとの記録です。自動の確認の合格は、この記録の代わりになりません。
- **ログの中身は記録欄に貼りません**: リポジトリは公開です。記録欄に書くのは、件数・権限・行数と大きさと更新時刻の差だけです。ログの行・打った文字列・流した表記は、記録欄にも返答にも貼りません。
- **前提**: 「導入」の 3. のとおり、`fcitx5 -rd` を端末で動かし、入力メソッドを `fluentim` にしておきます。`nix profile` で入れたときは、次の行で fcitx5 を起動し直します（`FCITX_ADDON_DIRS` を付けないと `fluentim` が読まれません）。

  ```sh
  export FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}"; export XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"; fcitx5 -rd
  ```

  config.txt には `log = on` の 1 行だけを書きます（`log` の key がなければ記録しません）。
- **置き場の見方**: 置き場を見る端末をもう 1 つ開き、次の行で見ます。どの行もログの中身を出しません（`jq -r .kind` は種類の名前だけを出します）。

  ```sh
  L="${XDG_STATE_HOME:-$HOME/.local/state}/fluentim/log"; F="$L/$(date +%F).jsonl"
  ls -ld "$L"                                     # 置き場（drwx------ なら 0700）
  stat -c '%a %n' "$L" "$F"                       # 権限（700 と 600）
  wc -l < "$F"                                    # 今日のファイルの行数
  stat -c '%s %Y' "$F"                            # 大きさ（バイト）と更新時刻
  nix shell nixpkgs#jq -c jq -r .kind "$F" | sort | uniq -c        # 種類ごとの行数
  nix shell nixpkgs#jq -c jq -r 'select(.kind == "flush" and .english) | "surface_null=\(.surface == null) keys_null=\(.keys == null) chars=\(.chars)"' "$F" | sort | uniq -c   # 英語の flush 行: surface と keys が null か（真偽と文字数だけ）
  ```

  「打つ前」と「打った後」の 2 回とり、差を記録欄に書きます。置き場がまだないときは `ls -ld` が失敗します（empty の状態）。それも記録欄に書きます。
- **確認に使う文**: 作った中立の文だけを打ちます（ほかの私的な文は打ちません）。

| 名前 | 打鍵列 | 使う場面 |
|------|--------|----------|
| 短い文＋Enter | `amegafuru` の後に Enter | 流した文節（`flush`）と Enter の区切り（`boundary`） |
| 選び直し | `kyouha` を打ち、`Ctrl+J` を 2 回押してから `Ctrl+K`（1 回目の `Ctrl+J` は候補窓を先頭の候補で開くだけで、2 回目で 2 番目の候補に移る。1 回だけで `Ctrl+K` を押すと先頭の候補のままなので選び直しになりません） | 選び直し（`reselect`） |
| 編集モード | config.txt に `edit = on` を書く。`amegafuru.` の後に `Ctrl+J` と BackSpace、続けて `Enter`（編集モードを抜ける）。もう一度 `amegafuru.` の後に `Ctrl+J`・BackSpace・`Esc`・`Esc` | 編集モードの出入り（`edit`） |
| 英単語＋Space | `kyouhatest` の後に Space | 英語の語は文字数だけ（`flush` の `surface`・`keys` が null） |
| 流した直後の BackSpace | `amegafuru` の後に Enter、続けて BackSpace を 2 回 | 素通りの BackSpace（`backspace`、内容なし） |

### 記録の確認（GNOME Text Editor）

記録する場面です。Hyprland のネイティブ Wayland の GNOME Text Editor（text-input-v3。作者の機ではアプリ名 `org.gnome.TextEditor`）で打ちます。

1. **打つ前**: 上の「置き場の見方」の行で、置き場の権限（`ls -ld`）と今日のファイルの行数（`wc -l`）を見て、記録欄に書きます（ないときは「なし」）。
2. **起動の行**: `GTK_IM_MODULE` と `QT_IM_MODULE` を外して起動します。

   ```sh
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor
   # 入っていなければ:
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE nix shell nixpkgs#gnome-text-editor -c gnome-text-editor
   ```

3. **打つ**: 上の表の文を、短い文＋Enter（日本語の暗黙確定）・選び直し・編集モード・英単語＋Space・流した直後の BackSpace の順に打ちます。選び直しは、`Ctrl+J` を 2 回（1 回目で候補窓が先頭の候補で開き、2 回目で 2 番目の候補に移る）押してから `Ctrl+K` です。
4. **見えるはずのもの**（success）:
   - 置き場が 0700（`drwx------`）、今日の地方時の日付の `YYYY-MM-DD.jsonl` が 0600 である（`stat -c '%a %n'` で `700` と `600`）。置き場がなかったときは、最初に流した文節で作られる。
   - 種類ごとの行数（`jq -r .kind | sort | uniq -c`）に、`boundary`・`flush`・`reselect`・`edit`・`backspace` がそれぞれ 1 以上ある。
   - 英単語の `flush` 行は `surface` と `keys` が `null` で、`chars` が文字数（`test ` なら 5）だけ残る。
   - 打っている間、preedit に残っている打鍵はまだ書かれず、流れた文節と区切りの行だけが増える（loading）。英単語は流すまで何も書かれない。
5. **error の場面（任意）**: 置き場を `chmod 755` にして 1 文を打つと、行数が増えず、`fcitx5 -rd` の端末に `fluentim: 入力ログ:` で始まる警告が 1 回だけ出る（打った内容を含まない）。見たら `chmod 700` に戻します。戻すと次の事象から書き込みが再開します。警告は fcitx5 の 1 回の起動の間に 1 回だけで、2 回目からは出ません。
6. **リポジトリ**: fluentim の checkout で、次の行に `.jsonl` が増えていないことを見ます（ログはリポジトリの中にできない）。

   ```sh
   git -C <fluentim の checkout> status --porcelain --ignored | grep -c '\.jsonl$'
   ```

7. 結果（権限・行数の差・種類ごとの件数）を記録欄の書式「### YYYY-MM-DD 入力ログ <場面>」（`<場面>` は `記録する GNOME Text Editor`）で残します。GNOME Text Editor が繋がらない・機にないときは、その旨と観察を書きます（黙って省きません。最終レビューで `NEEDS-USER` として裁定します）。

### 記録しない場面

パスワード欄・除外リストの端末・XIM のアプリで打っても、今日のファイルの行数も大きさも更新時刻も変わらないことを見ます。各場面で、打つ前と打った後に `wc -l < "$F"` と `stat -c '%s %Y' "$F"` をとります（打った後は、念のため別の窓にフォーカスを移さずにとります。フォーカスを記録する欄へ移すとその欄の区切りが書かれます）。

1. **Firefox のパスワード欄**（`Password` の欄）: パスワード欄だけのページを一時ディレクトリに作って `file://` で開き、欄をクリックして「短い文＋Enter」を打ちます。fcitx5 はパスワード欄で入力メソッドを切り替えることがあり、そのときは英字がそのまま入ります。どちらでも、ログの行数と大きさが変わらないことを見ます。Firefox はコマンドラインから渡したトップレベルの `data:` の HTML を開かないので、手元のファイルにします。ページは一時ディレクトリにだけ作り、リポジトリには置きません。

   ```sh
   d="$(mktemp -d)"; printf '%s\n' '<!doctype html><meta charset="utf-8"><title>pw</title><input type="password" size="40" autofocus>' > "$d/password.html"
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 firefox --new-instance --profile "$(mktemp -d)" "file://$d/password.html"
   # 入っていなければ:
   setsid -f env -u GTK_IM_MODULE -u QT_IM_MODULE MOZ_ENABLE_WAYLAND=1 nix shell nixpkgs#firefox -c firefox --new-instance --profile "$(mktemp -d)" "file://$d/password.html"
   ```

2. **除外リストの端末**（Alacritty。作者の機ではアプリ名 `Alacritty`）: シェルの行で「短い文＋Enter」を打ちます（シェルがコマンドとして読むので、Enter の前に `Ctrl+U` で行を消してもかまいません）。

   ```sh
   setsid -f alacritty
   # 入っていなければ:
   setsid -f nix shell nixpkgs#alacritty -c alacritty
   ```

3. **XIM の xterm**: 「XIM」の節と同じ行で起動し、「短い文＋Enter」を打ちます。xterm は除外リストにも入っているので、XIM と除外リストの両方で記録しない場面です。

   ```sh
   setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 xterm -fa 'Noto Sans Mono CJK JP' -fs 12
   # 入っていなければ:
   setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12
   ```

   on-the-spot を試すとき（「XIM」の節の任意の手順で `UseOnTheSpot=True` にしたとき）は次の行です。

   ```sh
   setsid -f env XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 nix shell nixpkgs#xterm -c xterm -fa 'Noto Sans Mono CJK JP' -fs 12 -xrm 'XTerm*preeditType: OnTheSpot'
   ```

4. **見えるはずのもの**: どの場面でも、打つ前と後で今日のファイルの行数・大きさ・更新時刻が変わらず、置き場に新しいファイルが増えない。リポジトリに `.jsonl` が増えない（上の 6. の行）。
5. **D-Bus の自動確認で確かめる場面**: アプリ名の分からない場面（空のアプリ名）・`Sensitive` だけの欄・`Disable` の欄・打っている途中で欄の種類が変わる場面（普通の欄からパスワード欄へ、また普通の欄へ）は、作者の機のアプリでは作りにくいので、「機械で確かめる部分」の `run-dbus-harness.sh` の入力ログの場面で確かめます。手で見る場面は上の 1.〜3. です。
6. 結果を場面ごとに記録欄の書式「### YYYY-MM-DD 入力ログ <場面>」（`<場面>` は `記録しない Firefox のパスワード欄`・`記録しない Alacritty`・`記録しない XIM xterm`）で残します。行数か大きさが 1 つでも増えたら `ng` です。アプリが機にない・繋がらないときは、その旨と観察を書きます。

### config.txt の log

`log = off` で記録が止まり、既存のログが消えも変わりもしないことを見ます。GNOME Text Editor（上の起動の行）で打ちます。

1. **打つ前**: 今日のファイルの `wc -l < "$F"` と `stat -c '%s %Y %a' "$F"`（大きさ・更新時刻・権限）を記録欄に書きます。
2. **止める**: config.txt（`${XDG_CONFIG_HOME:-$HOME/.config}/fluentim/config.txt`）に `log = off` を書いて保存し、GNOME Text Editor で 1 キー押します。`fcitx5 -rd` の端末に、`log = off` を含む設定の 1 行（`fluentim: config: … log = off, …`）が出ることを見ます。再読込は保存の後の次のキーで起き、そのキーから新しい値で決まります。保存してからそのキーまでの間も、どの欄の事象も書きません。
3. **打つ**: 「短い文＋Enter」と「流した直後の BackSpace」を打ち、別の窓へフォーカスを移して戻ります。1. の値（行数・大きさ・更新時刻・権限）がどれも変わらないことを見ます。置き場の前の日のファイルも消えず変わりません（`ls -l "$L"` を前後で比べる）。
4. **戻す**: `log = on` に戻して保存し、1 キー押してから「短い文＋Enter」を打ちます。同じ日のファイルに追記が続き（行数と大きさが増え、前の行はそのまま）、権限が 600 のままであることを見ます。`log = false` を書くと同じに止まり、`log = true` で同じに戻ることも見ます。
5. **不正な値**: `log = maybe` を書いて保存し、1 キー押します。fcitx5 のログに `config.txt:` と `log` を含む警告が 1 行出て（例 `fluentim: config.txt:1: key "log" の値が不正なので既定値 off にしました: on・off・true・false のどれかでなければなりません（"maybe"）`。打った内容は出ません）、既定の `log = off` として記録が止まることを見ます。
6. **除外リストの見え方**: `log_exclude = signal` を書いて保存し、1 キー押します。設定の 1 行の `log_exclude = …` に、既定の除外リスト（`foot,footclient,…,proton-pass`）の後ろに `signal` が足された全体がカンマ区切りで出ることを見ます。既定の名前は消せません。
7. 結果（書いた値・行数と大きさと更新時刻と権限の前後・警告の有無）を記録欄の書式「### YYYY-MM-DD 入力ログ <場面>」（`<場面>` は `config.txt`）で残します。終わったら config.txt を元に戻します。

## 学習

fluentim が確定した結果を手元の置き場（`$XDG_STATE_HOME/fluentim/learn/`、既定 `~/.local/state/fluentim/learn/`）にだけ覚えて次の変換に使い、`learn = off` で止まり、記録しない場面では覚えず、置き場を消すと忘れることを、作者が導入済みの fluentim で手で見て確かめます。学習は手元の PC の中だけで行い、外へは何も送りません。覚えること・覚えない場面・消し方は[学習](learning.md)にあります。

- **覚えた中身は記録欄に貼りません**: リポジトリは公開です。記録欄に書くのは、件数・権限・行数と大きさと更新時刻の差と、下の中立の文で見えた候補の順だけです。`history.tsv`・`input-history.tsv` の行は、記録欄にも返答にも貼りません。
- **前提**: 「入力ログ」の節と同じに `fcitx5 -rd` を端末で動かし、入力メソッドを `fluentim` にしておきます。config.txt に `learn` の行がなければ学習は有効です（既定 `learn = on`）。始める前に置き場を消して空の状態から始めるときは、下の 5. の行を先に使います。
- **置き場の見方**: 置き場を見る端末をもう 1 つ開き、次の行で見ます。どの行も覚えた中身を出しません。

  ```sh
  D="${XDG_STATE_HOME:-$HOME/.local/state}/fluentim/learn"
  ls -ld "$D"                                     # 置き場（drwx------ なら 0700）
  stat -c '%a %s %Y %n' "$D"/*.tsv                # 権限（600）・大きさ・更新時刻
  wc -l < "$D/history.tsv"                        # 確定の履歴の行数
  ```

- **書き込みの時機**: 確定が 3 秒止まったときと、打ち続けているときは 1 分ごとに書きます。打った後は 3 秒以上待ってから置き場を見ます。fcitx5 は fluentim を読み込むときに 1 回だけ読み、`fcitx5 -rd` の端末に件数だけの行（例 `fluentim: 学習: 確定の履歴 12 件、入力履歴 30 件`）が出ます。打った内容は出ません。

### 学習の確認（GNOME Text Editor）

「入力ログ」の「記録の確認」と同じ起動の行で GNOME Text Editor を開いて打ちます。打つのは中立の文 `kyouha`（今日は）だけです。

1. **選んで確定する**: `kyouha` を打ち、`Ctrl+J` を 2 回（1 回目で候補窓が先頭の候補で開き、2 回目で 2 番目の候補に移る）押してから `Ctrl+K` で確定します。選んだ表記を記録欄に書きます（覚える強さは強い方）。
2. **置き場ができる**: 3 秒以上待ってから「置き場の見方」の行で見ます。置き場が 0700（`drwx------`）、`history.tsv` が 0600 で、行数が 1 以上であることを見ます（置き場がなかったときは、ここで作られる）。
3. **次から寄る**: Enter で区切ってから、もう一度 `kyouha` を打ち、`Ctrl+J` を 1 回押して候補窓を開きます。1. で選んだ表記が前より上（多くは 1 番目）に出ることを見ます。候補の順を記録欄に書きます。`Esc` で候補窓を閉じ、Enter で確定します。
4. **`learn = off` で止まる**: config.txt に `learn = off` を書いて保存し、1 キー押します。`fcitx5 -rd` の端末の設定の 1 行に `learn = off` が出ることを見ます。`kyouha` を打って `Ctrl+J` を押し、1. で選んだ表記が学習の前の順に戻ることを見ます（覚えたものを使わない）。1. と同じに別の候補を選んで確定し、3 秒以上待って、`history.tsv` の大きさと更新時刻が変わらないことを見ます（覚えない）。`learn = on` に戻して保存し、1 キー押すと、3. の順に戻ることを見ます（覚えたものは残っている）。
5. **消すと忘れる**: fcitx5 を止めてから置き場ごと消し、fcitx5 を起動し直します（fcitx5 が動いている間に消すと、メモリに残っている分が次の保存で書き戻されます）。

   ```sh
   pkill -x fcitx5
   rm -r "${XDG_STATE_HOME:-$HOME/.local/state}/fluentim/learn"
   # 「入力ログ」の節の前提の行で fcitx5 -rd を起動し直す
   ```

   `kyouha` を打って `Ctrl+J` を押し、候補の順が学習の前に戻ることを見ます。
6. 結果を記録欄の書式「### YYYY-MM-DD 学習」で残します。

### 学習しない場面

除外リストの端末（Alacritty。「入力ログ」の「記録しない場面」の 2. と同じ起動の行）で、学習しないことを見ます。

1. **打つ前**: `stat -c '%a %s %Y %n' "$D"/*.tsv` の値を記録欄に書きます。
2. **打つ**: シェルの行で `kyouha` を打ち、上の 1. と同じに別の候補を選んで確定します（Enter の前に `Ctrl+U` で行を消してもかまいません）。
3. **見えるはずのもの**: 3 秒以上待っても、`history.tsv` と `input-history.tsv` の大きさと更新時刻が変わらない。GNOME Text Editor に戻って `kyouha` を打っても、Alacritty で選んだ表記が上に寄らない。
4. 結果を同じ書式「### YYYY-MM-DD 学習」の「学習しない場面」の行に書きます。パスワード欄・XIM のアプリ・アプリ名の分からない場面の扱いは入力ログと同じで、[学習](learning.md)の「覚えない場面」にあります。

## 機械で確かめる部分

devShell の中で動かします。D-Bus の確認は、私的な D-Bus と私的な fcitx5 だけを使います。作者のデスクトップの fcitx5 と設定には触れません。Wayland と X11 の表示も要りません。

```sh
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"
CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml
CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"
```

私的な D-Bus の設定ファイルは、devShell が環境変数 `FLUENTIM_TEST_DBUS_CONFIG` に入れ、`run-dbus-harness.sh` がそれを読みます（M009 で前の名前から改名しました。使い方は同じです）。

`run-dbus-harness.sh` は、作った addon を私的な fcitx5 に読み込ませ、`ProcessKeyEvent` で打鍵を送ります。届いた `CommitString` と `UpdateFormattedPreedit` を見て、次を確かめます。

- fcitx5 のログに `fluentim: mitsume-v1-nano loaded from $out/share/fluentim/mitsume-v1-nano (threads: <数>; english.dat: yes)` がちょうど 1 行あり、zenz のモデルと `system.dict` の行がない。
- preedit が空のときの Space・Return・BackSpace を食べない。
- 短い文では何も流れない。preedit に「〔 〕」のほかの印の文字がなく、全区間に下線がつく。
- `.` の後の打鍵で、「。」で終わる確定文字列が届き、新しい preedit が残る。
- preedit があるときの Return は、確定文字列が届いたうえで食べられない。
- `n` だけを打って `FocusOut` すると「ん」、`k` だけを打って `FocusOut` すると `k` が届く。
- config.txt の場面。私的な fcitx5 の `XDG_CONFIG_HOME` は一時ディレクトリで、作者の `~/.config` には触れません。書き換えのたびに mtime を明示的に進めます。
  - config.txt がないとき、ログに既定値の 1 行が出る。
  - `hold = 1` を書くと、同じ打鍵列で既定値より早く流れる。さらに `stable_k = 50` を書くと、`stable_k = 1` より流れが遅れる。
  - 知らない key と `hold = 9` で、ログに 1 行ずつ出て、IME が動き続ける。
  - preedit が空でないときに書き換えても、次の打鍵で preedit が流れず消えない。
  - 前の版の `converter = sweet` と zenz のモデルの key を書くと、ログに key ごとに 1 行ずつ（ほかの警告はなし）出て、効いている値の 1 行が既定値のままで、何も読み込まず、打鍵が失われず Enter でローマ字のない文字列が確定する（ラベル `removed keys:`）。
- 候補窓の場面。候補窓は入力の文脈の `UpdateClientSideUI` の信号（候補・選んでいる位置・auxDown）で受けます。私的な fcitx5 は `classicui` を外して動かし、文脈は `CLIENT_SIDE_INPUT_PANEL` の能力を立てています。
  - preedit が空のとき、Ctrl+J・変換・Ctrl+K・Esc・左右上下の矢印・Home・End・Tab を食べず、何も確定しない。
  - 一文を打って Ctrl+J を押すと食べられ、`UpdateClientSideUI` が届き、候補が 1 つ以上・最初の候補を選んでいる・auxDown が空でない・HighLight の区間がちょうど 1 つで先頭・カーソルが 0。
  - もう一度 Ctrl+J を押すと、選んでいる位置が進む。
  - Esc で preedit が Ctrl+J の前と同じに戻り、候補が消える。
  - 候補表示中の Ctrl+K で確定文字列が届く。候補表示中の Enter で全部が確定して Return が食べられない。preedit があるときの左矢印で全部が確定して食べられない。
  - Mitsume では、Ctrl+J の後の左矢印で先頭の範囲が読み 1 文字縮み、右矢印で 1 文字伸びる（auxDown の読みが短く・長くなり、候補が作り直され、選択が最初の候補に戻る。ラベル `candidate range: Left`・`candidate range: Right`）。巡回で範囲が 2 通り以上になる確認は、sweet の経路とともに M008 で消しました。
- 編集モードと強制確定の場面。合否はモデルの出力に依らない形（食べられたか・確定文字列が届いたか・カーソルの位置・ローマ字の区間）だけで見ます。
  - 「。」で終わる一文の後の BackSpace は食べられ、preedit の末尾だけが ASCII のローマ字になり（fcitx5 は同じ書式の隣り合う区間を 1 つにして送るので、区間でなく文字で見ます）、その前に英字も記号もなく、カーソルが末尾にある。何も確定しない。
  - 編集モードの左矢印は食べられ、カーソルが 1 打鍵分（1 バイト）前に動く。Esc は食べられ、BackSpace の前の preedit に戻り、何も確定しない。
  - 編集モードの Enter は食べられ、何も確定しない。Ctrl+J は食べられ、候補が 1 つ以上出て、先頭の区間だけが HighLight になる。
  - 編集モードで左矢印を押し続けると、先頭を越えたときだけ食べられず、全部が確定して preedit が空になる。
  - 普段の入力中の Ctrl+K は食べられ、確定文字列が届き、preedit が残る。preedit があるときの Home・End・Tab・Esc は食べられず、全部が確定する。
- 読点の設定の場面。
  - `comma = period` を書くと、効いている値の 1 行に `punct = attach, comma = period,` が出て、`kyouha,` の後の次の打鍵で「、」で終わる確定文字列が届き、新しい preedit が残る。
  - `comma = attach` を書くと、同じ打鍵で「、」までの確定は届かない。
  - `comma = both` を書くと、ログに `config.txt:1:` と `comma` を含む行がちょうど 1 行出て、効いている値の 1 行が `comma = attach,` になる。
- 保留の表示の場面（`pending display:` で始まる行）。合否は「〔 〕」と確定文字列の関係だけで見て、どの文節が保留になるかはモデルに依るので、試した文と見えた preedit は `finding:` に出ます。
  - 「確認に使う文」の「保留の表示」（`kouseiwotanomu`）などの文を順に打ち、「〔 〕」の中に判定の表記（ひらがなでない字）がある preedit が出る。「〔」と「〕」は対になり入れ子にならず、どの区間も下線だけで HighLight がない。
  - その Enter は食べられず、届いた確定文字列が preedit から「〔」「〕」を除いたものと同じで、「〔」「〕」を含まず、preedit が空になる。
  - 書式の検査は「〔 〕」を印として扱わず、ほかの印はこれまでどおり拒む。
- 長い文の場面。`stable_k = 50` を書いて自動の流れを止め、句点まで延びる長い文を打つと、すべての打鍵が食べられ、打鍵のたびに preedit が出ていて、句点までに何も確定しない。preedit は「。」で終わり英字がなく、Return で届く確定文字列がその preedit と同じ（全部が出ていた）。
- 英日の判別の場面。合否はモデルの出力に依らない形（確定文字列の末尾・半角の空白・preedit が空か残るか・英字が失われないか）だけで見ます。英字の大文字は Shift を付けて送ります。
  - `kyouha` を打って判定を待ってから `test`、と `kyouhatest` を一続きに打ったものの 2 通りで、Space の前は何も確定せず、Space は食べられ、確定文字列が `test ` で終わり、その前に英字のない左の読み（日本語）が流れていて、preedit が空。
  - `KeyBoard` ＋Space で、確定文字列が `KeyBoard ` で終わり、preedit が空。
  - `kyouhatest.` の後の `a` で、確定文字列が `test。` で終わる（空白なし）。`kyouhatest` の後の Enter は食べられず、確定文字列が `test` で終わり（空白なし）、preedit が空。
  - `made` ＋Space で、Space は食べられ、確定文字列は増えず、preedit は（「〔」「〕」を除いて）`made` か英字のない表記で始まり全角の空白で終わる。右の文脈 `ikimasu` と Enter で全部が流れ、確定文字列が `made ` で始まるか、英字がなく全角の空白を含む（打鍵の英字が英字か仮名で残る）。保留中の表記と流れた表記（英字か仮名か）は `finding:` に出ます。
  - `Made` で `Ctrl+J` を押すと、候補に打鍵のとおりの `Made` がある。
- 入力ログの場面。私的な fcitx5 の `XDG_STATE_HOME` と `HOME` は一時ディレクトリで、ログ置き場がその下にあることを最初に確かめます。作者の `~/.local/state/fluentim/log` には触れません。
  - 記録する: 打鍵・Enter・選び直し・preedit が空のときの BackSpace で、置き場が 0700、日ごとのファイルが 0600 で、`boundary`・`flush`・`reselect`・`backspace` の行ができ、どの行も `v`・`t`・`ctx`・`kind` を持ち、流した文節をつないだものが確定文字列と同じ。
  - preedit が空のときのフォーカスの移動: `focus` の区切りが 1 行だけ書かれ、何も流れない。
  - 記録しない capability とアプリ名: `Password` だけ・`Sensitive` だけ・`Terminal`・`Disable` の欄、除外リストのアプリ（`kitty` など）、アプリ名の分からない場面で打っても、置き場のファイルが増えず大きくならない。`log_unknown_apps = on` ではアプリ名の分からない場面も記録する。
  - 欄の種類が途中で変わる: 打っている途中でパスワード欄に変わると何も書かれず、普通の欄に戻ると `gate` の区切りが先に書かれ、戻った後に打った分だけが書かれる。
  - `log = off`: 次のキーから記録が止まり、置き場のファイルの名前・中身・大きさ・更新時刻・権限が変わらない。`log = on` に戻すと同じ日のファイルに追記され、前の中身が残る。
  - IME がオフ: 文字も Ctrl 付きのキーも記録されず、`ime_off` の区切りだけが書かれる。
  - 英単語＋Space: 英語の文節が 1 行で、`surface`・`reading`・`keys` が null、`chars` だけが残る。
- 書式の検査（最後の 1 回）は、上の編集モード・強制確定・読点・長い文・英日の判別の場面の preedit の更新も対象にします。

長い文で自動で流れた回数と、打鍵から preedit の更新が止まるまでの時間、候補の数と巡回で見えた範囲の数、編集モードで先頭まで食べられた左矢印の数、Ctrl+K で確定した文字数、長い文の文字数とバイト数は、合否にせず `finding:` の行に出ます。

**機械の確認は、手で見る確認の代わりになりません**。D-Bus の確認は私的な fcitx5 の D-Bus の口だけを通り、Wayland（text-input-v3・text-input-v1）・IM モジュール・XIM の経路も、アプリが下線や強調をどう描くかも通りません。人が見て確かめる項目は、上の「導入」の 2.〜4.、「入力ログ」の 3 つの小節、経路ごとの 4 つの節「text-input-v3（GTK4・Qt 6・Firefox）」「text-input-v1（Chromium）」「IM モジュール」「XIM」、「config.txt」の「作者が導入済みの fluentim で確かめる手順」、「候補窓」の 2.〜6. 、「英日の判別」の 2 つの小節です。英日の判別の D-Bus の場面と単体テストの合格も、英日の判別の記録欄の記録の代わりになりません。入力ログの D-Bus の場面と単体テストの合格も、入力ログの記録欄の記録（「入力ログ」の 3 つの小節）の代わりになりません。

## よくある失敗

| 見え方 | 原因と対処 |
|--------|------------|
| 入力メソッドの一覧に `fluentim` がない | fcitx5 が addon を見つけていません。NixOS では `i18n.inputMethod.fcitx5.addons` に入れてから `nixos-rebuild switch` し、ログインし直します。`nix profile` では `FCITX_ADDON_DIRS`・`XDG_DATA_DIRS` を fcitx5 の起動環境に足します。 |
| ログに `Could not locate library fluentim.so` が出る | `nix profile` で入れた fluentim を fcitx5 が見つけていません。`FCITX_ADDON_DIRS` に `$HOME/.nix-profile/lib/fcitx5` を含めて fcitx5 を起動します（「導入」の 3.）。 |
| 端末から起動したアプリがすぐ消える | 末尾の `&` で後ろに回したアプリは、端末や一度きりのシェルが終わると殺されます。`setsid -f env … ` の形の起動の行を使います。 |
| xterm で IM がまったく効かない | fcitx5 の既定（`UseOnTheSpot` がオフ）のまま `-xrm 'XTerm*preeditType: OnTheSpot'` を付けています。外して既定の over-the-spot で起動します（「XIM」の節）。 |
| 打った英字がそのまま入る（ログに `fluentim: mitsume-v1-nano not found`） | Mitsume のモデルと辞書が見つかっていません。`$out/share/fluentim/mitsume-v1-nano/` を確かめます。試しに別の場所のものを使うときは、`FLUENTIM_MITSUME`（ディレクトリ）で指定できます。 |
| X11 のアプリで英字が直接入る | XIM の経路が使えていません。`XMODIFIERS=@im=fcitx` を付けて起動したか、fcitx5 の `xim` addon が有効かを確かめます。GTK のアプリでは `GDK_BACKEND=x11` を忘れると、ネイティブ Wayland で動いてしまいます。 |
| Hyprland で preedit が見えない | アプリが text-input-v3 を使っていません。`GTK_IM_MODULE`・`QT_IM_MODULE` を外して起動します。繋がった方式は「text-input-v3（GTK4・Qt 6・Firefox）」の `tiproto` で確かめます。 |
| Chromium で日本語が入らない | Wayland の IME が有効になっていません。`--ozone-platform=wayland --enable-wayland-ime --wayland-text-input-version=1` を付けて起動したかを `chrome://version` で確かめます。 |
| preedit に下線が出ない | Hyprland の input-method-v2 では下線が届かないことがあります（既知の制約）。状態は「〔 〕」と表記で見ます。 |
| 判定が遅く、「〔 〕」の中がひらがなのまま続く | 判定は作業スレッドで動くので、打鍵は止まりません。`fcitx5 -rd` のログで、ほかの重い処理と重なっていないかを見ます。時間は記録欄に所見として書きます。 |
| `run-dbus-harness.sh` が `fcitx5 did not start` で止まる | devShell の外で動かしています。`nix develop -c` を付けます。 |

## 記録欄

確認のたびに、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ | 例 GNOME Text Editor 47.x（Wayland）、xterm 39x（X11）（経路ごとの結果は下の経路ごとの書式に書く） |
| 導入 | NixOS の設定 / nix profile、初回の nix build の時間 |
| ログの行 | `fluentim: mitsume-v1-nano loaded from ...` の写し |
| 気づいた点 | |
```

経路ごとの確認（「text-input-v3（GTK4・Qt 6・Firefox）」「text-input-v1（Chromium）」「IM モジュール」「XIM」）は、経路とアプリごとに下の書式の表を 1 つ足します。見出しの `<経路>` は `text-input-v3`・`text-input-v1`・`IM モジュール`・`XIM` のどれかです。各行は `ok`・`ng`・`機にない`・`繋がらない`・`描かれない` のどれかと、必要なら観察を書きます。`ok` 以外の行と、表を足せなかった経路・アプリは、最終レビューで `NEEDS-USER` として裁定します。

```markdown
### YYYY-MM-DD <経路> <アプリ名>

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ名と版 | 例 GNOME Text Editor 47.x、KWrite 24.x（Qt 6.x）、Firefox 13x、Chromium 13x、mousepad 0.6.x、xterm 39x |
| 起動の行 | 実際に使った行の写し |
| 繋がった方式 | text-input-v3: `tiproto` の出力 / text-input-v1: 下の `text-input-v1 の繋がりの証拠` の行 / IM モジュール: 本文の中に描かれたか / XIM: `UseOnTheSpot` の値と見え方（既定は over-the-spot。ほかに on-the-spot・root） |
| text-input-v1 の繋がりの証拠（text-input-v1 では必須。ほかの経路は 対象外） | `chrome://version` の「コマンドライン」の行のそのままの写し: ／ プロトコルの名前の出力（`sort -u "$out"`）のそのままの写し（`zwp_text_input_manager_v1` が出たか）: 。この行が埋まっていない Chromium の結果は text-input-v1 の経路の証拠になりません |
| 1. preedit が空のときの各キー | ok / ng |
| 2. 普段の入力（決定済みは囲みなし、保留中と未判定は確定時の表記で「〔 〕」の中、Enter で「〔 〕」を除いた表記が本文に入る、下線、「〔 〕」のほかの印も色もない） | ok / ng |
| 2. で「保留の表示」に見えた preedit | 例 `〔構成を頼む〕`（見えたものの写し） |
| 下線が描かれたか（区間ごとに切れて見えるか） | 描かれた / 描かれない（観察） |
| 3. 候補表示中（候補窓に範囲と候補、先頭だけ強調、巡回と折り返し、左右の矢印で区切りが変わる） | ok / ng |
| 最初の Ctrl+J で候補窓が先頭の文節の下に出たか（ちらつきは所見） | ok / ng / 対象外（観察） |
| 先頭の強調が描かれたか | 描かれた / 描かれない（観察） |
| 4. 範囲の伸縮と端、Esc の戻し、文字・数字・Space で選んでいる候補が本文に流れ打った文字が preedit の末尾に入る、候補表示中から入った編集モードの Esc で候補表示中に戻る | ok / ng |
| 5. 強制確定（候補表示中の Ctrl+K・下矢印・Enter、普段の入力中の Ctrl+K） | ok / ng |
| 6. 編集モード（末尾の文節だけローマ字、カーソルの移動と隣の文節、挿入と BackSpace、Enter・Esc・Ctrl+J、先頭と末尾を越える） | ok / ng |
| 7. 移動キー・クリック・フォーカス移動で全部流れる | ok / ng |
| 8. 句点まで延びる長い文が preedit に全部出る（自動で流れた回数は所見） | ok / ng |
| 変換キー（Henkan）が Ctrl+J と同じに動く | ok（手で見た）/ ng / 日本語キーボードがないので機械の確認で認める（`crates/fcitx5/tests/keysym.rs` と D-Bus の確認の Henkan 0xFF23 の結果） |
| IM モジュールだけ: 決定済みと保留中を「〔 〕」と下線で見分けられ、色で区別されていない | ok / ng / 対象外 |
| XIM だけ: フォーカス移動（末尾 `n` → ん、末尾 `k` → k） | ok / ng / 対象外 |
| 気づいた点 | |
```

config.txt の確認（「config.txt」の「作者が導入済みの fluentim で確かめる手順」）は、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD config.txt

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| アプリ | 例 GNOME Text Editor 47.x（Wayland） |
| config.txt がないときのログの行 | `fluentim: config: ...` の写し |
| 既定値での一文（流れた文の写し、流れた回数） | |
| `hold = 1`（書いた値と流れ方の違い） | |
| `stable_k = 3`（書いた値と流れ方の違い） | |
| `punct = count` / `punct = attach`（「今日は、」の「、」の残り方） | |
| `comma = period` / `comma = attach` / `comma = both`（次の文字で「、」まで流れるか、ログの行の写し） | |
| 打っている途中の書き換え（preedit が流れず消えないか） | ok / ng |
| 前の版の `converter = sweet`（無視した 1 行の写し、入力が止まらないか） | |
| `foo = 1`・`hold = 9`（ログの行の写し、IME が動き続けるか） | |
| 気づいた点 | |
```

候補窓の確認（「候補窓」の 2.〜6.）は、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD 候補窓

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| アプリ | 例 GNOME Text Editor 47.x（Wayland） |
| 選んでいる候補の行に classicui の強調が付き、巡回で移るか | ok / ng |
| 最初の Ctrl+J で候補窓が先頭の文節の下に出たか | ok / ng |
| 範囲の欄（`setAuxDown` に範囲の読みが出たか、左右で作り直されたか） | ok / ng |
| 左右の矢印で区切りを変えた例の有無（範囲の欄が縮む・伸びたか） | あり / なし |
| 番号のラベルが出ないこと・クリックで選ぶだけで流れないこと | ok / ng |
| fluentim 独自の窓が出ないこと・check-privacy の窓の 2 行 | ok / ng |
| 気づいた点 | |
```

英日の判別の確認（「英日の判別」の 2 つの小節）は、経路とアプリごとに下の書式の表を 1 つ足します。見出しの `<経路>` は `text-input-v3` か `IM モジュール`、`<アプリ名>` は `GNOME Text Editor` か `mousepad` です。`ok` 以外の行と、表を足せなかった経路は、最終レビューで `NEEDS-USER` として裁定します。この表が英日の判別（text-input-v3・IM モジュール）の証拠です。

```markdown
### YYYY-MM-DD 英日の判別 <経路> <アプリ名>

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ名と版 | 例 GNOME Text Editor 47.x、mousepad 0.6.x |
| 起動の行 | 実際に使った行の写し（最終レビューの前に 1 回走らせたもの） |
| 繋がった方式 | text-input-v3: `tiproto` の出力 / IM モジュール: 本文の中に描かれたか |
| 日本語の途中の英単語＋Space（左が先に流れ、`test ` が入り、preedit が空） | ok / ng |
| 日本語の後で間を置いた英単語＋Space | ok / ng |
| 大文字を含む英単語（`KeyBoard ` が入る） | ok / ng |
| 大文字で始めたローマ字（「MサイズのTシャツ」、`Kyou` が英字） | ok / ng |
| 日本語の後の Space（全角の空白が preedit に入る） | ok / ng |
| 句点の直前の英単語・Enter の直前の英単語（空白なし） | ok / ng |
| 両方に読める語＋Space で保留（Space の時点で何も流れない） | ok / ng |
| 保留中に見えた表記 | 例 `made`・まで・迄（判定の 1 番目の表記の写し） |
| 右の文脈が日本語のときに流れた表記 | 英字 / 仮名（流れた文字列の写し） |
| 右の文脈が英語のときに流れた表記 | 英字 / 仮名（流れた文字列の写し） |
| 流れた後に書き換わらない | ok / ng |
| 保留中の Ctrl+J（英語の綴りと仮名の候補が並ぶ） | ok / ng |
| 本文に入った英字の部分 | 英字の部分だけの写し（例 `test `・`KeyBoard `） |
| 打鍵の英字が失われない | ok / ng |
| 気づいた点 | |
```

入力ログの確認（「入力ログ」の 3 つの小節）は、場面ごとに下の書式の表を 1 つ足します。見出しの `<場面>` は `記録する GNOME Text Editor`・`記録しない Firefox のパスワード欄`・`記録しない Alacritty`・`記録しない XIM xterm`・`config.txt` のどれかです。**ログの行の中身・打った文字列・流した表記は貼りません**（リポジトリは公開です。件数・権限・行数と大きさと更新時刻の差だけを書きます）。下の起動の行は、作者が最終レビューの前に自分の機で 1 回走らせ、実際に使った行を残します。`ok` 以外の行と、表を足せなかった場面は、最終レビューで `NEEDS-USER` として裁定します。この表が入力ログ（記録する・記録しない・config.txt）の証拠で、D-Bus の確認と単体テストの合格はこの代わりになりません。

```markdown
### YYYY-MM-DD 入力ログ <場面>

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ名と版 | 例 GNOME Text Editor 47.x、Firefox 13x、Alacritty 0.1x、xterm 39x |
| 起動の行 | 実際に使った行の写し（最終レビューの前に 1 回走らせたもの） |
| 繋がった方式 | text-input-v3 / XIM（over-the-spot など） / 入力メソッドが切り替わった（英字がそのまま入った） |
| 場面 | 記録する / 記録しない（理由: パスワード欄・除外リスト・XIM） / config.txt（書いた値） |
| 結果 | ok / ng |
| 置き場とファイルの権限 | `stat -c '%a %n'` の数字だけ（例 700・600） |
| 打つ前の行数・大きさ・更新時刻 | `wc -l`・`stat -c '%s %Y'` の数字 |
| 打った後の行数・大きさ・更新時刻 | 同じ（記録しない場面と `log = off` では前と同じはず） |
| 種類ごとの件数（記録する場面） | `boundary` n / `flush` n / `reselect` n / `edit` n / `backspace` n（件数だけ） |
| 英単語の `flush` 行の `surface`・`keys` が null か（記録する場面） | ok / ng / 対象外 |
| 警告の有無（config.txt・権限） | 出た（`fluentim: 入力ログ:` か `config.txt:` の行が出た回数だけ。打った内容が含まれていないか） / 出ない |
| リポジトリに `.jsonl` が増えない | ok / ng |
| 気づいた点 | （ログの中身・打った文字列は書かない） |
```

学習の確認（「学習」の 2 つの小節）は、下の書式の表を 1 つ足します。**覚えた中身（`history.tsv`・`input-history.tsv` の行）は貼りません**（リポジトリは公開です）。`ok` 以外の行と、表を足せなかった小節は、最終レビューで `NEEDS-USER` として裁定します。

```markdown
### YYYY-MM-DD 学習

| 項目 | 内容 |
|------|------|
| fluentim の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ名と版 | 例 GNOME Text Editor 47.x、Alacritty 0.1x |
| 起動時のログの行 | `fluentim: 学習:` の行の写し（件数だけ） |
| 1. 選んで確定した表記 | 中立の文 `kyouha` で選んだ表記 |
| 2. 置き場と `history.tsv` の権限・行数 | `stat -c '%a'` の数字だけ（例 700・600）、`wc -l` の数 |
| 3. 次の `kyouha` の候補の順（前と後） | 例 前: 今日は・京は・… / 後: 京は・今日は・… |
| 4. `learn = off` の設定の 1 行・候補の順・`history.tsv` の大きさと更新時刻の前後 | ok / ng |
| 4. `learn = on` に戻して 3. の順に戻ったか | ok / ng |
| 5. 置き場を消した後に候補の順が戻ったか | ok / ng |
| 学習しない場面（Alacritty）: 大きさと更新時刻の前後 | ok / ng / 機にない |
| 気づいた点 | （覚えた中身・打った私的な文字列は書かない） |
```
