// src/core/delta/numeric.rs

use crate::core::delta::traits::{DeltaState, WeightedDelta, MergeableDelta};
use crate::core::delta::weighted_compressed::WeightedCompressedDelta;

#[derive(Clone, Debug)]
pub struct NumericDelta {
    pub patch: Vec<i32>,
    pub weight: WeightedCompressedDelta,
}

impl NumericDelta {
    pub fn new(patch: Vec<i32>, weight: f32) -> Self {
        let mut w = WeightedCompressedDelta::new(weight);
        w.compress_weight();
        Self { patch, weight: w }
    }
}

impl DeltaState for NumericDelta {
    fn apply(&self, master: &[u8]) -> Vec<u8> {
        let mut out = master.to_vec();
        for (i, v) in self.patch.iter().enumerate() {
            if i < out.len() {
                let new_val = (out[i] as i32 + v).clamp(0, 255);
                out[i] = new_val as u8;
            }
        }
        out
    }
}

impl WeightedDelta for NumericDelta {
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

impl MergeableDelta for NumericDelta {
    fn merge(&self, other: &Self) -> Self {
        let mut merged = self.patch.clone();
        for (i, v) in other.patch.iter().enumerate() {
            if i < merged.len() {
                merged[i] += v;
            }
        }

        let mut w = WeightedCompressedDelta::new(self.weight.weighted() + other.weight.weighted());
        w.compress_weight();

        NumericDelta {
            patch: merged,
            weight: w,
        }
    }
}
