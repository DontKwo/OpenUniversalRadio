"""One-command SDK template scaffolder for custom OUR plugins, MCU apps, packs, and profiles."""

from __future__ import annotations

import argparse
import logging
from pathlib import Path
import re
import shutil

LOGGER = logging.getLogger(__name__)
TEMPLATES_DIR = Path(__file__).resolve().parent
VALID_SLUG_PATTERN = re.compile(r"^[a-z][a-z0-9_]{1,40}$")
TEMPLATE_KINDS: tuple[str, ...] = ("wasm-dsp", "mcu-app", "interface-pack", "hardware-profile")


def to_pascal_case(slug_text: str) -> str:
    """Converts a snake_case slug into a PascalCase C++ identifier."""
    parts = [part for part in slug_text.split("_") if part]
    return "".join(part[0].upper() + part[1:] for part in parts)


def scaffold_template(kind: str, slug_name: str, output_dir: Path) -> Path:
    """Instantiates an SDK template into output_dir and returns the generated target path."""
    if kind not in TEMPLATE_KINDS:
        raise ValueError(f"Unsupported template kind: {kind}")
    if not VALID_SLUG_PATTERN.match(slug_name):
        raise ValueError("Template name must match ^[a-z][a-z0-9_]{1,40}$")

    output_dir.mkdir(parents=True, exist_ok=True)
    if kind == "wasm-dsp":
        dest_dir = output_dir / slug_name
        shutil.copytree(
            TEMPLATES_DIR / "wasm-dsp-plugin",
            dest_dir,
            dirs_exist_ok=True,
            ignore=shutil.ignore_patterns("target", "Cargo.lock", "__pycache__"),
        )
        cargo_path = dest_dir / "Cargo.toml"
        cargo_text = cargo_path.read_text(encoding="ascii").replace("our-wasm-dsp-plugin", f"our-dsp-{slug_name.replace('_', '-')}")
        cargo_path.write_text(cargo_text, encoding="ascii")
        lib_path = dest_dir / "src" / "lib.rs"
        lib_text = lib_path.read_text(encoding="ascii").replace("our.dsp.goertzel_tone", f"custom.{slug_name}")
        lib_path.write_text(lib_text, encoding="ascii")
        return dest_dir

    if kind == "mcu-app":
        class_name = f"{to_pascal_case(slug_name)}App"
        source_hpp = (TEMPLATES_DIR / "custom-mcu-app" / "my_app.hpp").read_text(encoding="ascii")
        rendered_hpp = (
            source_hpp.replace("MyCustomApp", class_name)
            .replace("custom.my_app", f"custom.{slug_name}")
            .replace("My Custom App", class_name)
        )
        dest_file = output_dir / f"{slug_name}.hpp"
        dest_file.write_text(rendered_hpp, encoding="ascii")
        return dest_file

    if kind == "interface-pack":
        source_yaml = (TEMPLATES_DIR / "custom-interface-pack" / "pack.yaml").read_text(encoding="ascii")
        rendered_yaml = (
            source_yaml.replace("custom.field_amber", f"custom.{slug_name}")
            .replace("Field Amber High-Contrast Pack", f"{to_pascal_case(slug_name)} Pack")
        )
        dest_file = output_dir / f"{slug_name}_pack.yaml"
        dest_file.write_text(rendered_yaml, encoding="ascii")
        return dest_file

    source_profile = (TEMPLATES_DIR / "custom-hardware-profile" / "profile.yaml").read_text(encoding="ascii")
    rendered_profile = (
        source_profile.replace("custom.vhf_bandpass_filter", f"custom.{slug_name}")
        .replace("2m Helical Bandpass Filter", f"{to_pascal_case(slug_name)} Filter")
    )
    dest_file = output_dir / f"{slug_name}_profile.yaml"
    dest_file.write_text(rendered_profile, encoding="ascii")
    return dest_file


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parses CLI options for template scaffolding."""
    parser = argparse.ArgumentParser(description="Scaffold custom Open Universal Radio artifacts")
    parser.add_argument("--kind", required=True, choices=TEMPLATE_KINDS, help="Artifact template type")
    parser.add_argument("--name", required=True, help="Snake-case identifier for the new artifact")
    parser.add_argument("--out", type=Path, default=Path("generated"), help="Destination directory")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint for scaffolding SDK artifacts."""
    logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s")
    args = parse_args(argv)
    created_path = scaffold_template(args.kind, args.name, args.out)
    LOGGER.info("Created %s template at %s", args.kind, created_path)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
