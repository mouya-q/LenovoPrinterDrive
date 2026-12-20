# Android raster conversion

## Native entry point

NativePrinter exposes nativeHalftoneGray8 for converting an 8-bit grayscale page to the 1-bit raster representation consumed by the page writer.

Inputs:

- Gray bytes, width, height and input row stride.
- Threshold tile bytes, tile width and tile height.
- Output row alignment, which must be a non-zero power of two.

The function applies the existing Rust ThresholdRule::M7206wAndroid comparison:

- A source gray value of zero is black.
- Otherwise, a black output bit is set only when (255 - gray) is strictly greater than the corresponding threshold value.
- The threshold tile repeats in both dimensions.

Output:

- Pixels are packed MSB-first.
- A set bit represents black.
- Output rows are padded to the requested alignment.
- Padding bytes are zero.

## Boundary

The JNI method receives the threshold tile from its caller. This repository does not contain a complete, byte-verified M7206W Android OEM threshold matrix. A generic or synthetic matrix is suitable for unit tests only; it must not be treated as the printer's calibrated halftone table.

The method is not called by the Print screen. PDF/image rendering, OEM matrix extraction, per-resolution matrix selection, full-page memory handling and byte-for-byte comparison with the original Android app remain open tasks.

Do not send the resulting raster or assembled job stream to a physical printer until those checks have passed.
