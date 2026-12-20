#!/usr/bin/env python3
"""Extract M7206W Linux halftone tables from the matching rawtobr3 ELF."""

from __future__ import annotations

import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path

EXPECTED_BINARY_SHA256 = (
    "e08e9645cc5e6d097e5495b6e4a85542001ce17be312a707164cd5f3bd6afecc"
)

TABLES = {
    "linux-8-row": (0x08050540, 8, 32),
    "linux-16-a": (0x08050640, 16, 32),
    "linux-16-b": (0x08050840, 16, 32),
    "linux-32-a": (0x08050C40, 32, 32),
    "linux-32-b": (0x08051040, 32, 32),
}


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def parse_rodata(data: bytes) -> tuple[int, int, int]:
    if len(data) < 52 or data[:4] != b"\x7fELF":
        raise ValueError("input is not an ELF file")
    if data[4] != 1 or data[5] != 1:
        raise ValueError("expected 32-bit little-endian ELF")
    machine = struct.unpack_from("<H", data, 18)[0]
    if machine != 3:
        raise ValueError(f"expected i386 ELF (machine=3), got {machine}")

    shoff = struct.unpack_from("<I", data, 32)[0]
    shentsize = struct.unpack_from("<H", data, 46)[0]
    shnum = struct.unpack_from("<H", data, 48)[0]
    shstrndx = struct.unpack_from("<H", data, 50)[0]
    if shentsize < 40 or shnum == 0 or shstrndx >= shnum:
        raise ValueError("invalid ELF section table")

    def section(index: int) -> tuple[int, ...]:
        offset = shoff + index * shentsize
        if offset + 40 > len(data):
            raise ValueError("section header exceeds input file")
        return struct.unpack_from("<IIIIIIIIII", data, offset)

    names_header = section(shstrndx)
    names_offset, names_size = names_header[4], names_header[5]
    names = data[names_offset : names_offset + names_size]
    if len(names) != names_size:
        raise ValueError("truncated section-name table")

    for index in range(shnum):
        header = section(index)
        name_offset = header[0]
        end = names.find(b"\0", name_offset)
        if end < 0:
            continue
        name = names[name_offset:end]
        if name == b".rodata":
            return header[3], header[4], header[5]
    raise ValueError("ELF has no .rodata section")


def extract(binary: Path, output_dir: Path, allow_other_build: bool) -> dict:
    data = binary.read_bytes()
    digest = sha256(data)
    if digest != EXPECTED_BINARY_SHA256 and not allow_other_build:
        raise ValueError(
            "rawtobr3 SHA-256 does not match the analyzed M7206W build; "
            "pass --allow-other-build only after checking the ELF layout"
        )

    rodata_vaddr, rodata_offset, rodata_size = parse_rodata(data)
    output_dir.mkdir(parents=True, exist_ok=True)
    manifest = {
        "source": str(binary),
        "source_sha256": digest,
        "expected_source_sha256": EXPECTED_BINARY_SHA256,
        "tables": {},
    }

    for name, (address, rows, columns) in TABLES.items():
        length = rows * columns
        start = rodata_offset + address - rodata_vaddr
        end = start + length
        relative_end = address - rodata_vaddr + length
        if (
            address < rodata_vaddr
            or relative_end > rodata_size
            or start < rodata_offset
            or end > len(data)
        ):
            raise ValueError(f"{name}: table range is outside .rodata")
        raw = data[start:end]
        filename = f"{name}.bin"
        (output_dir / filename).write_bytes(raw)
        manifest["tables"][name] = {
            "address": f"0x{address:08x}",
            "rows": rows,
            "columns": columns,
            "bytes": len(raw),
            "sha256": sha256(raw),
            "file": filename,
        }

    (output_dir / "manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n",
        encoding="utf-8",
    )
    return manifest


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rawtobr3", type=Path)
    parser.add_argument("output_dir", type=Path)
    parser.add_argument(
        "--allow-other-build",
        action="store_true",
        help="extract by ELF section mapping even if source SHA differs",
    )
    args = parser.parse_args()

    try:
        manifest = extract(args.rawtobr3, args.output_dir, args.allow_other_build)
    except (OSError, ValueError, struct.error) as error:
        print(f"extract_linux_halftone_tables: {error}", file=sys.stderr)
        return 1

    print(f"source SHA-256: {manifest['source_sha256']}")
    for name, entry in manifest["tables"].items():
        print(
            f"{name}: {entry['rows']}x{entry['columns']} "
            f"{entry['bytes']} bytes sha256={entry['sha256']}"
        )
    print(f"output: {args.output_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
