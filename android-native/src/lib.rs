use jni::objects::{JByteArray, JClass};
use jni::sys::{jboolean, jbyte, jbyteArray, jint};
use jni::JNIEnv;
use lenovo_printer_drive::{
    assemble_page_job, DriverFlags, DuplexMode, MediaType, PaperSize, PaperSource,
    PrintResolution, PrintSettings, RowMarkerMode, SleepTimeout,
};
use std::convert::TryFrom;

fn build_experimental_job(
    paper_index: jint,
    resolution_index: jint,
    media_index: jint,
    copies: jint,
    toner_save: jboolean,
    row_bytes: jint,
    rows: Vec<u8>,
) -> Result<Vec<u8>, String> {
    let paper_index = usize::try_from(paper_index)
        .map_err(|_| "paper index is invalid".to_owned())?;
    let resolution_index = usize::try_from(resolution_index)
        .map_err(|_| "resolution index is invalid".to_owned())?;
    let media_index = usize::try_from(media_index)
        .map_err(|_| "media index is invalid".to_owned())?;
    let copies = u16::try_from(copies)
        .map_err(|_| "copy count is invalid".to_owned())?;
    let row_bytes = usize::try_from(row_bytes)
        .map_err(|_| "row width is invalid".to_owned())?;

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

fn throw_argument_error(env: &mut JNIEnv<'_>, message: &str) -> jbyteArray {
    let _ = env.throw_new("java/lang/IllegalArgumentException", message);
    std::ptr::null_mut()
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

    let output_len = match jint::try_from(output.len()) {
        Ok(length) => length,
        Err(_) => return throw_argument_error(&mut env, "job stream is too large"),
    };

    let output_array = match env.new_byte_array(output_len) {
        Ok(array) => array,
        Err(error) => return throw_argument_error(&mut env, &error.to_string()),
    };

    let signed_bytes: Vec<jbyte> = output.into_iter().map(|byte| byte as jbyte).collect();
    if let Err(error) = env.set_byte_array_region(&output_array, 0, &signed_bytes) {
        return throw_argument_error(&mut env, &error.to_string());
    }

    output_array.into_raw()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ui_indices_build_an_experimental_job() {
        let output = build_experimental_job(0, 1, 0, 1, 0, 1, vec![0x80]).unwrap();
        assert!(output.starts_with(b"\x1b%-12345X"));
        assert!(output.ends_with(b"\x1b%-12345X"));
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
}
