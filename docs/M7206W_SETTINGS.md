# M7206W print settings

## Source files

The Linux settings model is based on the M7206W-specific files in the Lenovo driver:

- `brM7206Wfunc`: selectable resolution, paper source, duplex, paper, media, copies, sleep and toner-save values.
- `brM7206Wrc`: initial/default settings.
- `paperinf`: paper raster dimensions.
- `psconvert2`: conversion from the paper dimensions to the Ghostscript input geometry.
- The M7206W PPD: the smaller option set presented through CUPS.

The Rust representation is in `src/settings.rs`.

## Defaults

The `brM7206Wrc` defaults are:

| Setting | Default |
|---|---|
| Paper | A4 |
| Resolution | 600 |
| Paper source | Tray1 |
| Duplex | Off |
| Duplex edge | Long |
| Media | PlainPaper |
| Copies | 1 |
| Sleep | PrinterDefault |
| Toner save | Off |

## Paper dimensions

The `paperinf` dimensions are raster pixels at 600 dpi. For the paper types that have entries, the Rust model preserves those exact numbers.

| Paper | Width | Height |
|---|---:|---:|
| A4 | 4961 | 7016 |
| Letter | 5100 | 6600 |
| Legal | 5100 | 8400 |
| Folio | 5100 | 7800 |
| Executive | 4350 | 6300 |
| A5 | 3505 | 4960 |
| A6 | 2480 | 3496 |
| B5 | 4157 | 5900 |
| JIS B5 | 4299 | 6071 |
| B6 | 2953 | 4157 |
| C5 | 3835 | 5410 |
| DL | 2599 | 5194 |
| Com-10 | 2475 | 5700 |
| Monarch | 2325 | 4500 |
| Postcard | 2362 | 3496 |
| Photo 4 × 6 | 2409 | 3591 |
| Japanese postcard | 4724 | 3496 |
| You 4 | 2480 | 5551 |

The ten `CUSTOM0` through `CUSTOM9` entries in this Linux file all contain A4 dimensions. They are placeholders, not ten user-editable paper profiles. The app should not present them as real custom-size support.

## Resolution geometry

`psconvert2` applies integer scaling to the 600-dpi `paperinf` dimensions:

| Driver option | Ghostscript input resolution | Geometry |
|---|---:|---|
| 300 | 300 dpi | Each dimension divided by 2, integer division |
| 600 | 600 dpi | Unchanged |
| 1200 | 1200 dpi | Each dimension multiplied by 2 |
| HQ1200A | 1200 dpi | Each dimension multiplied by 2 |
| HQ1200B | 1200 dpi | Each dimension multiplied by 2 |

HQ1200A and HQ1200B share the same input raster dimensions but select different downstream printer modes. The PPD presents only 300 dpi, 600 dpi and 2400×600 dpi/HQ1200. The model's lower-level function table also lists 1200, HQ1200A and HQ1200B.

Do not equate the Ghostscript rasterization resolution with the physical dot pattern printed by the engine. HQ1200 has additional printer-side processing.

## Media, source and copies

The driver function table provides these media values:

- PlainPaper
- ThinPaper
- ThickPaper
- Thicker Paper
- BondPaper
- Transparencies
- Envelopes
- Env.Thick
- Env.Thin
- Recycled

Its paper-source table provides Manual, Tray1, Tray2, Tray3, MpTray and AutoSelect. These are values accepted by the shared driver function table; the presence of a tray option does not prove that a particular unit has that tray physically installed. Query or confirm the printer's configuration before showing fitted trays as available.

The copies range is 1–999. Sleep supports PrinterDefault or a value from 1–99. Toner-save supports ON and OFF.

## Duplex

The Linux function table contains Duplex OFF/ON and Long/Short edge values. The Windows M7206W model profile points to a shared DSI with `ManualDuplex=1` and `UnitDuplex=0`. Treat duplex as a **manual two-pass workflow** in the app: print one side, prompt for the user to reinsert the stack, then print the reverse side. Do not advertise automatic duplex hardware.

The PPD does not expose duplex as a selectable option. The app should keep manual duplex separate from the Linux low-level `Duplex=ON` option until the exact print-side interaction is reproduced and tested.

## UI and validation rules

- Use A4, 600 dpi, Tray1, PlainPaper, one copy, toner save off and printer-default sleep as the initial settings.
- Keep custom paper placeholders hidden until custom dimensions can be provided and validated.
- Expose only model-relevant source choices after checking the actual printer's reported hardware.
- Manual duplex must show a refeed step; it must never be labelled automatic.
- Validate copies and sleep values before writing the vendor RC/config structure.
