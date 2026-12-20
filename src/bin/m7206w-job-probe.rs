use lenovo_printer_drive::{assemble_page_job, DriverFlags, PrintSettings, RowMarkerMode};
use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str =
    "usage: m7206w-job-probe <row-bytes> <rows.bin> <job-stream.bin> [standard|zero-before-odd|zero-after]";

fn usage_error() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, USAGE)
}

fn parse_mode(value: Option<String>) -> Result<RowMarkerMode, io::Error> {
    match value.as_deref().unwrap_or("standard") {
        "standard" => Ok(RowMarkerMode::Standard),
        "zero-before-odd" => Ok(RowMarkerMode::ZeroBeforeOddRows),
        "zero-after" => Ok(RowMarkerMode::ZeroAfterRows),
        _ => Err(usage_error()),
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os();
    let _program = args.next();

    let row_bytes: usize = args
        .next()
        .ok_or_else(usage_error)?
        .to_string_lossy()
        .parse()?;
    let input_path = PathBuf::from(args.next().ok_or_else(usage_error)?);
    let output_path = PathBuf::from(args.next().ok_or_else(usage_error)?);
    let mode = parse_mode(
        args.next()
            .map(|value| value.to_string_lossy().into_owned()),
    )?;

    if args.next().is_some() || row_bytes == 0 {
        return Err(usage_error().into());
    }

    let input = fs::read(&input_path)?;
    if input.is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "raster input is empty").into());
    }
    if input.len() % row_bytes != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "input size {} is not a multiple of row width {}",
                input.len(),
                row_bytes
            ),
        )
        .into());
    }

    let settings = PrintSettings::default();
    let output = assemble_page_job(
        settings,
        DriverFlags::default(),
        row_bytes,
        &input,
        mode,
    )?;
    fs::write(&output_path, &output)?;

    println!("model: Lenovo M7206W");
    println!("rows: {}", input.len() / row_bytes);
    println!("row width: {row_bytes} bytes");
    println!("settings: A4, 600 dpi, Tray1, PlainPaper, one copy");
    println!("marker mode: {mode:?}");
    println!("raster input: {} bytes", input.len());
    println!("job stream: {} bytes", output.len());
    println!("output: {}", output_path.display());
    println!("Experimental output only; not verified for direct printer use.");

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("m7206w-job-probe: {error}");
            ExitCode::FAILURE
        }
    }
}
