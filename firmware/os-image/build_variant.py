# noqa: 29
"""Variant build planner and manifest generator for Open Universal Radio images."""

from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
import logging
from pathlib import Path
import sys
from typing import Any

LOGGER = logging.getLogger(__name__)


@dataclass(frozen=True)
class VariantSpec:
    """Build matrix definition for a firmware variant."""

    variant: str
    cargo_features: tuple[str, ...]
    default_arch: str
    flash_method: str
    rollback_capable: bool


VARIANT_MATRIX: dict[str, VariantSpec] = {
    "full": VariantSpec("full", ("full",), "x86_64", "native_installer", True),
    "ham": VariantSpec("ham", ("ham",), "x86_64", "native_installer", True),
    "strict": VariantSpec("strict", ("strict",), "aarch64-pi4", "pi_tryboot_ab", True),
    "receive-only": VariantSpec("receive-only", ("receive-only",), "aarch64-pi4", "pi_tryboot_ab", True),
    "classroom": VariantSpec("classroom", ("classroom",), "x86_64", "native_installer", True),
    "kiosk": VariantSpec("kiosk", ("kiosk",), "aarch64-pi4", "pi_tryboot_ab", True),
    "tethered": VariantSpec("tethered", ("tethered",), "aarch64-pi4", "pi_tryboot_ab", True),
    "lite-mcu": VariantSpec("lite-mcu", ("lite-mcu",), "esp32s3", "webserial", True),
    "simulator": VariantSpec("simulator", ("simulator",), "x86_64", "native_installer", False),
}

TARGET_FLASH_MAP: dict[str, tuple[str, bool]] = {
    "x86_64": ("native_installer", True),
    "aarch64-pi4": ("pi_tryboot_ab", True),
    "rp2040": ("uf2", False),
    "esp32s3": ("webserial", True),
    "wasm32": ("native_installer", False),
}


def plan_variant_build(
    variant: str,
    target_arch: str | None = None,
    version: str = "0.1.0",
    artifact_bytes: bytes | None = None,
) -> dict[str, Any]:
    """Produces a build plan and schema-valid firmware manifest for the requested variant."""
    if variant not in VARIANT_MATRIX:
        raise ValueError(f"Unknown firmware variant: {variant}")
    spec = VARIANT_MATRIX[variant]
    resolved_arch = target_arch if target_arch is not None else spec.default_arch
    if resolved_arch not in TARGET_FLASH_MAP:
        raise ValueError(f"Unsupported target_arch: {resolved_arch}")

    flash_method, rollback_capable = TARGET_FLASH_MAP[resolved_arch]
    if variant == "lite-mcu":
        build_command = ["pio", "run", "-d", "firmware/lite-mcu", "-e", "esp32s3_ab_ota"]
    elif resolved_arch == "rp2040":
        build_command = ["cargo", "build", "--manifest-path", "firmware/safety-controller/Cargo.toml", "--release"]
    else:
        build_command = [
            "cargo",
            "build",
            "--manifest-path",
            "software/rust/Cargo.toml",
            "-p",
            "our-daemon",
            "--release",
            "--no-default-features",
            "--features",
            ",".join(spec.cargo_features),
        ]
    payload_bytes = (
        artifact_bytes
        if artifact_bytes is not None
        else f"OUR-BUILD:{variant}:{resolved_arch}:{version}".encode("ascii")
    )
    manifest: dict[str, Any] = {
        "variant": variant,
        "target_arch": resolved_arch,
        "version": version,
        "sha256": hashlib.sha256(payload_bytes).hexdigest(),
        "size_bytes": len(payload_bytes),
        "rollback_capable": rollback_capable,
        "flash_method": flash_method,
    }
    return {
        "command": build_command,
        "features": list(spec.cargo_features),
        "manifest": manifest,
    }


def write_variant_manifest(
    variant: str,
    output_path: Path,
    target_arch: str | None = None,
    version: str = "0.1.0",
    binary_path: Path | None = None,
) -> dict[str, Any]:
    """Generates and writes a firmware manifest JSON file to disk."""
    artifact_bytes = binary_path.read_bytes() if binary_path is not None else None
    plan = plan_variant_build(
        variant=variant,
        target_arch=target_arch,
        version=version,
        artifact_bytes=artifact_bytes,
    )
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(plan, indent=2) + "\n", encoding="ascii")
    return plan


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parses command-line arguments for variant build planning."""
    parser = argparse.ArgumentParser(description="Build and emit manifest for an OUR firmware variant")
    parser.add_argument("--variant", required=True, choices=sorted(VARIANT_MATRIX.keys()), help="Firmware variant")
    parser.add_argument("--arch", default=None, choices=sorted(TARGET_FLASH_MAP.keys()), help="Target architecture")
    parser.add_argument("--version", default="0.1.0", help="Semantic version")
    parser.add_argument("--binary", type=Path, default=None, help="Optional compiled binary to hash")
    parser.add_argument("--out", type=Path, default=Path("dist/variant_manifest.json"), help="Output manifest JSON")
    parser.add_argument("--dry-run", action="store_true", help="Print build command and manifest without writing files")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint for variant build manifest creation."""
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    args = parse_args(argv)
    if args.dry_run:
        artifact_bytes = args.binary.read_bytes() if args.binary is not None else None
        plan = plan_variant_build(
            variant=args.variant,
            target_arch=args.arch,
            version=args.version,
            artifact_bytes=artifact_bytes,
        )
        sys.stdout.write(f"{json.dumps(plan, indent=2)}\n")
        return 0
    plan = write_variant_manifest(
        variant=args.variant,
        output_path=args.out,
        target_arch=args.arch,
        version=args.version,
        binary_path=args.binary,
    )
    LOGGER.info("Planned %s (%s) -> %s", args.variant, plan["manifest"]["target_arch"], args.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
