// src/core/delta/traits.rs

use crate::core::delta::compressed::CompressedDelta;

pub trait DeltaState {
    fn apply(&self, master: &[u8]) -> Vec<u8>;
}

pub trait WeightedDelta {
    fn weighted(&self) -> f32;
    fn set_weighted(&mut self, w: f32);

    fn compressed_weight(&self) -> Option<&CompressedDelta> {
        None
    }

    fn set_compressed_weight(&mut self, _cd: CompressedDelta) {}
}

pub trait MergeableDelta {
    fn merge(&self, other: &Self) -> Self;
}
