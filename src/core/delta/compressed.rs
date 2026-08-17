// src/core/delta/compressed.rs

#[derive(Clone, Debug)]
pub struct BitDropMeta {
    pub original_len: usize,
    pub zero_regions: usize,
    pub bitplanes: usize,
}

#[derive(Clone, Debug)]
pub struct CompressedDelta {
    pub data: Vec<u8>,
    pub meta: BitDropMeta,
}

impl CompressedDelta {
    pub fn from_raw(raw: Vec<u8>) -> Self {
        let original_len = raw.len();   // capture length BEFORE move

        Self {
            data: raw,                  // move raw safely
            meta: BitDropMeta {
                original_len,
                zero_regions: 0,
                bitplanes: 0,
            },
        }
    }
}
