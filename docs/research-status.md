# Driver research status

## Scope

The target is the Lenovo M7206W. The intended application is local-only printing; cloud accounts, advertising, scanning and unrelated vendor-app features are out of scope.

## Evidence collected from vendor packages

The Linux package contains a CUPS PPD and a model-specific filter chain. The documented host-side path is:

```text
PDF / PostScript
    -> PostScript conversion
    -> Ghostscript 1-bit raster
    -> model-specific raster filter
    -> printer data stream
```

The PPD describes a monochrome device and includes common paper sizes and raster resolutions. The Linux configuration contains media and resolution options. The Windows model DSI points to a shared settings file with ManualDuplex=1 and UnitDuplex=0, so the supported workflow is manual duplex rather than an automatic duplex unit. The Windows network-only profile enables WLLAN, disables LAN and omits scanner/TWAIN components. Windows Web Based Management resources expose mDNS, IPP and LPD configuration pages. macOS installer metadata also includes Bonjour service identifiers. Verify actual service records and ports on the printer before choosing a transport.

## Implementation status

| Area | Status |
|---|---|
| Rust crate and CI | Implemented |
| M7206W driver settings and paper raster geometry | Implemented from Linux function/RC/paper tables; fitted trays and print-side duplex behavior still require device verification |
| Checked 1-bit row layout | Implemented |
| Canonical padding, blank-row detection, black-pixel counting and visible inversion | Implemented |
| Packed and 4-byte-aligned stride calculations | Implemented |
| Generic 8-bit grayscale ordered dithering | Implemented with caller-supplied threshold tiles |
| Android LenovoPrint gray-to-mono comparator | Implemented; OEM matrix tables remain separate reference data |
| Linux rawtobr3 halftone comparator and mode selection | Implemented with external matrix tiles; exact Linux tables can be extracted from the matching ELF |
| M9 row-delta encoder and decoder | Experimental implementation; round-trip tests pass, vendor byte comparison pending |
| Linux rawtobr3 data-block framing, page writer and PJL/PCL job builder | Experimental implementation from target ELF disassembly; golden output capture pending |
| Network discovery and transport | Not implemented |
| Android PrintService integration | Not implemented |

## Verification requirements

No model-specific byte stream should be sent to a physical printer until all of the following exist:

1. A reproducible input raster fixture.
2. A reference output captured from the vendor driver for that exact fixture.
3. A decoder or structural validator for the generated stream.
4. Byte-for-byte comparison against the reference output.
5. A controlled physical print test.

The Linux framing layer now follows the exact structure recovered from the M7206W rawtobr3 binary, but it has not been compared with a captured run of that binary. Static disassembly can guide implementation, but it is not a substitute for reference-output comparison. Do not infer a network protocol or port from a function name or installer service declaration.

## Reference assets

Vendor installers and proprietary binaries are not committed to this repository. Keep reference fixtures generated from controlled tests small, documented, and free of personal documents or device credentials.
