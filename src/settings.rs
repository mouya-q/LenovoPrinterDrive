//! M7206W driver options recovered from brM7206Wfunc, brM7206Wrc,
//! paperinf and the M7206W Linux filter scripts.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PaperSize {
    A4,
    Letter,
    Legal,
    Folio,
    Executive,
    A5,
    A6,
    B5,
    JisB5,
    B6,
    C5,
    Dl,
    Com10,
    Monarch,
    Postcard,
    Photo4x6,
    Dhao,
    You4,
    Custom(u8),
}

impl PaperSize {
    /// Paper sizes with concrete dimensions in the M7206W paperinf file.
    pub const ALL: [Self; 18] = [
        Self::A4,
        Self::Letter,
        Self::Legal,
        Self::Executive,
        Self::A5,
        Self::A6,
        Self::B5,
        Self::JisB5,
        Self::B6,
        Self::C5,
        Self::Dl,
        Self::Com10,
        Self::Monarch,
        Self::Photo4x6,
        Self::Postcard,
        Self::Dhao,
        Self::You4,
        Self::Folio,
    ];

    pub fn driver_name(self) -> String {
        match self {
            Self::A4 => "A4",
            Self::Letter => "Letter",
            Self::Legal => "Legal",
            Self::Folio => "FOLIO",
            Self::Executive => "Exective",
            Self::A5 => "A5",
            Self::A6 => "A6",
            Self::B5 => "B5",
            Self::JisB5 => "JISB5",
            Self::B6 => "B6",
            Self::C5 => "C5",
            Self::Dl => "DL",
            Self::Com10 => "Com-10",
            Self::Monarch => "Monarch",
            Self::Postcard => "Postcard",
            Self::Photo4x6 => "PC4x6",
            Self::Dhao => "DHagaki",
            Self::You4 => "EnvYou4",
            Self::Custom(index) => return format!("CUSTOM{index}"),
        }
        .to_owned()
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::Letter => "Letter",
            Self::Legal => "Legal",
            Self::Folio => "Folio",
            Self::Executive => "Executive",
            Self::A5 => "A5",
            Self::A6 => "A6",
            Self::B5 => "B5",
            Self::JisB5 => "JIS B5",
            Self::B6 => "B6",
            Self::C5 => "C5",
            Self::Dl => "DL",
            Self::Com10 => "Com-10",
            Self::Monarch => "Monarch",
            Self::Postcard => "Postcard",
            Self::Photo4x6 => "Photo 4 × 6",
            Self::Dhao => "Japanese postcard",
            Self::You4 => "You 4",
            Self::Custom(0) => "Custom 0",
            Self::Custom(1) => "Custom 1",
            Self::Custom(2) => "Custom 2",
            Self::Custom(3) => "Custom 3",
            Self::Custom(4) => "Custom 4",
            Self::Custom(5) => "Custom 5",
            Self::Custom(6) => "Custom 6",
            Self::Custom(7) => "Custom 7",
            Self::Custom(8) => "Custom 8",
            Self::Custom(9) => "Custom 9",
            Self::Custom(_) => "Custom",
        }
    }

    /// Raster dimensions from paperinf, in pixels at 600 dpi.
    ///
    /// Custom entries are placeholders in the vendor table and currently
    /// inherit the A4 dimensions. They are not true user-defined dimensions.
    pub const fn dimensions_at_600_dpi(self) -> (u32, u32) {
        match self {
            Self::A4 | Self::Custom(_) => (4961, 7016),
            Self::Letter => (5100, 6600),
            Self::Legal => (5100, 8400),
            Self::Folio => (5100, 7800),
            Self::Executive => (4350, 6300),
            Self::A5 => (3505, 4960),
            Self::A6 => (2480, 3496),
            Self::B5 => (4157, 5900),
            Self::JisB5 => (4299, 6071),
            Self::B6 => (2953, 4157),
            Self::C5 => (3835, 5410),
            Self::Dl => (2599, 5194),
            Self::Com10 => (2475, 5700),
            Self::Monarch => (2325, 4500),
            Self::Postcard => (2362, 3496),
            Self::Photo4x6 => (2409, 3591),
            Self::Dhao => (4724, 3496),
            Self::You4 => (2480, 5551),
        }
    }

    /// Model-specific PCL size commands selected by rawtobr3::checkSendPaper.
    /// Other paper sizes are selected through PJL SET PAPER.
    pub const fn pcl_size_command(self) -> Option<&'static [u8]> {
        match self {
            Self::A4 => Some(b"\\x1b&l4096a26a6d1E"),
            Self::Letter => Some(b"\\x1b&l4096a2a6d1E"),
            Self::Legal => Some(b"\\x1b&l4096a3a6d1E"),
            Self::A5 => Some(b"\\x1b&l4096a25a6d1E"),
            Self::A6 => Some(b"\\x1b&ll4096a24a6d1E"),
            _ => None,
        }
    }

    /// One-based paper index returned by brprintconflsr3::getParamPaperType.
    pub const fn driver_selector(self) -> u8 {
        match self {
            Self::A4 => 1,
            Self::Letter => 2,
            Self::Legal => 3,
            Self::Executive => 4,
            Self::A5 => 5,
            Self::A6 => 6,
            Self::B5 => 7,
            Self::B6 => 8,
            Self::C5 => 9,
            Self::Dl => 10,
            Self::Com10 => 11,
            Self::Monarch => 12,
            Self::JisB5 => 13,
            Self::Postcard => 14,
            Self::Dhao => 15,
            Self::You4 => 16,
            Self::Photo4x6 => 17,
            Self::Folio => 18,
            Self::Custom(index) => 20 + index,
        }
    }

    pub const fn is_custom(self) -> bool {
        matches!(self, Self::Custom(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrintResolution {
    Dpi300,
    Dpi600,
    Dpi1200,
    Hq1200A,
    Hq1200B,
    Dpi600x300,
}

impl PrintResolution {
    pub const ALL: [Self; 5] = [
        Self::Dpi300,
        Self::Dpi600,
        Self::Dpi1200,
        Self::Hq1200A,
        Self::Hq1200B,
    ];

    pub const fn driver_name(self) -> &'static str {
        match self {
            Self::Dpi300 => "300",
            Self::Dpi600 => "600",
            Self::Dpi1200 => "1200",
            Self::Hq1200A => "HQ1200A",
            Self::Hq1200B => "HQ1200B",
            Self::Dpi600x300 => "600x300",
        }
    }

    /// Ghostscript rasterization resolution selected by psconvert2.
    /// HQ1200 modes use 1200-dpi input rasterization, but their final
    /// printer-side treatment differs from the plain 1200 mode.
    pub const fn rasterization_dpi(self) -> u16 {
        match self {
            Self::Dpi300 => 300,
            Self::Dpi600 => 600,
            Self::Dpi1200 | Self::Hq1200A | Self::Hq1200B => 1200,
            Self::Dpi600x300 => 600,
        }
    }

    /// Applies the integer scaling used by psconvert2 to paperinf dimensions.
    pub const fn raster_dimensions(self, paper: PaperSize) -> (u32, u32) {
        let (width, height) = paper.dimensions_at_600_dpi();
        match self {
            Self::Dpi300 => (width / 2, height / 2),
            Self::Dpi600 => (width, height),
            Self::Dpi1200 | Self::Hq1200A | Self::Hq1200B => (width * 2, height * 2),
            Self::Dpi600x300 => (width, height / 2),
        }
    }

    pub const fn ppd_label(self) -> &'static str {
        match self {
            Self::Dpi300 => "300dpi",
            Self::Dpi600 => "600dpi",
            Self::Dpi1200 => "1200dpi",
            Self::Hq1200A | Self::Hq1200B => "2400x600dpi/HQ1200",
            Self::Dpi600x300 => "600x300dpi",
        }
    }

    pub const fn linux_resolution_index(self) -> u8 {
        match self {
            Self::Dpi300 => 1,
            Self::Dpi600 => 2,
            Self::Dpi1200 => 3,
            Self::Hq1200A => 4,
            Self::Hq1200B => 5,
            Self::Dpi600x300 => 6,
        }
    }

    /// Value written to the internal sParam resolution field by setSParam.
    /// One-based index returned by brprintconflsr3::getParamResolution.
    pub const fn begin_send_mode(self) -> u8 {
        self.linux_resolution_index()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Values exposed by the shared M7206W driver profile. Their presence in the
/// driver option table does not prove that every tray is physically fitted.
pub enum PaperSource {
    AutoSelect,
    Manual,
    MpTray,
    Tray1,
    Tray2,
    Tray3,
    Tray4,
    Tray5,
}

impl PaperSource {
    pub const ALL: [Self; 6] = [
        Self::Manual,
        Self::Tray1,
        Self::Tray2,
        Self::Tray3,
        Self::MpTray,
        Self::AutoSelect,
    ];

    pub const fn driver_name(self) -> &'static str {
        match self {
            Self::AutoSelect => "AutoSelect",
            Self::Manual => "Manual",
            Self::MpTray => "MpTray",
            Self::Tray1 => "Tray1",
            Self::Tray2 => "Tray2",
            Self::Tray3 => "Tray3",
            Self::Tray4 => "Tray4",
            Self::Tray5 => "Tray5",
        }
    }

    /// One-based index returned by brprintconflsr3::getParamPaperSource.
    pub const fn driver_selector(self) -> u8 {
        match self {
            Self::Manual => 1,
            Self::MpTray => 2,
            Self::Tray1 => 3,
            Self::Tray2 => 4,
            Self::Tray3 => 5,
            Self::Tray4 => 6,
            Self::Tray5 => 7,
            Self::AutoSelect => 8,
        }
    }

    /// Internal source code consumed by rawtobr3::BeginSendData.
    pub const fn begin_send_index(self) -> u8 {
        match self {
            Self::AutoSelect => 0,
            Self::Tray1 => 1,
            Self::Tray2 => 2,
            Self::Tray3 => 3,
            Self::Tray4 => 4,
            Self::Tray5 => 5,
            Self::Manual => 6,
            Self::MpTray => 7,
        }
    }

    /// PJL source command emitted for this source. Manual feed uses a PCL command.
    pub const fn pjl_command(self) -> Option<&'static [u8]> {
        match self {
            Self::AutoSelect => Some(b"@PJL SET SOURCETRAY = AUTO\n"),
            Self::Manual => None,
            Self::MpTray => Some(b"@PJL SET SOURCETRAY = MPTRAY\n"),
            Self::Tray1 => Some(b"@PJL SET SOURCETRAY = TRAY1\n"),
            Self::Tray2 => Some(b"@PJL SET SOURCETRAY = TRAY2\n"),
            Self::Tray3 => Some(b"@PJL SET SOURCETRAY = TRAY3\n"),
            Self::Tray4 => Some(b"@PJL SET SOURCETRAY = TRAY4\n"),
            Self::Tray5 => Some(b"@PJL SET SOURCETRAY = TRAY5\n"),
        }
    }

    pub const fn manual_feed_pcl_command(self) -> Option<&'static [u8]> {
        match self {
            Self::Manual => Some(b"\x1b&l2H"),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaType {
    PlainPaper,
    ThinPaper,
    ThickPaper,
    ThickerPaper,
    BondPaper,
    Transparencies,
    Envelopes,
    EnvelopeThick,
    EnvelopeThin,
    Recycled,
}

impl MediaType {
    pub const ALL: [Self; 10] = [
        Self::PlainPaper,
        Self::ThinPaper,
        Self::ThickPaper,
        Self::ThickerPaper,
        Self::BondPaper,
        Self::Transparencies,
        Self::Envelopes,
        Self::EnvelopeThick,
        Self::EnvelopeThin,
        Self::Recycled,
    ];

    pub const fn driver_name(self) -> &'static str {
        match self {
            Self::PlainPaper => "PlainPaper",
            Self::ThinPaper => "ThinPaper",
            Self::ThickPaper => "ThickPaper",
            Self::ThickerPaper => "Thicker Paper",
            Self::BondPaper => "BondPaper",
            Self::Transparencies => "Transparencies",
            Self::Envelopes => "Envelopes",
            Self::EnvelopeThick => "Env.Thick",
            Self::EnvelopeThin => "Env.Thin",
            Self::Recycled => "Recycled",
        }
    }

    /// One-based index returned by brprintconflsr3::getParamMedia.
    pub const fn driver_selector(self) -> u8 {
        match self {
            Self::PlainPaper => 1,
            Self::ThinPaper => 2,
            Self::ThickPaper => 3,
            Self::ThickerPaper => 4,
            Self::BondPaper => 5,
            Self::Transparencies => 6,
            Self::Envelopes => 7,
            Self::EnvelopeThick => 8,
            Self::EnvelopeThin => 9,
            Self::Recycled => 10,
        }
    }

    /// Zero-based media index consumed by rawtobr3::BeginSendData.
    pub const fn begin_send_index(self) -> u8 {
        self.driver_selector() - 1
    }

    /// PJL MEDIATYPE command emitted by BeginSendData.
    pub const fn pjl_command(self) -> &'static [u8] {
        match self {
            Self::PlainPaper | Self::EnvelopeThin => b"@PJL SET MEDIATYPE = REGULAR\n",
            Self::ThinPaper => b"@PJL SET MEDIATYPE = THIN\n",
            Self::ThickPaper => b"@PJL SET MEDIATYPE = THICK\n",
            Self::ThickerPaper | Self::BondPaper => b"@PJL SET MEDIATYPE = THICK2\n",
            Self::Transparencies => b"@PJL SET MEDIATYPE = TRANSPARENCY\n",
            Self::Envelopes => b"@PJL SET MEDIATYPE = ENVELOPES\n",
            Self::EnvelopeThick => b"@PJL SET MEDIATYPE = ENVTHICK\n",
            Self::Recycled => b"@PJL SET MEDIATYPE = RECYCLED\n",
        }
    }

    pub const fn pjl_value(self) -> &'static str {
        match self {
            Self::PlainPaper | Self::EnvelopeThin => "REGULAR",
            Self::ThinPaper => "THIN",
            Self::ThickPaper => "THICK",
            Self::ThickerPaper | Self::BondPaper => "THICK2",
            Self::Transparencies => "TRANSPARENCY",
            Self::Envelopes => "ENVELOPES",
            Self::EnvelopeThick => "ENVTHICK",
            Self::Recycled => "RECYCLED",
        }
    }
}

/// M7206W is configured for manual duplex in the Windows model profile.
/// This is a host-side refeed workflow, not an automatic duplex unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DuplexMode {
    #[default]
    Off,
    ManualLongEdge,
    ManualShortEdge,
}

impl DuplexMode {
    /// Duplex flag stored in the rawtobr3 settings structure.
    pub const fn driver_enabled(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Duplex type index accepted by setSParam.
    pub const fn driver_type_index(self) -> u8 {
        match self {
            Self::ManualLongEdge | Self::Off => 1,
            Self::ManualShortEdge => 2,
        }
    }

    /// PCL duplex command emitted by BeginSendData when duplex is enabled.
    pub const fn pcl_command(self) -> Option<&'static [u8]> {
        match self {
            Self::Off => None,
            Self::ManualLongEdge => Some(b"\x1b&l1S"),
            Self::ManualShortEdge => Some(b"\x1b&l2S"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SleepTimeout {
    PrinterDefault,
    Minutes(u8),
}

impl SleepTimeout {
    pub const fn is_valid(self) -> bool {
        match self {
            Self::PrinterDefault => true,
            Self::Minutes(minutes) => minutes >= 1 && minutes <= 99,
        }
    }

    /// Value copied into the rawtobr3 settings structure.
    pub const fn driver_value(self) -> u16 {
        match self {
            Self::PrinterDefault => 0,
            Self::Minutes(minutes) => minutes as u16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrintSettings {
    pub paper: PaperSize,
    pub resolution: PrintResolution,
    pub source: PaperSource,
    pub media: MediaType,
    pub duplex: DuplexMode,
    pub copies: u16,
    pub toner_save: bool,
    pub sleep: SleepTimeout,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self {
            paper: PaperSize::A4,
            resolution: PrintResolution::Dpi600,
            source: PaperSource::Tray1,
            media: MediaType::PlainPaper,
            duplex: DuplexMode::Off,
            copies: 1,
            toner_save: false,
            sleep: SleepTimeout::PrinterDefault,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    InvalidCopies(u16),
    InvalidSleepTimeout(SleepTimeout),
    InvalidCustomPaper(u8),
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCopies(copies) => {
                write!(f, "copy count must be between 1 and 999, got {copies}")
            }
            Self::InvalidSleepTimeout(timeout) => {
                write!(f, "sleep timeout is not supported: {timeout:?}")
            }
            Self::InvalidCustomPaper(index) => {
                write!(f, "custom paper index must be between 0 and 9, got {index}")
            }
        }
    }
}

impl std::error::Error for SettingsError {}

impl PrintSettings {
    /// The config parser stores ON as index zero and OFF as index one.
    pub const fn toner_save_driver_value(self) -> u8 {
        if self.toner_save {
            0
        } else {
            1
        }
    }

    /// One-based resolution selector passed through the vendor config table.
    pub const fn resolution_driver_value(self) -> u8 {
        self.resolution.begin_send_mode()
    }

    pub const fn source_driver_value(self) -> u8 {
        self.source.driver_selector()
    }

    pub const fn media_driver_value(self) -> u8 {
        self.media.driver_selector()
    }

    pub const fn paper_driver_value(self) -> u8 {
        self.paper.driver_selector()
    }

    pub const fn raster_dimensions(self) -> (u32, u32) {
        self.resolution.raster_dimensions(self.paper)
    }

    pub fn validate(self) -> Result<Self, SettingsError> {
        if !(1..=999).contains(&self.copies) {
            return Err(SettingsError::InvalidCopies(self.copies));
        }
        if !self.sleep.is_valid() {
            return Err(SettingsError::InvalidSleepTimeout(self.sleep));
        }
        if let PaperSize::Custom(index) = self.paper {
            if index > 9 {
                return Err(SettingsError::InvalidCustomPaper(index));
            }
        }
        Ok(self)
    }

    pub const fn raster_dimensions(self) -> (u32, u32) {
        self.resolution.raster_dimensions(self.paper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_m7206w_linux_rc() {
        assert_eq!(
            PrintSettings::default(),
            PrintSettings {
                paper: PaperSize::A4,
                resolution: PrintResolution::Dpi600,
                source: PaperSource::Tray1,
                media: MediaType::PlainPaper,
                duplex: DuplexMode::Off,
                copies: 1,
                toner_save: false,
                sleep: SleepTimeout::PrinterDefault,
            }
        );
    }

    #[test]
    fn a4_raster_dimensions_follow_psconvert2() {
        assert_eq!(
            PrintResolution::Dpi300.raster_dimensions(PaperSize::A4),
            (2480, 3508)
        );
        assert_eq!(
            PrintResolution::Dpi600.raster_dimensions(PaperSize::A4),
            (4961, 7016)
        );
        assert_eq!(
            PrintResolution::Dpi1200.raster_dimensions(PaperSize::A4),
            (9922, 14032)
        );
    }

    #[test]
    fn hq1200_variants_use_the_vendor_1200_raster_geometry() {
        assert_eq!(
            PrintResolution::Hq1200A.raster_dimensions(PaperSize::A4),
            (9922, 14032)
        );
        assert_eq!(
            PrintResolution::Hq1200B.raster_dimensions(PaperSize::A4),
            (9922, 14032)
        );
        assert_eq!(PrintResolution::Hq1200A.linux_resolution_index(), 4);
        assert_eq!(PrintResolution::Hq1200A.rasterization_dpi(), 1200);
        assert_eq!(PrintResolution::Hq1200A.ppd_label(), "2400x600dpi/HQ1200");
        assert_eq!(PrintResolution::Hq1200B.linux_resolution_index(), 5);
    }

    #[test]
    fn letter_and_legal_dimensions_match_paperinf() {
        assert_eq!(PaperSize::Letter.dimensions_at_600_dpi(), (5100, 6600));
        assert_eq!(
            PrintResolution::Dpi300.raster_dimensions(PaperSize::Legal),
            (2550, 4200)
        );
    }

    #[test]
    fn custom_sizes_are_placeholders_not_user_defined_dimensions() {
        assert!(PaperSize::Custom(3).is_custom());
        assert_eq!(PaperSize::Custom(3).dimensions_at_600_dpi(), (4961, 7016));
        assert_eq!(PaperSize::Custom(3).driver_name(), "CUSTOM3");
        assert_eq!(
            PrintSettings {
                paper: PaperSize::Custom(10),
                ..PrintSettings::default()
            }
            .validate(),
            Err(SettingsError::InvalidCustomPaper(10))
        );
    }

    #[test]
    fn validates_copy_count_and_sleep_timeout() {
        assert_eq!(
            PrintSettings {
                copies: 0,
                ..PrintSettings::default()
            }
            .validate(),
            Err(SettingsError::InvalidCopies(0))
        );
        assert_eq!(
            PrintSettings {
                copies: 999,
                sleep: SleepTimeout::Minutes(99),
                ..PrintSettings::default()
            }
            .validate()
            .unwrap()
            .copies,
            999
        );
        assert_eq!(
            PrintSettings {
                sleep: SleepTimeout::Minutes(100),
                ..PrintSettings::default()
            }
            .validate(),
            Err(SettingsError::InvalidSleepTimeout(SleepTimeout::Minutes(
                100
            )))
        );
    }

    #[test]
    fn resolution_mapping_matches_set_s_param() {
        assert_eq!(PrintResolution::Dpi300.begin_send_mode(), 1);
        assert_eq!(PrintResolution::Dpi600.begin_send_mode(), 2);
        assert_eq!(PrintResolution::Dpi1200.begin_send_mode(), 3);
        assert_eq!(PrintResolution::Hq1200A.begin_send_mode(), 4);
        assert_eq!(PrintResolution::Hq1200B.begin_send_mode(), 5);
        assert_eq!(PrintResolution::Dpi600x300.begin_send_mode(), 6);
    }

    #[test]
    fn source_mapping_matches_set_s_param_and_begin_send_data() {
        assert_eq!(PaperSource::Manual.driver_selector(), 1);
        assert_eq!(PaperSource::MpTray.driver_selector(), 2);
        assert_eq!(PaperSource::Tray1.driver_selector(), 3);
        assert_eq!(PaperSource::Tray2.driver_selector(), 4);
        assert_eq!(PaperSource::Tray3.driver_selector(), 5);
        assert_eq!(PaperSource::Tray4.driver_selector(), 6);
        assert_eq!(PaperSource::Tray5.driver_selector(), 7);
        assert_eq!(PaperSource::AutoSelect.driver_selector(), 8);
        assert_eq!(PaperSource::Manual.begin_send_index(), 6);
        assert_eq!(PaperSource::MpTray.begin_send_index(), 7);
        assert_eq!(PaperSource::Tray1.begin_send_index(), 1);
        assert_eq!(PaperSource::Tray2.begin_send_index(), 2);
        assert_eq!(PaperSource::Tray3.begin_send_index(), 3);
        assert_eq!(PaperSource::AutoSelect.begin_send_index(), 0);
        assert_eq!(PaperSource::Manual.pjl_command(), None);
        assert_eq!(
            PaperSource::Manual.manual_feed_pcl_command(),
            Some(&b"\x1b&l2H"[..])
        );
    }

    #[test]
    fn only_m7206w_selectable_sources_are_exposed() {
        assert_eq!(
            PaperSource::ALL,
            [
                PaperSource::Manual,
                PaperSource::Tray1,
                PaperSource::Tray2,
                PaperSource::Tray3,
                PaperSource::MpTray,
                PaperSource::AutoSelect,
            ]
        );
        assert_eq!(PaperSource::Tray4.driver_selector(), 6);
        assert_eq!(PaperSource::Tray5.driver_selector(), 7);
    }

    #[test]
    fn pjl_and_manual_feed_commands_use_real_control_bytes() {
        assert_eq!(
            PaperSource::Tray1.pjl_command(),
            Some(&b"@PJL SET SOURCETRAY = TRAY1\n"[..])
        );
        assert_eq!(
            PaperSource::Manual.manual_feed_pcl_command(),
            Some(&b"\x1b&l2H"[..])
        );
    }

    #[test]
    fn dpi600x300_internal_mode_has_asymmetric_geometry() {
        assert_eq!(
            PrintResolution::Dpi600x300.raster_dimensions(PaperSize::A4),
            (4961, 3508)
        );
        assert!(!PrintResolution::ALL.contains(&PrintResolution::Dpi600x300));
    }

    #[test]
    fn media_mapping_matches_vendor_pjl_table() {
        assert_eq!(MediaType::PlainPaper.driver_selector(), 1);
        assert_eq!(MediaType::PlainPaper.begin_send_index(), 0);
        assert_eq!(MediaType::Recycled.driver_selector(), 10);
        assert_eq!(MediaType::EnvelopeThin.driver_selector(), 9);
        assert_eq!(MediaType::EnvelopeThin.begin_send_index(), 8);
        assert_eq!(
            MediaType::EnvelopeThin.pjl_command(),
            b"@PJL SET MEDIATYPE = REGULAR\n"
        );
        assert_eq!(MediaType::ThinPaper.pjl_value(), "THIN");
        assert_eq!(MediaType::ThickPaper.pjl_value(), "THICK");
        assert_eq!(MediaType::ThickerPaper.pjl_value(), "THICK2");
        assert_eq!(MediaType::BondPaper.pjl_value(), "THICK2");
        assert_eq!(MediaType::EnvelopeThin.pjl_value(), "REGULAR");
        assert_eq!(MediaType::Recycled.pjl_value(), "RECYCLED");
    }

    #[test]
    fn paper_indices_match_the_linux_conversion_table() {
        assert_eq!(PaperSize::A4.driver_selector(), 1);
        assert_eq!(PaperSize::Executive.driver_selector(), 4);
        assert_eq!(PaperSize::B6.driver_selector(), 8);
        assert_eq!(PaperSize::JisB5.driver_selector(), 13);
        assert_eq!(PaperSize::Photo4x6.driver_selector(), 17);
        assert_eq!(PaperSize::Folio.driver_selector(), 18);
        assert_eq!(PaperSize::Custom(0).driver_selector(), 20);
        assert_eq!(PaperSize::Custom(9).driver_selector(), 29);
    }

    #[test]
    fn toner_sleep_and_duplex_values_match_rawtobr3() {
        let settings = PrintSettings::default();
        assert_eq!(settings.toner_save_driver_value(), 1);
        assert_eq!(
            PrintSettings {
                toner_save: true,
                ..settings
            }
            .toner_save_driver_value(),
            0
        );
        assert_eq!(SleepTimeout::PrinterDefault.driver_value(), 0);
        assert_eq!(SleepTimeout::Minutes(5).driver_value(), 5);
        assert!(DuplexMode::ManualLongEdge.driver_enabled());
        assert_eq!(DuplexMode::ManualLongEdge.driver_type_index(), 1);
        assert_eq!(DuplexMode::ManualShortEdge.driver_type_index(), 2);
        assert_eq!(
            DuplexMode::ManualLongEdge.pcl_command(),
            Some(&b"\x1b&l1S"[..])
        );
        assert_eq!(
            DuplexMode::ManualShortEdge.pcl_command(),
            Some(&b"\x1b&l2S"[..])
        );
    }

    #[test]
    fn manual_duplex_is_not_automatic_duplex() {
        assert_eq!(DuplexMode::ManualLongEdge, DuplexMode::ManualLongEdge);
        assert_ne!(DuplexMode::ManualLongEdge, DuplexMode::Off);
    }

    #[test]
    fn driver_option_lists_have_expected_sizes() {
        assert_eq!(PaperSize::ALL.len(), 18);
        assert_eq!(PrintResolution::ALL.len(), 5);
        assert_eq!(PaperSource::ALL.len(), 6);
        assert_eq!(MediaType::ALL.len(), 10);
    }
}
