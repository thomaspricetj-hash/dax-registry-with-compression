// src/core/delta/mod.rs

// BitDrop-V2 compressed delta support
pub mod compressed;

// WeightedDelta with BitDrop-V2 compressed weight support
pub mod weighted_compressed;

// Delta traits (DeltaState, WeightedDelta, MergeableDelta)
pub mod traits;

// Concrete delta types
pub mod simple;
pub mod numeric;
pub mod zero;
