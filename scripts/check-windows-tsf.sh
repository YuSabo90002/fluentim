#!/usr/bin/env bash
# check-windows-tsf.sh — Windows 版の文字入力サービスとインストーラー（docs/windows-plan.md の M003）の
# 出力を読むだけで確かめる。
#
#   bash scripts/check-windows-tsf.sh TSF_OUT PAYLOAD
#     TSF_OUT は nix build .#tsf-windows、PAYLOAD は nix build .#windows-payload の出力。
#
# 確かめること（どれかが違えば NG）:
#   1. TSF_OUT はちょうど bin/fluentim-tsf-<版>.dll・bin/fluentim-setup.exe・
#      bin/mitsume-v1-nano/{config.json,vocab.json,lexicon.dict,model.safetensors,english.dat}。
#   2. どのファイルも Microsoft のライセンスの同意の旗（microsoftVisualStudioLicenseAccepted）に触れない。
#   3. DLL は x86-64 の DLL、EXE は x86-64 の実行ファイル。読み込む DLL は
#      scripts/check-windows-output.sh --imports の許可（Windows の System32 の DLL、CRT は静的）の中で、
#      通信の DLL（ws2_32・winhttp・wininet・urlmon・dnsapi・iphlpapi・mswsock・netapi32・
#      webio・winhttpcom）を読み込まない。
#   4. DLL の公開する関数はちょうど COM と登録の 8 つ（DllMain・DllGetClassObject・DllCanUnloadNow・
#      DllRegisterServer・DllUnregisterServer・FluentimEnable・FluentimDisable・FluentimSetDefault）と、
#      固定版 mitsume-ggml の bridge が自分で公開する mitsume_ggml_* の 8 つ。
#   5. DLL と EXE に版の情報（VERSIONINFO）とアイコン（ICON・GROUP_ICON、ロゴ）がある。
#   6. PAYLOAD（インストーラーに入るもの）はちょうど fluentim.ico と、app/ の下の DLL・EXE・設定アプリ
#      （fluentim-settings.exe）・束・ライセンスの 10 ファイルで、DLL・EXE・束は TSF_OUT と同じバイト列。ライセンスは english-words・
#      sudachidict・dictionary-oss・mitsume-engine・mitsume-single-kanji・mitsume-signs・ggml・
#      mitsume-v1-nano・settings-crates（設定アプリの crate）・fluentim の 10 個で、どれも空でない。
#   7. 設定アプリは x86-64 の実行ファイル（DLL でない）で、CRT を静的に組み込み、版の情報とアイコンがある。
#      画面の部品が Windows の多くの DLL を使うので、読み込む DLL は許可の一覧ではなく、CRT と 3 の通信の
#      DLL がないことを見る。
# インストーラーの登録は scripts/installer-check.ps1 が、実際に入れて確かめる。
#
# 出力: check-windows-tsf: ok で 0、だめなら check-windows-tsf: NG <理由> を 1 行ずつ出して 1。
# llvm-readobj は PATH か固定版 nixpkgs から取る。
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FLAG_WORD="microsoftVisualStudioLicenseAccepted"
BUNDLE=(config.json vocab.json lexicon.dict model.safetensors english.dat)
LICENSES=(dictionary-oss.txt english-words.txt fluentim.txt ggml.txt mitsume-engine.txt mitsume-signs.txt mitsume-single-kanji.txt mitsume-v1-nano.txt settings-crates.txt sudachidict.txt)
EXPORTS=(DllCanUnloadNow DllGetClassObject DllMain DllRegisterServer DllUnregisterServer FluentimDisable FluentimEnable FluentimSetDefault
  mitsume_ggml_candidate_list_free mitsume_ggml_clear_cache mitsume_ggml_close mitsume_ggml_convert mitsume_ggml_convert_live
  mitsume_ggml_open mitsume_ggml_prefill_context mitsume_ggml_reset_live)
NET_DLLS=(ws2_32.dll winhttp.dll wininet.dll urlmon.dll dnsapi.dll iphlpapi.dll mswsock.dll netapi32.dll webio.dll winhttpcom.dll)

problems=()
ng() { problems+=("$1"); }
finish() {
  if [ "${#problems[@]}" -eq 0 ]; then
    echo "check-windows-tsf: ok"
    exit 0
  fi
  local p
  for p in "${problems[@]}"; do echo "check-windows-tsf: NG $p"; done
  exit 1
}

[ "$#" -eq 2 ] || { echo "usage: check-windows-tsf.sh TSF_OUT PAYLOAD" >&2; exit 2; }
TSF="$1"
PAYLOAD="$2"
[ -d "$TSF" ] && [ -d "$PAYLOAD" ] || { echo "check-windows-tsf: not a directory: $TSF or $PAYLOAD" >&2; exit 2; }

readobj() {
  if command -v llvm-readobj >/dev/null 2>&1; then
    llvm-readobj "$@"
    return
  fi
  if [ -z "${LLVM:-}" ]; then
    LLVM="$(nix build --no-link --print-out-paths --inputs-from "$REPO" 'nixpkgs#llvmPackages.llvm' 2>/dev/null | head -n 1)" || LLVM=""
    [ -n "$LLVM" ] || { echo "check-windows-tsf: cannot provide llvm-readobj" >&2; exit 3; }
  fi
  "$LLVM/bin/llvm-readobj" "$@"
}

# 1. TSF_OUT の木
dll_rel="$(cd "$TSF" && find . -path './bin/fluentim-tsf-*.dll' | sed 's|^\./||')"
[ "$(printf '%s\n' "$dll_rel" | grep -c .)" -eq 1 ] || ng "TSF_OUT: expected exactly one bin/fluentim-tsf-<version>.dll"
expected="$( { echo "$dll_rel"; echo bin/fluentim-setup.exe; for b in "${BUNDLE[@]}"; do echo "bin/mitsume-v1-nano/$b"; done; } | sort)"
actual="$(cd "$TSF" && find . -mindepth 1 \( -type f -o -type l \) | sed 's|^\./||' | sort)"
if [ "$actual" != "$expected" ]; then
  ng "TSF_OUT: files differ from the install layout: $(diff <(printf '%s\n' "$expected") <(printf '%s\n' "$actual") | grep '^[<>]' | tr '\n' ' ')"
fi
DLL="$TSF/$dll_rel"
EXE="$TSF/bin/fluentim-setup.exe"

# 2. 同意の旗
while IFS= read -r f; do
  ng "${f}: mentions $FLAG_WORD"
done < <(grep -rlF -- "$FLAG_WORD" "$TSF" "$PAYLOAD" 2>/dev/null)

# 3. 形と読み込む DLL
for f in "$DLL" "$EXE"; do
  [ -f "$f" ] || { ng "$(basename "$f"): missing"; continue; }
  headers="$(readobj --file-headers "$f" 2>&1)" || { ng "$(basename "$f"): llvm-readobj failed"; continue; }
  format="$(printf '%s\n' "$headers" | sed -n 's/^Format: //p' | head -n 1)"
  [ "$format" = "COFF-x86-64" ] || ng "$(basename "$f"): not x86-64 (format: ${format:-unknown})"
  if [ "$f" = "$DLL" ]; then
    printf '%s\n' "$headers" | grep -q 'IMAGE_FILE_DLL' || ng "$(basename "$f"): not a DLL"
  else
    printf '%s\n' "$headers" | grep -q 'IMAGE_FILE_DLL' && ng "$(basename "$f"): a DLL, not an executable"
  fi
  imports="$(readobj --coff-imports "$f" | sed -n 's/^[[:space:]]*Name: //p' | sort -u)"
  echo "imports $(basename "$f"): $(printf '%s ' $imports)"
  if ! out="$(printf '%s\n' "$imports" | bash "$REPO/scripts/check-windows-output.sh" --imports - 2>&1)"; then
    while IFS= read -r line; do ng "$(basename "$f"): ${line#check-windows-output: NG }"; done < <(printf '%s\n' "$out" | grep 'NG')
  fi
  for d in $imports; do
    for n in "${NET_DLLS[@]}"; do
      [ "${d,,}" = "$n" ] && ng "$(basename "$f"): imports the network DLL $d"
    done
  done
  # 5. 版の情報とアイコン（出力を読み切ってから探す: grep -q が先に終わると pipefail で落ちる）
  res="$(readobj --coff-resources "$f")"
  grep -q 'VERSIONINFO' <<<"$res" || ng "$(basename "$f"): no VERSIONINFO resource"
  grep -q 'GROUP_ICON' <<<"$res" || ng "$(basename "$f"): no icon resource"
done

# 4. DLL の公開する関数
if [ -f "$DLL" ]; then
  exports="$(readobj --coff-exports "$DLL" | sed -n 's/^[[:space:]]*Name: //p' | sort)"
  want="$(printf '%s\n' "${EXPORTS[@]}" | sort)"
  [ "$exports" = "$want" ] || ng "DLL exports differ: $(diff <(printf '%s\n' "$want") <(printf '%s\n' "$exports") | grep '^[<>]' | tr '\n' ' ')"
fi

# 6. インストーラーに入るもの
app="$PAYLOAD/app"
want="$( { echo fluentim.ico; echo "app/$(basename "$DLL")"; echo app/fluentim-setup.exe; echo app/fluentim-settings.exe
  printf 'app/mitsume-v1-nano/%s\n' "${BUNDLE[@]}"; printf 'app/licenses/%s\n' "${LICENSES[@]}"; } | sort)"
files="$(cd "$PAYLOAD" && find . -mindepth 1 \( -type f -o -type l \) | sed 's|^\./||' | sort)"
[ "$files" = "$want" ] || ng "PAYLOAD: files differ: $(diff <(printf '%s\n' "$want") <(printf '%s\n' "$files") | grep '^[<>]' | tr '\n' ' ')"
cmp -s "$app/$(basename "$DLL")" "$DLL" || ng "PAYLOAD: $(basename "$DLL") differs from TSF_OUT"
cmp -s "$app/fluentim-setup.exe" "$EXE" || ng "PAYLOAD: fluentim-setup.exe differs from TSF_OUT"
for b in "${BUNDLE[@]}"; do
  cmp -s "$app/mitsume-v1-nano/$b" "$TSF/bin/mitsume-v1-nano/$b" || ng "PAYLOAD: mitsume-v1-nano/$b differs from TSF_OUT"
done
for l in "${LICENSES[@]}"; do
  [ -s "$app/licenses/$l" ] || ng "PAYLOAD: licenses/$l is missing or empty"
done

# 7. 設定アプリ
SETTINGS="$app/fluentim-settings.exe"
if [ -f "$SETTINGS" ]; then
  headers="$(readobj --file-headers "$SETTINGS")"
  grep -q '^Format: COFF-x86-64' <<<"$headers" || ng "fluentim-settings.exe: not x86-64"
  grep -q 'IMAGE_FILE_DLL' <<<"$headers" && ng "fluentim-settings.exe: a DLL, not an executable"
  imports="$(readobj --coff-imports "$SETTINGS" | sed -n 's/^[[:space:]]*Name: //p' | sort -u)"
  echo "imports fluentim-settings.exe: $(printf '%s ' $imports)"
  crt="$(grep -iE '^(vcruntime|msvcp|ucrtbase|api-ms-win-crt-|libstdc|libgcc|libwinpthread|mcfgthread)' <<<"$imports" || true)"
  [ -z "$crt" ] || ng "fluentim-settings.exe: the CRT is not linked statically: $(tr '\n' ' ' <<<"$crt")"
  for n in "${NET_DLLS[@]}"; do
    grep -qixF "$n" <<<"$imports" && ng "fluentim-settings.exe: imports the network DLL $n"
  done
  res="$(readobj --coff-resources "$SETTINGS")"
  grep -q 'VERSIONINFO' <<<"$res" || ng "fluentim-settings.exe: no VERSIONINFO resource"
  grep -q 'GROUP_ICON' <<<"$res" || ng "fluentim-settings.exe: no icon resource"
fi

finish
