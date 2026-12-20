# M9 row codec

## Status

The repository contains an experimental row-delta encoder and decoder in src/m9.rs. The code is useful for controlled tests, but it is not approved for production print jobs until it has been compared byte-for-byte with the Lenovo M7206W vendor filter.

## Row representation

An encoded row begins with a one-byte segment count. Each segment then describes a number of unchanged bytes followed by either literal bytes or a repeated byte.

- Literal segments carry their data bytes directly.
- Repeat segments carry one byte and a run length. Runs emitted by the encoder contain at least three bytes.
- Bytes skipped by a segment are inherited from the reference row.
- A row with no changes is represented by a zero segment count.

The reference row is managed by the page encoder, not by the row codec. The Linux rawtobr3 caller also handles blank-row markers, resolution-specific row adjustments and an optional converted-overflow prefix. These page-level paths are not implemented in this module.

## Control fields

| Segment | Control bit layout | Inline skip | Inline data length |
|---|---|---:|---:|
| Literal | 5 skip bits, 3 length bits | 0–15 bytes | 1–8 bytes |
| Repeat | marker bit, 2 skip bits, 5 length bits | 0–3 bytes | 2–33 bytes in the field representation |

The encoder only emits repeat runs of at least three bytes. For literal segments, the stored length is the actual length minus one. For repeat segments, the stored length is the actual run length minus two.

When a field reaches its maximum inline value, extension bytes follow. Each FF byte adds 255 to the field; the first byte below FF is the final remainder. An exact multiple of 255 therefore ends with a zero byte.

## Segment-count fallback

The row stream reserves the upper segment-count values for control flow. After 253 segments have been emitted, any remaining row bytes are placed in one final literal segment. The decoder rejects FF as a segment count because that value belongs to page-level marker handling.

## Probe utility

The experimental row codec can be exercised with two raw row files:

```sh
cargo run --bin m9-probe -- reference-row.bin current-row.bin encoded-row.bin
```

All three files contain one row of packed bytes. The command writes only the row-delta payload; it does not add blank-row markers, PCL commands, page headers or network framing.

## Tests

The current tests cover unchanged rows, separated differences, literal/repeat transitions, skip and length extension boundaries, the segment-count fallback, malformed inputs and 300 deterministic randomized round trips.

These tests prove that the repository encoder and decoder agree with each other. They do not prove compatibility with the vendor implementation.

## Required verification

Before using this format for a printer job:

1. Produce fixed raster rows with known bytes.
2. Run those exact rows through the M7206W vendor filter.
3. Capture the corresponding row data and framing.
4. Compare each encoded segment byte-for-byte.
5. Test full pages and physical output at each supported resolution.

Do not send output from this experimental module directly to a printer.
