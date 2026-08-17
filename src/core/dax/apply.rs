// src/core/dax/apply.rs

use crate::core::dax::registry::DaxRegistry;

/// Reconstruct full state: master + delta.
/// XOR patch semantics (replace with your real delta logic later).
pub fn reconstruct_state(reg: &DaxRegistry, id: u64) -> Option<Vec<u8>> {
    // Use the public accessor instead of private field access
    let master = reg.master().to_vec();

    // Retrieve decompressed delta bytes
    let delta = reg.get_delta_raw(id)?;

    let mut out = master.clone();

    // Simple XOR patch (placeholder)
    for (i, b) in delta.iter().enumerate() {
        if i < out.len() {
            out[i] ^= *b;
        }
    }

    Some(out)
}
