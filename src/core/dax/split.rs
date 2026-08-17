// src/core/dax/split.rs

/// A single fractal chunk of the master state.
#[derive(Clone, Debug)]
pub struct FractalChunk {
    pub start: usize,
    pub len: usize,
    pub data: Vec<u8>,
}

/// Fractal-split the master into recursively sized chunks.
///
/// Strategy:
/// - Start with `max_chunk_len`
/// - Recursively halve until minimum size reached
/// - Emit contiguous chunks that cover the entire master
pub fn fractal_split(master: &[u8], max_chunk_len: usize, min_chunk_len: usize) -> Vec<FractalChunk> {
    assert!(max_chunk_len >= min_chunk_len);
    assert!(min_chunk_len > 0);

    let mut chunks = Vec::new();
    let mut offset = 0;

    while offset < master.len() {
        let remaining = master.len() - offset;
        let mut chunk_len = max_chunk_len.min(remaining);

        // recursively shrink if needed
        while chunk_len > min_chunk_len && remaining < chunk_len {
            chunk_len /= 2;
        }

        let end = offset + chunk_len;
        let data = master[offset..end].to_vec();

        chunks.push(FractalChunk {
            start: offset,
            len: chunk_len,
            data,
        });

        offset = end;
    }

    chunks
}
