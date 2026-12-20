//! Experimental implementation of the M9 row-delta format.
//!
//! The format has not yet been byte-compared with a captured M7206W vendor
//! output. Keep it out of the production print path until that comparison and
//! a physical printer test are complete.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum M9Error {
    EmptyRow,
    RowWidthMismatch { current: usize, reference: usize },
    TruncatedInput,
    InvalidSegmentCount,
    InvalidRepeatLength,
    RowOverflow,
    TrailingData,
}

impl fmt::Display for M9Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyRow => write!(f, "M9 rows must not be empty"),
            Self::RowWidthMismatch { current, reference } => {
                write!(
                    f,
                    "row width mismatch: current {current}, reference {reference}"
                )
            }
            Self::TruncatedInput => write!(f, "M9 row data is truncated"),
            Self::InvalidSegmentCount => write!(f, "M9 segment count is invalid"),
            Self::InvalidRepeatLength => write!(f, "M9 repeat segment is shorter than three bytes"),
            Self::RowOverflow => write!(f, "M9 segment exceeds the row width"),
            Self::TrailingData => write!(f, "M9 row contains trailing bytes"),
        }
    }
}

impl std::error::Error for M9Error {}

fn push_extended_length(output: &mut Vec<u8>, mut length: usize) {
    while length >= 255 {
        output.push(0xFF);
        length -= 255;
    }
    output.push(length as u8);
}

fn push_literal(output: &mut Vec<u8>, skip: usize, data: &[u8]) {
    debug_assert!(!data.is_empty());

    let encoded_skip = skip.min(15);
    let encoded_length = (data.len() - 1).min(7);
    output.push(((encoded_skip as u8) << 3) | encoded_length as u8);

    if skip >= 15 {
        push_extended_length(output, skip - 15);
    }
    if data.len() >= 8 {
        push_extended_length(output, data.len() - 8);
    }
    output.extend_from_slice(data);
}

fn push_repeat(output: &mut Vec<u8>, skip: usize, run_length: usize, value: u8) {
    debug_assert!(run_length >= 3);

    let encoded_skip = skip.min(3);
    let encoded_length = (run_length - 2).min(31);
    output.push(0x80 | ((encoded_skip as u8) << 5) | encoded_length as u8);

    if skip >= 3 {
        push_extended_length(output, skip - 3);
    }
    if run_length >= 33 {
        push_extended_length(output, run_length - 33);
    }
    output.push(value);
}

/// Encodes one row against its reference row.
///
/// The returned byte stream starts with the number of encoded segments.
/// Unchanged bytes are inherited from reference. Blank-row markers and
/// page-level framing are deliberately handled by a separate layer.
pub fn encode_row_delta(current: &[u8], reference: &[u8]) -> Result<Vec<u8>, M9Error> {
    if current.is_empty() {
        return Err(M9Error::EmptyRow);
    }
    if current.len() != reference.len() {
        return Err(M9Error::RowWidthMismatch {
            current: current.len(),
            reference: reference.len(),
        });
    }

    let mut output = vec![0u8];
    let mut position = 0usize;
    let mut segment_count = 0usize;
    let width = current.len();

    while position < width {
        // The legacy encoder reserves 0xFD-0xFF as special segment-count
        // values. Once 0xFD segments have been emitted, it writes the rest
        // of the row as one literal segment.
        if segment_count > 0xFC {
            push_literal(&mut output, 0, &current[position..]);
            segment_count += 1;
            break;
        }

        let mut skip = 0usize;
        while position + skip < width && current[position + skip] == reference[position + skip] {
            skip += 1;
        }
        position += skip;

        if position == width {
            break;
        }

        let mut difference_length = 0usize;
        while position + difference_length < width
            && current[position + difference_length] != reference[position + difference_length]
        {
            difference_length += 1;
        }

        if difference_length <= 2 {
            push_literal(
                &mut output,
                skip,
                &current[position..position + difference_length],
            );
            segment_count += 1;
            position += difference_length;
            continue;
        }

        let end = position + difference_length;
        let mut cursor = position;
        let mut first_segment_skip = skip;

        while cursor < end {
            if segment_count > 0xFC {
                position = cursor;
                break;
            }

            let has_repeat = cursor + 2 < end
                && current[cursor] == current[cursor + 1]
                && current[cursor + 1] == current[cursor + 2];

            if has_repeat {
                let start = cursor;
                cursor += 3;
                while cursor < end && current[cursor] == current[cursor - 1] {
                    cursor += 1;
                }

                push_repeat(
                    &mut output,
                    first_segment_skip,
                    cursor - start,
                    current[cursor - 1],
                );
            } else {
                let start = cursor;
                let mut next_repeat = end;
                let mut probe = cursor;

                while probe + 2 < end {
                    if current[probe] == current[probe + 1]
                        && current[probe + 1] == current[probe + 2]
                    {
                        next_repeat = probe;
                        break;
                    }
                    probe += 1;
                }

                cursor = next_repeat;
                push_literal(&mut output, first_segment_skip, &current[start..cursor]);
            }

            segment_count += 1;
            first_segment_skip = 0;
        }

        if cursor == end {
            position = end;
        }
    }

    output[0] = segment_count as u8;
    Ok(output)
}

fn read_byte(input: &[u8], cursor: &mut usize) -> Result<u8, M9Error> {
    let value = *input.get(*cursor).ok_or(M9Error::TruncatedInput)?;
    *cursor += 1;
    Ok(value)
}

fn read_extended_length(input: &[u8], cursor: &mut usize) -> Result<usize, M9Error> {
    let mut length = 0usize;
    loop {
        let byte = usize::from(read_byte(input, cursor)?);
        if byte == 0xFF {
            length = length.checked_add(255).ok_or(M9Error::RowOverflow)?;
        } else {
            return length.checked_add(byte).ok_or(M9Error::RowOverflow);
        }
    }
}

/// Decodes a row delta by applying it to a copy of the reference row.
pub fn decode_row_delta(encoded: &[u8], reference: &[u8]) -> Result<Vec<u8>, M9Error> {
    if reference.is_empty() {
        return Err(M9Error::EmptyRow);
    }
    let segment_count = *encoded.first().ok_or(M9Error::TruncatedInput)?;
    if segment_count == 0xFF {
        return Err(M9Error::InvalidSegmentCount);
    }

    let mut output = reference.to_vec();
    let mut cursor = 1usize;
    let mut position = 0usize;

    for _ in 0..segment_count {
        let control = read_byte(encoded, &mut cursor)?;
        let is_repeat = control & 0x80 != 0;

        let (skip_field, skip_limit, length_field, length_base, length_limit) = if is_repeat {
            (
                usize::from((control >> 5) & 0x03),
                3usize,
                usize::from(control & 0x1F),
                2usize,
                31usize,
            )
        } else {
            (
                usize::from((control >> 3) & 0x0F),
                15usize,
                usize::from(control & 0x07),
                1usize,
                7usize,
            )
        };

        let skip_extension = if skip_field == skip_limit {
            read_extended_length(encoded, &mut cursor)?
        } else {
            0
        };
        let length_extension = if length_field == length_limit {
            read_extended_length(encoded, &mut cursor)?
        } else {
            0
        };

        let skip = skip_field
            .checked_add(skip_extension)
            .ok_or(M9Error::RowOverflow)?;
        let length = length_base
            .checked_add(length_field)
            .and_then(|value| value.checked_add(length_extension))
            .ok_or(M9Error::RowOverflow)?;

        position = position.checked_add(skip).ok_or(M9Error::RowOverflow)?;
        let end = position.checked_add(length).ok_or(M9Error::RowOverflow)?;
        if end > output.len() {
            return Err(M9Error::RowOverflow);
        }

        if is_repeat {
            if length < 3 {
                return Err(M9Error::InvalidRepeatLength);
            }
            let value = read_byte(encoded, &mut cursor)?;
            output[position..end].fill(value);
        } else {
            let data_end = cursor.checked_add(length).ok_or(M9Error::TruncatedInput)?;
            let data = encoded
                .get(cursor..data_end)
                .ok_or(M9Error::TruncatedInput)?;
            output[position..end].copy_from_slice(data);
            cursor = data_end;
        }

        position = end;
    }

    if cursor != encoded.len() {
        return Err(M9Error::TrailingData);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_row_has_zero_segments() {
        let row = [0x12, 0x34, 0x56];
        let encoded = encode_row_delta(&row, &row).unwrap();
        assert_eq!(encoded, [0]);
        assert_eq!(decode_row_delta(&encoded, &row).unwrap(), row);
    }

    #[test]
    fn encodes_literal_then_repeat_then_literal() {
        let reference = [0u8; 8];
        let current = [1, 2, 7, 7, 7, 8, 9, 0];
        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded[0], 3);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn encodes_separated_changes_with_leading_skip() {
        let reference = [0u8; 12];
        let mut current = reference;
        current[2] = 4;
        current[6..9].fill(9);

        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded[0], 2);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn literal_skip_and_length_extensions_match_boundaries() {
        let reference = [0u8; 25];
        let mut current = reference;
        current[16..25].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9]);

        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(&encoded[..4], &[1, 0x7F, 1, 1]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn repeat_skip_and_length_extensions_match_boundaries() {
        let reference = [0u8; 36];
        let mut current = reference;
        current[3..].fill(0x55);

        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded, [1, 0xFF, 0, 0, 0x55]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn falls_back_after_reserved_segment_count_range() {
        let reference = [0u8; 510];
        let mut current = reference;
        for index in (0..current.len()).step_by(2) {
            current[index] = 1;
        }

        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded[0], 254);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn randomized_rows_round_trip() {
        let mut seed = 0x1234_5678u32;
        for case in 0..300 {
            let mut reference = vec![0u8; 257];
            let mut current = vec![0u8; 257];

            for index in 0..257 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                reference[index] = (seed >> 24) as u8;
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                current[index] = (seed >> 24) as u8;
            }

            if case % 3 == 0 {
                current[32..64].copy_from_slice(&reference[32..64]);
            }
            if case % 4 == 0 {
                current[96..128].fill(0xA5);
            }

            let encoded = encode_row_delta(&current, &reference).unwrap();
            assert_eq!(
                decode_row_delta(&encoded, &reference).unwrap(),
                current,
                "case {case}"
            );
        }
    }

    #[test]
    fn literal_extensions_cover_multiple_255_byte_chunks() {
        let reference = vec![0u8; 263];
        let current: Vec<u8> = (0..263)
            .map(|index| if index % 2 == 0 { 0x11 } else { 0x22 })
            .collect();
        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(&encoded[..4], &[1, 0x07, 0xFF, 0x00]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn repeat_extensions_cover_multiple_255_byte_chunks() {
        let reference = vec![0u8; 288];
        let current = vec![0x5A; 288];
        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded, [1, 0x9F, 0xFF, 0x00, 0x5A]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn literal_skip_extension_accepts_exact_255_chunk() {
        let reference = vec![0u8; 271];
        let mut current = reference.clone();
        current[270] = 1;
        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded, [1, 0x78, 0xFF, 0x00, 1]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn repeat_skip_extension_accepts_exact_255_chunk() {
        let reference = vec![0u8; 261];
        let mut current = reference.clone();
        current[258..].fill(0x37);
        let encoded = encode_row_delta(&current, &reference).unwrap();
        assert_eq!(encoded, [1, 0xE1, 0xFF, 0x00, 0x37]);
        assert_eq!(decode_row_delta(&encoded, &reference).unwrap(), current);
    }

    #[test]
    fn rejects_truncated_and_overflowing_rows() {
        assert_eq!(
            decode_row_delta(&[1, 0x07], &[0; 8]),
            Err(M9Error::TruncatedInput)
        );
        assert_eq!(
            decode_row_delta(&[1, 0x07, 1, 2, 3, 4, 5, 6, 7, 8], &[0; 4]),
            Err(M9Error::RowOverflow)
        );
    }
}
