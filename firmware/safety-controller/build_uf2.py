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


def build_safety_controller_uf2(
    input_bin_path: Path | None,
    output_uf2_path: Path,
    version: str = "0.1.0",
    allow_sim_stub: bool = True,
) -> dict[str, Any]:
    """Generates a UF2 file and matching firmware manifest dictionary."""
    if input_bin_path is not None:
        if not input_bin_path.is_file():
            raise FileNotFoundError(f"Compiled firmware binary not found: {input_bin_path}")
        payload_bytes = input_bin_path.read_bytes()
    else:
        if not allow_sim_stub:
            raise ValueError("Missing --input-bin; pass --sim-test-stub only for test packaging.")
        payload_bytes = f"OUR-SAFETY-RP2040-SIM-STUB:{version}".encode("ascii").ljust(256, b"\xFF")

    uf2_bytes = encode_uf2_blocks(payload_bytes=payload_bytes)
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
    if args.input_bin is None and not args.sim_test_stub:
        LOGGER.error("Refusing to emit unbootable UF2 without --input-bin (pass --sim-test-stub only for test artifacts)")
        return 2
    manifest = build_safety_controller_uf2(args.input_bin, args.output, args.version, allow_sim_stub=args.sim_test_stub)
    LOGGER.info("Built UF2 %s (%d bytes, sha256=%s)", args.output, manifest["size_bytes"], manifest["sha256"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
