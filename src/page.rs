//! Linux M7206W page assembly built on the experimental M9 row codec.
//!
//! Row markers and reference-row resets follow the rawtobr3 SendData_1030
//! control flow. This excludes PCL settings, the special converted-overflow
//! prefix and physical transport.

use crate::framing::{page_trailer, FramingError, RawTobr3Framer, RASTER_MODE_ENTER};
use crate::m9::{encode_row_delta, M9Error};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowMarkerMode {
    Standard,
    /// rawtobr3 emits a zero record before every odd-numbered row.
    ZeroBeforeOddRows,
    /// rawtobr3 emits an additional zero record after every row.
    ZeroAfterRows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageMarker {
    BlankRow,
    UnchangedRow,
}

impl PageMarker {
    fn byte(self) -> u8 {
        match self {
            Self::BlankRow => 0xFF,
            Self::UnchangedRow => 0x00,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageError {
    EmptyRow,
    RowWidthMismatch { expected: usize, actual: usize },
    M9(M9Error),
    Framing(FramingError),
}

impl fmt::Display for PageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRow => write!(f, "page row must not be empty"),
            Self::RowWidthMismatch { expected, actual } => {
                write!(
                    f,
                    "page row width mismatch: expected {expected}, got {actual}"
                )
            }
            Self::M9(error) => write!(f, "{error}"),
            Self::Framing(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for PageError {}

impl From<M9Error> for PageError {
    fn from(value: M9Error) -> Self {
        Self::M9(value)
    }
}

impl From<FramingError> for PageError {
    fn from(value: FramingError) -> Self {
        Self::Framing(value)
    }
}

/// Builds one Linux raster page stream.
///
/// row_bytes is the full raster storage stride, including alignment bytes.
/// Pass canonical rows with unused bits and padding bytes set to zero. The
/// first nonblank row and rows at rawtobr3's 128-record boundary use a
/// bitwise-complement reference row before M9 encoding.
#[derive(Debug)]
pub struct M7206wPageWriter {
    row_bytes: usize,
    row_index: usize,
    marker_mode: RowMarkerMode,
    previous_row: Vec<u8>,
    framer: RawTobr3Framer,
    output: Vec<u8>,
}

impl M7206wPageWriter {
    pub fn new(row_bytes: usize, marker_mode: RowMarkerMode) -> Result<Self, PageError> {
        if row_bytes == 0 {
            return Err(PageError::EmptyRow);
        }

        Ok(Self {
            row_bytes,
            row_index: 0,
            marker_mode,
            previous_row: vec![0; row_bytes],
            framer: RawTobr3Framer::new(),
            output: RASTER_MODE_ENTER.to_vec(),
        })
    }

    pub fn row_index(&self) -> usize {
        self.row_index
    }

    pub fn save_call_count(&self) -> u16 {
        self.framer.save_call_count()
    }

    pub fn push_marker(&mut self, marker: PageMarker) -> Result<(), PageError> {
        self.push_record(&[marker.byte()])
    }

    pub fn push_row(&mut self, row: &[u8]) -> Result<(), PageError> {
        if row.len() != self.row_bytes {
            return Err(PageError::RowWidthMismatch {
                expected: self.row_bytes,
                actual: row.len(),
            });
        }

        if self.marker_mode == RowMarkerMode::ZeroBeforeOddRows && self.row_index % 2 == 1 {
            self.push_marker(PageMarker::UnchangedRow)?;
        }

        let record = if row.iter().all(|byte| *byte == 0) {
            vec![PageMarker::BlankRow.byte()]
        } else {
            let reset_reference = self.row_index == 0 || self.framer.save_call_count() & 0x7F == 0;

            let inverted_reference;
            let reference = if reset_reference {
                inverted_reference = row.iter().map(|byte| !byte).collect::<Vec<_>>();
                inverted_reference.as_slice()
            } else {
                self.previous_row.as_slice()
            };

            let encoded = encode_row_delta(row, reference)?;
            if encoded == [0] {
                vec![PageMarker::UnchangedRow.byte()]
            } else {
                encoded
            }
        };

        self.push_record(&record)?;
        self.previous_row.copy_from_slice(row);

        if self.marker_mode == RowMarkerMode::ZeroAfterRows {
            self.push_marker(PageMarker::UnchangedRow)?;
        }

        self.row_index = self.row_index.checked_add(1).ok_or(PageError::EmptyRow)?;
        Ok(())
    }

    /// Flushes the last data block and appends the rawtobr3 page trailer.
    pub fn finish(mut self) -> Result<Vec<u8>, PageError> {
        if let Some(block) = self.framer.finish()? {
            self.output.extend_from_slice(&block);
        }
        self.output.extend_from_slice(&page_trailer());
        Ok(self.output)
    }

    fn push_record(&mut self, record: &[u8]) -> Result<(), PageError> {
        if let Some(block) = self.framer.push_record(record)? {
            self.output.extend_from_slice(&block);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_has_mode_entry_data_block_and_trailer() {
        let mut page = M7206wPageWriter::new(2, RowMarkerMode::Standard).unwrap();
        page.push_row(&[0x12, 0x34]).unwrap();
        let output = page.finish().unwrap();

        assert!(output.starts_with(RASTER_MODE_ENTER));
        assert!(output.ends_with(b"1030M\x0C"));
        assert!(output.windows(2).any(|part| part == b"w\x00"));
    }

    #[test]
    fn blank_and_unchanged_rows_use_distinct_markers() {
        let mut page = M7206wPageWriter::new(2, RowMarkerMode::Standard).unwrap();
        page.push_row(&[0x10, 0x20]).unwrap();
        page.push_row(&[0x10, 0x20]).unwrap();
        page.push_row(&[0, 0]).unwrap();
        let output = page.finish().unwrap();

        assert!(output.windows(2).any(|part| part == [0, 0xFF]));
        assert!(output.windows(2).any(|part| part == [0, 0x00]));
    }

    #[test]
    fn odd_row_mode_emits_zero_before_odd_rows() {
        let mut page = M7206wPageWriter::new(1, RowMarkerMode::ZeroBeforeOddRows).unwrap();
        page.push_row(&[0x80]).unwrap();
        let count_before_second_row = page.save_call_count();
        page.push_row(&[0x40]).unwrap();

        assert_eq!(page.save_call_count(), count_before_second_row + 2);
    }

    #[test]
    fn after_row_mode_emits_zero_after_each_row() {
        let mut page = M7206wPageWriter::new(1, RowMarkerMode::ZeroAfterRows).unwrap();
        page.push_row(&[0x80]).unwrap();
        assert_eq!(page.save_call_count(), 2);
        page.push_row(&[0]).unwrap();
        assert_eq!(page.save_call_count(), 4);
    }

    #[test]
    fn record_counter_forces_complement_reference_reset_at_128() {
        let mut page = M7206wPageWriter::new(1, RowMarkerMode::Standard).unwrap();
        page.push_row(&[0x80]).unwrap();

        for _ in 1..128 {
            page.push_row(&[0]).unwrap();
        }
        assert_eq!(page.save_call_count(), 128);

        page.push_row(&[0x80]).unwrap();
        assert_eq!(page.save_call_count(), 129);
    }

    #[test]
    fn rejects_wrong_row_width() {
        let mut page = M7206wPageWriter::new(2, RowMarkerMode::Standard).unwrap();
        assert_eq!(
            page.push_row(&[0xFF]),
            Err(PageError::RowWidthMismatch {
                expected: 2,
                actual: 1
            })
        );
    }

    #[test]
    fn rejects_empty_row_stride() {
        assert_eq!(
            M7206wPageWriter::new(0, RowMarkerMode::Standard).err(),
            Some(PageError::EmptyRow)
        );
    }
}
