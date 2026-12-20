#![forbid(unsafe_code)]

pub mod halftone;
/// Experimental row codec. It is not validated for direct printer output.
pub mod m9;
pub mod raster;

pub use halftone::{
    halftone_gray8, GrayImage, HalftoneConfig, HalftoneError, ThresholdRule, ThresholdTile,
};
pub use raster::{RasterError, RasterLayout, RasterPage};

/// Driver implementation status. Protocol encoding remains intentionally
/// unavailable until verified against reference output from the vendor driver.
pub const DRIVER_MODEL: &str = "Lenovo M7206W";
