use crate::raster::{RasterError, RasterPage};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdRule {
    /// Set a black output bit when the input gray value is <= the matrix value.
    DarkerThanThreshold,
    /// Set a black output bit when (255 - gray) is >= the matrix value.
    InvertedGrayAtLeastThreshold,
    /// Linux rawtobr3 rule: set a black bit when gray is strictly greater than the threshold.
    M7206wLinuxGreaterThanThreshold,
    /// Android LenovoPrint rule: gray == 0, or (255 - gray) > threshold.
    M7206wAndroid,
}

#[derive(Debug, Clone, Copy)]
pub struct GrayImage<'a> {
    pub data: &'a [u8],
    pub width: usize,
    pub height: usize,
    pub stride: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct ThresholdTile<'a> {
    pub values: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct HalftoneConfig {
    pub output_alignment: usize,
    pub rule: ThresholdRule,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxThresholdTable {
    EightRows,
    SixteenA,
    SixteenB,
    ThirtyTwoA,
    ThirtyTwoB,
}

impl LinuxThresholdTable {
    pub const fn rows(self) -> usize {
        match self {
            Self::EightRows => 8,
            Self::SixteenA | Self::SixteenB => 16,
            Self::ThirtyTwoA | Self::ThirtyTwoB => 32,
        }
    }

    pub const fn matrix_address(self) -> u32 {
        match self {
            Self::EightRows => 0x0805_0540,
            Self::SixteenA => 0x0805_0640,
            Self::SixteenB => 0x0805_0840,
            Self::ThirtyTwoA => 0x0805_0C40,
            Self::ThirtyTwoB => 0x0805_1040,
        }
    }

    pub const fn byte_len(self) -> usize {
        self.rows() * 32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinuxHalftoneProfile {
    pub table: LinuxThresholdTable,
}

impl LinuxHalftoneProfile {
    /// Selects the table using the mode word at config+8 and submode at config+4.
    pub const fn from_driver_values(mode: u16, submode: u16) -> Self {
        let table = match mode {
            2 | 6 => {
                if submode == 2 || submode == 5 {
                    LinuxThresholdTable::SixteenB
                } else {
                    LinuxThresholdTable::SixteenA
                }
            }
            3 | 5 => LinuxThresholdTable::ThirtyTwoB,
            4 => LinuxThresholdTable::ThirtyTwoA,
            _ => LinuxThresholdTable::EightRows,
        };
        Self { table }
    }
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
    image: GrayImage<'_>,
    tile: ThresholdTile<'_>,
    config: HalftoneConfig,
) -> Result<RasterPage, HalftoneError> {
    halftone_gray8_with_row_offset(image, tile, config, 0)
}

/// Linux rawtobr3 path. The selected table must be 32 columns wide and have
/// the row count prescribed by the driver mode. The matrix row counter is
/// incremented before the first raster row, and the output is 4-byte aligned.
pub fn halftone_gray8_linux(
    image: GrayImage<'_>,
    tile: ThresholdTile<'_>,
    profile: LinuxHalftoneProfile,
) -> Result<RasterPage, HalftoneError> {
    if tile.width != 32 || tile.height != profile.table.rows() {
        return Err(HalftoneError::InvalidMatrix);
    }

    halftone_gray8_with_row_offset(
        image,
        tile,
        HalftoneConfig {
            output_alignment: 4,
            rule: ThresholdRule::M7206wLinuxGreaterThanThreshold,
        },
        1,
    )
}

fn halftone_gray8_with_row_offset(
    image: GrayImage<'_>,
    tile: ThresholdTile<'_>,
    config: HalftoneConfig,
    row_offset: usize,
) -> Result<RasterPage, HalftoneError> {
    if image.width == 0 || image.height == 0 {
        return Err(HalftoneError::ZeroDimension);
    }
    if tile.width == 0
        || tile.height == 0
        || tile.width.checked_mul(tile.height) != Some(tile.values.len())
    {
        return Err(HalftoneError::InvalidMatrix);
    }
    if image.stride < image.width {
        return Err(HalftoneError::InputStrideTooSmall);
    }
    let expected = image
        .stride
        .checked_mul(image.height)
        .ok_or(HalftoneError::ZeroDimension)?;
    if image.data.len() != expected {
        return Err(HalftoneError::InputLength {
            expected,
            actual: image.data.len(),
        });
    }
    if config.output_alignment == 0 || !config.output_alignment.is_power_of_two() {
        return Err(HalftoneError::InvalidOutputAlignment);
    }

    let packed_stride = image
        .width
        .checked_add(7)
        .ok_or(HalftoneError::ZeroDimension)?
        / 8;
    let stride = packed_stride
        .checked_add(config.output_alignment - 1)
        .map(|value| value & !(config.output_alignment - 1))
        .ok_or(HalftoneError::ZeroDimension)?;
    let output_len = stride
        .checked_mul(image.height)
        .ok_or(HalftoneError::ZeroDimension)?;
    let mut output = vec![0u8; output_len];

    for y in 0..image.height {
        let input_row = y * image.stride;
        let output_row = y * stride;
        let matrix_y = (y % tile.height + row_offset % tile.height) % tile.height;

        for x in 0..image.width {
            let gray = image.data[input_row + x];
            let threshold = tile.values[matrix_y * tile.width + (x % tile.width)];
            let black = match config.rule {
                ThresholdRule::DarkerThanThreshold => gray <= threshold,
                ThresholdRule::InvertedGrayAtLeastThreshold => 255 - gray >= threshold,
                ThresholdRule::M7206wLinuxGreaterThanThreshold => gray > threshold,
                ThresholdRule::M7206wAndroid => gray == 0 || 255 - gray > threshold,
            };
            if black {
                output[output_row + (x / 8)] |= 0x80 >> (x % 8);
            }
        }
    }

    Ok(RasterPage::from_aligned_rows(
        image.width,
        image.height,
        config.output_alignment,
        &output,
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(data: &[u8], width: usize, height: usize, stride: usize) -> GrayImage<'_> {
        GrayImage {
            data,
            width,
            height,
            stride,
        }
    }

    fn tile(values: &[u8], width: usize, height: usize) -> ThresholdTile<'_> {
        ThresholdTile {
            values,
            width,
            height,
        }
    }

    fn config(output_alignment: usize, rule: ThresholdRule) -> HalftoneConfig {
        HalftoneConfig {
            output_alignment,
            rule,
        }
    }

    #[test]
    fn packs_pixels_msb_first_and_aligns_rows() {
        let pixels = [0, 255, 0, 255, 0, 255, 0, 255, 0];
        let page = halftone_gray8(
            image(&pixels, 9, 1, 9),
            tile(&[0], 1, 1),
            config(4, ThresholdRule::DarkerThanThreshold),
        )
        .unwrap();

        assert_eq!(page.layout().stride, 4);
        assert_eq!(page.data(), &[0b1010_1010, 0b1000_0000, 0, 0]);
    }

    #[test]
    fn repeats_threshold_tile_in_both_directions() {
        let pixels = [0, 255, 255, 0];
        let page = halftone_gray8(
            image(&pixels, 2, 2, 2),
            tile(&[0, 255], 2, 1),
            config(1, ThresholdRule::DarkerThanThreshold),
        )
        .unwrap();

        assert_eq!(page.data(), &[0b1100_0000, 0b0100_0000]);
    }

    #[test]
    fn supports_inverted_gray_rule() {
        let pixels = [0, 255];
        let page = halftone_gray8(
            image(&pixels, 2, 1, 2),
            tile(&[255], 1, 1),
            config(1, ThresholdRule::InvertedGrayAtLeastThreshold),
        )
        .unwrap();

        assert_eq!(page.data(), &[0b1000_0000]);
    }

    #[test]
    fn m7206w_android_rule_uses_strict_threshold_and_zero_special_case() {
        let pixels = [0, 254, 253, 255];
        let thresholds = [255, 1, 1, 0];
        let page = halftone_gray8(
            image(&pixels, 4, 1, 4),
            tile(&thresholds, 4, 1),
            config(1, ThresholdRule::M7206wAndroid),
        )
        .unwrap();

        assert_eq!(page.data(), &[0b1010_0000]);
    }


    #[test]
    fn linux_profile_selects_vendor_matrix_geometry() {
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(2, 2).table,
            LinuxThresholdTable::SixteenB
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(6, 5).table,
            LinuxThresholdTable::SixteenB
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(2, 3).table,
            LinuxThresholdTable::SixteenA
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(3, 0).table,
            LinuxThresholdTable::ThirtyTwoB
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(5, 0).table,
            LinuxThresholdTable::ThirtyTwoB
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(4, 0).table,
            LinuxThresholdTable::ThirtyTwoA
        );
        assert_eq!(
            LinuxHalftoneProfile::from_driver_values(1, 0).table,
            LinuxThresholdTable::EightRows
        );
    }

    #[test]
    fn linux_halftone_uses_strict_comparison_and_starts_on_matrix_row_one() {
        let pixels = [100u8; 16];
        let mut thresholds = vec![0u8; 32 * 16];
        thresholds[32..64].fill(100);
        let page = halftone_gray8_linux(
            image(&pixels, 8, 2, 8),
            tile(&thresholds, 32, 16),
            LinuxHalftoneProfile::from_driver_values(2, 2),
        )
        .unwrap();

        assert_eq!(page.layout().stride, 4);
        assert_eq!(page.data(), &[0, 0, 0, 0, 0xFF, 0, 0, 0]);
    }

    #[test]
    fn linux_halftone_rejects_wrong_matrix_geometry() {
        let pixels = [0u8; 8];
        let thresholds = vec![0u8; 8 * 8];
        assert_eq!(
            halftone_gray8_linux(
                image(&pixels, 8, 1, 8),
                tile(&thresholds, 8, 8),
                LinuxHalftoneProfile::from_driver_values(2, 2)
            ),
            Err(HalftoneError::InvalidMatrix)
        );
    }

    #[test]
    fn rejects_invalid_input_and_matrix() {
        let pixels = [0, 0];
        assert_eq!(
            halftone_gray8(
                image(&pixels, 3, 1, 2),
                tile(&[0], 1, 1),
                config(1, ThresholdRule::DarkerThanThreshold)
            ),
            Err(HalftoneError::InputStrideTooSmall)
        );
        assert_eq!(
            halftone_gray8(
                image(&[0], 1, 1, 1),
                tile(&[], 0, 1),
                config(1, ThresholdRule::DarkerThanThreshold)
            ),
            Err(HalftoneError::InvalidMatrix)
        );
        assert_eq!(
            halftone_gray8(
                image(&[0], 1, 1, 1),
                tile(&[0], 1, 1),
                config(0, ThresholdRule::DarkerThanThreshold)
            ),
            Err(HalftoneError::InvalidOutputAlignment)
        );
    }
}
