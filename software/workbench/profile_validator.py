"""Schema and physical plausibility validator for OUR configs, profiles, packs, and scenarios."""

from __future__ import annotations

import argparse
from dataclasses import dataclass, field
import json
import logging
from pathlib import Path
import re
import sys
from typing import Any

import yaml

LOGGER = logging.getLogger(__name__)

REPO_ROOT = Path(__file__).resolve().parents[2]
SCHEMAS_DIR = REPO_ROOT / "contracts" / "schemas"

SCHEMA_FILENAME_MAP: dict[str, str] = {
    "config": "config.schema.json",
    "firmware_manifest": "firmware_manifest.schema.json",
    "hardfloor": "hardfloor.schema.json",
    "hardware_profile": "hardware_profile.schema.json",
    "interface_pack": "interface_pack.schema.json",
    "scenario": "scenario.schema.json",
    "task_recipe": "task_recipe.schema.json",
}

KIND_ALIASES: dict[str, str] = {
    "task": "task_recipe",
    "profile": "hardware_profile",
    "pack": "interface_pack",
}

HEX_COLOR_PATTERN = re.compile(r"^#[0-9A-Fa-f]{6}$")
WCAG_AA_TEXT_RATIO = 4.5
SRGB_THRESHOLD = 0.03928
SRGB_SCALE_LOW = 12.92
SRGB_OFFSET = 0.055
SRGB_SCALE_HIGH = 1.055
SRGB_GAMMA = 2.4
ENERGY_EFFICIENCY_TOLERANCE = 1.01
MIN_NYQUIST_SAMPLE_RATE_HZ = 16000.0
MIN_FONT_SCALE = 0.75
MAX_FONT_SCALE = 3.0


@dataclass
class ValidationResult:
    """Structured schema and physics verification result."""

    valid: bool
    artifact_kind: str
    errors: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)


def normalize_kind(artifact_kind: str) -> str:
    """Resolve short CLI kind aliases to canonical schema artifact kinds."""
    cleaned = artifact_kind.strip().lower()
    return KIND_ALIASES.get(cleaned, cleaned)


def load_schema(artifact_kind: str) -> dict[str, Any]:
    """Loads the JSON Schema dictionary for the specified artifact kind."""
    resolved_kind = normalize_kind(artifact_kind)
    if resolved_kind not in SCHEMA_FILENAME_MAP:
        raise ValueError(f"Unsupported artifact kind: {artifact_kind}")
    schema_path = SCHEMAS_DIR / SCHEMA_FILENAME_MAP[resolved_kind]
    raw_text = schema_path.read_text(encoding="utf-8")
    return dict(json.loads(raw_text))


def load_artifact_file(artifact_path: Path) -> dict[str, Any]:
    """Safely parses a YAML or JSON artifact file into a dictionary."""
    raw_text = artifact_path.read_text(encoding="utf-8")
    if artifact_path.suffix.lower() == ".json":
        parsed = json.loads(raw_text)
    else:
        parsed = yaml.safe_load(raw_text)
    if not isinstance(parsed, dict):
        raise ValueError(f"Artifact at {artifact_path} must deserialize to a mapping")
    return parsed


def _matches_json_type(value: Any, expected_type: str) -> bool:
    if expected_type == "object":
        return isinstance(value, dict)
    if expected_type == "array":
        return isinstance(value, list)
    if expected_type == "string":
        return isinstance(value, str)
    if expected_type == "boolean":
        return isinstance(value, bool)
    if expected_type == "null":
        return value is None
    if expected_type == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if expected_type == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    return True


def _check_scalar_constraints(value: Any, schema: dict[str, Any], path_label: str, errors: list[str]) -> None:
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path_label}: value {value!r} not in allowed enum {schema['enum']}")
    if isinstance(value, str):
        min_len = schema.get("minLength")
        if min_len is not None and len(value) < int(min_len):
            errors.append(f"{path_label}: string length {len(value)} < minLength {min_len}")
        pattern_str = schema.get("pattern")
        if pattern_str is not None and re.search(str(pattern_str), value) is None:
            errors.append(f"{path_label}: string {value!r} fails pattern {pattern_str}")
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        num_val = float(value)
        if "minimum" in schema and num_val < float(schema["minimum"]):
            errors.append(f"{path_label}: value {num_val} < minimum {schema['minimum']}")
        if "maximum" in schema and num_val > float(schema["maximum"]):
            errors.append(f"{path_label}: value {num_val} > maximum {schema['maximum']}")
        if "exclusiveMinimum" in schema and num_val <= float(schema["exclusiveMinimum"]):
            errors.append(f"{path_label}: value {num_val} <= exclusiveMinimum {schema['exclusiveMinimum']}")


def validate_against_schema(value: Any, schema: dict[str, Any], path_label: str = "$") -> list[str]:
    """Recursively validates a Python structure against a JSON Schema subset."""
    errors: list[str] = []
    expected_types = schema.get("type")
    if expected_types is not None:
        allowed_list = expected_types if isinstance(expected_types, list) else [expected_types]
        if not any(_matches_json_type(value, item_type) for item_type in allowed_list):
            errors.append(f"{path_label}: expected type {allowed_list}, got {type(value).__name__}")
            return errors

    _check_scalar_constraints(value, schema, path_label, errors)

    if isinstance(value, dict):
        for req_key in schema.get("required", []):
            if req_key not in value:
                errors.append(f"{path_label}: missing required key '{req_key}'")
        properties = schema.get("properties", {})
        for prop_key, prop_schema in properties.items():
            if prop_key in value:
                errors.extend(validate_against_schema(value[prop_key], prop_schema, f"{path_label}.{prop_key}"))

    if isinstance(value, list):
        min_items = schema.get("minItems")
        if min_items is not None and len(value) < int(min_items):
            errors.append(f"{path_label}: array length {len(value)} < minItems {min_items}")
        item_schema = schema.get("items")
        if isinstance(item_schema, dict):
            for elem_idx, elem_val in enumerate(value):
                errors.extend(validate_against_schema(elem_val, item_schema, f"{path_label}[{elem_idx}]"))
    return errors


def _linearize_channel(channel_unit: float) -> float:
    if channel_unit <= SRGB_THRESHOLD:
        return channel_unit / SRGB_SCALE_LOW
    shifted = (channel_unit + SRGB_OFFSET) / SRGB_SCALE_HIGH
    return shifted ** SRGB_GAMMA


def _relative_luminance(hex_color: str) -> float:
    red_unit = int(hex_color[1:3], 16) / 255.0
    green_unit = int(hex_color[3:5], 16) / 255.0
    blue_unit = int(hex_color[5:7], 16) / 255.0
    red_lin = _linearize_channel(red_unit)
    green_lin = _linearize_channel(green_unit)
    blue_lin = _linearize_channel(blue_unit)
    red_term = 0.2126 * red_lin
    green_term = 0.7152 * green_lin
    blue_term = 0.0722 * blue_lin
    return red_term + green_term + blue_term


def compute_contrast_ratio(hex_bg: str, hex_fg: str) -> float:
    """Computes WCAG 2.1 contrast ratio between two #RRGGBB color strings."""
    if not HEX_COLOR_PATTERN.match(hex_bg) or not HEX_COLOR_PATTERN.match(hex_fg):
        raise ValueError("Colors must use #RRGGBB hex notation")
    lum_bg = _relative_luminance(hex_bg)
    lum_fg = _relative_luminance(hex_fg)
    brighter = max(lum_bg, lum_fg)
    darker = min(lum_bg, lum_fg)
    return (brighter + 0.05) / (darker + 0.05)


def _check_hardware_profile_physics(payload: dict[str, Any], errors: list[str], warnings: list[str]) -> None:
    min_hz = payload.get("min_hz")
    max_hz = payload.get("max_hz")
    if isinstance(min_hz, (int, float)) and isinstance(max_hz, (int, float)):
        if float(min_hz) >= float(max_hz):
            errors.append(f"Frequency bounds invalid: min_hz ({min_hz}) must be < max_hz ({max_hz})")

    kind_val = payload.get("kind")
    if kind_val == "amplifier":
        tx_power_w = payload.get("tx_power_max_w")
        dc_input_w = payload.get("dc_input_w")
        efficiency = float(payload.get("efficiency", 0.95))
        if isinstance(tx_power_w, (int, float)) and isinstance(dc_input_w, (int, float)):
            max_rf_w = float(dc_input_w) * efficiency
            if float(tx_power_w) > max_rf_w * ENERGY_EFFICIENCY_TOLERANCE:
                errors.append(f"Energy conservation violation: tx_power_max_w {tx_power_w} W > dc_input_w * efficiency ({max_rf_w:.2f} W)")
        req_drive = payload.get("required_drive_dbm")
        max_drive = payload.get("max_input_drive_dbm")
        if isinstance(req_drive, (int, float)) and isinstance(max_drive, (int, float)):
            if float(req_drive) > float(max_drive):
                errors.append(f"Drive limit contradiction: required_drive_dbm ({req_drive}) > max_input_drive_dbm ({max_drive})")

    if kind_val == "filter" and isinstance(payload.get("gain_db"), (int, float)):
        if float(payload["gain_db"]) > 0.0:
            errors.append(f"Passive filter cannot report positive gain_db ({payload['gain_db']})")

    if kind_val == "sdr" and payload.get("can_tx") and not payload.get("clock_ppm"):
        warnings.append("Transmitting SDR profile should specify clock_ppm accuracy")


def _check_hardfloor_physics(payload: dict[str, Any], errors: list[str]) -> None:
    for entry in payload.get("entries", []):
        if not isinstance(entry, dict):
            continue
        min_hz = entry.get("min_hz", 0)
        max_hz = entry.get("max_hz", 0)
        entry_id = entry.get("id", "unknown")
        if isinstance(min_hz, (int, float)) and isinstance(max_hz, (int, float)) and float(min_hz) >= float(max_hz):
            errors.append(f"Hardfloor entry '{entry_id}' has min_hz ({min_hz}) >= max_hz ({max_hz})")
        citation = str(entry.get("citation", ""))
        if "RR" not in citation and "ITU" not in citation and "Appendix" not in citation:
            errors.append(f"Hardfloor entry '{entry_id}' lacks an ITU Radio Regulations citation")

    for excl in payload.get("open_exclusions", []):
        if not isinstance(excl, dict):
            continue
        if float(excl.get("min_hz", 0)) >= float(excl.get("max_hz", 0)):
            errors.append("Hardfloor open_exclusion has min_hz >= max_hz")


def _check_scenario_physics(payload: dict[str, Any], errors: list[str], warnings: list[str]) -> None:
    sample_rate_hz = float(payload.get("sample_rate_hz", 0.0))
    center_hz = float(payload.get("center_hz", 0.0))
    noise_floor_dbfs = float(payload.get("noise_floor_dbfs", 0.0))
    multi_band_world = bool(payload.get("multi_band_world", False))
    if sample_rate_hz < MIN_NYQUIST_SAMPLE_RATE_HZ:
        errors.append(f"Scenario sample_rate_hz ({sample_rate_hz}) below minimum {MIN_NYQUIST_SAMPLE_RATE_HZ}")
    if noise_floor_dbfs >= 0.0:
        errors.append(f"Scenario noise_floor_dbfs ({noise_floor_dbfs}) must be strictly < 0 dBFS")

    half_span_hz = sample_rate_hz * 0.5
    for emitter in payload.get("emitters", []):
        if not isinstance(emitter, dict):
            continue
        emitter_id = emitter.get("id", "unknown")
        emitter_freq_hz = float(emitter.get("freq_hz", 0.0))
        emitter_bw_hz = float(emitter.get("bandwidth_hz", 0.0))
        emitter_power_dbfs = float(emitter.get("power_dbfs", 0.0))
        freq_offset_hz = abs(emitter_freq_hz - center_hz)
        if freq_offset_hz > half_span_hz:
            msg = f"Emitter '{emitter_id}' offset {freq_offset_hz:.1f} Hz exceeds Nyquist half-span {half_span_hz:.1f} Hz"
            if multi_band_world:
                warnings.append(msg)
            else:
                errors.append(msg)
        if emitter_bw_hz > sample_rate_hz:
            errors.append(f"Emitter '{emitter_id}' bandwidth_hz {emitter_bw_hz:.1f} exceeds sample_rate_hz {sample_rate_hz:.1f}")
        if emitter_power_dbfs > 0.0:
            errors.append(f"Emitter '{emitter_id}' power_dbfs ({emitter_power_dbfs}) exceeds 0 dBFS full scale")


def _check_interface_pack_physics(payload: dict[str, Any], errors: list[str]) -> None:
    tokens = payload.get("tokens")
    if not isinstance(tokens, dict):
        return
    color_keys = ("bg", "surface", "text", "accent", "danger")
    for key_name in color_keys:
        color_val = tokens.get(key_name)
        if not isinstance(color_val, str) or not HEX_COLOR_PATTERN.match(color_val):
            errors.append(f"Interface pack token '{key_name}' must be a #RRGGBB hex color")
    font_scale = tokens.get("font_scale")
    if not isinstance(font_scale, (int, float)) or isinstance(font_scale, bool):
        errors.append("Interface pack token 'font_scale' must be numeric")
    elif float(font_scale) < MIN_FONT_SCALE or float(font_scale) > MAX_FONT_SCALE:
        errors.append(f"Interface pack font_scale ({font_scale}) out of bounds [{MIN_FONT_SCALE}, {MAX_FONT_SCALE}]")

    bg_val = str(tokens.get("bg", ""))
    surface_val = str(tokens.get("surface", ""))
    text_val = str(tokens.get("text", ""))
    if HEX_COLOR_PATTERN.match(bg_val) and HEX_COLOR_PATTERN.match(text_val):
        bg_contrast = compute_contrast_ratio(bg_val, text_val)
        if bg_contrast < WCAG_AA_TEXT_RATIO:
            errors.append(f"WCAG AA contrast failure between bg and text ({bg_contrast:.2f}:1 < 4.5:1)")
    if HEX_COLOR_PATTERN.match(surface_val) and HEX_COLOR_PATTERN.match(text_val):
        surface_contrast = compute_contrast_ratio(surface_val, text_val)
        if surface_contrast < WCAG_AA_TEXT_RATIO:
            errors.append(f"WCAG AA contrast failure between surface and text ({surface_contrast:.2f}:1 < 4.5:1)")


def _check_task_and_config_physics(kind: str, payload: dict[str, Any], errors: list[str], warnings: list[str]) -> None:
    if kind == "task_recipe":
        center_hz = payload.get("center_hz")
        min_hz = payload.get("search_min_hz")
        max_hz = payload.get("search_max_hz")
        if isinstance(center_hz, (int, float)) and isinstance(min_hz, (int, float)) and float(center_hz) < float(min_hz):
            errors.append("Task center_hz cannot be below search_min_hz")
        if isinstance(center_hz, (int, float)) and isinstance(max_hz, (int, float)) and float(center_hz) > float(max_hz):
            errors.append("Task center_hz cannot exceed search_max_hz")
        if payload.get("direction") in ("tx", "trx") and payload.get("recommended_filter") is None:
            warnings.append("Transmit task should specify a recommended_filter")
    elif kind == "config":
        policy_mode = payload.get("policy_mode")
        radio_cfg = payload.get("radio", {})
        if isinstance(radio_cfg, dict):
            tx_limit_w = radio_cfg.get("tx_power_limit_w")
            if policy_mode == "receive_only" and isinstance(tx_limit_w, (int, float)) and float(tx_limit_w) > 0.0:
                errors.append("receive_only policy cannot configure positive tx_power_limit_w")
            if policy_mode == "receive_only" and payload.get("firmware_variant") != "receive-only":
                warnings.append("receive_only policy pairs best with receive-only firmware_variant")


def validate_artifact(artifact_kind: str, payload: dict[str, Any]) -> ValidationResult:
    """Validates a parsed artifact dictionary against its JSON Schema and physics laws."""
    resolved_kind = normalize_kind(artifact_kind)
    schema = load_schema(resolved_kind)
    errors = validate_against_schema(payload, schema)
    warnings: list[str] = []

    if resolved_kind == "hardware_profile":
        _check_hardware_profile_physics(payload, errors, warnings)
    elif resolved_kind == "hardfloor":
        _check_hardfloor_physics(payload, errors)
    elif resolved_kind == "scenario":
        _check_scenario_physics(payload, errors, warnings)
    elif resolved_kind == "interface_pack":
        _check_interface_pack_physics(payload, errors)
    elif resolved_kind in ("task_recipe", "config"):
        _check_task_and_config_physics(resolved_kind, payload, errors, warnings)

    is_valid = len(errors) == 0
    if not is_valid:
        LOGGER.warning("Validation failed for %s: %s", resolved_kind, errors)
    return ValidationResult(valid=is_valid, artifact_kind=resolved_kind, errors=errors, warnings=warnings)


def validate_file(artifact_kind: str, artifact_path: Path) -> ValidationResult:
    """Loads a YAML/JSON artifact file and validates schema and physics rules."""
    payload = load_artifact_file(artifact_path)
    return validate_artifact(artifact_kind, payload)


def validate_data_directory(data_root: Path) -> tuple[int, list[str]]:
    """Validate all config, hardfloor, packs, profiles, scenarios, and tasks under data_root."""
    targets: list[tuple[str, Path]] = []
    if (data_root / "hardfloor.yaml").is_file():
        targets.append(("hardfloor", data_root / "hardfloor.yaml"))
    subdir_kinds: tuple[tuple[str, str], ...] = (
        ("config", "config"),
        ("packs", "interface_pack"),
        ("profiles", "hardware_profile"),
        ("scenarios", "scenario"),
        ("tasks", "task_recipe"),
    )
    for subdir_name, kind_name in subdir_kinds:
        sub_path = data_root / subdir_name
        if sub_path.is_dir():
            for yaml_file in sorted(sub_path.glob("*.yaml")):
                targets.append((kind_name, yaml_file))

    failures: list[str] = []
    for kind_name, yaml_path in targets:
        try:
            result = validate_file(kind_name, yaml_path)
            if not result.valid:
                failures.append(f"{yaml_path}: {'; '.join(result.errors)}")
        except Exception as exc:  # noqa: BLE001
            failures.append(f"{yaml_path}: {exc}")
    return len(targets), failures


def main(argv: list[str] | None = None) -> int:
    """CLI entrypoint supporting --kind/--file and --all data directory checks."""
    parser = argparse.ArgumentParser(description="Validate Open Universal Radio profiles, packs, configs, and tasks.")
    parser.add_argument("--kind", type=str, help="Artifact kind (config, hardfloor, hardware_profile/profile, interface_pack/pack, scenario, task_recipe/task).")
    parser.add_argument("--file", type=Path, help="Path to a single YAML or JSON artifact file.")
    parser.add_argument("--all", dest="all_dir", type=Path, help="Validate an entire data directory tree.")
    args = parser.parse_args(argv)

    logging.basicConfig(level=logging.WARNING, format="%(levelname)s: %(message)s")
    if args.all_dir is not None:
        checked_count, failures = validate_data_directory(args.all_dir)
        if failures:
            for item in failures:
                LOGGER.error("VALIDATION FAILED: %s", item)
            return 1
        sys_stdout = f"Validated {checked_count} files under {args.all_dir}: all valid."
        sys.stdout.write(f"{sys_stdout}\n")
        return 0

    if not args.kind or args.file is None:
        parser.error("Specify either --all <dir> or both --kind <kind> and --file <path>.")

    result = validate_file(args.kind, args.file)
    if not result.valid:
        for err_line in result.errors:
            LOGGER.error("%s: %s", args.file, err_line)
        return 1
    sys.stdout.write(f"Valid ({result.artifact_kind}): {args.file}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
