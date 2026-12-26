//! The bundle is checked before the engine (ggml) ever reads it: the first
//! existing directory that fluentim-core would open must hold the five files
//! of mitsume-v1-nano (the four model files and english.dat), with the sizes recorded at build time when the build
//! recorded them (`FLUENTIM_BUNDLE_SIZES`, `name=bytes` pairs separated by
//! commas; the Nix build sets it). A bundle that fails the check is never
//! opened: keys pass through to the application.

const FILES: [&str; 5] = ["config.json", "vocab.json", "lexicon.dict", "model.safetensors", "english.dat"];

fn expected(name: &str) -> Option<u64> {
    let sizes = option_env!("FLUENTIM_BUNDLE_SIZES")?;
    sizes.split(',').find_map(|pair| {
        let (n, b) = pair.split_once('=')?;
        (n.trim() == name).then(|| b.trim().parse().ok()).flatten()
    })
}

pub fn check() -> bool {
    let Some(dir) = fluentim_core::mitsume_dirs().into_iter().find(|d| d.is_dir()) else {
        return false;
    };
    FILES.iter().all(|name| match std::fs::metadata(dir.join(name)) {
        Ok(m) if m.is_file() => expected(name).is_none_or(|size| m.len() == size),
        _ => false,
    })
}
