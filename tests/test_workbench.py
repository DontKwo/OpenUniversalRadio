"""Automated verification suite for Profile Validator, AI Workbench, Firmware Flasher, and SDK CLIs."""

from __future__ import annotations

import hashlib
import importlib.util
from pathlib import Path
import struct
import sys
from typing import Any

import pytest

from software.workbench.firmware_flasher import (
    ESP32S3_FAMILY_ID,
    RP2040_FAMILY_ID,
    UF2_BLOCK_SIZE_BYTES,
    UF2_MAGIC_END,
    UF2_MAGIC_START0,
    UF2_MAGIC_START1,
    OtaSlotSimulator,
    build_uf2_image,
    build_webserial_flash_package,
    generate_firmware_manifest,
    verify_uf2_image,
)
from software.workbench.profile_validator import (
    compute_contrast_ratio,
    validate_artifact,
    validate_file,
)
from software.workbench.workbench_pipeline import WorkbenchPipeline

REPO_ROOT = Path(__file__).resolve().parents[1]


def _load_script_module(script_relpath: str, module_name: str) -> Any:
    script_path = REPO_ROOT / script_relpath
    spec = importlib.util.spec_from_file_location(module_name, script_path)
    assert spec is not None and spec.loader is not None
    loaded_module = importlib.util.module_from_spec(spec)
    sys.modules[module_name] = loaded_module
    spec.loader.exec_module(loaded_module)
    return loaded_module


def test_sdk_templates_pass_schema_and_physics_validation() -> None:
    """Built-in SDK YAML templates must pass schema and WCAG/physics checks."""
    pack_path = REPO_ROOT / "firmware" / "sdk-templates" / "custom-interface-pack" / "pack.yaml"
    pack_result = validate_file("interface_pack", pack_path)
    assert pack_result.valid, f"Pack validation failed: {pack_result.errors}"

    profile_path = REPO_ROOT / "firmware" / "sdk-templates" / "custom-hardware-profile" / "profile.yaml"
    profile_result = validate_file("hardware_profile", profile_path)
    assert profile_result.valid, f"Profile validation failed: {profile_result.errors}"


@pytest.mark.parametrize(
    ("artifact_kind", "bad_payload", "expected_fragment"),
    [
        (
            "hardware_profile",
            {
                "id": "bad.amp",
                "kind": "amplifier",
                "name": "Impossible Amp",
                "min_hz": 7_000_000,
                "max_hz": 14_000_000,
                "tx_power_max_w": 500.0,
                "dc_input_w": 200.0,
                "efficiency": 0.6,
                "connector": "SO-239",
                "datasheet_source": "Unverified test fixture",
            },
            "Energy conservation violation",
        ),
        (
            "hardware_profile",
            {
                "id": "bad.filter",
                "kind": "filter",
                "name": "Active Passive Filter",
                "min_hz": 144_000_000,
                "max_hz": 148_000_000,
                "gain_db": 6.0,
                "connector": "SMA",
                "datasheet_source": "Unverified test fixture",
            },
            "Passive filter cannot report positive gain_db",
        ),
        (
            "hardware_profile",
            {
                "id": "bad.freq",
                "kind": "sdr",
                "name": "Inverted Range SDR",
                "min_hz": 100_000_000,
                "max_hz": 50_000_000,
                "connector": "SMA",
                "datasheet_source": "Unverified test fixture",
            },
            "Frequency bounds invalid",
        ),
        (
            "scenario",
            {
                "id": "bad.nyquist",
                "title": "Out of band emitter",
                "seed": 1,
                "sample_rate_hz": 200_000,
                "center_hz": 144_000_000,
                "noise_floor_dbfs": -90.0,
                "emitters": [
                    {
                        "id": "out_of_span",
                        "label": "Far Carrier",
                        "freq_hz": 144_500_000,
                        "modulation": "NFM",
                        "power_dbfs": -20.0,
                        "bandwidth_hz": 12_500,
                    }
                ],
            },
            "exceeds Nyquist half-span",
        ),
        (
            "interface_pack",
            {
                "id": "bad.contrast",
                "name": "Low Contrast Pack",
                "version": "0.1.0",
                "author": "Tester",
                "license": "MIT",
                "screen_sizes": ["desktop"],
                "permissions": ["receive"],
                "tokens": {
                    "bg": "#222222",
                    "surface": "#2A2A2A",
                    "text": "#333333",
                    "accent": "#F59E0B",
                    "danger": "#EF4444",
                    "font_scale": 1.0,
                },
            },
            "WCAG AA contrast failure",
        ),
        (
            "config",
            {
                "version": "0.1.0",
                "build_class": "class0_laptop",
                "firmware_variant": "receive-only",
                "region": "US",
                "policy_mode": "receive_only",
                "complexity": "beginner",
                "theme_id": "modern_dark",
                "radio": {
                    "center_hz": 98_500_000,
                    "sample_rate_hz": 2_400_000,
                    "mode": "FM",
                    "active_sdr": "rtl_sdr_v4",
                    "active_antenna": "dipole",
                    "tx_power_limit_w": 5.0,
                },
            },
            "receive_only policy cannot configure positive tx_power_limit_w",
        ),
    ],
)
def test_physical_and_schema_rejections(
    artifact_kind: str,
    bad_payload: dict[str, Any],
    expected_fragment: str,
) -> None:
    """Validator must catch physics contradictions and schema errors deterministically."""
    result = validate_artifact(artifact_kind, bad_payload)
    assert not result.valid
    combined_errors = " | ".join(result.errors)
    assert expected_fragment in combined_errors


def test_hardfloor_and_contrast_helpers() -> None:
    """Validates hardfloor schema checks and exact WCAG contrast ratio boundaries."""
    high_ratio = compute_contrast_ratio("#000000", "#FFFFFF")
    assert high_ratio == pytest.approx(21.0, rel=1e-3)

    low_ratio = compute_contrast_ratio("#202020", "#2A2A2A")
    assert low_ratio < 4.5

    entries: list[dict[str, Any]] = []
    for idx in range(10):
        base_hz = 100_000_000 + idx * 1_000_000
        entries.append(
            {
                "id": f"rr_band_{idx}",
                "name": f"Protected Band {idx}",
                "category": "distress_safety",
                "min_hz": base_hz,
                "max_hz": base_hz + 25_000,
                "citation": "ITU RR 5.200",
                "last_checked": "2026-11-01",
            }
        )
    valid_hardfloor = {
        "edition": "2024",
        "last_verified": "2026-11-01",
        "entries": entries,
        "open_exclusions": [
            {"min_hz": 1_240_000_000, "max_hz": 1_300_000_000, "reason": "Amateur secondary"}
        ],
    }
    assert validate_artifact("hardfloor", valid_hardfloor).valid

    entries[0]["citation"] = "Blog post"
    invalid_hardfloor = validate_artifact("hardfloor", valid_hardfloor)
    assert not invalid_hardfloor.valid


def test_workbench_pipeline_rx_auto_install_and_tx_human_approval_gate(tmp_path: Path) -> None:
    """Receive-only artifacts auto-install; adding transmit_request pauses until approved."""
    pipeline = WorkbenchPipeline()

    rx_result = pipeline.run(
        prompt_text="Create NOAA weather receive task for 162.55 MHz",
        artifact_kind="task_recipe",
        install_dir=tmp_path,
        human_approved=False,
    )
    assert rx_result.status == "installed"
    assert rx_result.validation.valid
    assert rx_result.sim_result.passed
    assert not rx_result.permissions_diff.requires_human_approval
    assert rx_result.installed_path is not None and rx_result.installed_path.exists()

    tx_blocked = pipeline.run(
        prompt_text="Build an interface pack with transmit button for beacons",
        artifact_kind="interface_pack",
        install_dir=tmp_path,
        human_approved=False,
    )
    assert tx_blocked.status == "awaiting_human_approval"
    assert "transmit_request" in tx_blocked.permissions_diff.added
    assert tx_blocked.permissions_diff.requires_human_approval
    assert tx_blocked.installed_path is None

    tx_approved = pipeline.run(
        prompt_text="Build an interface pack with transmit button for beacons",
        artifact_kind="interface_pack",
        install_dir=tmp_path,
        human_approved=True,
    )
    assert tx_approved.status == "installed"
    assert tx_approved.installed_path is not None and tx_approved.installed_path.exists()

    mcu_tx_blocked = pipeline.run(
        prompt_text="Write a CW transmit beacon MCU app",
        artifact_kind="mcu_app",
        install_dir=tmp_path,
        human_approved=False,
    )
    assert mcu_tx_blocked.status == "awaiting_human_approval"
    assert "transmit_request" in mcu_tx_blocked.permissions_diff.added


def test_workbench_pipeline_rejects_broken_generator_even_if_approved(tmp_path: Path) -> None:
    """Schema or simulation failure must block install even when human_approved=True."""
    pipeline = WorkbenchPipeline()

    def broken_generator(_contract: Any) -> dict[str, Any]:
        return {
            "id": "broken.amp",
            "kind": "amplifier",
            "name": "Perpetual Motion Amp",
            "min_hz": 7_000_000,
            "max_hz": 7_300_000,
            "can_tx": True,
            "tx_power_max_w": 1000.0,
            "dc_input_w": 100.0,
            "efficiency": 0.5,
            "connector": "N",
            "datasheet_source": "None",
        }

    rejected = pipeline.run(
        prompt_text="Create amplifier profile",
        artifact_kind="hardware_profile",
        install_dir=tmp_path,
        human_approved=True,
        custom_generator=broken_generator,
    )
    assert rejected.status == "rejected"
    assert rejected.installed_path is None
    assert not rejected.validation.valid


def test_uf2_roundtrip_verification_and_corruption_detection() -> None:
    """UF2 generator must emit exact 512-byte Microsoft blocks and reject tampered magic."""
    firmware_blob = bytes((idx % 251 for idx in range(700)))
    uf2_bytes = build_uf2_image(firmware_blob, base_addr=0x10000000, family_id=RP2040_FAMILY_ID)
    assert len(uf2_bytes) == 3 * UF2_BLOCK_SIZE_BYTES

    magic0, magic1 = struct.unpack("<II", uf2_bytes[:8])
    magic_end = struct.unpack("<I", uf2_bytes[UF2_BLOCK_SIZE_BYTES - 4 : UF2_BLOCK_SIZE_BYTES])[0]
    assert magic0 == UF2_MAGIC_START0
    assert magic1 == UF2_MAGIC_START1
    assert magic_end == UF2_MAGIC_END

    verified = verify_uf2_image(uf2_bytes, expected_family_id=RP2040_FAMILY_ID)
    assert verified.valid
    assert verified.block_count == 3
    assert verified.family_id == RP2040_FAMILY_ID
    assert verified.payload_bytes == firmware_blob

    corrupted = bytearray(uf2_bytes)
    corrupted[0] = 0x00
    corrupted_result = verify_uf2_image(bytes(corrupted), expected_family_id=RP2040_FAMILY_ID)
    assert not corrupted_result.valid

    wrong_family = build_uf2_image(firmware_blob, family_id=ESP32S3_FAMILY_ID)
    family_mismatch = verify_uf2_image(wrong_family, expected_family_id=RP2040_FAMILY_ID)
    assert not family_mismatch.valid


def test_firmware_manifest_ota_rollback_and_webserial_package() -> None:
    """Tests SHA-256 manifest schema, 3-boot OTA rollback, and WebSerial packaging."""
    firmware_v2 = b"OUR-LITE-MCU-V2-BINARY-IMAGE" * 16
    manifest = generate_firmware_manifest(
        image_bytes=firmware_v2,
        variant="lite-mcu",
        target_arch="esp32s3",
        version="0.2.0",
        flash_method="webserial",
        rollback_capable=True,
    )
    assert manifest["sha256"] == hashlib.sha256(firmware_v2).hexdigest()
    assert manifest["size_bytes"] == len(firmware_v2)

    ota = OtaSlotSimulator(initial_version="0.1.0")
    bad_stage = ota.stage_update(firmware_v2, "0.2.0", expected_sha256="0" * 64)
    assert not bad_stage.staged

    good_stage = ota.stage_update(firmware_v2, "0.2.0", expected_sha256=manifest["sha256"])
    assert good_stage.staged
    assert ota.active_slot == "slot_b"

    boot1 = ota.boot_step(mark_valid=False)
    boot2 = ota.boot_step(mark_valid=False)
    boot3 = ota.boot_step(mark_valid=False)
    assert not boot1.rolled_back and boot1.active_slot == "slot_b"
    assert not boot2.rolled_back and boot2.active_slot == "slot_b"
    assert boot3.rolled_back and boot3.active_slot == "slot_a"
    assert boot3.active_version == "0.1.0"

    # Second OTA attempt with mark_valid=True on boot 1 commits Slot B permanently.
    ota.stage_update(firmware_v2, "0.2.0", expected_sha256=manifest["sha256"])
    confirmed_boot = ota.boot_step(mark_valid=True)
    assert confirmed_boot.confirmed
    assert not confirmed_boot.rolled_back
    assert confirmed_boot.active_slot == "slot_b"
    assert confirmed_boot.active_version == "0.2.0"

    webserial_pkg = build_webserial_flash_package(firmware_v2, version="0.2.0")
    assert webserial_pkg["chip_family"] == "esp32s3"
    assert len(webserial_pkg["segments"]) == 4
    assert validate_artifact("firmware_manifest", webserial_pkg["manifest"]).valid


def test_firmware_cli_scripts_end_to_end(tmp_path: Path) -> None:
    """Verifies build_uf2.py, build_variant.py, and our_fw_new.py produce valid artifacts."""
    uf2_builder = _load_script_module("firmware/safety-controller/build_uf2.py", "our_test_build_uf2")
    uf2_out = tmp_path / "safety.uf2"
    uf2_manifest = uf2_builder.build_safety_controller_uf2(None, uf2_out, version="0.1.5")
    assert uf2_out.exists()
    assert validate_artifact("firmware_manifest", uf2_manifest).valid
    assert verify_uf2_image(uf2_out.read_bytes(), expected_family_id=RP2040_FAMILY_ID).valid

    # Build a minimal valid ELF32 image with RP2040 flash PT_LOAD at 0x10000000 and verify UF2 extraction.
    elf_path = tmp_path / "safety.elf"
    payload = b"\x00\x20\x00\x20\xc1\x01\x00\x10" + b"\xaa" * 300
    ph_off = 52
    seg_off = ph_off + 32
    elf_hdr = struct.pack(
        "<16sHHIIIIIHHHHHH",
        b"\x7fELF\x01\x01\x01" + b"\x00" * 9,
        2,
        40,
        1,
        0x10000004,
        ph_off,
        0,
        0,
        52,
        32,
        1,
        0,
        0,
        0,
    )
    phdr = struct.pack("<IIIIIIII", 1, seg_off, 0x10000000, 0x10000000, len(payload), len(payload), 5, 4)
    elf_path.write_bytes(elf_hdr + phdr + payload)
    elf_uf2_out = tmp_path / "safety_from_elf.uf2"
    elf_manifest = uf2_builder.build_safety_controller_uf2(None, elf_uf2_out, version="0.2.0", input_elf_path=elf_path)
    assert validate_artifact("firmware_manifest", elf_manifest).valid
    assert verify_uf2_image(elf_uf2_out.read_bytes(), expected_family_id=RP2040_FAMILY_ID).valid

    variant_builder = _load_script_module("firmware/os-image/build_variant.py", "our_test_build_variant")
    variant_out = tmp_path / "ham_manifest.json"
    plan = variant_builder.write_variant_manifest("ham", variant_out, target_arch="aarch64-pi4", version="0.3.0")
    assert variant_out.exists()
    assert validate_artifact("firmware_manifest", plan["manifest"]).valid
    assert "ham" in plan["features"]

    scaffolder = _load_script_module("firmware/sdk-templates/our_fw_new.py", "our_test_our_fw_new")
    pack_out = scaffolder.scaffold_template("interface-pack", "field_night", tmp_path / "sdk_out")
    assert pack_out.exists()
    assert validate_file("interface_pack", pack_out).valid

    profile_out = scaffolder.scaffold_template("hardware-profile", "uhf_cavity", tmp_path / "sdk_out")
    assert profile_out.exists()
    assert validate_file("hardware_profile", profile_out).valid

    mcu_out = scaffolder.scaffold_template("mcu-app", "pocket_beacon", tmp_path / "sdk_out")
    assert mcu_out.exists()
    assert "REGISTER_OUR_APP(our_fw::user::PocketBeaconApp)" in mcu_out.read_text(encoding="ascii")

    wasm_out = scaffolder.scaffold_template("wasm-dsp", "ctcss_finder", tmp_path / "sdk_out")
    assert (wasm_out / "Cargo.toml").exists()
    assert (wasm_out / "src" / "lib.rs").exists()
