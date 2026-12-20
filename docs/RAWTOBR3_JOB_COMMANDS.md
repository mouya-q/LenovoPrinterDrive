# M7206W PJL/PCL job construction

## Scope and status

The Linux M7206W rawtobr3 binary exposes the job setup routine as BeginSendData. The Rust implementation is build_job_preamble and append_job_footer in src/job.rs.

This is a reconstruction from static disassembly and the model option tables. It has not yet been compared byte-for-byte with a captured run of the original i386 filter. The full-job probe is a development tool only, not a release driver.

## Command descriptor convention

PCLSendCommand accepts a descriptor whose first byte is the number of following command bytes. The length byte itself is not written to the printer. This is handled by command_payload in src/command.rs.

## PJL preamble

The standard preamble starts with the Universal Exit Language sequence, followed by an optional job-name record. The zero-valued default 16-digit model flags used by the Linux wrapper select the job-name and EOJ records.

The stable option branches reconstructed from BeginSendData are:

| Option | PJL output |
|---|---|
| 300 dpi | @PJL SET RESOLUTION = 300 |
| 600 dpi | @PJL SET RESOLUTION = 600 |
| 1200 dpi | @PJL SET RESOLUTION = 1200, then PAPERFEEDSPEED=HALF |
| HQ1200A | @PJL SET RESOLUTION = 600, then RAS1200MODE = TRUE |
| HQ1200B | @PJL SET RESOLUTION = 1200, then PAPERFEEDSPEED=FULL |
| Toner save enabled | @PJL SET ECONOMODE = ON |
| Toner save disabled | @PJL SET ECONOMODE = OFF |
| Plain / thin / thick media | MEDIATYPE = REGULAR / THIN / THICK |
| Thicker / bond media | MEDIATYPE = THICK2 |
| Transparency | MEDIATYPE = TRANSPARENCY |
| Envelope | MEDIATYPE = ENVELOPES |
| Thick envelope | MEDIATYPE = ENVTHICK |
| Recycled | MEDIATYPE = RECYCLED |

For the default flag string, the 300 dpi, 600 dpi and 600×300 modes also emit RAS1200MODE = OFF. Some HQM behavior is selected from the second digit of the 16-digit driver-flags string. The code keeps that branch separate from the user-visible resolution selector.

When a non-default sleep timeout is supplied, the routine writes both DEFAULT and SET records for AUTOSLEEP and TIMEOUTSLEEP.

## Paper-size branch

The Linux checkSendPaper routine selects orientation and then chooses one of two paper-size paths:

- A4, Letter, Legal, A5 and A6 use their model-table PCL size descriptors.
- Other paper types use @PJL SET PAPER = followed by the driver name.

The PCL descriptors recovered from the model table are:

| Paper | PCL bytes |
|---|---|
| A4 | ESC&l4096a26a6d1E |
| Letter | ESC&l4096a2a6d1E |
| Legal | ESC&l4096a3a6d1E |
| A5 | ESC&l4096a25a6d1E |
| A6 | ESC&ll4096a24a6d1E |

The source stores these as control-byte strings and passes them through the same length-prefixed command function. The Rust paper model holds these five descriptors separately from the remaining PJL paper names.

## PCL setup

After the PJL paper and page-protection settings, the original routine enters PCL and resets the printer (ESC E). It then sends the PCL paper descriptor when the paper table provides one, followed by the resolution-specific PCL density commands:

| Mode | PCL density commands |
|---|---|
| 300 dpi | ESC&u1200D, ESC*t600R |
| 600 dpi | ESC&u1200D, ESC*t1200R |
| 1200 dpi | ESC&u1200D, ESC*t1200R |
| HQ1200A | ESC&u600D, ESC*t600R |
| HQ1200B | ESC&u300D, ESC*t300R |
| 600×300 | ESC&u150D, ESC*t150R |

Manual source selection adds ESC&l2H. Copies above one add ESC&l followed by the copy count and X. Duplex adds ESC&l1S for long-edge and ESC&l2S for short-edge selection. The M7206W is treated as a manual-refeed duplex workflow; this PCL flag does not imply an automatic duplexer.

## Page and job ending

The page writer emits ESC*b1030m, the raster data blocks, and 1030M followed by form feed. The job footer sends EOJ when the first model-flag digit is even, then sends the final UEL sequence. These byte sequences are assembled by assemble_page_job.

## Probe

Use a fixed-width 1-bit raster file. Row width includes any row alignment bytes:

~~~sh
cargo run --release --bin m7206w-job-probe -- 624 page-600dpi.bin job-stream.bin
~~~

This produces the default A4/600-dpi/Tray1/plain-paper single-copy job. It does not perform discovery or open a network connection.

## Required validation

Before using this stream for a real print:

1. Run the matching Linux vendor filter with a deterministic raster fixture.
2. Capture the complete output, including PJL and PCL setup.
3. Compare the setup, each M9 row record, data block boundaries and footer byte-for-byte.
4. Verify each paper and resolution branch independently.
5. Perform a controlled physical print test on the target model.

Do not treat internal unit tests as proof of vendor compatibility.
