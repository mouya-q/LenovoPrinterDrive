//! Single-page PJL/PCL job setup recovered from rawtobr3::BeginSendData.
//!
//! The raster row stream is emitted separately by M7206wPageWriter. This
//! module assembles the preceding PJL/PCL settings and the job-ending UEL.
//! The result is still experimental until byte-compared with a captured
//! vendor-driver run and printed on a physical M7206W.

use crate::command::{PCL_RESET, PJL_ENTER_PCL, UEL_PJL};
use crate::page::{M7206wPageWriter, PageError, RowMarkerMode};
use crate::settings::{PrintResolution, PrintSettings, SettingsError};
use std::fmt;

const JOB_NAME: &[u8] = b"@PJL JOB NAME=\"Linux print job\"\n";
const JOB_END: &[u8] = b"@PJL EOJ NAME=\"Linux print job\"\n";

const RAS1200_OFF: &[u8] = b"@PJL SET RAS1200MODE = OFF\n";
const RAS1200_TRUE: &[u8] = b"@PJL SET RAS1200MODE = TRUE\n";
const RES_300: &[u8] = b"@PJL SET RESOLUTION = 300\n";
const RES_600: &[u8] = b"@PJL SET RESOLUTION = 600\n";
const RES_1200: &[u8] = b"@PJL SET RESOLUTION = 1200\n";
const PAPER_SPEED_HALF: &[u8] = b"@PJL SET PAPERFEEDSPEED=HALF\n";
const PAPER_SPEED_FULL: &[u8] = b"@PJL SET PAPERFEEDSPEED=FULL\n";
const HQM_ON: &[u8] = b"@PJL SET HQMMODE = ON\n";
const ECONO_ON: &[u8] = b"@PJL SET ECONOMODE = ON\n";
const ECONO_OFF: &[u8] = b"@PJL SET ECONOMODE = OFF\n";
const ORIENTATION_PORTRAIT: &[u8] = b"@PJL SET ORIENTATION = PORTRAIT\n";
const PAGE_PROTECT_AUTO: &[u8] = b"@PJL SET PAGEPROTECT = AUTO\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverFlags {
    digits: [u8; 16],
}

impl DriverFlags {
    /// The Linux filter passes sixteen zero digits for the M7206W.
    pub const fn m7206w_default() -> Self {
        Self {
            digits: *b"0000000000000000",
        }
    }

    pub fn parse(value: &str) -> Result<Self, JobError> {
        let bytes = value.as_bytes();
        if bytes.len() != 16 || !bytes.iter().all(u8::is_ascii_digit) {
            return Err(JobError::InvalidFlags);
        }

        let mut digits = [0u8; 16];
        digits.copy_from_slice(bytes);
        Ok(Self { digits })
    }

    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.digits
    }

    fn first_flag_is_even(self) -> bool {
        (self.digits[0] - b'0') & 1 == 0
    }

    fn second_flag_is_even(self) -> bool {
        ((self.digits[1] - b'0') >> 1) & 1 == 0
    }

    fn second_flag_is_odd(self) -> bool {
        (self.digits[1] - b'0') & 1 != 0
    }
}

impl Default for DriverFlags {
    fn default() -> Self {
        Self::m7206w_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobError {
    InvalidFlags,
    EmptyRaster,
    InvalidRasterStride { stride: usize, length: usize },
    Settings(SettingsError),
    Page(PageError),
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFlags => write!(f, "driver flags must contain exactly 16 ASCII digits"),
            Self::EmptyRaster => write!(f, "raster input must contain at least one row"),
            Self::InvalidRasterStride { stride, length } => write!(
                f,
                "raster byte length {length} is not a multiple of row stride {stride}"
            ),
            Self::Settings(error) => write!(f, "{error}"),
            Self::Page(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for JobError {}

impl From<PageError> for JobError {
    fn from(value: PageError) -> Self {
        Self::Page(value)
    }
}

impl From<SettingsError> for JobError {
    fn from(value: SettingsError) -> Self {
        Self::Settings(value)
    }
}

fn append_resolution_pjl(output: &mut Vec<u8>, resolution: PrintResolution, flags: DriverFlags) {
    match resolution {
        PrintResolution::Dpi300 => {
            if flags.second_flag_is_even() {
                output.extend_from_slice(RAS1200_OFF);
            }
            output.extend_from_slice(RES_300);
        }
        PrintResolution::Dpi600 => {
            if flags.second_flag_is_even() {
                output.extend_from_slice(RAS1200_OFF);
            }
            output.extend_from_slice(RES_600);
            if flags.second_flag_is_odd() {
                output.extend_from_slice(HQM_ON);
            }
        }
        PrintResolution::Dpi1200 => {
            output.extend_from_slice(RES_1200);
            output.extend_from_slice(PAPER_SPEED_HALF);
        }
        PrintResolution::Hq1200A => {
            output.extend_from_slice(RES_600);
            output.extend_from_slice(RAS1200_TRUE);
        }
        PrintResolution::Hq1200B => {
            output.extend_from_slice(RES_1200);
            output.extend_from_slice(PAPER_SPEED_FULL);
        }
        PrintResolution::Dpi600x300 => {
            if flags.second_flag_is_even() {
                output.extend_from_slice(RAS1200_OFF);
            }
            output.extend_from_slice(RES_600);
        }
    }
}

/// Builds the PJL/PCL settings sequence before the raster mode command.
///
/// This reproduces the stable M7206W BeginSendData branches. Paper is named
/// through PJL here; paper-specific vendor PCL size descriptors are not yet
/// included because their selection/escape framing still needs a golden-byte
/// comparison with the original filter.
pub fn build_job_preamble(
    settings: PrintSettings,
    flags: DriverFlags,
) -> Result<Vec<u8>, JobError> {
    let settings = settings.validate()?;
    let mut output = Vec::with_capacity(512);
    output.extend_from_slice(UEL_PJL);

    if flags.first_flag_is_even() {
        output.extend_from_slice(JOB_NAME);
    }

    append_resolution_pjl(&mut output, settings.resolution, flags);
    output.extend_from_slice(if settings.toner_save {
        ECONO_ON
    } else {
        ECONO_OFF
    });

    if let Some(source_command) = settings.source.pjl_command() {
        output.extend_from_slice(source_command);
    }
    output.extend_from_slice(settings.media.pjl_command());

    if let crate::settings::SleepTimeout::Minutes(minutes) = settings.sleep {
        output.extend_from_slice(b"@PJL DEFAULT AUTOSLEEP=ON\n");
        output.extend_from_slice(b"@PJL DEFAULT TIMEOUTSLEEP=");
        output.extend_from_slice(minutes.to_string().as_bytes());
        output.push(b'\n');
        output.extend_from_slice(b"@PJL SET AUTOSLEEP=ON\n");
        output.extend_from_slice(b"@PJL SET TIMEOUTSLEEP=");
        output.extend_from_slice(minutes.to_string().as_bytes());
        output.push(b'\n');
    }

    output.extend_from_slice(ORIENTATION_PORTRAIT);
    if settings.paper.pcl_size_command().is_none() {
        output.extend_from_slice(b"@PJL SET PAPER = ");
        output.extend_from_slice(settings.paper.driver_name().as_bytes());
        output.push(b'\n');
    }
    output.extend_from_slice(PAGE_PROTECT_AUTO);
    output.extend_from_slice(PJL_ENTER_PCL);
    output.extend_from_slice(PCL_RESET);

    if let Some(paper_command) = settings.paper.pcl_size_command() {
        output.extend_from_slice(paper_command);
    }
    append_pcl_resolution(&mut output, settings.resolution);

    if let Some(manual_feed) = settings.source.manual_feed_pcl_command() {
        output.extend_from_slice(manual_feed);
    }

    if settings.copies > 1 {
        output.extend_from_slice(b"\x1b&l");
        output.extend_from_slice(settings.copies.to_string().as_bytes());
        output.extend_from_slice(b"X");
    }

    if let Some(duplex_command) = settings.duplex.pcl_command() {
        output.extend_from_slice(duplex_command);
    }

    Ok(output)
}

fn append_pcl_resolution(output: &mut Vec<u8>, resolution: PrintResolution) {
    match resolution {
        PrintResolution::Dpi300 => {
            output.extend_from_slice(b"\x1b&u1200D");
            output.extend_from_slice(b"\x1b*t600R");
        }
        PrintResolution::Dpi600 => {
            output.extend_from_slice(b"\x1b&u1200D");
            output.extend_from_slice(b"\x1b*t1200R");
        }
        PrintResolution::Dpi1200 => {
            output.extend_from_slice(b"\x1b&u1200D");
            output.extend_from_slice(b"\x1b*t1200R");
        }
        PrintResolution::Hq1200A => {
            output.extend_from_slice(b"\x1b&u600D");
            output.extend_from_slice(b"\x1b*t600R");
        }
        PrintResolution::Hq1200B => {
            output.extend_from_slice(b"\x1b&u300D");
            output.extend_from_slice(b"\x1b*t300R");
        }
        PrintResolution::Dpi600x300 => {
            output.extend_from_slice(b"\x1b&u150D");
            output.extend_from_slice(b"\x1b*t150R");
        }
    }
}

/// Builds one complete experimental M7206W page job from fixed-width 1-bit rows.
///
/// This combines PJL/PCL setup, rawtobr3 raster mode and data blocks, and the
/// job footer. It remains a reference-development function; paper-size PCL
/// descriptors are not yet reproduced.
pub fn assemble_page_job(
    settings: PrintSettings,
    flags: DriverFlags,
    row_bytes: usize,
    rows: &[u8],
    marker_mode: RowMarkerMode,
) -> Result<Vec<u8>, JobError> {
    settings.validate()?;
    if row_bytes == 0 || rows.len() % row_bytes != 0 {
        return Err(JobError::InvalidRasterStride {
            stride: row_bytes,
            length: rows.len(),
        });
    }
    if rows.is_empty() {
        return Err(JobError::EmptyRaster);
    }

    let mut output = build_job_preamble(settings, flags)?;
    let mut page = M7206wPageWriter::new(row_bytes, marker_mode)?;
    for row in rows.chunks_exact(row_bytes) {
        page.push_row(row)?;
    }
    output.extend_from_slice(&page.finish()?);
    append_job_footer(&mut output, flags);
    Ok(output)
}

/// Appends the rawtobr3 end-of-job UEL sequence.
///
/// The original filter emits the EOJ record when the low bit of its first
/// model flag is clear, then emits the final UEL in either case.
pub fn append_job_footer(output: &mut Vec<u8>, flags: DriverFlags) {
    if flags.first_flag_is_even() {
        output.extend_from_slice(UEL_PJL);
        output.extend_from_slice(JOB_END);
    }
    output.extend_from_slice(UEL_PJL);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{DuplexMode, MediaType, PaperSource, PrintResolution, SleepTimeout};

    #[test]
    fn default_preamble_matches_m7206w_linux_options() {
        let output =
            build_job_preamble(PrintSettings::default(), DriverFlags::m7206w_default()).unwrap();

        assert!(output.starts_with(UEL_PJL));
        assert!(output
            .windows(26)
            .any(|part| part == b"@PJL SET RESOLUTION = 600\n"));
        assert!(output
            .windows(25)
            .any(|part| part == b"@PJL SET ECONOMODE = OFF\n"));
        assert!(output
            .windows(28)
            .any(|part| part == b"@PJL SET SOURCETRAY = TRAY1\n"));
        assert!(output
            .windows(29)
            .any(|part| part == b"@PJL SET MEDIATYPE = REGULAR\n"));
        assert!(!output.ends_with(PCL_RESET));
        assert!(output.windows(2).any(|part| part == b"\x1bE"));
    }

    #[test]
    fn paper_commands_follow_rawtobr3_table() {
        let a4 = build_job_preamble(PrintSettings::default(), DriverFlags::default()).unwrap();
        assert!(a4
            .windows(b"\x1b&l4096a26a6d1E".len())
            .any(|part| part == b"\x1b&l4096a26a6d1E"));
        assert!(!a4
            .windows(b"@PJL SET PAPER = A4\n".len())
            .any(|part| part == b"@PJL SET PAPER = A4\n"));

        let folio = build_job_preamble(
            PrintSettings {
                paper: crate::settings::PaperSize::Folio,
                ..PrintSettings::default()
            },
            DriverFlags::default(),
        )
        .unwrap();
        assert!(folio
            .windows(b"@PJL SET PAPER = FOLIO\n".len())
            .any(|part| part == b"@PJL SET PAPER = FOLIO\n"));
    }

    #[test]
    fn resolution_branches_follow_begin_send_data() {
        let flags = DriverFlags::default();

        let dpi300 = build_job_preamble(
            PrintSettings {
                resolution: PrintResolution::Dpi300,
                ..PrintSettings::default()
            },
            flags,
        )
        .unwrap();
        assert!(dpi300
            .windows(26)
            .any(|part| part == b"@PJL SET RESOLUTION = 300\n"));

        let dpi1200 = build_job_preamble(
            PrintSettings {
                resolution: PrintResolution::Dpi1200,
                ..PrintSettings::default()
            },
            flags,
        )
        .unwrap();
        assert!(dpi1200
            .windows(56)
            .any(|part| part == b"@PJL SET RESOLUTION = 1200\n@PJL SET PAPERFEEDSPEED=HALF\n"));

        let hq1200a = build_job_preamble(
            PrintSettings {
                resolution: PrintResolution::Hq1200A,
                ..PrintSettings::default()
            },
            flags,
        )
        .unwrap();
        assert!(hq1200a
            .windows(54)
            .any(|part| part == b"@PJL SET RESOLUTION = 600\n@PJL SET RAS1200MODE = TRUE\n"));
    }

    #[test]
    fn custom_flags_change_the_resolution_options() {
        let flags = DriverFlags::parse("0300000000000000").unwrap();
        let output = build_job_preamble(PrintSettings::default(), flags).unwrap();

        assert!(output
            .windows(22)
            .any(|part| part == b"@PJL SET HQMMODE = ON\n"));
        assert!(!output
            .windows(27)
            .any(|part| part == b"@PJL SET RAS1200MODE = OFF\n"));
    }

    #[test]
    fn sleep_manual_feed_copies_and_duplex_commands_are_included() {
        let settings = PrintSettings {
            source: PaperSource::Manual,
            media: MediaType::ThickPaper,
            sleep: SleepTimeout::Minutes(5),
            copies: 3,
            duplex: DuplexMode::ManualLongEdge,
            toner_save: true,
            ..PrintSettings::default()
        };
        let output = build_job_preamble(settings, DriverFlags::default()).unwrap();

        assert!(output
            .windows(24)
            .any(|part| part == b"@PJL SET ECONOMODE = ON\n"));
        assert!(output
            .windows(24)
            .any(|part| part == b"@PJL SET TIMEOUTSLEEP=5\n"));
        assert!(output.windows(5).any(|part| part == b"\x1b&l2H"));
        assert!(output.windows(5).any(|part| part == b"\x1b&l3X"));
        assert!(output.windows(5).any(|part| part == b"\x1b&l1S"));
    }

    #[test]
    fn footer_emits_eoj_only_for_even_first_flag() {
        let mut default = Vec::new();
        append_job_footer(&mut default, DriverFlags::default());
        assert!(default.windows(JOB_END.len()).any(|part| part == JOB_END));
        assert!(default.ends_with(UEL_PJL));

        let mut odd = Vec::new();
        append_job_footer(&mut odd, DriverFlags::parse("1000000000000000").unwrap());
        assert!(!odd.windows(JOB_END.len()).any(|part| part == JOB_END));
        assert!(odd.ends_with(UEL_PJL));
    }

    #[test]
    fn assembles_a_complete_experimental_page_job() {
        let rows = [0x80, 0x40, 0x20];
        let output = assemble_page_job(
            PrintSettings::default(),
            DriverFlags::default(),
            1,
            &rows,
            RowMarkerMode::Standard,
        )
        .unwrap();

        assert!(output.starts_with(UEL_PJL));
        assert!(output.windows(8).any(|part| part == b"\x1b*b1030m"));
        assert!(output.windows(6).any(|part| part == b"1030M\x0C"));
        assert!(output.windows(JOB_END.len()).any(|part| part == JOB_END));
        assert!(output.ends_with(UEL_PJL));
    }

    #[test]
    fn rejects_unaligned_or_empty_raster_input() {
        assert_eq!(
            assemble_page_job(
                PrintSettings::default(),
                DriverFlags::default(),
                0,
                &[0x80],
                RowMarkerMode::Standard,
            ),
            Err(JobError::InvalidRasterStride {
                stride: 0,
                length: 1,
            })
        );
        assert_eq!(
            assemble_page_job(
                PrintSettings::default(),
                DriverFlags::default(),
                2,
                &[0x80],
                RowMarkerMode::Standard,
            ),
            Err(JobError::InvalidRasterStride {
                stride: 2,
                length: 1,
            })
        );
        assert_eq!(
            assemble_page_job(
                PrintSettings::default(),
                DriverFlags::default(),
                2,
                &[],
                RowMarkerMode::Standard,
            ),
            Err(JobError::EmptyRaster)
        );
    }

    #[test]
    fn rejects_bad_flag_strings() {
        assert_eq!(DriverFlags::parse("000"), Err(JobError::InvalidFlags));
        assert_eq!(
            DriverFlags::parse("000000000000000x"),
            Err(JobError::InvalidFlags)
        );
    }
}
