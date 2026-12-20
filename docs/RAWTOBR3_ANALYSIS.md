# M7206W Linux rawtobr3 framing

## Binary examined

The target is the Linux M7206W filter executable extracted from the uploaded package:

- Package: m7206wlpr-3.0.1-1.i386.deb
- Executable: opt/lenovo/Printers/M7206W/lpd/rawtobr3
- ELF: 32-bit little-endian i386, dynamically linked, not stripped
- SHA-256: e08e9645cc5e6d097e5495b6e4a85542001ce17be312a707164cd5f3bd6afecc

The binary is not committed to this repository.

## Relevant symbols

| Function | ELF address | Role |
|---|---:|---|
| SendData_1030 | 0x08049ee2 | Raster page flow |
| compressM9_1030 | 0x0804a488 | Row-delta compression |
| saveDumb_1030 | 0x0804abb4 | Append record and apply flush policy |
| serialSend_1030 | 0x0804ac43 | Emit a buffered raster data block |
| checkOptByte | 0x0804ad69 | Encode segment control and length extensions |
| PCLSendCommand | 0x0804b500 | Write bytes after a length-prefixed command descriptor |
| PCLSendData | 0x0804b55f | Write a raw byte range |

## Page command sequence

The Linux driver sends the raster mode entry command before raster records:

```text
1B 2A 62 31 30 33 30 6D
ESC * b 1 0 3 0 m
```

After the final buffered block, the caller sends:

```text
31 30 33 30 4D 0C
1  0  3  0  M  FF
```

That is the literal byte sequence for 1030M followed by form feed. No extra ESC byte is present in the command descriptor at the call site.

## Data block structure

The data block emitted by serialSend_1030 is:

```text
ASCII decimal(payload length + 2)
'w'
00
record count
payload bytes
```

The ASCII decimal length includes the two bytes after the w command. The command descriptor in the ELF is stored as 01 77, but PCLSendCommand treats the first byte as the descriptor length and writes only the following byte. Therefore the emitted command is the single ASCII byte 77 ('w'), not the two-byte sequence 01 77.

The block count is a byte incremented for each saveDumb_1030 record appended to the current buffer. It is reset when serialSend_1030 sends the buffer.

## Buffer policy

saveDumb_1030 flushes the existing buffer before appending a record when either condition is true:

- pending bytes + incoming record bytes is greater than 0x4000 (16,384).
- the 16-bit save-call counter masked with 0x7F is zero.

The counter advances after each record is appended and is not reset by serialSend_1030. The per-block record count is reset after sending. The caller performs a final serialSend_1030 before the page-ending commands.

## Row record handling

SendData_1030 calls checkZero on each input row using the full raster stride:

- A fully zero row is appended as a one-byte FF marker.
- A nonblank row is passed to compressM9_1030.
- If the row compressor reports zero output length, a one-byte 00 marker is appended.
- Otherwise the compressed row buffer is appended as one record.
- The previous-row pointer is then moved to the just-processed raster row.

Before compressing the first nonblank row, and whenever the existing save-call counter masked with 0x7F is zero, SendData_1030 calls invertData to seed the reference buffer with the bitwise complement of the current row. The inverted copy is in a separate reference buffer; the source row itself is not modified. This makes those rows full refresh points for the delta codec.

There are two additional marker patterns selected by the mode value in the page settings:

- Mode 4 emits a 00 record before each odd-numbered row.
- Mode 6 emits an additional 00 record after every row.

These modes also affect other page calculations. The Rust page writer exposes only the marker behavior; it does not claim to reproduce all mode-specific geometry or halftone branches.

## Implementation

- src/framing.rs reproduces the Linux data-block layout, 16 KiB buffer limit, 128-record flush rule, raster mode entry command and page trailer.
- src/page.rs joins row-delta output to the Linux framing layer, applies FF/00 row markers, and performs complement-reference resets using the same save-call counter.
- src/m9.rs provides the experimental row codec used by the page writer.

The implementation is based on the target ELF's disassembly. It has not yet been compared byte-for-byte with output captured by executing the original i386 program, and it has not been tested on a physical printer. Page settings, converted-overflow prefixes, some mode-specific geometry and the Android driver's distinct outer container remain separate work.
