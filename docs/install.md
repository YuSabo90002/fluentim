# fluentim の導入

fluentim を作り、fcitx5 に入れて有効にするまでの手順です。入れた後の使い方は[操作マニュアル](manual.md)を見てください。

## 動作環境

- Linux の fcitx5。Wayland の text-input-v3（GTK4・Qt 6・Firefox）と text-input-v1（Chromium）、XWayland の上の IM モジュールと XIM でつながります。IBus・macOS・Windows・Android には対応しません。
- x86_64 の CPU で、AVX2・FMA・F16C の命令があること。`fluentim.so` に組み込んだ ggml は、ビルドする機械によらずこれらの命令で作ります（`nix/mitsume.nix` の `ggmlBuild.cflags`）。
- Nix（flake を有効にしたもの）。

## 1. 作る

```sh
nix build .#default        # = .#fluentim
```

初回のビルドでは、固定出力の取得に通信が要ります。取得するのは mitsume-engine（ggml を含む）、mitsume-v1-nano、Mozc OSS の使用許諾の表示、crate です。

出力には次が入ります。

- `lib/fcitx5/fluentim.so`、`share/fcitx5/addon/fluentim.conf`、`share/fcitx5/inputmethod/fluentim.conf`
- `share/icons/hicolor/*/apps/fluentim.svg`（入力メソッドのアイコン。ロゴ）
- `share/fluentim/mitsume-v1-nano/`（Mitsume のモデルと辞書。`config.json`・`vocab.json`・`lexicon.dict`・`model.safetensors` を変更せずに入れ、`english.dat` は Nix のビルドで作ります）
- `share/fluentim/licenses/`（使用許諾の表示）

辞書は Mitsume の `lexicon.dict` だけで、fluentim は辞書を作りません。

## 2. 入れる

### NixOS（推奨）

fluentim の flake を input にして、`overlays.default` の `fluentim`（入力メソッド）と `fluentim-settings`（設定アプリ）を fcitx5 の addon に足します。

overlay は、使っている NixOS の nixpkgs で作ります。設定アプリはシステムの GPU のドライバーを読み込むので、`packages` の `settings` を直接入れると、fluentim の flake の nixpkgs がシステムより古いときに窓が開きません。設定アプリが要らなければ `fluentim` だけでも動きます。

```nix
# flake.nix
{
  inputs.fluentim.url = "github:YuSabo90002/fluentim";
  # 手元の checkout を使うときは: inputs.fluentim.url = "path:/home/<user>/src/fluentim";

  outputs = { nixpkgs, fluentim, ... }: {
    nixosConfigurations.<host> = nixpkgs.lib.nixosSystem {
      modules = [
        ({ pkgs, ... }: {
          nixpkgs.overlays = [ fluentim.overlays.default ];
          i18n.inputMethod = {
            enable = true;
            type = "fcitx5";
            fcitx5.addons = [
              pkgs.fluentim
              pkgs.fluentim-settings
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

適用した後、ログインし直します。

### nix profile

NixOS の設定を変えずに試すときに使います。

```sh
nix profile install github:YuSabo90002/fluentim     # 手元の checkout なら: nix profile install .#default
```

この場合、fcitx5 がプロファイルの addon を読むように、fcitx5 を起動する環境に次を足します。付けずに起動すると、fcitx5 のログに `Could not locate library fluentim.so` が出て `fluentim` が読まれません。

```sh
export FCITX_ADDON_DIRS="$HOME/.nix-profile/lib/fcitx5:${FCITX_ADDON_DIRS:-}"
export XDG_DATA_DIRS="$HOME/.nix-profile/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
```

## 3. fcitx5 を再起動する

```sh
fcitx5 -rd
```

ログに次の行が出れば、fluentim がモデルと辞書を読んでいます。

```text
fluentim: mitsume-v1-nano loaded from <出力>/share/fluentim/mitsume-v1-nano (threads: <数>; english.dat: yes)
```

`fluentim: mitsume-v1-nano not found` と出たときは、モデルが見つかっていません。このときキーはそのままアプリに渡ります。別の場所のモデルを試すときは、環境変数 `FLUENTIM_MITSUME` にそのディレクトリを指定します。

## 4. fluentim を有効にする

次のどちらかで、入力メソッドの一覧に `fluentim` を足します。

- `fcitx5-configtool` を使う。足した後は、fluentim の設定ボタンから設定アプリも開けます（`fluentim-settings` を入れたとき）。
- `~/.config/fcitx5/profile` の `[Groups/0/Items/N]` に `Name=fluentim` を足し、fcitx5 を再起動する。

以前の名前（sekkai）のときから使っていたプロファイルにも、`fluentim` を一度だけ足し直します。以前の名前のフォルダ（設定・データ・入力ログ）は移しも読みもしません。要らなければ自分で消します。

## ファイルの置き場

| もの | 置き場 |
|------|--------|
| 設定 | `$XDG_CONFIG_HOME/fluentim/config.txt`（既定 `~/.config/fluentim/config.txt`）。[設定](configuration.md) |
| データ | `$XDG_DATA_HOME/fluentim`（既定 `~/.local/share/fluentim`） |
| 入力ログ | `$XDG_STATE_HOME/fluentim/log`（既定 `~/.local/state/fluentim/log`）。[入力ログ](input-log.md) |
| 学習 | `$XDG_STATE_HOME/fluentim/learn`（既定 `~/.local/state/fluentim/learn`）。[学習](learning.md) |

## 出力を確かめる

devShell（`nix develop`）の中で、次のコマンドで確かめられます。

| 確かめること | コマンド |
|--------------|----------|
| 出力の配置 | `bash scripts/check-nix-output.sh "$(nix build --no-link --print-out-paths .#default)"` |
| 固定版のほかに推論ライブラリが入っていない（candle・onnxruntime・llama・tract がなく、ggml は固定版の mitsume-ggml が作ったものだけ） | `bash scripts/check-inference-libs.sh "$(nix build .#fluentim --no-link --print-out-paths)"` |
| 出典の記録 | `bash scripts/check-provenance.sh` |

各経路のアプリで動きを確かめる手順は[確認手順書](walkthrough.md)にあります。
