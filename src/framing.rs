//! Linux rawtobr3 output framing for M7206W.
//!
//! The byte layout is derived from the M7206W rawtobr3 ELF:
//! - raster mode entry: ESC * b 1030 m
//! - data block: decimal(payload length + 2), 'w', 0x00, record count, payload
//! - page end: 1030M followed by form feed
//!
//! This layer reproduces the Linux filter's output framing. It is separate from
//! the row codec because the Android driver uses a different outer container.

use std::fmt;

pub const RASTER_MODE_ENTER: &[u8] = b"\x1b*b1030m";
pub const RASTER_MODE_EXIT: &[u8] = b"1030M";
pub const FORM_FEED: &[u8] = b"\x0c";
pub const RASTER_BUFFER_CAPACITY: usize = 0x4000;
const PERIODIC_FLUSH_MASK: u16 = 0x007f;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FramingError {
    EmptyRecord,
    RecordTooLarge { max: usize, actual: usize },
    LengthOverflow,
}

impl fmt::Display for FramingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRecord => write!(f, "raster record must not be empty"),
            Self::RecordTooLarge { max, actual } => {
                write!(f, "raster record is too large: maximum {max}, got {actual}")
            }
            Self::LengthOverflow => write!(f, "raster block length overflow"),
        }
    }
}

impl std::error::Error for FramingError {}

/// Encodes one rawtobr3 w data block.
///
/// The decimal length includes the two bytes following the w command:
/// a zero status byte and the number of raster records in this block.
pub fn encode_data_block(payload: &[u8], record_count: u8) -> Result<Vec<u8>, FramingError> {
    if payload.is_empty() || record_count == 0 {
        return Err(FramingError::EmptyRecord);
    }

    let declared_length = payload
        .len()
        .checked_add(2)
        .ok_or(FramingError::LengthOverflow)?;

    let mut output = Vec::with_capacity(declared_length.saturating_add(16));
    output.extend_from_slice(declared_length.to_string().as_bytes());
    output.push(b'w');
    output.push(0);
    output.push(record_count);
    output.extend_from_slice(payload);
    Ok(output)
}

/// Buffers records using the flush policy in saveDumb_1030.
///
/// A pending block is emitted before a record is appended when the new size
/// would exceed 16 KiB, or when the previous save-call count is divisible by
/// 128. The 16-bit save-call counter is not reset by a block flush.
#[derive(Debug, Clone, Default)]
pub struct RawTobr3Framer {
    pending: Vec<u8>,
    save_call_count: u16,
    block_record_count: u8,
}

impl RawTobr3Framer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    pub fn block_record_count(&self) -> u8 {
        self.block_record_count
    }

    pub fn save_call_count(&self) -> u16 {
        self.save_call_count
    }

    /// Adds one row record. Returns a block if the previous pending buffer
    /// had to be sent before this record could be appended.
    pub fn push_record(&mut self, record: &[u8]) -> Result<Option<Vec<u8>>, FramingError> {
        if record.is_empty() {
            return Err(FramingError::EmptyRecord);
        }
        if record.len() > RASTER_BUFFER_CAPACITY {
            return Err(FramingError::RecordTooLarge {
                max: RASTER_BUFFER_CAPACITY,
                actual: record.len(),
            });
        }

        let combined_len = self
            .pending
            .len()
            .checked_add(record.len())
            .ok_or(FramingError::LengthOverflow)?;
        let size_limit_reached = combined_len > RASTER_BUFFER_CAPACITY;
        let periodic_flush = self.save_call_count & PERIODIC_FLUSH_MASK == 0;

        let flushed = if size_limit_reached || periodic_flush {
            self.flush()?
        } else {
            None
        };

        self.pending.extend_from_slice(record);
        self.save_call_count = self.save_call_count.wrapping_add(1);
        self.block_record_count = self.block_record_count.wrapping_add(1);

        Ok(flushed)
    }

    /// Sends the final pending block. Returns None when the buffer is empty.
    pub fn finish(&mut self) -> Result<Option<Vec<u8>>, FramingError> {
        self.flush()
    }

    fn flush(&mut self) -> Result<Option<Vec<u8>>, FramingError> {
        if self.pending.is_empty() {
            self.block_record_count = 0;
            return Ok(None);
        }

        let payload = std::mem::take(&mut self.pending);
        let record_count = std::mem::replace(&mut self.block_record_count, 0);
        encode_data_block(&payload, record_count).map(Some)
    }
}

/// Returns the page trailer emitted by the Linux M7206W filter.
pub fn page_trailer() -> Vec<u8> {
    let mut output = Vec::with_capacity(RASTER_MODE_EXIT.len() + FORM_FEED.len());
    output.extend_from_slice(RASTER_MODE_EXIT);
    output.extend_from_slice(FORM_FEED);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_block_uses_decimal_length_then_w_and_two_header_bytes() {
        let encoded = encode_data_block(&[0xAA, 0xBB, 0xCC], 2).unwrap();
        assert_eq!(encoded, b"5w\x00\x02\xAA\xBB\xCC");
    }

    #[test]
    fn flushes_before_the_129th_record() {
        let mut framer = RawTobr3Framer::new();

        for index in 0..128u8 {
            let flushed = framer.push_record(&[index]).unwrap();
            assert!(flushed.is_none(), "unexpected flush at record {index}");
        }

        assert_eq!(framer.pending_len(), 128);
        assert_eq!(framer.block_record_count(), 128);

        let flushed = framer.push_record(&[0xFE]).unwrap().unwrap();
        assert_eq!(&flushed[..4], b"130w");
        assert_eq!(&flushed[4..6], &[0, 128]);
        assert_eq!(&flushed[6..], &(0u8..128).collect::<Vec<_>>());
        assert_eq!(framer.pending_len(), 1);
        assert_eq!(framer.block_record_count(), 1);
        assert_eq!(framer.save_call_count(), 129);
    }

    #[test]
    fn flushes_when_the_next_record_would_exceed_16_kib() {
        let mut framer = RawTobr3Framer::new();
        let large = vec![0x5A; RASTER_BUFFER_CAPACITY];

        assert!(framer.push_record(&large).unwrap().is_none());
        assert_eq!(framer.pending_len(), RASTER_BUFFER_CAPACITY);

        let flushed = framer.push_record(&[0xA5]).unwrap().unwrap();
        assert_eq!(flushed.len(), RASTER_BUFFER_CAPACITY + 8);
        assert_eq!(&flushed[..6], b"16386w");
        assert_eq!(&flushed[6..8], &[0, 1]);
        assert_eq!(framer.pending_len(), 1);
        assert_eq!(framer.block_record_count(), 1);
    }

    #[test]
    fn exact_capacity_is_allowed() {
        let mut framer = RawTobr3Framer::new();
        let large = vec![0x33; RASTER_BUFFER_CAPACITY];
        assert!(framer.push_record(&large).unwrap().is_none());
        assert_eq!(framer.pending_len(), RASTER_BUFFER_CAPACITY);
        let block = framer.finish().unwrap().unwrap();
        assert_eq!(&block[..6], b"16386w");
        assert_eq!(block.len(), RASTER_BUFFER_CAPACITY + 8);
    }

    #[test]
    fn finish_emits_pending_block_and_page_trailer_is_exact() {
        let mut framer = RawTobr3Framer::new();
        assert!(framer.push_record(&[0xFF]).unwrap().is_none());
        let block = framer.finish().unwrap().unwrap();
        assert_eq!(block, b"3w\x00\x01\xFF");
        assert_eq!(page_trailer(), b"1030M\x0C");
    }

    #[test]
    fn rejects_empty_and_oversized_records() {
        let mut framer = RawTobr3Framer::new();
        assert_eq!(framer.push_record(&[]), Err(FramingError::EmptyRecord));
        assert_eq!(
            framer.push_record(&vec![0; RASTER_BUFFER_CAPACITY + 1]),
            Err(FramingError::RecordTooLarge {
                max: RASTER_BUFFER_CAPACITY,
                actual: RASTER_BUFFER_CAPACITY + 1
            })
        );
    }

    #[test]
    fn raster_mode_entry_is_exact() {
        assert_eq!(RASTER_MODE_ENTER, b"\x1b*b1030m");
    }
}
