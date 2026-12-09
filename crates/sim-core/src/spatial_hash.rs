//! Allocation-free O(N) Counting-Sort Uniform Spatial Hash Grid (40x24 cells @ 48px).
//!
//! Layout:
//!   1. Clear `counts[960]`
//!   2. Histogram pass: count entities per cell
//!   3. Prefix-sum pass: compute `offsets[961]`
//!   4. Scatter pass: write contiguous entity indices into `sorted_indices`
//! Querying a radius scans only overlapping cells' contiguous slice -> cache-friendly, 0 allocs.

use crate::config::{HASH_CELLS, HASH_CELL_SIZE, HASH_COLS, HASH_ROWS};

pub struct SpatialHash {
    counts: [u32; HASH_CELLS],
    offsets: [u32; HASH_CELLS + 1],
    cursor: [u32; HASH_CELLS],
    sorted_indices: Vec<u16>,
    active_len: usize,
}

impl SpatialHash {
    pub fn with_capacity(max_entities: usize) -> Self {
        Self {
            counts: [0; HASH_CELLS],
            offsets: [0; HASH_CELLS + 1],
            cursor: [0; HASH_CELLS],
            sorted_indices: vec![0; max_entities],
            active_len: 0,
        }
    }

    #[inline]
    pub fn cell_coords(x: f32, y: f32) -> (usize, usize) {
        let cx = ((x / HASH_CELL_SIZE) as isize).clamp(0, (HASH_COLS - 1) as isize) as usize;
        let cy = ((y / HASH_CELL_SIZE) as isize).clamp(0, (HASH_ROWS - 1) as isize) as usize;
        (cx, cy)
    }

    #[inline]
    fn cell_index(cx: usize, cy: usize) -> usize {
        cy * HASH_COLS + cx
    }

    /// Rebuilds the entire spatial index in O(N + CELLS) with zero heap allocation.
    pub fn rebuild(&mut self, xs: &[f32], ys: &[f32], len: usize) {
        let n = len.min(self.sorted_indices.len());
        self.active_len = n;
        self.counts.fill(0);

        for i in 0..n {
            let (cx, cy) = Self::cell_coords(xs[i], ys[i]);
            self.counts[Self::cell_index(cx, cy)] += 1;
        }

        let mut sum = 0u32;
        for c in 0..HASH_CELLS {
            self.offsets[c] = sum;
            self.cursor[c] = sum;
            sum += self.counts[c];
        }
        self.offsets[HASH_CELLS] = sum;

        for i in 0..n {
            let (cx, cy) = Self::cell_coords(xs[i], ys[i]);
            let cell = Self::cell_index(cx, cy);
            let dst = self.cursor[cell] as usize;
            self.sorted_indices[dst] = i as u16;
            self.cursor[cell] += 1;
        }
    }

    /// Visits every entity index whose cell overlaps the bounding box of `(x, y, radius)`.
    /// Caller performs exact squared-distance check if strict circle membership is needed.
    #[inline]
    pub fn query_rect_for_radius<F: FnMut(usize)>(&self, x: f32, y: f32, radius: f32, mut f: F) {
        if self.active_len == 0 {
            return;
        }
        let min_cx = (((x - radius) / HASH_CELL_SIZE).floor() as isize)
            .clamp(0, (HASH_COLS - 1) as isize) as usize;
        let max_cx = (((x + radius) / HASH_CELL_SIZE).floor() as isize)
            .clamp(0, (HASH_COLS - 1) as isize) as usize;
        let min_cy = (((y - radius) / HASH_CELL_SIZE).floor() as isize)
            .clamp(0, (HASH_ROWS - 1) as isize) as usize;
        let max_cy = (((y + radius) / HASH_CELL_SIZE).floor() as isize)
            .clamp(0, (HASH_ROWS - 1) as isize) as usize;

        for cy in min_cy..=max_cy {
            let row_base = cy * HASH_COLS;
            for cx in min_cx..=max_cx {
                let cell = row_base + cx;
                let start = self.offsets[cell] as usize;
                let end = self.offsets[cell + 1] as usize;
                for &idx in &self.sorted_indices[start..end] {
                    f(idx as usize);
                }
            }
        }
    }
}
