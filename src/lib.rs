#![forbid(unsafe_code)]

pub mod command;
pub mod framing;
pub mod halftone;
pub mod job;
/// Experimental row codec. It is not validated for direct printer output.
pub mod m9;
pub mod page;
pub mod raster;
pub mod settings;

pub use command::{append_command, command_payload, CommandError};
pub use job::{
    append_job_footer, assemble_page_job, build_job_preamble, DriverFlags, JobError,
};
pub use framing::{encode_data_block, page_trailer, FramingError, RawTobr3Framer};
pub use halftone::{
    halftone_gray8, halftone_gray8_linux, GrayImage, HalftoneConfig, HalftoneError,
    LinuxHalftoneProfile, LinuxThresholdTable, ThresholdRule, ThresholdTile,
};
pub use page::{M7206wPageWriter, PageError, PageMarker, RowMarkerMode};
pub use raster::{RasterError, RasterLayout, RasterPage};
pub use settings::{
    DuplexMode, MediaType, PaperSize, PaperSource, PrintResolution, PrintSettings, SettingsError,
    SleepTimeout,
};

/// Driver implementation status. The row codec remains experimental until
/// it is compared with reference output from the vendor driver.
pub const DRIVER_MODEL: &str = "Lenovo M7206W";
