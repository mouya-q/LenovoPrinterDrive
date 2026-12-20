# M7206W Linux halftone

## Scope

This is the Linux CUPS filter's grayscale-to-1-bit path, not the Android LenovoPrint implementation. Linux `SendData_1030` calls `HalftonePixMap` when its input-mode flag is 2. It passes the grayscale image, width and height to that function.

The Rust implementation is `halftone_gray8_linux` in `src/halftone.rs`. It accepts the threshold matrix as a caller-provided `ThresholdTile`; the binary tables are not embedded in this repository.

## Pixel conversion

For each input pixel, the function compares the 8-bit grayscale value to the corresponding matrix byte:

```text
black = gray > threshold
```

The comparison is strict. A set bit is black. Pixels are packed MSB-first, 32 at a time, and written in Motorola/network byte order. Each output row is padded to a four-byte boundary:

```text
stride = ((width + 7) / 8 + 3) & ~3
```

The first raster row uses threshold-matrix row 1, not row 0. The global row index is incremented before selecting the matrix row and wraps at the matrix's row count.

A fully zero input row is detected before conversion and the output row is cleared. This produces the same zero output row as the pixel comparator, but the Rust caller should preserve blank-row information separately for page markers.

## Table selection

The target `rawtobr3` build selects one of five matrices:

| Mode at config + 8 | Submode at config + 4 | Matrix | Dimensions |
|---:|---:|---|---:|
| 2 or 6 | 2 or 5 | Sixteen B | 16 × 32 |
| 2 or 6 | Other | Sixteen A | 16 × 32 |
| 3 or 5 | Any | Thirty-two B | 32 × 32 |
| 4 | Any | Thirty-two A | 32 × 32 |
| Other | Any | Eight row | 8 × 32 |

The profile mapping is encoded in `LinuxHalftoneProfile::from_driver_values`. The matrix bytes can be extracted from the matching vendor executable:

```sh
python3 tools/extract_linux_halftone_tables.py /path/to/rawtobr3 ./linux-halftone-tables
```

The tool accepts the analyzed M7206W binary by default and checks its SHA-256 before extracting. The optional `--allow-other-build` bypasses the binary hash check; use it only after verifying the ELF layout. It writes five raw matrix files and a manifest containing their addresses, dimensions and SHA-256 hashes.

## Table fingerprints

For the analyzed Linux M7206W `rawtobr3` executable:

| Table | Address | Dimensions | SHA-256 |
|---|---:|---:|---|
| Eight row | 0x08050540 | 8 × 32 | `c5f833f93d16ad5d62585e8fe3b5f805fbfa4c6a5b6502a0a2dd645f35696155` |
| Sixteen A | 0x08050640 | 16 × 32 | `365c8b12cd74ed9ce117afa6bda4f8b54351923b04da306f109f00c708e0106b` |
| Sixteen B | 0x08050840 | 16 × 32 | `513fbfedda1e9ed5a5526cc8b7354823c01f4664cf6c5e450678f532ec32a845` |
| Thirty-two A | 0x08050C40 | 32 × 32 | `e12ef406f7969fa8623ddf63af51e4f241664e4e6a0e6b881e8b6b93309ed15d` |
| Thirty-two B | 0x08051040 | 32 × 32 | `65854766b5fdadce670bfbaf7e48d77cba0de3e94c57e2e48c76c1ee40b2d070` |

These fingerprints identify the source data without copying the vendor matrix contents into this repository.

## Tests and remaining validation

Unit tests cover mode-to-table selection, strict comparison, matrix-row phase, output stride and invalid matrix dimensions.

The Rust implementation has not yet been compared byte-for-byte against a run of the original i386 filter. The extracted table fingerprints establish which source bytes are selected, but they do not prove the full caller's image geometry, input format or printer output. Keep Linux halftoning separate from the Android path until both have independent reference fixtures.
