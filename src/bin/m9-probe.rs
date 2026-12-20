use lenovo_printer_drive::m9::encode_row_delta;
use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

fn run() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os();
    let _program = args.next();

    let reference_path = args.next().map(PathBuf::from).ok_or(
        "usage: m9-probe <reference-row.bin> <current-row.bin> <encoded-row.bin>",
    )?;
    let current_path = args.next().map(PathBuf::from).ok_or(
        "usage: m9-probe <reference-row.bin> <current-row.bin> <encoded-row.bin>",
    )?;
    let output_path = args.next().map(PathBuf::from).ok_or(
        "usage: m9-probe <reference-row.bin> <current-row.bin> <encoded-row.bin>",
    )?;
    if args.next().is_some() {
        return Err(
            "usage: m9-probe <reference-row.bin> <current-row.bin> <encoded-row.bin>".into(),
        );
    }

    let reference = fs::read(&reference_path)?;
    let current = fs::read(&current_path)?;
    let encoded = encode_row_delta(&current, &reference)?;
    fs::write(&output_path, &encoded)?;

    println!("row width: {} bytes", current.len());
    println!("segment count: {}", encoded[0]);
    println!("encoded size: {} bytes", encoded.len());
    println!("output: {}", output_path.display());
    println!("Note: this is an experimental M9 row only, not a complete print job.");

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("m9-probe: {error}");
            ExitCode::FAILURE
        }
    }
}
