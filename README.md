# LenovoPrinterDrive

A local, host-side print engine for the Lenovo M7206W.

The project is being built from the vendor Linux, Windows, macOS and Android driver packages. It is intended to provide local printing without account, cloud, advertising or scanning features.

## Current state

- Rust library scaffold and CI build.
- Checked 1-bit raster layout helpers, canonical padding, blank-row checks and visible-pixel inversion.
- 8-bit grayscale halftoning with explicit threshold tiles, including the strict comparison rule recovered from LenovoPrint Android; OEM matrix selection is separate.
- An experimental M9 row-delta encoder/decoder with internal round-trip tests; vendor byte comparison is pending.
- Linux rawtobr3 data-block framing, 16 KiB buffering and page mode commands are implemented from the target ELF disassembly.
- The framing layer is not yet integrated with the M9 page encoder. Network discovery and transport are not implemented.
- Network discovery and transport are not enabled until the printer's actual service records and data path are verified.

## Build

```sh
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release --bin m9-probe
```

## CI artifacts

GitHub Actions builds the experimental M9 probe for Linux x86_64, Windows x64 and macOS ARM64. The probe accepts two raw row files (reference and current) and writes the encoded row. It is a reverse-engineering test utility, not a complete printer driver or a tool for sending jobs to a printer. Artifacts are attached to each successful [Rust CI run](https://github.com/mouya-q/LenovoPrinterDrive/actions).

## Design

The implementation separates page rendering, raster preprocessing, row compression, Linux output framing and network transport. The M9 codec remains experimental until compared with vendor output; Android's outer container is a separate implementation.

## License

MIT. Vendor driver files and trademarks are not included in this repository.
