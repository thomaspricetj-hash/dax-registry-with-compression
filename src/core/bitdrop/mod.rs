// src/core/bitdrop/mod.rs

pub use crate::core::delta::compressed::{CompressedDelta, BitDropMeta};

use rayon::prelude::*;
use std::arch::x86_64::*;

const ZERO_RUN: u8 = 0xF8;
const PATTERN_RUN: u8 = 0xF9;
const RAW_ESCAPE: u8 = 0xFA;

const CHUNK_SIZE: usize = 256 * 1024;

// =========================================================
// PUBLIC API (HYBRID: V3 for DAX deltas, V5 for raw data)
// =========================================================

pub fn compress_delta(raw: &[u8]) -> CompressedDelta {
    // HARD RULE:
    // If this is a DAX delta (patch), ALWAYS use V3.
    if is_dax_delta(raw) {
        return compress_v3(raw);
    }

    // Sparse raw → V3
    if is_sparse(raw) {
        return compress_v3(raw);
    }

    // Dense raw → V5
    bitdrop_v5_hybrid_compress(raw)
}

pub fn decompress_delta(cd: &CompressedDelta) -> Vec<u8> {
    // If V3 markers exist → V3
    if looks_like_v3(&cd.data) {
        return decompress_v3(cd);
    }

    // Otherwise V5
    bitdrop_v5_hybrid_decompress(&cd.data, cd.meta.original_len)
}

// =========================================================
// MODE DETECTION (DAX-safe)
// =========================================================

fn is_dax_delta(raw: &[u8]) -> bool {
    // DAX deltas ALWAYS satisfy:
    // - small values (0–3)
    // - XOR semantics
    // - patch-like structure
    raw.iter().all(|&b| b <= 3)
}

fn is_sparse(raw: &[u8]) -> bool {
    if raw.is_empty() {
        return true;
    }

    let mut zeros = 0usize;
    for &b in raw.iter().step_by(16) {
        if b == 0 {
            zeros += 1;
        }
    }

    let samples = (raw.len() + 15) / 16;
    let zero_ratio = zeros as f64 / samples as f64;

    zero_ratio > 0.30
}

fn looks_like_v3(data: &[u8]) -> bool {
    data.iter().any(|&b| b == ZERO_RUN || b == PATTERN_RUN || b == RAW_ESCAPE)
}

// =========================================================
// BitDrop‑V3 (RLE) — round-trip-safe XOR-compatible codec
// =========================================================

fn compress_v3(raw: &[u8]) -> CompressedDelta {
    let mut data = Vec::new();
    let mut i = 0;

    while i < raw.len() {
        let b = raw[i];

        if b == 0 {
            let mut run = 1;
            while i + run < raw.len() && raw[i + run] == 0 {
                run += 1;
            }
            data.push(ZERO_RUN);
            data.push(run as u8);
            i += run;
            continue;
        }

        let mut run = 1;
        while i + run < raw.len() && raw[i + run] == b {
            run += 1;
        }

        if run >= 4 {
            data.push(PATTERN_RUN);
            data.push(b);
            data.push(run as u8);
            i += run;
            continue;
        }

        if b == ZERO_RUN || b == PATTERN_RUN || b == RAW_ESCAPE {
            data.push(RAW_ESCAPE);
        }
        data.push(b);

        i += 1;
    }

    CompressedDelta {
        data,
        meta: BitDropMeta {
            original_len: raw.len(),
            zero_regions: 0,
            bitplanes: 0,
        },
    }
}

fn decompress_v3(cd: &CompressedDelta) -> Vec<u8> {
    let mut out = Vec::with_capacity(cd.meta.original_len);
    let mut i = 0;

    while i < cd.data.len() && out.len() < cd.meta.original_len {
        let b = cd.data[i];

        match b {
            ZERO_RUN => {
                let run = cd.data[i + 1] as usize;
                out.extend(std::iter::repeat(0u8).take(run));
                i += 2;
            }
            PATTERN_RUN => {
                let byte = cd.data[i + 1];
                let run = cd.data[i + 2] as usize;
                out.extend(std::iter::repeat(byte).take(run));
                i += 3;
            }
            RAW_ESCAPE => {
                out.push(cd.data[i + 1]);
                i += 2;
            }
            _ => {
                out.push(b);
                i += 1;
            }
        }
    }

    out.resize(cd.meta.original_len, 0);
    out
}

// =========================================================
// BitDrop‑V5 Hybrid (SIMD + delta-of-delta + bitplanes)
// =========================================================

fn bitdrop_v5_hybrid_compress(raw: &[u8]) -> CompressedDelta {
    let len = raw.len();
    let chunks: Vec<&[u8]> = raw.chunks(CHUNK_SIZE).collect();

    let compressed_chunks: Vec<Vec<u8>> = chunks
        .par_iter()
        .enumerate()
        .map(|(chunk_idx, chunk)| compress_chunk_v5(chunk, chunk_idx * CHUNK_SIZE))
        .collect();

    let mut data = Vec::with_capacity(
        compressed_chunks.iter().map(|c| c.len()).sum()
    );

    for c in compressed_chunks {
        data.extend_from_slice(&c);
    }

    CompressedDelta {
        data,
        meta: BitDropMeta {
            original_len: len,
            zero_regions: 0,
            bitplanes: 8,
        },
    }
}

fn bitdrop_v5_hybrid_decompress(data: &[u8], original_len: usize) -> Vec<u8> {
    decompress_v5(data, original_len)
}

// =========================================================
// V5 internals (unchanged)
// =========================================================

#[inline]
fn compress_chunk_v5(chunk: &[u8], base_index: usize) -> Vec<u8> {
    let len = chunk.len();
    if len == 0 {
        return Vec::new();
    }

    let mut dod = vec![0u8; len];
    compute_delta_of_delta_simd(chunk, &mut dod);

    let bitplanes = collapse_bitplanes(&dod);

    let mut out = Vec::with_capacity(len / 8);

    for (plane_idx, plane) in bitplanes.iter().enumerate() {
        let plane_ptr = plane.as_ptr();
        let plane_len = plane.len();
        let mut i = 0usize;

        unsafe {
            while i + 32 <= plane_len {
                let v = _mm256_loadu_si256(plane_ptr.add(i) as *const __m256i);
                let zeros = _mm256_set1_epi8(0);
                let cmp = _mm256_cmpeq_epi8(v, zeros);
                let mask = _mm256_movemask_epi8(cmp) as u32;

                if mask != 0xFFFF_FFFF {
                    for offset in 0..32 {
                        let bit = (mask >> offset) & 1;
                        let is_non_zero = 1 ^ bit;
                        if is_non_zero != 0 {
                            let idx = base_index + i + offset;
                            let val = *plane_ptr.add(i + offset);

                            out.push(plane_idx as u8);
                            out.extend_from_slice(&(idx as u32).to_le_bytes());
                            out.push(val);
                        }
                    }
                }

                i += 32;
            }

            while i < plane_len {
                let b = *plane_ptr.add(i);
                let is_non_zero = (b != 0) as u8;
                if is_non_zero != 0 {
                    let idx = base_index + i;
                    out.push(plane_idx as u8);
                    out.extend_from_slice(&(idx as u32).to_le_bytes());
                    out.push(b);
                }
                i += 1;
            }
        }
    }

    out
}

#[inline]
fn compute_delta_of_delta_simd(input: &[u8], out: &mut [u8]) {
    let len = input.len();
    if len == 0 {
        return;
    }

    out[0] = input[0];

    let ptr_in = input.as_ptr();
    let ptr_out = out.as_mut_ptr();

    let mut i = 1usize;

    unsafe {
        while i + 32 <= len {
            let curr = _mm256_loadu_si256(ptr_in.add(i) as *const __m256i);
            let prev = _mm256_loadu_si256(ptr_in.add(i - 1) as *const __m256i);

            let delta = _mm256_sub_epi8(curr, prev);
            _mm256_storeu_si256(ptr_out.add(i) as *mut __m256i, delta);

            i += 32;
        }

        while i < len {
            let c = *ptr_in.add(i);
            let p = *ptr_in.add(i - 1);
            *ptr_out.add(i) = c.wrapping_sub(p);
            i += 1;
        }
    }
}

#[inline]
fn collapse_bitplanes(dod: &[u8]) -> [Vec<u8>; 8] {
    let len = dod.len();
    let mut planes: [Vec<u8>; 8] = [
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
        Vec::with_capacity(len),
    ];

    for &b in dod {
        for bit in 0..8 {
            let mask = 1u8 << bit;
            let v = ((b & mask) != 0) as u8;
            planes[bit].push(v);
        }
    }

    planes
}

#[inline]
fn decompress_v5(data: &[u8], original_len: usize) -> Vec<u8> {
    let mut planes: [Vec<u8>; 8] = [
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
        vec![0u8; original_len],
    ];

    let mut i = 0usize;
    while i + 6 <= data.len() {
        let plane_idx = data[i] as usize;
        let idx = u32::from_le_bytes([
            data[i + 1],
            data[i + 2],
            data[i + 3],
            data[i + 4],
        ]) as usize;
        let val = data[i + 5];

        if plane_idx < 8 && idx < original_len {
            planes[plane_idx][idx] = val;
        }

        i += 6;
    }

    let mut dod = vec![0u8; original_len];
    for pos in 0..original_len {
        let mut b = 0u8;
        for bit in 0..8 {
            let v = planes[bit][pos];
            if v != 0 {
                b |= 1u8 << bit;
            }
        }
        dod[pos] = b;
    }

    let mut out = vec![0u8; original_len];
    if original_len == 0 {
        return out;
    }

    out[0] = dod[0];

    for i in 1..original_len {
        out[i] = out[i - 1].wrapping_add(dod[i]);
    }

    out
}



