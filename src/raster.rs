use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RasterError {
    ZeroDimension,
    RowLength { expected: usize, actual: usize },
    BufferLength { expected: usize, actual: usize },
    SizeOverflow,
}

impl fmt::Display for RasterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => write!(f, "raster dimensions must be non-zero"),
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
            return Err(RasterError::SizeOverflow);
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

    pub fn buffer_len(self) -> Result<usize, RasterError> {
        self.stride
            .checked_mul(self.height)
            .ok_or(RasterError::SizeOverflow)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterPage {
    layout: RasterLayout,
    data: Vec<u8>,
}

impl RasterPage {
    pub fn from_packed_rows(width: usize, height: usize, rows: &[u8]) -> Result<Self, RasterError> {
        let layout = RasterLayout::packed_1bpp(width, height)?;
        let expected = layout.buffer_len()?;
        if rows.len() != expected {
            return Err(RasterError::BufferLength {
                expected,
                actual: rows.len(),
            });
        }
        Ok(Self {
            layout,
            data: rows.to_vec(),
        })
    }

    pub fn from_aligned_rows(
        width: usize,
        height: usize,
        alignment: usize,
        rows: &[u8],
    ) -> Result<Self, RasterError> {
        let layout = RasterLayout::aligned_1bpp(width, height, alignment)?;
        let expected = layout.buffer_len()?;
        if rows.len() != expected {
            return Err(RasterError::BufferLength {
                expected,
                actual: rows.len(),
            });
        }
        Ok(Self {
            layout,
            data: rows.to_vec(),
        })
    }

    pub fn layout(&self) -> RasterLayout {
        self.layout
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn row(&self, index: usize) -> Option<&[u8]> {
        if index >= self.layout.height {
            return None;
        }
        let start = index * self.layout.stride;
        Some(&self.data[start..start + self.layout.stride])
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
}
