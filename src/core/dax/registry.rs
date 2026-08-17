// src/core/dax/registry.rs

use std::collections::HashMap;

use crate::core::bitdrop::{compress_delta, decompress_delta};
use crate::core::delta::compressed::CompressedDelta;

/// Full master snapshot
#[derive(Clone, Debug)]
pub struct DaxMasterState {
    pub bytes: Vec<u8>,
}

/// A single compressed delta entry
#[derive(Clone, Debug)]
pub struct DaxDeltaEntry {
    pub id: u64,
    pub compressed: CompressedDelta,
}

/// DAX registry storing master + compressed deltas
#[derive(Clone, Debug)]
pub struct DaxRegistry {
    master: DaxMasterState,
    deltas: HashMap<u64, DaxDeltaEntry>,
}

impl DaxRegistry {
    /// Create a new registry with a master snapshot
    pub fn new(master_bytes: Vec<u8>) -> Self {
        Self {
            master: DaxMasterState { bytes: master_bytes },
            deltas: HashMap::new(),
        }
    }

    /// Access master bytes
    pub fn master(&self) -> &[u8] {
        &self.master.bytes
    }

    /// Store a delta in compressed form using BitDrop Hybrid (V3/V5 auto-select)
    pub fn add_delta(&mut self, id: u64, raw_delta_bytes: Vec<u8>) {
        let compressed = compress_delta(&raw_delta_bytes);
        self.deltas.insert(id, DaxDeltaEntry { id, compressed });
    }

    /// Retrieve raw (decompressed) delta bytes for a given id
    pub fn get_delta_raw(&self, id: u64) -> Option<Vec<u8>> {
        self.deltas
            .get(&id)
            .map(|d| decompress_delta(&d.compressed))
    }

    /// Retrieve compressed delta entry
    pub fn get_delta_compressed(&self, id: u64) -> Option<&CompressedDelta> {
        self.deltas.get(&id).map(|d| &d.compressed)
    }

    /// List all delta IDs (sorted for deterministic collapse)
    pub fn delta_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self.deltas.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// Multi-delta collapse: XOR all deltas in deterministic order
    pub fn collapse(&self, ids: &[u64]) -> Option<Vec<u8>> {
        if ids.is_empty() {
            return None;
        }

        let mut state = self.master.bytes.clone();

        for id in ids {
            let delta = self.get_delta_raw(*id)?;
            for (i, b) in delta.iter().enumerate() {
                if i < state.len() {
                    state[i] ^= *b;
                }
            }
        }

        Some(state)
    }

    /// Collapse ALL deltas in registry (sorted)
    pub fn collapse_all(&self) -> Vec<u8> {
        let ids = self.delta_ids();
        self.collapse(&ids).unwrap_or_else(|| self.master.bytes.clone())
    }
}
