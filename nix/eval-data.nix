# Pinned public evaluation corpora for fluentim-eval. Every source is a
# fixed-output fetch (commit plus hash); the evaluation command never fetches
# anything at run time. Each source's licence file sits beside its data.
{
  lib,
  runCommand,
  fetchFromGitHub,
  fetchurl,
}:

let
  # UD Japanese GSD (CC BY-SA 4.0): typing-replay corpus.
  udGsd = fetchFromGitHub {
    owner = "UniversalDependencies";
    repo = "UD_Japanese-GSD";
    rev = "33e7310b58308e85fd2b33a2fc3ef3e434f821c7";
    hash = "sha256-yqEE9hIlc0FUjTSmBDiYRyprUKYAHF88uKXM49UbA6E=";
  };

  # AJIMEE-Bench (CC BY-SA 3.0): conversion accuracy, 200 items.
  ajimeeRev = "401666cd56d1a570c2021798b64b6da4396bfd45";
  ajimeeItems = fetchurl {
    url = "https://raw.githubusercontent.com/azooKey/AJIMEE-Bench/${ajimeeRev}/JWTD_v2/v1/evaluation_items.json";
    sha256 = "e9eb668fd6aa14b1e26436f429b5550108af0a1dfd443b8cea0bcb3ab3028fca";
  };
  # The repository has no LICENSE file; its README states the data licence
  # (CC BY-SA 3.0, following the source dataset), so it ships as the notice.
  ajimeeLicense = fetchurl {
    url = "https://raw.githubusercontent.com/azooKey/AJIMEE-Bench/${ajimeeRev}/README.md";
    hash = "sha256-TKdJs7vZB8yp3ib63MPiv7tvJH0xCsmixqzHL6Y215s=";
  };

  # Mozc quality_regression_test TSVs (BSD-3).
  mozc = fetchFromGitHub {
    owner = "google";
    repo = "mozc";
    rev = "2b9916deb8204f121a91e6ddad7bf88f0567d706";
    sparseCheckout = [ "src/data/test/quality_regression_test" ];
    hash = "sha256-EDBWbgBPH4SOoYBdvrHBZ65djyyIyv4JLypBBPLvKko=";
  };

  # ITA corpus (Unlicense): smoke test of the keystroke generator.
  ita = fetchFromGitHub {
    owner = "mmorise";
    repo = "ita-corpus";
    rev = "994844bcac6925c900fd4ab45beab11b0b9ea7bd";
    hash = "sha256-bD0LssI3hRXd0IjskTDh4dPOpKlSrLqf2AkMDeHOxsE=";
  };
in
runCommand "fluentim-eval-data" { } ''
  mkdir -p $out/ud-gsd $out/ajimee $out/mozc $out/ita
  for split in train dev test; do
    install -m644 ${udGsd}/ja_gsd-ud-$split.conllu $out/ud-gsd/
  done
  install -m644 ${udGsd}/LICENSE.txt $out/ud-gsd/LICENSE.txt
  install -m644 ${ajimeeItems} $out/ajimee/evaluation_items.json
  install -m644 ${ajimeeLicense} $out/ajimee/README.md
  install -m644 ${mozc}/src/data/test/quality_regression_test/oss.tsv $out/mozc/oss.tsv
  install -m644 ${mozc}/src/data/test/quality_regression_test/regression.tsv $out/mozc/regression.tsv
  install -m644 ${mozc}/LICENSE $out/mozc/LICENSE
  install -m644 ${ita}/*_transcript_ruby_utf8.txt $out/ita/
  install -m644 ${ita}/LICENCE.txt $out/ita/LICENCE.txt
''
