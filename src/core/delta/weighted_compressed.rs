// src/core/delta/weighted_compressed.rs

use crate::core::delta::traits::WeightedDelta;
use crate::core::delta::compressed::CompressedDelta;
use crate::core::bitdrop::{compress_delta, decompress_delta};

#[derive(Clone, Debug)]
pub struct WeightedCompressedDelta {
    pub raw_weight: f32,
    pub compressed: Option<CompressedDelta>,
}

impl WeightedCompressedDelta {
    pub fn new(weight: f32) -> Self {
        Self {
            raw_weight: weight,
            compressed: None,
        }
    }

    pub fn compress_weight(&mut self) {
        let bytes = self.raw_weight.to_le_bytes();
        let cd = compress_delta(&bytes);
        self.compressed = Some(cd);
    }

    pub fn decompress_weight(&self) -> f32 {
        if let Some(cd) = &self.compressed {
            let raw = decompress_delta(cd);
            let mut arr = [0u8; 4];
            arr.copy_from_slice(&raw[..4]);
            f32::from_le_bytes(arr)
        } else {
            self.raw_weight
        }
    }
}

impl WeightedDelta for WeightedCompressedDelta {
    fn weighted(&self) -> f32 {
        self.decompress_weight()
    }

    fn set_weighted(&mut self, w: f32) {
        self.raw_weight = w;
        self.compress_weight();
    }

    fn compressed_weight(&self) -> Option<&CompressedDelta> {
        self.compressed.as_ref()
    }

    fn set_compressed_weight(&mut self, cd: CompressedDelta) {
        self.compressed = Some(cd);
    }
}
