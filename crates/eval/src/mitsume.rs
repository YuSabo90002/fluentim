//! Mitsume in the evaluation: the runtime wrapper lives in
//! [`fluentim_mitsume`] (M008 T001) and is re-exported here; this module
//! keeps only the pins baked into `.#eval` at build time.

use std::path::PathBuf;

pub use fluentim_mitsume::{
    BUNDLE_FILES, Converted, DagEdge, IME_THREADS_MAX, ImeJudge, MarginalCounts, MarginalSource, Mitsume, MitsumeSegment,
    THREADS_ENV, cpu_features, ime_threads,
};

/// The mitsume-v1-nano bundle baked into `.#eval`; `None` in other builds.
pub fn default_bundle_dir() -> Option<PathBuf> {
    option_env!("FLUENTIM_EVAL_MITSUME_DIR").map(PathBuf::from)
}

/// The installed IME bundle (`share/fluentim/mitsume-v1-nano` of
/// `.#fluentim`, with `english.dat`) baked into `.#eval` for `--adapter ime`;
/// `None` in other builds.
pub fn default_ime_bundle_dir() -> Option<PathBuf> {
    option_env!("FLUENTIM_EVAL_MITSUME_IME_DIR").map(PathBuf::from)
}

/// The `english.dat` line of `== mitsume ==` with `--adapter ime`:
/// `english.dat: sha256 <64 lowercase hex>` of `<bundle>/english.dat`, or
/// `english.dat: none` when the bundle has no such file.
pub fn english_dat_line(bundle: &std::path::Path) -> anyhow::Result<String> {
    let p = bundle.join("english.dat");
    if !p.is_file() {
        return Ok("english.dat: none".to_string());
    }
    let bytes = std::fs::read(&p).map_err(|e| anyhow::anyhow!("cannot read {}: {e}", p.display()))?;
    Ok(format!("english.dat: sha256 {}", sha256_hex(&bytes)))
}

/// SHA-256 (FIPS 180-4) of `data` as 64 lowercase hex digits.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
        0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
        0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
        0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
        0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
        0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
        0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    let bits = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, c) in block.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The pinned mitsume-engine commit (40 hex) baked into `.#eval`; `"unknown"`
/// in other builds.
pub fn engine_commit() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_ENGINE").unwrap_or("unknown")
}

/// The pinned mitsume-v1-nano revision (40 hex) baked into `.#eval`;
/// `"unknown"` in other builds.
pub fn model_revision() -> &'static str {
    option_env!("FLUENTIM_EVAL_MITSUME_MODEL").unwrap_or("unknown")
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha256_known_vectors() {
        assert_eq!(super::sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(super::sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
        assert_eq!(super::sha256_hex(long), "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1");
    }
}
