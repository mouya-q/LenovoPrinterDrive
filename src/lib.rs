#![forbid(unsafe_code)]

pub mod halftone;
pub mod raster;

pub use halftone::{halftone_gray8, HalftoneError, ThresholdRule};
pub use raster::{RasterError, RasterLayout, RasterPage};

/// Driver implementation status. Protocol encoding remains intentionally
/// unavailable until verified against reference output from the vendor driver.
pub const DRIVER_MODEL: &str = "Lenovo M7206W";
