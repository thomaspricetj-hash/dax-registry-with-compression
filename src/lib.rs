// src/lib.rs

//! SyntheticMind / DAX Agent Orchestrator
//! Root library wiring for:
//! - BitDrop-V2 compression
//! - DeltaState / CompressedDelta
//! - DAX registry (master + compressed deltas)
//! - State reconstruction pipeline

pub mod core;
pub use core::*;
