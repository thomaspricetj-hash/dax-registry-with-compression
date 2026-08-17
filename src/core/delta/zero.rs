// src/core/delta/zero.rs

use crate::core::delta::traits::{DeltaState, WeightedDelta, MergeableDelta};
use crate::core::delta::weighted_compressed::WeightedCompressedDelta;

#[derive(Clone, Debug)]
pub struct ZeroDelta {
    pub weight: WeightedCompressedDelta,
}

impl ZeroDelta {
    pub fn new(weight: f32) -> Self {
        let mut w = WeightedCompressedDelta::new(weight);
        w.compress_weight();
        Self { weight: w }
    }
}

impl DeltaState for ZeroDelta {
    fn apply(&self, master: &[u8]) -> Vec<u8> {
        master.to_vec()
    }
}

impl WeightedDelta for ZeroDelta {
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

impl MergeableDelta for ZeroDelta {
    fn merge(&self, other: &Self) -> Self {
        let mut w = WeightedCompressedDelta::new(self.weight.weighted() + other.weight.weighted());
        w.compress_weight();
        ZeroDelta { weight: w }
    }
}
