# LenovoPrinterDrive

A local, host-side print engine for the Lenovo M7206W.

The project is being built from the vendor Linux, Windows, macOS and Android driver packages. It is intended to provide local printing without account, cloud, advertising or scanning features.

## Current state

- Rust library scaffold and CI build.
- Checked 1-bit raster layout helpers.
- Packed and 4-byte-aligned row layouts.
- M7206W-specific M9 encoding and transport framing are under reverse-engineering and are **not yet implemented or validated**.
- Network discovery and transport are not enabled until the printer's actual service records and data path are verified.

## Build

```sh
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Design

The implementation separates page rendering, raster preprocessing, model-specific encoding, output framing and network transport. This keeps unverified protocol assumptions out of the transport layer.

## License

MIT. Vendor driver files and trademarks are not included in this repository.
