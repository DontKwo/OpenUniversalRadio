"""UF2 binary builder, SHA-256 manifest validator, A/B OTA rollback simulator, and WebSerial packager."""

from __future__ import annotations

import argparse
import base64
from dataclasses import dataclass, field
import hashlib
import logging
from pathlib import Path
import struct
import sys
from typing import Any

from software.workbench.profile_validator import validate_artifact

LOGGER = logging.getLogger(__name__)

UF2_MAGIC_START0: int = 0x0A324655
UF2_MAGIC_START1: int = 0x9E5D5157
UF2_MAGIC_END: int = 0x0AB16F30
UF2_FLAG_FAMILY_ID_PRESENT: int = 0x00002000
RP2040_FAMILY_ID: int = 0xE48BFF56
ESP32S3_FAMILY_ID: int = 0xC47E5767

UF2_BLOCK_SIZE_BYTES: int = 512
UF2_HEADER_SIZE_BYTES: int = 32
UF2_DATA_FIELD_BYTES: int = 476
UF2_DEFAULT_CHUNK_BYTES: int = 256
RP2040_FLASH_BASE_ADDR: int = 0x10000000
RP2040_FLASH_END_ADDR: int = 0x11000000
MAX_UNCONFIRMED_OTA_BOOTS: int = 3
DEFAULT_WEBSERIAL_BAUD_BPS: int = 921600


@dataclass
class Uf2VerificationResult:
    """Result of parsing and verifying a Microsoft UF2 image blob."""

    valid: bool
    block_count: int
    family_id: int | None
    payload_bytes: bytes
    sha256: str
    errors: list[str] = field(default_factory=list)


@dataclass
class OtaStageResult:
    """Result of staging an OTA update into the inactive slot."""

    staged: bool
    target_slot: str
    reason: str


@dataclass
class OtaBootStepResult:
    """State observed after a single MCU or Pi A/B boot attempt."""

    active_slot: str
    unconfirmed_boots: int
    confirmed: bool
    rolled_back: bool
    active_version: str


def build_uf2_image(
    payload_bytes: bytes,
    base_addr: int = RP2040_FLASH_BASE_ADDR,
    family_id: int = RP2040_FAMILY_ID,
    chunk_bytes: int = UF2_DEFAULT_CHUNK_BYTES,
) -> bytes:
    """Encodes raw firmware bytes into 512-byte Microsoft UF2 flash blocks."""
    if not payload_bytes:
        raise ValueError("UF2 payload cannot be empty")
    if chunk_bytes <= 0 or chunk_bytes > UF2_DATA_FIELD_BYTES:
        raise ValueError(f"UF2 chunk_bytes must be between 1 and {UF2_DATA_FIELD_BYTES}")

    total_blocks = (len(payload_bytes) + chunk_bytes - 1) // chunk_bytes
    output_buf = bytearray()
    for block_idx in range(total_blocks):
        start_offset = block_idx * chunk_bytes
        slice_bytes = payload_bytes[start_offset : start_offset + chunk_bytes]
        padded_data = slice_bytes.ljust(UF2_DATA_FIELD_BYTES, b"\x00")
        target_addr = base_addr + start_offset
        header_bytes = struct.pack(
            "<IIIIIIII",
            UF2_MAGIC_START0,
            UF2_MAGIC_START1,
            UF2_FLAG_FAMILY_ID_PRESENT,
            target_addr,
            len(slice_bytes),
            block_idx,
            total_blocks,
            family_id,
        )
        trailer_bytes = struct.pack("<I", UF2_MAGIC_END)
        output_buf.extend(header_bytes)
        output_buf.extend(padded_data)
        output_buf.extend(trailer_bytes)
    return bytes(output_buf)


def verify_uf2_image(uf2_bytes: bytes, expected_family_id: int | None = None) -> Uf2VerificationResult:
    """Parses and validates all 512-byte UF2 blocks and reconstructs the binary payload."""
    errors: list[str] = []
    if len(uf2_bytes) == 0 or len(uf2_bytes) % UF2_BLOCK_SIZE_BYTES != 0:
        return Uf2VerificationResult(
            valid=False,
            block_count=0,
            family_id=None,
            payload_bytes=b"",
            sha256="",
            errors=[f"UF2 length ({len(uf2_bytes)}) must be a non-zero multiple of 512 bytes"],
        )

    total_blocks = len(uf2_bytes) // UF2_BLOCK_SIZE_BYTES
    reconstructed = bytearray()
    detected_family_id: int | None = None

    for block_idx in range(total_blocks):
        block_offset = block_idx * UF2_BLOCK_SIZE_BYTES
        block_slice = uf2_bytes[block_offset : block_offset + UF2_BLOCK_SIZE_BYTES]
        header = struct.unpack("<IIIIIIII", block_slice[:UF2_HEADER_SIZE_BYTES])
        magic0, magic1, flags, target_addr, payload_len, block_no, num_blocks, family_id = header
        magic_end = struct.unpack("<I", block_slice[UF2_BLOCK_SIZE_BYTES - 4 :])[0]

        if magic0 != UF2_MAGIC_START0 or magic1 != UF2_MAGIC_START1:
            errors.append(f"Block {block_idx}: invalid UF2 start magic")
        if magic_end != UF2_MAGIC_END:
            errors.append(f"Block {block_idx}: invalid UF2 end magic")
        if block_no != block_idx or num_blocks != total_blocks:
            errors.append(f"Block {block_idx}: sequence mismatch ({block_no}/{num_blocks} != {block_idx}/{total_blocks})")
        if payload_len == 0:
            errors.append(f"Block {block_idx}: payload_len must be > 0")
        elif payload_len > UF2_DATA_FIELD_BYTES:
            errors.append(f"Block {block_idx}: payload_len {payload_len} exceeds 476 bytes")
        if expected_family_id == RP2040_FAMILY_ID and not (
            RP2040_FLASH_BASE_ADDR <= target_addr < RP2040_FLASH_END_ADDR
        ):
            errors.append(f"Block {block_idx}: RP2040 target_addr {hex(target_addr)} outside XIP flash range")
        if flags & UF2_FLAG_FAMILY_ID_PRESENT:
            if detected_family_id is None:
                detected_family_id = family_id
            elif family_id != detected_family_id:
                errors.append(f"Block {block_idx}: inconsistent family_id {hex(family_id)}")

        data_end = UF2_HEADER_SIZE_BYTES + min(payload_len, UF2_DATA_FIELD_BYTES)
        reconstructed.extend(block_slice[UF2_HEADER_SIZE_BYTES:data_end])

    if expected_family_id is not None and detected_family_id != expected_family_id:
        errors.append(f"Family ID mismatch: expected {hex(expected_family_id)}, got {detected_family_id}")

    payload_out = bytes(reconstructed)
    return Uf2VerificationResult(
        valid=len(errors) == 0,
        block_count=total_blocks,
        family_id=detected_family_id,
        payload_bytes=payload_out,
        sha256=hashlib.sha256(uf2_bytes).hexdigest(),
        errors=errors,
    )


def generate_firmware_manifest(
    image_bytes: bytes,
    variant: str,
    target_arch: str,
    version: str,
    flash_method: str,
    rollback_capable: bool,
) -> dict[str, Any]:
    """Computes SHA-256 manifest metadata and validates it against firmware_manifest.schema.json."""
    manifest: dict[str, Any] = {
        "variant": variant,
        "target_arch": target_arch,
        "version": version,
        "sha256": hashlib.sha256(image_bytes).hexdigest(),
        "size_bytes": len(image_bytes),
        "rollback_capable": rollback_capable,
        "flash_method": flash_method,
    }
    validation = validate_artifact("firmware_manifest", manifest)
    if not validation.valid:
        raise ValueError(f"Generated firmware manifest failed schema check: {validation.errors}")
    return manifest


class OtaSlotSimulator:
    """Simulates A/B OTA updates and automatic 3-boot watchdog rollback."""

    def __init__(self, initial_version: str = "0.1.0") -> None:
        self.active_slot: str = "slot_a"
        self.fallback_slot: str = "slot_a"
        self.confirmed_version: str = initial_version
        self.pending_version: str = initial_version
        self.confirmed: bool = True
        self.unconfirmed_boots: int = 0
        self.rollback_events: list[str] = []
        self.slot_hashes: dict[str, str] = {"slot_a": "", "slot_b": ""}

    def stage_update(self, firmware_bytes: bytes, version: str, expected_sha256: str) -> OtaStageResult:
        """Verifies SHA-256 and flashes inactive slot for trial boot."""
        actual_sha256 = hashlib.sha256(firmware_bytes).hexdigest()
        target_slot = "slot_b" if self.active_slot == "slot_a" else "slot_a"
        if actual_sha256 != expected_sha256:
            return OtaStageResult(
                staged=False,
                target_slot=target_slot,
                reason=f"SHA-256 mismatch: expected {expected_sha256}, computed {actual_sha256}",
            )
        self.fallback_slot = self.active_slot
        self.active_slot = target_slot
        self.pending_version = version
        self.slot_hashes[target_slot] = actual_sha256
        self.confirmed = False
        self.unconfirmed_boots = 0
        return OtaStageResult(staged=True, target_slot=target_slot, reason=f"Staged {version} on {target_slot}")

    def boot_step(self, mark_valid: bool = False) -> OtaBootStepResult:
        """Advances one boot cycle and triggers rollback after 3 unconfirmed boots."""
        if self.confirmed:
            return OtaBootStepResult(
                active_slot=self.active_slot,
                unconfirmed_boots=0,
                confirmed=True,
                rolled_back=False,
                active_version=self.confirmed_version,
            )

        self.unconfirmed_boots += 1
        if mark_valid:
            self.confirmed = True
            self.unconfirmed_boots = 0
            self.fallback_slot = self.active_slot
            self.confirmed_version = self.pending_version
            return OtaBootStepResult(
                active_slot=self.active_slot,
                unconfirmed_boots=0,
                confirmed=True,
                rolled_back=False,
                active_version=self.confirmed_version,
            )

        if self.unconfirmed_boots >= MAX_UNCONFIRMED_OTA_BOOTS:
            failed_slot = self.active_slot
            self.active_slot = self.fallback_slot
            self.pending_version = self.confirmed_version
            self.confirmed = True
            self.unconfirmed_boots = 0
            self.rollback_events.append(f"Rolled back from {failed_slot} to {self.active_slot}")
            LOGGER.warning("OTA rollback triggered: %s -> %s", failed_slot, self.active_slot)
            return OtaBootStepResult(
                active_slot=self.active_slot,
                unconfirmed_boots=0,
                confirmed=True,
                rolled_back=True,
                active_version=self.confirmed_version,
            )

        return OtaBootStepResult(
            active_slot=self.active_slot,
            unconfirmed_boots=self.unconfirmed_boots,
            confirmed=False,
            rolled_back=False,
            active_version=self.pending_version,
        )


def build_webserial_flash_package(
    app_binary_bytes: bytes,
    version: str = "0.1.0",
    variant: str = "lite-mcu",
    baud_rate_bps: int = DEFAULT_WEBSERIAL_BAUD_BPS,
    bootloader_bytes: bytes | None = None,
    partition_table_bytes: bytes | None = None,
) -> dict[str, Any]:
    """Packages ESP32-S3 WebSerial segments and a schema-validated firmware manifest."""
    if not app_binary_bytes:
        raise ValueError("Application binary cannot be empty")
    flash_ready = bootloader_bytes is not None and partition_table_bytes is not None
    effective_bootloader = bootloader_bytes if bootloader_bytes is not None else b"\xff" * 32
    effective_partitions = partition_table_bytes if partition_table_bytes is not None else b"\xff" * 64
    ota_data_bytes = b"\xff" * 32

    segments = [
        {"name": "bootloader", "offset_hex": "0x0000", "bytes": effective_bootloader},
        {"name": "partitions", "offset_hex": "0x8000", "bytes": effective_partitions},
        {"name": "ota_data", "offset_hex": "0xe000", "bytes": ota_data_bytes},
        {"name": "app0", "offset_hex": "0x10000", "bytes": app_binary_bytes},
    ]

    encoded_segments: list[dict[str, Any]] = []
    combined_bytes = bytearray()
    for seg in segments:
        raw_seg = bytes(seg["bytes"])
        combined_bytes.extend(raw_seg)
        encoded_segments.append(
            {
                "name": seg["name"],
                "offset_hex": seg["offset_hex"],
                "size_bytes": len(raw_seg),
                "sha256": hashlib.sha256(raw_seg).hexdigest(),
                "payload_b64": base64.b64encode(raw_seg).decode("ascii"),
            }
        )

    manifest = generate_firmware_manifest(
        image_bytes=bytes(combined_bytes),
        variant=variant,
        target_arch="esp32s3",
        version=version,
        flash_method="webserial",
        rollback_capable=True,
    )
    return {
        "chip_family": "esp32s3",
        "baud_rate_bps": baud_rate_bps,
        "flash_ready": flash_ready,
        "manifest": manifest,
        "segments": encoded_segments,
    }


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint to build or verify UF2 firmware images."""
    parser = argparse.ArgumentParser(description="Verify or package OUR RP2040/ESP32-S3 firmware images.")
    parser.add_argument("--verify-uf2", type=Path, help="Verify a UF2 file integrity and family ID.")
    parser.add_argument("--build-uf2", type=Path, help="Build a UF2 image from a compiled .bin file.")
    parser.add_argument("--out", type=Path, help="Destination .uf2 output path when using --build-uf2.")
    args = parser.parse_args(argv)

    if args.verify_uf2 is not None:
        result = verify_uf2_image(args.verify_uf2.read_bytes(), expected_family_id=RP2040_FAMILY_ID)
        if not result.valid:
            sys.stdout.write(f"UF2 INVALID: {result.errors}\n")
            return 1
        sys.stdout.write(
            f"UF2 VALID: {result.block_count} blocks, family={hex(result.family_id or 0)}\n"
        )
        return 0

    if args.build_uf2 is not None:
        if args.out is None:
            parser.error("--out is required with --build-uf2")
        uf2_blob = build_uf2_image(args.build_uf2.read_bytes())
        args.out.write_bytes(uf2_blob)
        sys.stdout.write(f"Wrote {len(uf2_blob)} bytes to {args.out}\n")
        return 0

    parser.print_help()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
