use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RasterError {
    ZeroDimension,
    InvalidAlignment,
    RowLength { expected: usize, actual: usize },
    BufferLength { expected: usize, actual: usize },
    SizeOverflow,
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => write!(f, "raster dimensions must be non-zero"),
            Self::InvalidAlignment => {
                write!(f, "row alignment must be a non-zero power of two")
            }
            Self::RowLength { expected, actual } => {
                write!(f, "row length mismatch: expected {expected}, got {actual}")
            }
            Self::BufferLength { expected, actual } => {
                write!(
                    f,
                    "buffer length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::SizeOverflow => write!(f, "raster dimensions overflow addressable memory"),
        }
    }
}

impl std::error::Error for RasterError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterLayout {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

impl RasterLayout {
    pub fn packed_1bpp(width: usize, height: usize) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::ZeroDimension);
        }
        let stride = width.checked_add(7).ok_or(RasterError::SizeOverflow)? / 8;
        Ok(Self {
            width,
            height,
            stride,
        })
    }

    pub fn aligned_1bpp(
        width: usize,
        height: usize,
        alignment: usize,
    ) -> Result<Self, RasterError> {
        if width == 0 || height == 0 {
            return Err(RasterError::ZeroDimension);
        }
        if alignment == 0 || !alignment.is_power_of_two() {
            return Err(RasterError::InvalidAlignment);
        }
        let packed = width.checked_add(7).ok_or(RasterError::SizeOverflow)? / 8;
        let stride = packed
            .checked_add(alignment - 1)
            .ok_or(RasterError::SizeOverflow)?
            & !(alignment - 1);
        Ok(Self {
            width,
            height,
            stride,
        })
    }

    pub fn packed_stride(self) -> usize {
        self.width.div_ceil(8)
    }

    pub fn buffer_len(self) -> Result<usize, RasterError> {
        self.stride
            .checked_mul(self.height)
            .ok_or(RasterError::SizeOverflow)
    }

    pub fn has_partial_byte(self) -> bool {
        self.width % 8 != 0
    }
}

/// A canonical 1-bit page. Bits are MSB-first and set bits represent black
/// pixels. Unused bits and alignment bytes are always zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterPage {
    layout: RasterLayout,
    data: Vec<u8>,
}

impl RasterPage {
    pub fn from_packed_rows(width: usize, height: usize, rows: &[u8]) -> Result<Self, RasterError> {
        let layout = RasterLayout::packed_1bpp(width, height)?;
        Self::from_strided_rows(layout, rows)
    }

    pub fn from_aligned_rows(
        width: usize,
        height: usize,
        alignment: usize,
        rows: &[u8],
    ) -> Result<Self, RasterError> {
        let layout = RasterLayout::aligned_1bpp(width, height, alignment)?;
        Self::from_strided_rows(layout, rows)
    }

    fn from_strided_rows(layout: RasterLayout, rows: &[u8]) -> Result<Self, RasterError> {
        let expected = layout.buffer_len()?;
        if rows.len() != expected {
            return Err(RasterError::BufferLength {
                expected,
                actual: rows.len(),
            });
        }

        let mut data = rows.to_vec();
        let packed_stride = layout.packed_stride();
        let remainder = layout.width % 8;
        if remainder != 0 {
            let visible_mask = 0xFF << (8 - remainder);
            for row in data.chunks_exact_mut(layout.stride) {
                row[packed_stride - 1] &= visible_mask;
            }
        }
        for row in data.chunks_exact_mut(layout.stride) {
            row[packed_stride..].fill(0);
        }

        Ok(Self { layout, data })
    }

    pub fn layout(&self) -> RasterLayout {
        self.layout
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns a complete storage row, including zeroed alignment bytes.
    pub fn row(&self, index: usize) -> Option<&[u8]> {
        if index >= self.layout.height {
            return None;
        }
        let start = index * self.layout.stride;
        Some(&self.data[start..start + self.layout.stride])
    }

    /// Returns only the bytes containing visible pixels.
    pub fn visible_row(&self, index: usize) -> Option<&[u8]> {
        self.row(index)
            .map(|row| &row[..self.layout.packed_stride()])
    }

    pub fn is_blank_row(&self, index: usize) -> Option<bool> {
        self.visible_row(index)
            .map(|row| row.iter().all(|byte| *byte == 0))
    }

    pub fn is_blank(&self) -> bool {
        self.data.iter().all(|byte| *byte == 0)
    }

    pub fn black_pixel_count(&self) -> u64 {
        let packed_stride = self.layout.packed_stride();
        self.data
            .chunks_exact(self.layout.stride)
            .map(|row| {
                let full_bytes = self.layout.width / 8;
                let mut count = row[..full_bytes]
                    .iter()
                    .map(|byte| u64::from(byte.count_ones()))
                    .sum::<u64>();
                let remainder = self.layout.width % 8;
                if remainder != 0 {
                    let mask = 0xFF << (8 - remainder);
                    count += u64::from((row[packed_stride - 1] & mask).count_ones());
                }
                count
            })
            .sum()
    }

    /// Inverts visible pixels only. Row padding and unused low bits stay zero.
    pub fn invert_visible(&mut self) {
        let packed_stride = self.layout.packed_stride();
        let remainder = self.layout.width % 8;
        let tail_mask = if remainder == 0 {
            0xFF
        } else {
            0xFF << (8 - remainder)
        };

        for row in self.data.chunks_exact_mut(self.layout.stride) {
            for byte in &mut row[..packed_stride] {
                *byte = !*byte;
            }
            if remainder != 0 {
                row[packed_stride - 1] &= tail_mask;
            }
            row[packed_stride..].fill(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_stride_rounds_up_to_whole_bytes() {
        assert_eq!(RasterLayout::packed_1bpp(100, 1).unwrap().stride, 13);
        assert_eq!(RasterLayout::packed_1bpp(4961, 1).unwrap().stride, 621);
    }

    #[test]
    fn aligned_stride_rounds_up_to_alignment() {
        assert_eq!(RasterLayout::aligned_1bpp(100, 1, 4).unwrap().stride, 16);
        assert_eq!(RasterLayout::aligned_1bpp(512, 1, 4).unwrap().stride, 64);
        assert_eq!(RasterLayout::aligned_1bpp(4961, 1, 4).unwrap().stride, 624);
    }

    #[test]
    fn rejects_invalid_alignment() {
        assert_eq!(
            RasterLayout::aligned_1bpp(10, 1, 3),
            Err(RasterError::InvalidAlignment)
        );
    }

    #[test]
    fn rejects_wrong_buffer_size() {
        let err = RasterPage::from_packed_rows(100, 2, &[0; 12]).unwrap_err();
        assert_eq!(
            err,
            RasterError::BufferLength {
                expected: 26,
                actual: 12
            }
        );
    }

    #[test]
    fn exposes_rows_without_copying() {
        let page = RasterPage::from_packed_rows(16, 2, &[1, 2, 3, 4]).unwrap();
        assert_eq!(page.row(0), Some(&[1, 2][..]));
        assert_eq!(page.row(1), Some(&[3, 4][..]));
        assert_eq!(page.row(2), None);
    }

    #[test]
    fn clears_unused_bits_and_alignment_bytes() {
        let page = RasterPage::from_aligned_rows(9, 1, 4, &[0xFF, 0xFF, 0xAA, 0xBB]).unwrap();
        assert_eq!(page.data(), &[0xFF, 0x80, 0, 0]);
    }

    #[test]
    fn counts_visible_black_pixels_only() {
        let page = RasterPage::from_aligned_rows(9, 1, 4, &[0xFF, 0xFF, 0xFF, 0xFF]).unwrap();
        assert_eq!(page.black_pixel_count(), 9);
        assert!(!page.is_blank());
        assert_eq!(page.is_blank_row(0), Some(false));
    }

    #[test]
    fn visible_inversion_preserves_zero_padding() {
        let mut page =
            RasterPage::from_aligned_rows(9, 1, 4, &[0xFF, 0x80, 0xFF, 0xFF]).unwrap();
        page.invert_visible();
        assert_eq!(page.data(), &[0x00, 0x00, 0x00, 0x00]);
        assert_eq!(page.black_pixel_count(), 0);
        assert!(page.is_blank());
    }

    #[test]
    fn rejects_overflowing_buffer_dimensions() {
        assert_eq!(
            RasterLayout::packed_1bpp(usize::MAX, 2),
            Err(RasterError::SizeOverflow)
        );
    }
}
