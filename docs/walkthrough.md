# sekkai M001 の確認手順書

sekkai M001（暗黙確定の最小の骨組み）が作者の機で動くことを確かめる手順です。項目は 2 種類あります。

- **機械で確かめる項目**: コマンドの終了コードで合否が決まります（「機械で確かめる部分」）。
- **人が見て確かめる項目**: 画面を見て判断し、結果を「記録欄」に書きます（「導入」の後半、「Hyprland（text-input-v3）」、「X11」）。

仕様の参照は `sekkai M001 SC3` のように書きます。

## 確認に使う文

すべての節で同じ文を使います。打つときは変換キーも確定キーも押しません。

| 名前 | 文 | 打鍵列（ローマ字） |
|------|----|--------------------|
| 一文 | 今日は、駅前の本屋で新しい辞書を買いました。 | `kyouha,ekimaenohonnyadeatarashiijishowokaimashita.` |
| 短い文（2 文節） | 雨が降る | `amegafuru` |
| 長い文（句点なし） | 私は明日の朝六時に起きて駅まで歩いて授業に間に合うのだろうかと思いながら今夜の予定を考えている | `watashihaashitanoasaharokujiniokiteekimadearuitejugyounimaniaunodaroukatoomoinagarakonnyanoyoteiwokangaeteiru` |

- `,` は「、」、`.` は「。」になります。
- `n` は次の打鍵で決まるまで未変換です（`honnya`・`konnya` のように「ん」の後に母音か `y` が続くときは `nn` と打ちます）。

## 導入

`sekkai M001 SC3`。ここでの目的は 2 つです。作者の機に sekkai を入れ、fcitx5 で `sekkai` を有効にします。sweet-ime と並べて入れても、sweet-ime の設定とデータが変わらないことを確かめます（`sekkai M001 E3`・`N6`）。

### 1. 作る（機械で確かめる）

clean な checkout から始めます。辞書とモデルはリポジトリにありません。

```sh
git ls-files | grep -E '\.(dict|dic|safetensors|swz|gguf)$'   # 何も出なければよい
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"                       # exit 0 ならよい
ls -R "$out"
```

`ls -R` の出力で次を見ます。

- 名前がすべて `sekkai` であること。対象は `lib/fcitx5/sekkai.so`、`share/fcitx5/addon/sekkai.conf`、`share/fcitx5/inputmethod/sekkai.conf`、`share/sekkai/` です。
- `share/sekkai/zenz-v3.1-xsmall/model.safetensors` が Nix ストアの中にあること。
- `bin/` がないこと。

初回のビルドでは、固定出力の取得に通信が要ります。取得するのは Mozc OSS、SudachiDict、zenz のモデル、crate です。取得の後に `sweet-dictc` が `system.dict` を作ります。かかった時間は記録欄に書きます。

### 2. 入れる

**NixOS（推奨）**: sekkai の flake を input にして、fcitx5 の addon に足します。

```nix
# flake.nix
{
  inputs.sekkai.url = "github:YuSabo90002/sekkai";
  # 手元の checkout を使うときは: inputs.sekkai.url = "path:/home/<user>/src/sekkai";

  outputs = { nixpkgs, sekkai, ... }: {
    nixosConfigurations.<host> = nixpkgs.lib.nixosSystem {
      modules = [
        ({ pkgs, ... }: {
          i18n.inputMethod = {
            enable = true;
            type = "fcitx5";
            fcitx5.addons = [
              sekkai.packages.${pkgs.stdenv.hostPlatform.system}.sekkai
              # sweet-ime も並べて入れる場合はここに残す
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
nix profile install github:YuSabo90002/sekkai     # 手元の checkout なら: nix profile install .#default
```

この場合、fcitx5 がプロファイルの addon を読むように、fcitx5 を起動する環境に次を足します。

```sh
export FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}"
export XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
```

### 3. sweet-ime の設定とデータの記録を取る（再起動の前）

```sh
snap() { find ~/.config/sweet-ime ~/.local/share/sweet-ime -exec stat -c '%Y %s %n' {} + 2>/dev/null | sort -k3; }
snap > /tmp/sweet-ime-before.txt
wc -l /tmp/sweet-ime-before.txt
```

### 4. fcitx5 を再起動してログを見る

```sh
fcitx5 -rd 2>&1 | tee /tmp/fcitx5-sekkai.log
```

ログに次の行が出ることを見ます。`<out>` は 1. の `$out` で、NixOS では system の closure の中の同じストアパスです。

```text
sekkai: zenz model loaded from <out>/share/sekkai/zenz-v3.1-xsmall (system.dict: <out>/share/sekkai/system.dict)
```

この行が出れば、モデルはリポジトリでなく、導入済みの addon の出力から読まれています。

### 5. sekkai を有効にする

次のどちらかで、入力メソッドの一覧に `sekkai` を足します。

- `fcitx5-configtool` を使う。
- `~/.config/fcitx5/profile` の `[Groups/0/Items/N]` に `Name=sekkai` を足し、fcitx5 を再起動する。

一覧で次を見ます。

- `Sweet IME` と `sekkai` が別々に並ぶこと（sweet-ime も入れている場合）。
- `sekkai` を選べること。

### 6. sweet-ime の設定とデータが変わらないことを確かめる（使った後）

下の「Hyprland」か「X11」の節で sekkai を使い終えてから実行します。

```sh
snap > /tmp/sweet-ime-after.txt
diff /tmp/sweet-ime-before.txt /tmp/sweet-ime-after.txt && echo "sweet-ime: unchanged"
ls -la ~/.config/sekkai ~/.local/share/sekkai 2>&1   # M001 の sekkai はファイルを書かないので、無くてもよい
```

`sweet-ime: unchanged` と出ればよい結果です。ただし、確認の間に sweet-ime 自身を使った場合は除きます。

## Hyprland（text-input-v3）

`sekkai M001 SC4`。

- **アプリ**: GNOME Text Editor（GTK4、ネイティブ Wayland）を使います。`GTK_IM_MODULE` を設定せずに起動するので、text-input-v3 を通ります。

  ```sh
  env -u GTK_IM_MODULE -u QT_IM_MODULE gnome-text-editor   # 入っていなければ: env -u GTK_IM_MODULE nix run nixpkgs#gnome-text-editor
  ```

- **前提**: 「導入」の 4. で `fcitx5 -rd` が動いていて、入力メソッドが `sekkai` であること。

### 手順と見えるはずのもの

1. **preedit が空のとき**: 新しい文書で、まず `Space`・`Enter`・`BackSpace` を押します。空白、改行、1 字の削除がそのまま本文に入ることを見ます（`sekkai M001 E7`）。
2. **一文**: 一文の打鍵列を打ちます。打っている間に次を見ます。
   - preedit は全体に下線つきで出る。決定済みの文節は漢字かな交じり、保留中の文節はひらがなで出る。
   - 印の文字（`▽`・`▼`・`[ ]` など）は preedit に入らない。
   - 打ちかけのローマ字（例 `k`）は、preedit の末尾に英字のまま出る。
   - 打鍵の直後は、打った分がひらがなで出る。判定が戻ると preedit が漢字かな交じりに変わる。入力は止まらない。
3. **左からの流れ**: 打ち進めると、先頭の文節から順に preedit の外（本文）へ流れます。流れた直後に、preedit に文節が 3 つ以上残っていることを見ます。
4. **句点**: `.` を打つと、preedit の残りがすべて漢字かな交じりになることを見ます（保留の決定）。続けて次の文字（例 `a`）を打つと、「。」までが本文に流れ、`a` から新しい preedit が始まることを見ます。
5. **短い文**: 短い文 `amegafuru` を打ち、少し待ちます。preedit が「雨が降る」（またはその一部がひらがな）のまま残り、自動では流れないことを見ます（`sekkai M001 E4`。右に 3 文節がそろわないため）。
6. **Enter**: 文の途中で `Enter` を押すと、preedit の全部が本文に流れたうえで改行が入ることを見ます。
7. **長い文**: 長い文を句点なしで打ちます。preedit が長くなっても打った文字が失われず、`Enter` で全部流れることを見ます。
   - 途中で自動で流れた回数は、モデルの出力に依ります。合否の対象にせず、所見として記録欄に書きます。
   - preedit が 4000 バイトを超えると fcitx5 が preedit を送らず、preedit が見えなくなることがあります（M001 の長い文は約 150 バイトなので通常は起きません）。見えなくなっても、`Enter` で流せば打った文字は失われないことを確かめます。
8. 結果を「記録欄」に書きます。

## X11

`sekkai M001 SC5`。Hyprland の XWayland の上で、X11 のアプリを使って確かめます。

- **アプリ**: xterm を使います（fcitx5 の XIM の経路）。

  ```sh
  XMODIFIERS=@im=fcitx LC_CTYPE=ja_JP.UTF-8 xterm -fa 'Noto Sans Mono CJK JP' -fs 12 &
  # 入っていなければ: XMODIFIERS=@im=fcitx nix run nixpkgs#xterm -- -fa 'Noto Sans Mono CJK JP'
  ```

- **GTK のアプリで確かめる場合**: ネイティブ Wayland で動かないように X11 に固定し、fcitx5 の IM モジュールの経路を使います。

  ```sh
  GDK_BACKEND=x11 GTK_IM_MODULE=fcitx XMODIFIERS=@im=fcitx mousepad &
  ```

- **前提**: fcitx5 の `xim` addon が有効なこと。「機械で確かめる部分」の確認は `xim` を外して動かしますが、作者の機の fcitx5 では外しません。

### 手順と見えるはずのもの

1. **preedit が空のとき**: `Space`・`Enter`・`BackSpace` がそのままアプリに入ることを見ます（`sekkai M001 E7`）。
2. **一文**: Hyprland と同じ一文を打ちます。次を見ます。
   - 決定済みは漢字かな交じり、保留中はひらがなで preedit に出る。xterm では fcitx5 の窓に出ることがある。
   - 先頭から左に流れる。
   - 句点の後の次の打鍵で、句点までが流れる。
3. **フォーカス移動（末尾が `n`）**: 末尾を打ちかけの `n` にした状態（例 `kyouhan`）で、別の窓にフォーカスを移します（マウスか Hyprland のキー）。元の窓に戻り、preedit の全部が本文に入っていて、末尾の `n` が「ん」になっていることを見ます（`sekkai M001 E8`）。
4. **フォーカス移動（末尾が `k`）**: 同じように末尾を打ちかけの `k` にして（例 `kyouhak`）フォーカスを移します。`k` が英字のまま本文に入り、打った文字が失われていないことを見ます（`sekkai M001 E8`・`N8`）。
5. 結果を「記録欄」に書きます。

## 機械で確かめる部分

devShell の中で動かします。D-Bus の確認は、私的な D-Bus と私的な fcitx5 だけを使います。作者のデスクトップの fcitx5 と設定には触れません。Wayland と X11 の表示も要りません。

```sh
out="$(nix build --no-link --print-out-paths .#default)"
bash scripts/check-nix-output.sh "$out"
CARGO_NET_OFFLINE=true nix develop -c cargo test --locked --release --manifest-path crates/fcitx5/Cargo.toml
CARGO_NET_OFFLINE=true nix develop -c sh crates/fcitx5/tests/run-dbus-harness.sh "$out"
```

`run-dbus-harness.sh` は、作った addon を私的な fcitx5 に読み込ませ、`ProcessKeyEvent` で打鍵を送ります。届いた `CommitString` と `UpdateFormattedPreedit` を見て、次を確かめます。

- fcitx5 のログに `sekkai: zenz model loaded from $out/share/sekkai/zenz-v3.1-xsmall` がある（`sekkai M001 SC3`）。
- preedit が空のときの Space・Return・BackSpace を食べない（`sekkai M001 E7`）。
- 短い文では何も流れない。preedit に印の文字がなく、全区間に下線がつく（`sekkai M001 E4`）。
- `.` の後の打鍵で、「。」で終わる確定文字列が届き、新しい preedit が残る。
- preedit があるときの Return は、確定文字列が届いたうえで食べられない。
- `n` だけを打って `FocusOut` すると「ん」、`k` だけを打って `FocusOut` すると `k` が届く（`sekkai M001 E8`）。

長い文で自動で流れた回数と、打鍵から preedit の更新が止まるまでの時間は、合否にせず `finding:` の行に出ます。

人が見て確かめる項目は、上の「導入」の 2.〜6.、「Hyprland」、「X11」です。機械の確認では代わりになりません。

## よくある失敗

| 見え方 | 原因と対処 |
|--------|------------|
| 入力メソッドの一覧に `sekkai` がない | fcitx5 が addon を見つけていません。NixOS では `i18n.inputMethod.fcitx5.addons` に入れてから `nixos-rebuild switch` し、ログインし直します。`nix profile` では `FCITX_ADDON_DIRS`・`XDG_DATA_DIRS` を fcitx5 の起動環境に足します。 |
| 打った英字がそのまま入る（ログに `sekkai: system.dict not found` か `sekkai: zenz model not found`） | 資産が見つかっていません。`$out/share/sekkai/` を確かめます。試しに別の場所の資産を使うときは、`SEKKAI_DICT`（ファイル）と `SEKKAI_ZENZ`（ディレクトリか `.swz`）で指定できます。 |
| X11 のアプリで英字が直接入る | XIM の経路が使えていません。`XMODIFIERS=@im=fcitx` を付けて起動したか、fcitx5 の `xim` addon が有効かを確かめます。GTK のアプリでは `GDK_BACKEND=x11` を忘れると、ネイティブ Wayland で動いてしまいます。 |
| Hyprland で preedit が見えない | アプリが text-input-v3 を使っていません。`GTK_IM_MODULE` を外して起動します。GTK4 のアプリを使います。 |
| preedit に下線が出ない | Hyprland の input-method-v2 では下線が届かないことがあります（既知の制約）。状態は文字種（漢字かな交じり・ひらがな）で見ます。 |
| 判定が遅く、ひらがなのまま続く | 判定は作業スレッドで動くので、打鍵は止まりません。`fcitx5 -rd` のログで、ほかの重い処理と重なっていないかを見ます。時間は記録欄に所見として書きます。 |
| `run-dbus-harness.sh` が `fcitx5 did not start` で止まる | devShell の外で動かしています。`nix develop -c` を付けます。 |

## 記録欄

確認のたびに、下の書式の表を 1 つ足します。

```markdown
### YYYY-MM-DD

| 項目 | 内容 |
|------|------|
| sekkai の commit | `git rev-parse HEAD` の値 |
| 環境の版 | NixOS の版 / Hyprland の版 / fcitx5 の版（`fcitx5 --version`） |
| アプリ | 例 GNOME Text Editor 47.x（Wayland）、xterm 39x（X11） |
| 導入 | NixOS の設定 / nix profile、初回の nix build の時間 |
| ログの行 | `sekkai: zenz model loaded from ...` の写し |
| sweet-ime の設定とデータ | unchanged / 変わった（diff の写し） |
| Hyprland: 空の Space・Enter・BackSpace | ok / ng |
| Hyprland: 一文（流れた文の写し） | |
| Hyprland: 短い文が流れない | ok / ng |
| Hyprland: 句点・Enter | ok / ng |
| Hyprland: 長い文（自動で流れた回数、失われた文字の有無） | |
| X11: 一文（流れた文の写し） | |
| X11: フォーカス移動（末尾 `n` → ん、末尾 `k` → k） | ok / ng |
| 気づいた点 | |
```
