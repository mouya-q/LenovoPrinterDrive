//! Helpers for the length-prefixed command descriptors used by rawtobr3.
//!
//! PCLSendCommand receives a pointer whose first byte is the number of command
//! bytes; it writes the following bytes to the output stream. This is distinct
//! from the row-data block framing in framing.rs.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    EmptyDescriptor,
    TruncatedDescriptor { declared: usize, available: usize },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDescriptor => write!(f, "command descriptor is empty"),
            Self::TruncatedDescriptor {
                declared,
                available,
            } => write!(
                f,
                "command descriptor is truncated: declares {declared} bytes, has {available}"
            ),
        }
    }
}

impl std::error::Error for CommandError {}

/// Returns the exact bytes PCLSendCommand writes for a length-prefixed
/// descriptor. Extra bytes after the declared payload are ignored, matching
/// the vendor routine's use of its leading length byte.
pub fn command_payload(descriptor: &[u8]) -> Result<&[u8], CommandError> {
    let Some((&declared, payload)) = descriptor.split_first() else {
        return Err(CommandError::EmptyDescriptor);
    };

    let declared = usize::from(declared);
    if payload.len() < declared {
        return Err(CommandError::TruncatedDescriptor {
            declared,
            available: payload.len(),
        });
    }

    Ok(&payload[..declared])
}

/// Copies a vendor command descriptor into an output buffer.
pub fn append_command(output: &mut Vec<u8>, descriptor: &[u8]) -> Result<(), CommandError> {
    output.extend_from_slice(command_payload(descriptor)?);
    Ok(())
}

pub const UEL_PJL: &[u8] = b"\x1b%-12345X@PJL\n";
pub const PJL_JOB_NAME: &[u8] = b"@PJL JOB NAME=\"Linux print job\"\n";
pub const PJL_ENTER_PCL: &[u8] = b"@PJL ENTER LANGUAGE = PCL\n";
pub const PCL_RESET: &[u8] = b"\x1bE";
pub const PCL_RASTER_MODE_ENTER: &[u8] = b"\x1b*b1030m";
pub const PCL_RASTER_MODE_EXIT: &[u8] = b"1030M";
pub const PCL_FORM_FEED: &[u8] = b"\x0c";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptor_length_byte_is_not_written() {
        assert_eq!(command_payload(&[1, b'w']).unwrap(), b"w");
        assert_eq!(command_payload(&[2, 0x1B, b'E']).unwrap(), b"\x1bE");
    }

    #[test]
    fn descriptor_may_contain_unused_trailing_bytes() {
        assert_eq!(command_payload(&[1, b'w', 0xAA]).unwrap(), b"w");
    }

    #[test]
    fn rejects_empty_and_truncated_descriptors() {
        assert_eq!(command_payload(&[]), Err(CommandError::EmptyDescriptor));
        assert_eq!(
            command_payload(&[3, b'A', b'B']),
            Err(CommandError::TruncatedDescriptor {
                declared: 3,
                available: 2
            })
        );
    }

    #[test]
    fn appends_payload_only() {
        let mut output = vec![0x10];
        append_command(&mut output, &[2, 0x1B, b'E']).unwrap();
        assert_eq!(output, [0x10, 0x1B, b'E']);
    }

    #[test]
    fn fixed_page_commands_match_vendor_bytes() {
        assert_eq!(UEL_PJL, b"\x1b%-12345X@PJL\n");
        assert_eq!(PJL_ENTER_PCL, b"@PJL ENTER LANGUAGE = PCL\n");
        assert_eq!(PCL_RESET, b"\x1bE");
        assert_eq!(PCL_RASTER_MODE_ENTER, b"\x1b*b1030m");
        assert_eq!(PCL_RASTER_MODE_EXIT, b"1030M");
        assert_eq!(PCL_FORM_FEED, b"\x0c");
    }
}
