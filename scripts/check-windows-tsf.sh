#!/usr/bin/env bash
# check-windows-tsf.sh — Windows 版の文字入力サービスとインストーラー（docs/windows-plan.md の M003）の
# 出力を読むだけで確かめる。
#
#   bash scripts/check-windows-tsf.sh TSF_OUT MSI_OUT
#     TSF_OUT は nix build .#tsf-windows、MSI_OUT は nix build .#msi-windows の出力。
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
#   6. MSI の File の表がちょうど DLL・EXE・束の 4 ファイル・ライセンスの 9 ファイルで、
#      取り出した DLL・EXE・束は TSF_OUT と同じバイト列。ライセンスは english-words・sudachidict・
#      dictionary-oss・mitsume-engine・mitsume-single-kanji・mitsume-signs・ggml・mitsume-v1-nano・
#      fluentim の 9 つ。
#   7. MSI の Registry の表はちょうど COM の 3 行（既定値 fluentim、InprocServer32 = [#TsfDll]、
#      ThreadingModel = Apartment）、CustomAction の表はちょうど登録の 4 行（register と unregister は
#      deferred・no-impersonate、enable と disable は deferred・impersonate）。
#   8. MSI の ARPPRODUCTICON が fluentim.ico で、Icon の表がその 1 行（ロゴ）。
#
# 出力: check-windows-tsf: ok で 0、だめなら check-windows-tsf: NG <理由> を 1 行ずつ出して 1。
# llvm-readobj は PATH か固定版 nixpkgs から、msiinfo・msiextract は .#msi-windows.msitools から取る。
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
FLAG_WORD="microsoftVisualStudioLicenseAccepted"
BUNDLE=(config.json vocab.json lexicon.dict model.safetensors english.dat)
LICENSES=(dictionary-oss.txt english-words.txt fluentim.txt ggml.txt mitsume-engine.txt mitsume-signs.txt mitsume-single-kanji.txt mitsume-v1-nano.txt sudachidict.txt)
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

[ "$#" -eq 2 ] || { echo "usage: check-windows-tsf.sh TSF_OUT MSI_OUT" >&2; exit 2; }
TSF="$1"
MSI_OUT="$2"
[ -d "$TSF" ] && [ -d "$MSI_OUT" ] || { echo "check-windows-tsf: not a directory: $TSF or $MSI_OUT" >&2; exit 2; }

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
MSITOOLS="$(nix build --no-link --print-out-paths "$REPO#msi-windows.msitools" 2>/dev/null | head -n 1)"
[ -n "$MSITOOLS" ] || { echo "check-windows-tsf: cannot build .#msi-windows.msitools" >&2; exit 3; }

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
done < <(grep -rlF -- "$FLAG_WORD" "$TSF" "$MSI_OUT" 2>/dev/null)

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

# 6. MSI のファイル
msi="$(find "$MSI_OUT" -maxdepth 1 -name 'fluentim-*-x64.msi' | head -n 1)"
[ -n "$msi" ] || { ng "MSI_OUT: no fluentim-<version>-x64.msi"; finish; }
msi="$(cd "$(dirname "$msi")" && pwd)/$(basename "$msi")" # 作業 dir から読むので絶対パスに
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
# 作業 dir で読む: 中身のある表（Icon など）は、msiinfo がその場に <表>/ として書き出す。
table() { (cd "$work" && "$MSITOOLS/bin/msiinfo" export "$msi" "$1") | tr -d '\r' | tail -n +4; }
files="$(table File | cut -f3 | sed 's/.*|//' | sort)"
want="$( { basename "$DLL"; echo fluentim-setup.exe; printf '%s\n' "${BUNDLE[@]}" "${LICENSES[@]}"; } | sort)"
[ "$files" = "$want" ] || ng "MSI File table differs: $(diff <(printf '%s\n' "$want") <(printf '%s\n' "$files") | grep '^[<>]' | tr '\n' ' ')"
(cd "$work" && "$MSITOOLS/bin/msiextract" -C "$work/x" "$msi" >/dev/null 2>&1) || ng "msiextract failed"
x="$(find "$work/x" -type d -name fluentim | head -n 1)"
if [ -n "$x" ]; then
  cmp -s "$x/$(basename "$DLL")" "$DLL" || ng "the MSI's $(basename "$DLL") differs from TSF_OUT"
  cmp -s "$x/fluentim-setup.exe" "$EXE" || ng "the MSI's fluentim-setup.exe differs from TSF_OUT"
  for b in "${BUNDLE[@]}"; do
    cmp -s "$x/mitsume-v1-nano/$b" "$TSF/bin/mitsume-v1-nano/$b" || ng "the MSI's mitsume-v1-nano/$b differs from TSF_OUT"
  done
  for l in "${LICENSES[@]}"; do
    [ -s "$x/licenses/$l" ] || ng "the MSI's licenses/$l is missing or empty"
  done
else
  ng "no fluentim folder in the extracted MSI"
fi

# 7. MSI の登録の行
clsid='{8E94B71F-B0A3-4403-9E50-304EA1E45BC4}'
reg="$(table Registry | cut -f2- | sort)"
want="$(printf '%s\n' \
  "2	SOFTWARE\\Classes\\CLSID\\$clsid\\		fluentim	C_dll" \
  "2	SOFTWARE\\Classes\\CLSID\\$clsid\\InprocServer32\\		[#TsfDll]	C_dll" \
  "2	SOFTWARE\\Classes\\CLSID\\$clsid\\InprocServer32\\	ThreadingModel	Apartment	C_dll" | sort)"
[ "$reg" = "$want" ] || ng "MSI Registry table differs: $(printf '%s' "$reg" | tr '\t\n' ' |')"
ca="$(table CustomAction | sort)"
# 種類: 18 = 入れたファイルの EXE、+1024 deferred、+2048 no-impersonate、+64 戻り値を見ない。
want="$(printf '%s\n' \
  "DisableForUser	1106	SetupExe	disable	" \
  "EnableForUser	1106	SetupExe	enable	" \
  "RegisterProfile	3090	SetupExe	register	" \
  "UnregisterProfile	3154	SetupExe	unregister	" | sort)"
[ "$ca" = "$want" ] || ng "MSI CustomAction table differs: $(printf '%s' "$ca" | tr '\t\n' ' |')"

# 8. 「インストールされているアプリ」のアイコン
table Property | grep -qx "ARPPRODUCTICON	fluentim.ico" || ng "MSI ARPPRODUCTICON is not fluentim.ico"
[ "$(table Icon | cut -f1)" = fluentim.ico ] || ng "MSI Icon table is not exactly fluentim.ico"

finish
