use crate::raster::{RasterError, RasterPage};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdRule {
    /// Set a black output bit when the input gray value is <= the matrix value.
    DarkerThanThreshold,
    /// Set a black output bit when (255 - gray) is >= the matrix value.
    InvertedGrayAtLeastThreshold,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HalftoneError {
    ZeroDimension,
    InvalidMatrix,
    InvalidOutputAlignment,
    InputStrideTooSmall,
    InputLength { expected: usize, actual: usize },
    Raster(RasterError),
}

impl fmt::Display for HalftoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimension => write!(f, "image dimensions must be non-zero"),
            Self::InvalidMatrix => write!(f, "threshold matrix dimensions or data are invalid"),
            Self::InvalidOutputAlignment => {
                write!(f, "output alignment must be a non-zero power of two")
            }
            Self::InputStrideTooSmall => write!(f, "input stride is smaller than image width"),
            Self::InputLength { expected, actual } => {
                write!(
                    f,
                    "input length mismatch: expected {expected}, got {actual}"
                )
            }
            Self::Raster(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for HalftoneError {}

impl From<RasterError> for HalftoneError {
    fn from(value: RasterError) -> Self {
        Self::Raster(value)
    }
}

/// Converts an 8-bit grayscale image to an MSB-first, 1-bit raster.
///
/// The threshold tile repeats horizontally and vertically. A set output bit
/// represents a black pixel. This is a generic ordered-dither primitive; the
/// vendor matrix and exact M7206W polarity still require reference validation.
pub fn halftone_gray8(
    input: &[u8],
    width: usize,
    height: usize,
    input_stride: usize,
    thresholds: &[u8],
    threshold_width: usize,
    threshold_height: usize,
    output_alignment: usize,
    rule: ThresholdRule,
) -> Result<RasterPage, HalftoneError> {
    if width == 0 || height == 0 {
        return Err(HalftoneError::ZeroDimension);
    }
    if threshold_width == 0
        || threshold_height == 0
        || threshold_width.checked_mul(threshold_height) != Some(thresholds.len())
    {
        return Err(HalftoneError::InvalidMatrix);
    }
    if input_stride < width {
        return Err(HalftoneError::InputStrideTooSmall);
    }
    let expected = input_stride
        .checked_mul(height)
        .ok_or(HalftoneError::InputLength {
            expected: usize::MAX,
            actual: input.len(),
        })?;
    if input.len() != expected {
        return Err(HalftoneError::InputLength {
            expected,
            actual: input.len(),
        });
    }

    if output_alignment == 0 || !output_alignment.is_power_of_two() {
        return Err(HalftoneError::InvalidOutputAlignment);
    }
    let packed_stride = width.checked_add(7).ok_or(HalftoneError::ZeroDimension)? / 8;
    let stride = packed_stride
        .checked_add(output_alignment - 1)
        .map(|value| value & !(output_alignment - 1))
        .ok_or(HalftoneError::ZeroDimension)?;
    let output_len = stride
        .checked_mul(height)
        .ok_or(HalftoneError::ZeroDimension)?;
    let mut output = vec![0u8; output_len];

    for y in 0..height {
        let input_row = y * input_stride;
        let output_row = y * stride;
        let matrix_y = y % threshold_height;

        for x in 0..width {
            let gray = input[input_row + x];
            let threshold = thresholds[matrix_y * threshold_width + (x % threshold_width)];
            let black = match rule {
                ThresholdRule::DarkerThanThreshold => gray <= threshold,
                ThresholdRule::InvertedGrayAtLeastThreshold => 255 - gray >= threshold,
            };
            if black {
                output[output_row + (x / 8)] |= 0x80 >> (x % 8);
            }
        }
    }

    Ok(RasterPage::from_aligned_rows(
        width,
        height,
        output_alignment,
        &output,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_pixels_msb_first_and_aligns_rows() {
        let image = [0, 255, 0, 255, 0, 255, 0, 255, 0];
        let page = halftone_gray8(
            &image,
            9,
            1,
            9,
            &[0],
            1,
            1,
            4,
            ThresholdRule::DarkerThanThreshold,
        )
        .unwrap();

        assert_eq!(page.layout().stride, 4);
        assert_eq!(page.data(), &[0b1010_1010, 0b1000_0000, 0, 0]);
    }

    #[test]
    fn repeats_threshold_tile_in_both_directions() {
        let image = [0, 255, 255, 0];
        let page = halftone_gray8(
            &image,
            2,
            2,
            2,
            &[0, 255],
            2,
            1,
            1,
            ThresholdRule::DarkerThanThreshold,
        )
        .unwrap();

        assert_eq!(page.data(), &[0b1100_0000, 0b0100_0000]);
    }

    #[test]
    fn supports_inverted_gray_rule() {
        let page = halftone_gray8(
            &[0, 255],
            2,
            1,
            2,
            &[255],
            1,
            1,
            1,
            ThresholdRule::InvertedGrayAtLeastThreshold,
        )
        .unwrap();

        assert_eq!(page.data(), &[0b1000_0000]);
    }

    #[test]
    fn rejects_invalid_input_and_matrix() {
        assert_eq!(
            halftone_gray8(
                &[0, 0],
                2,
                1,
                2,
                &[0],
                1,
                1,
                1,
                ThresholdRule::DarkerThanThreshold
            ),
            Err(HalftoneError::InputStrideTooSmall)
        );
        assert_eq!(
            halftone_gray8(
                &[0],
                1,
                1,
                1,
                &[],
                0,
                1,
                1,
                ThresholdRule::DarkerThanThreshold
            ),
            Err(HalftoneError::InvalidMatrix)
        );
        assert_eq!(
            halftone_gray8(
                &[0],
                1,
                1,
                1,
                &[0],
                1,
                1,
                0,
                ThresholdRule::DarkerThanThreshold
            ),
            Err(HalftoneError::InvalidOutputAlignment)
        );
    }
}
