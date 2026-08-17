// src/core/delta/simple.rs

use crate::core::delta::traits::{DeltaState, WeightedDelta, MergeableDelta};
use crate::core::delta::weighted_compressed::WeightedCompressedDelta;

#[derive(Clone, Debug)]
pub struct SimpleDelta {
    pub patch: Vec<u8>,
    pub weight: WeightedCompressedDelta,
}

impl SimpleDelta {
    pub fn new(patch: Vec<u8>, weight: f32) -> Self {
        let mut w = WeightedCompressedDelta::new(weight);
        w.compress_weight();
        Self { patch, weight: w }
    }
}

impl DeltaState for SimpleDelta {
    fn apply(&self, master: &[u8]) -> Vec<u8> {
        let mut out = master.to_vec();
        for (i, b) in self.patch.iter().enumerate() {
            if i < out.len() {
                out[i] ^= *b;
            }
        }
        out
    }
}

impl WeightedDelta for SimpleDelta {
    fn weighted(&self) -> f32 {
        self.weight.weighted()
    }

    fn set_weighted(&mut self, w: f32) {
        self.weight.set_weighted(w);
    }

    fn compressed_weight(&self) -> Option<&crate::core::delta::compressed::CompressedDelta> {
        self.weight.compressed_weight()
    }

    fn set_compressed_weight(&mut self, cd: crate::core::delta::compressed::CompressedDelta) {
        self.weight.set_compressed_weight(cd);
    }
}

impl MergeableDelta for SimpleDelta {
    fn merge(&self, other: &Self) -> Self {
        let mut merged = self.patch.clone();
        for (i, b) in other.patch.iter().enumerate() {
            if i < merged.len() {
                merged[i] ^= *b;
            }
        }

        let mut w = WeightedCompressedDelta::new(self.weight.weighted() + other.weight.weighted());
        w.compress_weight();

        SimpleDelta {
            patch: merged,
            weight: w,
        }
    }
}
