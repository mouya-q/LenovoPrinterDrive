# LenovoPrinterDrive

A local, host-side print engine for the Lenovo M7206W.

The project is being built from the vendor Linux, Windows, macOS and Android driver packages. It is intended to provide local printing without account, cloud, advertising or scanning features.

## Current state

- Rust library scaffold and CI build.
- Checked 1-bit raster layout helpers, canonical padding, blank-row checks and visible-pixel inversion.
- Separate 8-bit halftone paths for Linux rawtobr3 and Android LenovoPrint. Linux uses its own mode-selected matrix and strict gray comparison; matrix bytes are extracted from the matching vendor ELF.
- An experimental M9 row-delta encoder/decoder with internal round-trip tests; vendor byte comparison is pending.
- M7206W settings model: paper dimensions, five Linux resolution modes, media, paper source, copies, sleep, toner-save and host-side manual duplex.
- An experimental Linux page writer combines M9 rows, FF/00 row markers, complement-reference resets and rawtobr3 data-block framing.
- An experimental PJL/PCL job builder adds driver flags, media, source, resolution, paper-size commands, copies, manual duplex and job footer.
- Page assembly follows the target ELF disassembly but still needs byte-for-byte comparison with the original filter. Android network service discovery is implemented; direct M7206W network printing remains disabled.

## Android app

The `:androidApp` module uses Compose Miuix and a Miuix `NavigationBar`, with a Chinese interface. It supports local PDF/image selection and preview, Android system printing through `PrintManager`, and a list of this app's system print jobs. Complete PDF page ranges are passed through without rasterizing; selected subsets are rendered to PDF, and images are converted to PDF.

The system print screen manages paper size, copies and printer selection. Choose a local print service there. The app also provides Android network service discovery and manual IP address storage, but those are not proof of connectivity and are not used by the system print path. Direct M7206W network transport remains disabled until its protocol is verified. See [Android discovery](docs/ANDROID_DISCOVERY.md) and [Android system printing](docs/ANDROID_PRINT_FRAMEWORK.md).

## Android native bridge

The `android-native` crate exposes the Rust experimental page-job builder through JNI. Its host tests check UI option indices and invalid input handling. Android CI cross-compiles the arm64-v8a library, checks the JNI export, packages it into the debug APK, and verifies the APK entry.

The bridge can convert 8-bit gray pages to 1-bit rows using a caller-provided threshold tile, then assemble an experimental PJL/PCL/raster stream. The OEM Android threshold matrix is not bundled or byte-verified; the native bridge is still separate from the Android system print adapter and does not open a direct printer connection. See [Android raster conversion](docs/ANDROID_RASTER.md).

To build locally with the Android NDK installed:

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk --locked
CARGO_NDK_PLATFORM=24 cargo ndk -t arm64-v8a -o androidApp/src/main/jniLibs build --release --manifest-path android-native/Cargo.toml
./gradlew :androidApp:assembleDebug
```

## Build

```sh
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --release --bin m9-probe --bin m7206w-page-probe --bin m7206w-job-probe
```

## Halftone implementation

Linux and Android use different matrix selection and comparison rules. The Linux matrix extractor and profile mapping are documented in [Linux halftone](docs/LINUX_HALFTONE.md). Matrix bytes are not embedded in the repository.

## Settings model

Default settings and paper raster geometry are documented in [M7206W settings](docs/M7206W_SETTINGS.md). Raster dimensions follow the Linux `paperinf` and `psconvert2` conversion. The UI must not treat the shared driver's tray list as proof that every tray is fitted.

## Page probe

The input file is a sequence of fixed-width 1-bit raster rows. The row width includes any alignment bytes. Example:

```sh
cargo run --release --bin m7206w-page-probe -- 624 page-600dpi.bin page-stream.bin
```

The default marker mode is `standard`; `zero-before-odd` and `zero-after` expose two mode-specific row marker patterns recovered from the Linux filter. The generated stream contains raster mode entry, framed row records and the page trailer. It does not contain the job's paper, media or resolution setup commands.

## Job command reconstruction

BeginSendData and the M7206W paper-size command branches are documented in [rawtobr3 job commands](docs/RAWTOBR3_JOB_COMMANDS.md). The current builder still needs byte-for-byte comparison with the vendor filter.

## Complete job probe

The full-job probe uses the M7206W default setup (A4, 600 dpi, Tray1, plain paper, one copy) and accepts the same fixed-width 1-bit row input:

```sh
cargo run --release --bin m7206w-job-probe -- 624 page-600dpi.bin job-stream.bin
```

It generates a PJL/PCL preamble, raster page, and job footer. This is an experimental assembly path; paper commands, M9 rows and framing still require comparison with a captured vendor output before any physical print test.

## CI artifacts

GitHub Actions builds the M9 row probe, page-stream probe and full-job probe for Linux x86_64, Windows x64 and macOS ARM64. These are reverse-engineering utilities, not a release print driver or tools for sending jobs directly to a printer. Artifacts are attached to each successful [Rust CI run](https://github.com/mouya-q/LenovoPrinterDrive/actions).

## Design

The implementation separates page rendering, raster preprocessing, row compression, Linux output framing and network transport. The M9 codec remains experimental until compared with vendor output; Android's outer container is a separate implementation.

## License

MIT. Vendor driver files and trademarks are not included in this repository.
