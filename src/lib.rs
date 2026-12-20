#![forbid(unsafe_code)]

pub mod framing;
pub mod halftone;
/// Experimental row codec. It is not validated for direct printer output.
pub mod m9;
pub mod raster;

pub use framing::{encode_data_block, page_trailer, FramingError, RawTobr3Framer};
pub use halftone::{
    halftone_gray8, GrayImage, HalftoneConfig, HalftoneError, ThresholdRule, ThresholdTile,
};
pub use raster::{RasterError, RasterLayout, RasterPage};

/// Driver implementation status. Protocol encoding remains intentionally
/// unavailable until verified against reference output from the vendor driver.
pub const DRIVER_MODEL: &str = "Lenovo M7206W";
