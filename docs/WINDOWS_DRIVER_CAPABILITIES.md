# M7206W Windows driver findings

## Model identification

The Windows package identifies the printer as:

- Model: Lenovo M7206W
- USB printer ID: `USBPRINT\\LENOVOM7206WA3CF`
- USB device identifier: `VID_17EF&PID_5624`
- Model DSI: `LESPM7206W.DSI`
- Shared settings DSI: `LEPRM14A.DSI`

The model-specific DSI references `LEPRM14A.DSI` through `SeriesSettingFile`. The duplex flags are in that shared settings file, not in the short model DSI itself.

## Duplex capability

The shared DSI contains:

```ini
ManualDuplex=1
UnitDuplex=0
```

It also provides a `PaperSize_ManualDuplex` list and a separate `PaperSize_UnitDuplex` list. The model-specific DSI has no separate automatic-duplex unit declaration.

For the application, expose **manual duplex** as a two-pass workflow. Do not expose automatic duplex as a printer capability. The generic shared DSI includes paper sizes used by other models in the same driver family; use the M7206W model profile and Linux PPD when deciding which sizes to show.

Source SHA-256:
- `LESPM7206W.DSI`: `7282853b8f712ade2e4a8d253fb4d0fbe88247969703f1143f57f4bf79bf8a11`
- `LEPRM14A.DSI`: `56e0bdd3d53bf3d38e1bae159735029f80fd55651cd4cc6e7c8e81ae65979223`

## Windows print pipeline

The XML Paper Specification pipeline for the model declares five filters:

1. Preparation filter
2. Order filter
3. Layout filter
4. Finisher filter
5. RIP filter

The RIP filter outputs through the Windows print-write-stream interface. This is a separate host pipeline from the Linux CUPS filter and its 1-bit Ghostscript-to-M9 path. Do not assume their intermediate raster layouts are identical.

The Windows package also has a GDI printer-driver package. Its model INF maps M7206W to the model DSI and the USB printer ID above.

## Network-only installation

The package's `install/M7206W_net/Brinst_Common.ini` declares:

```ini
InstallType=PrtDrvOnly
ScannerInfName=Nodata
ScannerDrvName=Nodata
PortDrvName=Nodata
DUPLEX=0
USB=0
Prtdrv=1
PrtdrvPs=0
Twain=0
NetTwain=0
LAN=0
WLLAN=1
EnableServer=1
```

This establishes that the vendor provides a wireless-network printer-only installation path. Scanner and TWAIN components are not part of that installation profile. `WLLAN=1` and `LAN=0` describe the supported connection configuration in this installer.

SHA-256 of the network installation profile:
- `Brinst_Common.ini`: `6bcda08f97f57db8f8d846c9e0390b76e809a8405c3e5ea6767555fd26fd071c`

## Network services

The supplied Web Based Management resources include configuration/help pages for:

- mDNS service name; the page warns that disabling mDNS prevents access from macOS.
- IPP usage port; the page describes enabling the port opened by the print server.
- LPD; the page exposes its banner-page setting.
- Protocol selection and service overview.

The macOS installer metadata previously inspected also declares Bonjour service types, including `_pdl-datastream._tcp.`, `_printer._tcp.` and `_ipp._tcp.`.

These are good discovery and transport candidates, but the generic Web Based Management help files do not reveal whether every service is enabled by default on a specific printer. Discovery should inspect actual service records and verify the advertised port before connecting. Keep manual IP entry as a fallback.

## Implementation consequences

- Default connection target: local Wi-Fi.
- Discovery: DNS-SD/mDNS, with service records inspected before selecting a transport.
- Transport candidates: IPP and LPD; use only a service actually advertised by the printer.
- Print-only package: do not port scanner, TWAIN or cloud-management components.
- Duplex UI: manual two-pass only.
- Resolution and paper-size options: derive from the M7206W-specific model profile and Linux PPD, not every option in the shared family DSI.
