"""UF2 image packager for the RP2040 Hardware Safety Controller."""

from __future__ import annotations

import argparse
import hashlib
import json
import logging
from pathlib import Path
import struct
from typing import Any

LOGGER = logging.getLogger(__name__)

UF2_MAGIC_START0: int = 0x0A324655
UF2_MAGIC_START1: int = 0x9E5D5157
UF2_MAGIC_END: int = 0x0AB16F30
UF2_FLAG_FAMILY_ID_PRESENT: int = 0x00002000
RP2040_FAMILY_ID: int = 0xE48BFF56
RP2040_FLASH_BASE_ADDR: int = 0x10000000
UF2_BLOCK_SIZE_BYTES: int = 512
UF2_PAYLOAD_CHUNK_BYTES: int = 256
UF2_DATA_FIELD_BYTES: int = 476


def encode_uf2_blocks(
    payload_bytes: bytes,
    base_addr: int = RP2040_FLASH_BASE_ADDR,
    family_id: int = RP2040_FAMILY_ID,
) -> bytes:
    """Packs binary payload bytes into 512-byte Microsoft UF2 blocks."""
    if not payload_bytes:
        raise ValueError("Payload bytes must not be empty.")
    total_blocks = (len(payload_bytes) + UF2_PAYLOAD_CHUNK_BYTES - 1) // UF2_PAYLOAD_CHUNK_BYTES
    blocks_out = bytearray()
    for block_index in range(total_blocks):
        offset_bytes = block_index * UF2_PAYLOAD_CHUNK_BYTES
        chunk_bytes = payload_bytes[offset_bytes : offset_bytes + UF2_PAYLOAD_CHUNK_BYTES]
        padded_data = chunk_bytes.ljust(UF2_DATA_FIELD_BYTES, b"\x00")
        target_addr = base_addr + offset_bytes
        header_bytes = struct.pack(
            "<IIIIIIII",
            UF2_MAGIC_START0,
            UF2_MAGIC_START1,
            UF2_FLAG_FAMILY_ID_PRESENT,
            target_addr,
            len(chunk_bytes),
            block_index,
            total_blocks,
            family_id,
        )
        trailer_bytes = struct.pack("<I", UF2_MAGIC_END)
        blocks_out.extend(header_bytes)
        blocks_out.extend(padded_data)
        blocks_out.extend(trailer_bytes)
    return bytes(blocks_out)


def extract_rp2040_bin_from_elf(elf_bytes: bytes) -> tuple[int, bytes]:
    """Extracts contiguous RP2040 flash payload bytes and base address from an ELF32 binary."""
    if len(elf_bytes) < 52 or elf_bytes[:4] != b"\x7fELF":
        raise ValueError("Input file is not a valid ELF binary.")
    e_entry, e_phoff, _e_shoff, _e_flags, _ehsize, e_phentsize, e_phnum = struct.unpack(
        "<IIIIHHH", elf_bytes[24:46]
    )
    flash_segments: list[tuple[int, bytes]] = []
    for index in range(e_phnum):
        off = e_phoff + index * e_phentsize
        p_type, p_offset, _p_vaddr, p_paddr, p_filesz, _memsz, _flags, _align = struct.unpack(
            "<IIIIIIII", elf_bytes[off : off + 32]
        )
        if p_type == 1 and p_filesz > 0 and RP2040_FLASH_BASE_ADDR <= p_paddr < 0x11000000:
            flash_segments.append((p_paddr, elf_bytes[p_offset : p_offset + p_filesz]))
    if not flash_segments:
        raise ValueError("ELF contains no RP2040 flash PT_LOAD segments at 0x10000000..0x11000000.")
    flash_segments.sort(key=lambda seg: seg[0])
    base_addr = flash_segments[0][0]
    end_addr = max(addr + len(chunk) for addr, chunk in flash_segments)
    if e_entry < base_addr or e_entry >= end_addr:
        raise ValueError(f"ELF entry 0x{e_entry:08x} lies outside extracted flash image.")
    buf = bytearray(b"\xFF" * (end_addr - base_addr))
    for addr, chunk in flash_segments:
        rel = addr - base_addr
        buf[rel : rel + len(chunk)] = chunk
    return base_addr, bytes(buf)


def build_safety_controller_uf2(
    input_bin_path: Path | None,
    output_uf2_path: Path,
    version: str = "0.1.0",
    allow_sim_stub: bool = True,
    input_elf_path: Path | None = None,
) -> dict[str, Any]:
    """Generates a UF2 file and matching firmware manifest dictionary."""
    base_addr = RP2040_FLASH_BASE_ADDR
    if input_elf_path is not None:
        if not input_elf_path.is_file():
            raise FileNotFoundError(f"Compiled firmware ELF not found: {input_elf_path}")
        base_addr, payload_bytes = extract_rp2040_bin_from_elf(input_elf_path.read_bytes())
    elif input_bin_path is not None:
        if not input_bin_path.is_file():
            raise FileNotFoundError(f"Compiled firmware binary not found: {input_bin_path}")
        payload_bytes = input_bin_path.read_bytes()
    else:
        if not allow_sim_stub:
            raise ValueError("Missing --input-bin or --input-elf; pass --sim-test-stub only for test packaging.")
        payload_bytes = f"OUR-SAFETY-RP2040-SIM-STUB:{version}".encode("ascii").ljust(256, b"\xFF")

    uf2_bytes = encode_uf2_blocks(payload_bytes=payload_bytes, base_addr=base_addr)
    output_uf2_path.parent.mkdir(parents=True, exist_ok=True)
    output_uf2_path.write_bytes(uf2_bytes)

    manifest_dict: dict[str, Any] = {
        "variant": "safety-controller",
        "target_arch": "rp2040",
        "version": version,
        "sha256": hashlib.sha256(uf2_bytes).hexdigest(),
        "size_bytes": len(uf2_bytes),
        "rollback_capable": False,
        "flash_method": "uf2",
    }
    manifest_path = output_uf2_path.with_suffix(".manifest.json")
    manifest_path.write_text(json.dumps(manifest_dict, indent=2) + "\n", encoding="ascii")
    return manifest_dict


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parses command-line arguments for UF2 generation."""
    parser = argparse.ArgumentParser(description="Package RP2040 Safety Controller UF2 image")
    parser.add_argument("--input-bin", type=Path, default=None, help="Compiled RP2040 firmware binary (.bin)")
    parser.add_argument("--input-elf", type=Path, default=None, help="Compiled RP2040 firmware ELF executable")
    parser.add_argument("--sim-test-stub", action="store_true", help="Allow test stub payload without --input-bin")
    parser.add_argument(
        "--output",
        type=Path,
        default=Path("dist/our_safety_controller.uf2"),
        help="Destination UF2 output path",
    )
    parser.add_argument("--version", type=str, default="0.2.0", help="Firmware semantic version")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint for building the safety controller UF2 image."""
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    args = parse_args(argv)
    if args.input_bin is None and args.input_elf is None and not args.sim_test_stub:
        LOGGER.error("Refusing to emit unbootable UF2 without --input-bin or --input-elf (pass --sim-test-stub only for test artifacts)")
        return 2
    manifest = build_safety_controller_uf2(
        args.input_bin,
        args.output,
        args.version,
        allow_sim_stub=args.sim_test_stub,
        input_elf_path=args.input_elf,
    )
    LOGGER.info("Built UF2 %s (%d bytes, sha256=%s)", args.output, manifest["size_bytes"], manifest["sha256"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
