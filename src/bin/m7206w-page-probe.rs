use lenovo_printer_drive::{M7206wPageWriter, RowMarkerMode};
use std::env;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str =
    "usage: m7206w-page-probe <row-bytes> <rows.bin> <page-stream.bin> [standard|zero-before-odd|zero-after]";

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

    let row_count = input.len() / row_bytes;
    let mut writer = M7206wPageWriter::new(row_bytes, mode)?;
    for row in input.chunks_exact(row_bytes) {
        writer.push_row(row)?;
    }

    let output = writer.finish()?;
    fs::write(&output_path, &output)?;

    println!("rows: {row_count}");
    println!("row width: {row_bytes} bytes");
    println!("input size: {} bytes", input.len());
    println!("page stream size: {} bytes", output.len());
    println!("marker mode: {mode:?}");
    println!("output: {}", output_path.display());
    println!("Experimental output only; not verified for direct printer use.");

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("m7206w-page-probe: {error}");
            ExitCode::FAILURE
        }
    }
}
