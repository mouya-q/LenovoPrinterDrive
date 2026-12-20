use jni::objects::{JByteArray, JClass};
use jni::sys::{jboolean, jbyte, jbyteArray, jint};
use jni::JNIEnv;
const MAX_ANDROID_HALFTONE_PIXELS: usize = 50_000_000;
const MAX_ANDROID_HALFTONE_TILE_BYTES: usize = 1_048_576;
const MAX_ANDROID_HALFTONE_ALIGNMENT: usize = 16;

use lenovo_printer_drive::{
    assemble_page_job, halftone_gray8, DriverFlags, DuplexMode, GrayImage, HalftoneConfig,
    MediaType, PaperSize, PaperSource, PrintResolution, PrintSettings, RowMarkerMode, SleepTimeout,
    ThresholdRule, ThresholdTile,
};

fn build_experimental_job(
    paper_index: jint,
    resolution_index: jint,
    media_index: jint,
    copies: jint,
    toner_save: jboolean,
    row_bytes: jint,
    rows: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let paper_index =
        usize::try_from(paper_index).map_err(|_| "paper index is invalid".to_owned())?;
    let resolution_index =
        usize::try_from(resolution_index).map_err(|_| "resolution index is invalid".to_owned())?;
    let media_index =
        usize::try_from(media_index).map_err(|_| "media index is invalid".to_owned())?;
    let copies = u16::try_from(copies).map_err(|_| "copy count is invalid".to_owned())?;
    let row_bytes = usize::try_from(row_bytes).map_err(|_| "row width is invalid".to_owned())?;

    let paper = *PaperSize::ALL
        .get(paper_index)
        .ok_or_else(|| "paper option is out of range".to_owned())?;
    let resolution = *PrintResolution::ALL
        .get(resolution_index)
        .ok_or_else(|| "resolution option is out of range".to_owned())?;
    let media = *MediaType::ALL
        .get(media_index)
        .ok_or_else(|| "media option is out of range".to_owned())?;

    let settings = PrintSettings {
        paper,
        resolution,
        source: PaperSource::Tray1,
        media,
        duplex: DuplexMode::Off,
        copies,
        toner_save: toner_save != 0,
        sleep: SleepTimeout::PrinterDefault,
    }
    .validate()
    .map_err(|error| error.to_string())?;

    assemble_page_job(
        settings,
        DriverFlags::default(),
        row_bytes,
        &rows,
        RowMarkerMode::Standard,
    )
    .map_err(|error| error.to_string())
}

/// Converts caller-supplied 8-bit gray pixels using the Android threshold rule.
/// The threshold matrix is supplied by the caller; no unverified OEM matrix is bundled.
fn halftone_android_rows(
    gray: Vec<u8>,
    width: jint,
    height: jint,
    input_stride: jint,
    thresholds: Vec<u8>,
    tile_width: jint,
    tile_height: jint,
    output_alignment: jint,
) -> Result<Vec<u8>, String> {
    let width = usize::try_from(width).map_err(|_| "image width is invalid".to_owned())?;
    let height = usize::try_from(height).map_err(|_| "image height is invalid".to_owned())?;
    let input_stride =
        usize::try_from(input_stride).map_err(|_| "input stride is invalid".to_owned())?;
    let tile_width = usize::try_from(tile_width).map_err(|_| "tile width is invalid".to_owned())?;
    let tile_height =
        usize::try_from(tile_height).map_err(|_| "tile height is invalid".to_owned())?;
    let output_alignment =
        usize::try_from(output_alignment).map_err(|_| "output alignment is invalid".to_owned())?;
    let pixel_count = width
        .checked_mul(height)
        .filter(|count| *count <= MAX_ANDROID_HALFTONE_PIXELS)
        .ok_or_else(|| "image dimensions exceed the native conversion limit".to_owned())?;
    let tile_len = tile_width
        .checked_mul(tile_height)
        .filter(|count| *count <= MAX_ANDROID_HALFTONE_TILE_BYTES)
        .ok_or_else(|| "threshold tile exceeds the native conversion limit".to_owned())?;
    if gray.len() < pixel_count || thresholds.len() != tile_len {
        return Err("image or threshold tile buffer length is invalid".to_owned());
    }
    if output_alignment > MAX_ANDROID_HALFTONE_ALIGNMENT {
        return Err("output alignment exceeds the native conversion limit".to_owned());
    }

    let page = halftone_gray8(
        GrayImage {
            data: &gray,
            width,
            height,
            stride: input_stride,
        },
        ThresholdTile {
            values: &thresholds,
            width: tile_width,
            height: tile_height,
        },
        HalftoneConfig {
            output_alignment,
            rule: ThresholdRule::M7206wAndroid,
        },
    )
    .map_err(|error| error.to_string())?;

    Ok(page.data().to_vec())
}

fn throw_argument_error(env: &mut JNIEnv<'_>, message: &str) -> jbyteArray {
    let _ = env.throw_new("java/lang/IllegalArgumentException", message);
    std::ptr::null_mut()
}

fn to_java_byte_array(env: &mut JNIEnv<'_>, output: Vec<u8>) -> jbyteArray {
    let output_len = match jint::try_from(output.len()) {
        Ok(length) => length,
        Err(_) => return throw_argument_error(env, "native output is too large"),
    };

    let output_array = match env.new_byte_array(output_len) {
        Ok(array) => array,
        Err(error) => return throw_argument_error(env, &error.to_string()),
    };

    let signed_bytes: Vec<jbyte> = output.into_iter().map(|byte| byte as jbyte).collect();
    if let Err(error) = env.set_byte_array_region(&output_array, 0, &signed_bytes) {
        return throw_argument_error(env, &error.to_string());
    }

    output_array.into_raw()
}

#[no_mangle]
pub extern "system" fn Java_dev_mouya_lenovoprinter_NativePrinter_nativeBuildExperimentalJob(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    paper_index: jint,
    resolution_index: jint,
    media_index: jint,
    copies: jint,
    toner_save: jboolean,
    row_bytes: jint,
    row_data: JByteArray<'_>,
) -> jbyteArray {
    let rows = match env.convert_byte_array(&row_data) {
        Ok(rows) => rows,
        Err(error) => return throw_argument_error(&mut env, &error.to_string()),
    };

    let output = match build_experimental_job(
        paper_index,
        resolution_index,
        media_index,
        copies,
        toner_save,
        row_bytes,
        rows,
    ) {
        Ok(output) => output,
        Err(error) => return throw_argument_error(&mut env, &error),
    };

    to_java_byte_array(&mut env, output)
}

#[no_mangle]
pub extern "system" fn Java_dev_mouya_lenovoprinter_NativePrinter_nativeHalftoneGray8(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    width: jint,
    height: jint,
    input_stride: jint,
    gray_data: JByteArray<'_>,
    tile_width: jint,
    tile_height: jint,
    threshold_data: JByteArray<'_>,
    output_alignment: jint,
) -> jbyteArray {
    let gray = match env.convert_byte_array(&gray_data) {
        Ok(data) => data,
        Err(error) => return throw_argument_error(&mut env, &error.to_string()),
    };
    let thresholds = match env.convert_byte_array(&threshold_data) {
        Ok(data) => data,
        Err(error) => return throw_argument_error(&mut env, &error.to_string()),
    };

    let output = match halftone_android_rows(
        gray,
        width,
        height,
        input_stride,
        thresholds,
        tile_width,
        tile_height,
        output_alignment,
    ) {
        Ok(data) => data,
        Err(error) => return throw_argument_error(&mut env, &error),
    };

    to_java_byte_array(&mut env, output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ui_indices_build_an_experimental_job() {
        let output = build_experimental_job(0, 1, 0, 1, 0, 1, vec![0x80]).unwrap();
        assert!(output.starts_with(b"\x1b%-12345X"));
        assert!(output.ends_with(b"\x1b%-12345X@PJL\n"));
    }

    #[test]
    fn rejects_indices_outside_the_rust_option_tables() {
        assert!(build_experimental_job(99, 1, 0, 1, 0, 1, vec![0x80]).is_err());
        assert!(build_experimental_job(0, 99, 0, 1, 0, 1, vec![0x80]).is_err());
        assert!(build_experimental_job(0, 1, 99, 1, 0, 1, vec![0x80]).is_err());
    }

    #[test]
    fn rejects_invalid_copy_counts_and_raster_layouts() {
        assert!(build_experimental_job(0, 1, 0, 0, 0, 1, vec![0x80]).is_err());
        assert!(build_experimental_job(0, 1, 0, 1000, 0, 1, vec![0x80]).is_err());
        assert!(build_experimental_job(0, 1, 0, 1, 0, 2, vec![0x80]).is_err());
    }

    #[test]
    fn android_halftone_applies_the_driver_rule_and_row_alignment() {
        let rows =
            halftone_android_rows(vec![0, 254, 253, 255], 4, 1, 4, vec![255, 1, 1, 0], 4, 1, 4)
                .unwrap();

        assert_eq!(rows, vec![0b1010_0000, 0, 0, 0]);
    }

    #[test]
    fn android_halftone_rejects_unbounded_buffer_requests() {
        assert!(halftone_android_rows(vec![0], 1, 1, 1, vec![0], 1, 1, 32).is_err());
        assert!(halftone_android_rows(
            vec![0],
            100_000_000,
            1,
            100_000_000,
            vec![0],
            1,
            1,
            4,
        )
        .is_err());
    }

    #[test]
    fn android_halftone_rejects_bad_dimensions_and_matrix_lengths() {
        assert!(halftone_android_rows(vec![0], 0, 1, 1, vec![0], 1, 1, 1).is_err());
        assert!(halftone_android_rows(vec![0], 1, 1, 1, vec![], 0, 1, 1).is_err());
        assert!(halftone_android_rows(vec![0], 1, 1, 1, vec![0, 1], 1, 1, 1).is_err());
        assert!(halftone_android_rows(vec![0], 1, 1, 1, vec![0], 1, 1, 3).is_err());
    }
}
