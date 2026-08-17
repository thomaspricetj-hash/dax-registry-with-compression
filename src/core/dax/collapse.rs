// src/core/dax/collapse.rs

use crate::core::dax::registry::DaxRegistry;

/// Collapse multiple deltas into a single reconstructed state.
///
/// XOR-based collapse (you can upgrade to WeightedDelta later).
pub fn collapse_states(reg: &DaxRegistry, ids: &[u64]) -> Option<Vec<u8>> {
    if ids.is_empty() {
        return None;
    }

    let mut state = reg.master().to_vec();

    for id in ids {
        if let Some(delta) = reg.get_delta_raw(*id) {
            for (i, b) in delta.iter().enumerate() {
                if i < state.len() {
                    state[i] ^= *b;
                }
            }
        } else {
            return None;
        }
    }

    Some(state)
}
