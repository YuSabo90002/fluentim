# Release の作り方（開発者向け）

Release に添えるファイルは、GitHub Actions（`.github/workflows/release.yml`）が作ります。手元の PC では作りません。

## 決めたこと

- **所有者、2026-12-28**: この PC で作るのをやめて、CI で作る。Windows のインストーラーは MSI から Inno Setup に変える。[linux-packages-plan.md](linux-packages-plan.md) の「GitHub Actions は使わない」（同じ日の 2a）を置き換える。
- **所有者、2026-12-28、原文「1a,2a」**
  - 1a：CI は下書きの Release まで作る。VM で確かめ、説明を書いてから、手で公開する。
  - 2a：MSI は次の版でやめて、Inno Setup に一本化する。

## 手順

1. `Cargo.toml` の版を上げる PR をマージする（`Cargo.lock` と、文書の中の版も）。
2. main のそのコミットにタグを付けて push する。タグが `Cargo.toml` の版と違うと、CI は何も作らずに止まる。

   ```sh
   git tag v<版> && git push origin v<版>
   ```

3. CI が終わると、下書きの Release に deb・rpm・`fluentim-<版>-x64-setup.exe`・`SHA256SUMS` が付く。
4. 下書きのインストーラーを VM で確かめる（[windows-vm.md](windows-vm.md)）。

   ```sh
   gh release download v<版> --pattern '*-setup.exe' --dir /tmp/fluentim-release
   bash scripts/vm/setup-check.sh /tmp/fluentim-release/fluentim-<版>-x64-setup.exe
   ```

5. 下書きの説明を書き、公開する。

CI をやり直すと、下書きのファイルは入れ替わります。説明の中の SHA256 は古いままなので、`SHA256SUMS` に合わせて直します。公開した Release のファイルは、CI では入れ替わりません。

## CI がすること

| ジョブ | 内容 |
|---|---|
| Version | `Cargo.toml` の版を読み、タグと比べる |
| Windows binaries | Ubuntu の Nix で `.#tsf-windows` と `.#windows-payload` を作り、`scripts/check-windows-tsf.sh` で確かめる |
| Windows installer | Windows で `installer/fluentim.iss` から setup.exe を作り、`scripts/installer-check.ps1` で、入れる・入れ直す・外す・0.2.1 の MSI から移ることを確かめる |
| Linux package | `.#deb-ubuntu2404`・`.#rpm-fedora43` を作り、`-check` でまっさらなイメージに入れて D-Bus のハーネスを回す |
| Draft Release | タグのときだけ。下書きの Release を作る |

- 動くのは、`v*` のタグを push したときと、手で実行したとき（workflow_dispatch）だけです。手での実行は、Draft Release のほかは同じことをします。できたファイルは、その実行の成果物（`dist-*`）にあります。
- PR では動きません。PR で動くのはテスト（`.github/workflows/ci.yml`）だけで、パッケージは作りません。パッケージに関わるファイルを変えたときは、タグを付ける前に手で実行すると、先に確かめられます: `gh workflow run release.yml --ref <ブランチ>`
- CI は、アプリに打って確かめることはしません。それは VM でします。
- Windows の DLL を作るときに使う Microsoft の SDK は配り直せないので、Nix の store を公開のキャッシュや成果物に載せません。

## インストーラーの作り

- `C:\Program Files\fluentim\<版>\` に、版ごとに入れます。アプリが DLL と辞書を開いたままにするので、ほかの版のファイルを上書きしないためです。古い版のフォルダーは、入れたあとに消します。使用中なら、次の再起動で消えます。
- 0.2.1 までの MSI は、先に外します。CLSID が同じなので、残すと、あとで MSI を外したときに新しい版の登録まで消えるためです。
- より新しい版が入っていれば、断ります。
- 登録に失敗すると、終了コードは 100 です。

VM で確かめたこと（2026-12-28、Windows 11 25H2、CI が作った 0.2.1 の setup.exe）:

- `scripts/vm/setup-check.sh` が通った（メモ帳と Edge の両方）。
- MSI の版の DLL を explorer・SearchHost・Edge が読み込んだままでも、setup.exe は MSI を外して入り、登録は新しい版だけになった。
- DLL が使用中のまま外して、再起動せずに同じ版を入れ直すと、新しい DLL は再起動のときに置き換わるように予約される。再起動のあと、入ったファイルは CI が作ったものと同じだった。
