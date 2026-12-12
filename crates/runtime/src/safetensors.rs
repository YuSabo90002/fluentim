//! Reads tensors from a `.safetensors` file in place.
//!
//! Format: an 8-byte little-endian header length `n`, then `n` bytes of JSON
//! mapping each tensor name to `{dtype, shape, data_offsets: [begin, end]}`
//! (offsets relative to the byte after the header), then the raw tensor data
//! in little-endian order. The file is memory-mapped read-only and never
//! written; values are decoded explicitly as little-endian so the same file
//! serves every host.

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};

pub struct SafeTensors {
    map: memmap2::Mmap,
    data_start: usize,
    entries: HashMap<String, Entry>,
}

struct Entry {
    dtype: String,
    shape: Vec<usize>,
    begin: usize,
    end: usize,
}

impl SafeTensors {
    pub fn open(path: &Path) -> Result<SafeTensors> {
        let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
        // SAFETY: the file is opened read-only and the mapping is private to
        // this process; the pinned model files are not modified while loaded.
        let map = unsafe { memmap2::Mmap::map(&file) }
            .with_context(|| format!("map {}", path.display()))?;
        if map.len() < 8 {
            bail!("{}: shorter than the 8-byte header length", path.display());
        }
        let mut len_bytes = [0u8; 8];
        len_bytes.copy_from_slice(&map[..8]);
        let header_len = usize::try_from(u64::from_le_bytes(len_bytes)).context("header length")?;
        let data_start = 8usize
            .checked_add(header_len)
            .filter(|&e| e <= map.len())
            .ok_or_else(|| anyhow!("{}: header past end of file", path.display()))?;
        let header: serde_json::Value =
            serde_json::from_slice(&map[8..data_start]).context("safetensors header JSON")?;
        let obj = header
            .as_object()
            .ok_or_else(|| anyhow!("safetensors header is not an object"))?;
        let mut entries = HashMap::new();
        for (name, v) in obj {
            if name == "__metadata__" {
                continue;
            }
            let dtype = v["dtype"]
                .as_str()
                .ok_or_else(|| anyhow!("{name}: no dtype"))?
                .to_string();
            let shape = v["shape"]
                .as_array()
                .ok_or_else(|| anyhow!("{name}: no shape"))?
                .iter()
                .map(|d| {
                    d.as_u64()
                        .map(|d| d as usize)
                        .ok_or_else(|| anyhow!("{name}: bad shape"))
                })
                .collect::<Result<Vec<_>>>()?;
            let off = v["data_offsets"]
                .as_array()
                .ok_or_else(|| anyhow!("{name}: no data_offsets"))?;
            let (begin, end) = match (
                off.first().and_then(|o| o.as_u64()),
                off.get(1).and_then(|o| o.as_u64()),
            ) {
                (Some(b), Some(e)) if b <= e => (b as usize, e as usize),
                _ => bail!("{name}: bad data_offsets"),
            };
            if data_start.checked_add(end).is_none_or(|e| e > map.len()) {
                bail!("{name}: data past end of file");
            }
            entries.insert(
                name.clone(),
                Entry {
                    dtype,
                    shape,
                    begin,
                    end,
                },
            );
        }
        Ok(SafeTensors {
            map,
            data_start,
            entries,
        })
    }

    /// The tensor `name` as f32 values in row-major order, with its shape.
    /// BF16 and F16 widen exactly; F32 is copied.
    pub fn f32(&self, name: &str) -> Result<(Vec<f32>, Vec<usize>)> {
        let e = self
            .entries
            .get(name)
            .ok_or_else(|| anyhow!("tensor {name} missing"))?;
        let bytes = &self.map[self.data_start + e.begin..self.data_start + e.end];
        let count: usize = e.shape.iter().product();
        let width = match e.dtype.as_str() {
            "BF16" | "F16" => 2,
            "F32" => 4,
            other => bail!("tensor {name}: unsupported dtype {other}"),
        };
        if bytes.len() != count * width {
            bail!(
                "tensor {name}: {} bytes for {count} {} values",
                bytes.len(),
                e.dtype
            );
        }
        let values = match e.dtype.as_str() {
            // bfloat16 is the upper half of an f32.
            "BF16" => bytes
                .chunks_exact(2)
                .map(|b| f32::from_bits((u16::from_le_bytes([b[0], b[1]]) as u32) << 16))
                .collect(),
            "F16" => bytes
                .chunks_exact(2)
                .map(|b| half_to_f32(u16::from_le_bytes([b[0], b[1]])))
                .collect(),
            _ => bytes
                .chunks_exact(4)
                .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                .collect(),
        };
        Ok((values, e.shape.clone()))
    }
}

/// IEEE binary16 → binary32 (exact).
fn half_to_f32(h: u16) -> f32 {
    let sign = ((h >> 15) as u32) << 31;
    let exp = ((h >> 10) & 0x1f) as u32;
    let man = (h & 0x3ff) as u32;
    let bits = match (exp, man) {
        (0, 0) => sign,
        (0, m) => {
            // Subnormal: normalize the mantissa.
            let mut e = 127 - 15 + 1;
            let mut m = m;
            while m & 0x400 == 0 {
                m <<= 1;
                e -= 1;
            }
            sign | (e << 23) | ((m & 0x3ff) << 13)
        }
        (0x1f, m) => sign | 0x7f80_0000 | (m << 13),
        (e, m) => sign | ((e + 127 - 15) << 23) | (m << 13),
    };
    f32::from_bits(bits)
}
