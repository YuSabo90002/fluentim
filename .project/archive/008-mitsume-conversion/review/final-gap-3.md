# Gap Review — 3: an existing user config.txt survives the converter key's addition and removal

Reviewed HEAD: 772fef448f9f4ea3c30355103f6b695066390c55
Gap verdict: pass
Risk: an existing user config.txt survives the converter key's addition and removal
Waves checked: 1, 4, 5

## Checked evidence

- **Check**: `nix develop -c cargo test -p sweet-fcitx5 --test config_txt --locked; git log over crates/fcitx5/src/config.rs comparing KEYS and the set() match arms at every commit (20d3ebe … 9368bc4 T010 … adaa299 T012); read crates/fcitx5/src/lib.rs read_settings/reload_config/mitsume_judge and dbus_harness.py scene (10) with its recorded output in .project/build/verify-ledger.jsonl; read README.md config paragraph`
- **Observed**: config_txt passed 24 of 24 with 0 failures. `removed_converter_and_zenz_keys_are_ignored_with_one_warning` tries `converter` and the zenz model key with the values sweet/mitsume/xsmall/small/""/zenz, placed between `hold = 2` and `stable_k = 3`. Each case gives exactly one `config.txt:2:` warning that names the key, and the settings equal the defaults plus hold=2 and stable_k=3. `converter = sweet` plus `<zenz key> = small` gives 2 warnings and `Settings::default()`. `without_threshold_or_strong_line_the_mitsume_values_hold` shows that old-key-only files keep 1.0/3.0 and that an explicit sweet-era `threshold_nats = 2.7`/`strong_nats = 1.39` still applies. `e6_any_bytes_never_panic` covers both removed keys. In the git history, every key any earlier version accepted is either in KEYS at HEAD or in REMOVED_KEYS, no threshold key was renamed, and T010 changed only the default constants. In lib.rs, read_settings falls back to the defaults on a missing or unreadable file, reload_config prints each warning plus the summary line, and the worker always opens fluentim_mitsume::ImeJudge with no path that selects a converter from Settings, so a sweet fallback cannot happen. The harness (10) output in the ledger, with `converter = sweet` and `<zenz key> = small` in a live fcitx5, records `one line naming converter: 1`, `one line naming the zenz model key: 1`, `no other warning: 2` and `the settings line is the defaults: [True]`. It also records `nothing loaded: []`, `every key eaten: True` and `Enter commits text without romaji: True`. README.md:60 lists the 15 current keys and the Mitsume defaults, and quotes the exact removed-key warning text that config.rs emits.
- **Reference**: crates/fcitx5/src/config.rs:115,212-233,384-416; crates/fcitx5/tests/config_txt.rs:430-492; crates/fcitx5/src/lib.rs:118-131,252-262,334-355; crates/fcitx5/tests/dbus_harness.py:1011-1042; .project/build/verify-ledger.jsonl; README.md:60; .project/tasks/T012-ime-nix-deletion.md Log

## Finding

- **Found**: A config.txt from any earlier version still loads at HEAD, including files with `converter = sweet|mitsume`, `zenz_model = xsmall|small` and the threshold keys. The IME runs on Mitsume only. Each removed key gives exactly one warning line that names it, with no failure and no silent fallback, and every other key still applies. An explicitly written sweet-era threshold applies as written, which follows the documented key rules. Outside the risk, the stale doc comment at crates/fcitx5/src/ffi.rs:19-20 is already noted in the T012 Log and has no behavioral effect.
- **Fix direction**: none
