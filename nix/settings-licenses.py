"""settings-licenses.py <built.txt> <metadata.json>: the notices of the built
crates (nix/settings-licenses.nix), written to stdout."""

import json
import os
import sys

built = {tuple(line.split()) for line in open(sys.argv[1], encoding="utf-8")}
packages = [
    p for p in json.load(open(sys.argv[2], encoding="utf-8"))["packages"]
    if p["source"] and (p["name"], "v" + p["version"]) in built
]
texts, without = {}, []
for p in sorted(packages, key=lambda p: (p["name"], p["version"])):
    name = f"{p['name']} {p['version']} ({p['license']})"
    root = os.path.dirname(p["manifest_path"])
    files = sorted(f for f in os.listdir(root)
                   if f.upper().startswith(("LICEN", "COPYING", "COPYRIGHT", "UNLICENSE", "NOTICE"))
                   and os.path.isfile(os.path.join(root, f)))
    for f in files:
        text = open(os.path.join(root, f), encoding="utf-8", errors="replace").read().replace("\r\n", "\n").strip()
        texts.setdefault(text, []).append(name)
    if not files:
        without.append(f"{name}, {', '.join(p['authors']) or 'no author named'}, {p['repository'] or ''}")

print("The settings app of fluentim (fluentim-settings) is built with these crates.")
print("Their source is at https://crates.io/crates/<name>/<version>, used unmodified.\n")
print("These crates carry no licence file; the licence is the one they declare:\n")
print("\n".join("  " + w for w in without))
for text, names in texts.items():
    print("\n" + "=" * 79)
    print("\n".join("  " + n for n in names))
    print("-" * 79 + "\n" + text)
