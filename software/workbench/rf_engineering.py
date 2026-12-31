"""Typed RF, power, thermal, and BOM verification helpers for Open Universal Radio."""

import logging
import math
from pathlib import Path
from typing import Any

import yaml

logger = logging.getLogger(__name__)

CU_RESISTIVITY_20C_OHM_M = 1.724e-8
CU_TEMP_COEFF_PER_C = 0.00393
OET65_GROUND_REFLECTION_FACTOR = 2.56
PI_CONST = math.pi
THERMAL_KELVIN_ZERO_C = 273.15

AWG_AMPACITY_A: dict[int, float] = {
    2: 140.0,
    4: 105.0,
    6: 75.0,
    8: 55.0,
    10: 45.0,
    12: 30.0,
    14: 20.0,
    16: 15.0,
    18: 10.0,
    20: 7.5,
    22: 5.0,
    24: 3.5,
}

REQUIRED_BOM_TOP_KEYS = (
    "tier_id",
    "tier_name",
    "kit_ids",
    "build_class",
    "power_class",
    "budget_range_usd",
    "slots",
    "totals",
)

REQUIRED_SLOT_KEYS = (
    "slot_id",
    "role",
    "quantity",
    "mass_g",
    "power_w",
    "thermal_limit_c",
    "connector",
    "alternatives",
)

REQUIRED_ALT_KEYS = ("part", "vendor", "sku", "unit_usd", "source_url_or_ref")


def calc_cascade_noise_figure_db(stages: list[dict[str, float]]) -> float:
    """Compute Friis cascaded system noise figure in dB from ordered stage dicts."""
    if not stages:
        raise ValueError("stages must contain at least one RF stage")
    for stage in stages:
        if stage["noise_figure_db"] < 0.0:
            raise ValueError("stage noise_figure_db must be non-negative")

    first_nf_linear = 10.0 ** (stages[0]["noise_figure_db"] / 10.0)
    total_nf_linear = first_nf_linear
    cum_gain_linear = 10.0 ** (stages[0]["gain_db"] / 10.0)
    for stage in stages[1:]:
        stage_nf_linear = 10.0 ** (stage["noise_figure_db"] / 10.0)
        stage_gain_linear = 10.0 ** (stage["gain_db"] / 10.0)
        num = stage_nf_linear - 1.0
        term1 = num / cum_gain_linear
        total_nf_linear = total_nf_linear + term1
        cum_gain_linear = cum_gain_linear * stage_gain_linear

    total_nf_db = 10.0 * math.log10(total_nf_linear)
    return total_nf_db


def calc_cascade_iip3_dbm(stages: list[dict[str, float]]) -> float:
    """Compute worst-case coherent cascaded IIP3 in dBm referred to input."""
    if not stages:
        raise ValueError("stages must contain at least one RF stage")

    inv_total_iip3_mw = 0.0
    cum_gain_linear = 1.0
    for stage in stages:
        stage_gain_db = stage["gain_db"]
        stage_iip3_dbm = stage["iip3_dbm"] if "iip3_dbm" in stage else stage["oip3_dbm"] - stage_gain_db
        stage_iip3_mw = 10.0 ** (stage_iip3_dbm / 10.0)
        term1 = cum_gain_linear / stage_iip3_mw
        inv_total_iip3_mw = inv_total_iip3_mw + term1
        stage_gain_linear = 10.0 ** (stage_gain_db / 10.0)
        cum_gain_linear = cum_gain_linear * stage_gain_linear

    total_iip3_mw = 1.0 / inv_total_iip3_mw
    total_iip3_dbm = 10.0 * math.log10(total_iip3_mw)
    return total_iip3_dbm


def calc_drive_ladder_attenuation_db(
    exciter_power_dbm: float,
    target_output_w: float,
    pa_stages: list[dict[str, float]],
    post_pa_loss_db: float = 0.7,
    step_size_db: float = 0.5,
) -> dict[str, Any]:
    """Compute required attenuator step and verify every PA stage stays within drive and efficiency ceilings."""
    if target_output_w <= 0.0:
        raise ValueError("target_output_w must be positive")
    if post_pa_loss_db < 0.0 or step_size_db < 0.0:
        raise ValueError("post_pa_loss_db and step_size_db must be non-negative")
    if not pa_stages:
        raise ValueError("pa_stages must contain at least one amplifier stage")

    target_antenna_dbm = 10.0 * math.log10(target_output_w * 1000.0)
    required_final_pa_out_dbm = target_antenna_dbm + post_pa_loss_db
    total_pa_gain_db = sum(stage["gain_db"] for stage in pa_stages)
    required_first_in_dbm = required_final_pa_out_dbm - total_pa_gain_db
    exact_atten_db = exciter_power_dbm - required_first_in_dbm

    violations: list[str] = []
    if exact_atten_db < 0.0:
        violations.append("insufficient_exciter_drive")
        selected_atten_db = 0.0
    elif step_size_db > 0.0:
        selected_atten_db = math.ceil(exact_atten_db / step_size_db) * step_size_db
    else:
        selected_atten_db = exact_atten_db

    current_power_dbm = exciter_power_dbm - selected_atten_db
    first_stage_drive_dbm = current_power_dbm
    stage_levels: list[dict[str, float]] = []

    for stage_idx, stage in enumerate(pa_stages):
        stage_in_dbm = current_power_dbm
        max_input_dbm = stage["max_input_dbm"]
        if stage_in_dbm > max_input_dbm:
            violations.append(f"stage_{stage_idx}_input_overdrive")

        stage_out_dbm = stage_in_dbm + stage["gain_db"]
        stage_out_w = (10.0 ** (stage_out_dbm / 10.0)) / 1000.0
        max_output_w = stage["max_output_w"]
        if stage_out_w > max_output_w:
            violations.append(f"stage_{stage_idx}_power_exceeded")

        if "dc_input_w" in stage and "efficiency" in stage:
            efficiency_ceiling_w = stage["dc_input_w"] * stage["efficiency"]
            if stage_out_w > efficiency_ceiling_w:
                violations.append(f"stage_{stage_idx}_efficiency_ceiling_exceeded")

        headroom_db = max_input_dbm - stage_in_dbm
        stage_levels.append(
            {
                "stage_index": float(stage_idx),
                "input_dbm": stage_in_dbm,
                "output_dbm": stage_out_dbm,
                "output_w": stage_out_w,
                "input_headroom_db": headroom_db,
            }
        )
        current_power_dbm = stage_out_dbm

    delivered_antenna_dbm = current_power_dbm - post_pa_loss_db
    delivered_antenna_w = (10.0 ** (delivered_antenna_dbm / 10.0)) / 1000.0
    return {
        "required_attenuation_db": exact_atten_db,
        "selected_attenuation_db": selected_atten_db,
        "first_stage_drive_dbm": first_stage_drive_dbm,
        "delivered_antenna_w": delivered_antenna_w,
        "achievable": len(violations) == 0,
        "violations": violations,
        "stage_levels": stage_levels,
    }


def _fcc_oet65_mpe_mw_cm2(freq_mhz: float, controlled: bool) -> float:
    """Return FCC OET Bulletin 65 Table 1 plane-wave equivalent MPE limit in mW/cm^2."""
    if controlled:
        if freq_mhz < 3.0:
            return 100.0
        if freq_mhz < 30.0:
            return 900.0 / (freq_mhz ** 2)
        if freq_mhz < 300.0:
            return 1.0
        if freq_mhz < 1500.0:
            return freq_mhz / 300.0
        return 5.0

    if freq_mhz < 1.34:
        return 100.0
    if freq_mhz < 30.0:
        return 180.0 / (freq_mhz ** 2)
    if freq_mhz < 300.0:
        return 0.2
    if freq_mhz < 1500.0:
        return freq_mhz / 1500.0
    return 1.0


def calc_rf_exposure_safe_distance_m(
    power_w: float,
    antenna_gain_dbi: float,
    freq_mhz: float,
    duty_cycle: float = 1.0,
    controlled: bool = False,
    ground_reflection: bool = True,
) -> dict[str, float]:
    """Compute FCC OET-65 minimum safe separation distance in meters with ground reflection."""
    if power_w < 0.0:
        raise ValueError("power_w must be non-negative")
    if freq_mhz <= 0.0:
        raise ValueError("freq_mhz must be positive")
    if duty_cycle <= 0.0 or duty_cycle > 1.0:
        raise ValueError("duty_cycle must be in (0.0, 1.0]")

    mpe_mw_cm2 = _fcc_oet65_mpe_mw_cm2(freq_mhz, controlled)
    mpe_w_m2 = mpe_mw_cm2 * 10.0
    gain_linear = 10.0 ** (antenna_gain_dbi / 10.0)
    avg_power_w = power_w * duty_cycle
    eirp_w = avg_power_w * gain_linear
    reflection_factor = OET65_GROUND_REFLECTION_FACTOR if ground_reflection else 1.0

    num = reflection_factor * eirp_w
    denom = 4.0 * PI_CONST * mpe_w_m2
    safe_distance_m = math.sqrt(num / denom)
    return {
        "safe_distance_m": safe_distance_m,
        "mpe_limit_mw_cm2": mpe_mw_cm2,
        "mpe_limit_w_m2": mpe_w_m2,
        "eirp_w": eirp_w,
        "avg_power_w": avg_power_w,
        "reflection_factor": reflection_factor,
    }


def calc_battery_runtime_hours(
    capacity_ah: float,
    nominal_voltage_v: float,
    load_power_w: float,
    usable_fraction: float = 0.85,
    dc_dc_efficiency: float = 0.90,
    duty_cycle: float = 1.0,
    idle_power_w: float = 0.0,
) -> dict[str, float]:
    """Compute LiFePO4 or USB-PD pack runtime in hours from capacity, duty cycle, and efficiency."""
    if capacity_ah <= 0.0 or nominal_voltage_v <= 0.0:
        raise ValueError("capacity_ah and nominal_voltage_v must be positive")
    if load_power_w < 0.0 or idle_power_w < 0.0:
        raise ValueError("load_power_w and idle_power_w must be non-negative")
    if usable_fraction <= 0.0 or usable_fraction > 1.0:
        raise ValueError("usable_fraction must be in (0.0, 1.0]")
    if dc_dc_efficiency <= 0.0 or dc_dc_efficiency > 1.0:
        raise ValueError("dc_dc_efficiency must be in (0.0, 1.0]")
    if duty_cycle <= 0.0 or duty_cycle > 1.0:
        raise ValueError("duty_cycle must be in (0.0, 1.0]")

    nominal_wh = capacity_ah * nominal_voltage_v
    usable_wh = nominal_wh * usable_fraction
    term1 = load_power_w * duty_cycle
    term2 = idle_power_w * (1.0 - duty_cycle)
    avg_load_w = term1 + term2
    if avg_load_w <= 0.0:
        raise ValueError("effective load power must be positive")

    avg_draw_w = avg_load_w / dc_dc_efficiency
    runtime_hours = usable_wh / avg_draw_w
    peak_current_a = load_power_w / (nominal_voltage_v * dc_dc_efficiency)
    return {
        "runtime_hours": runtime_hours,
        "nominal_wh": nominal_wh,
        "usable_wh": usable_wh,
        "avg_draw_w": avg_draw_w,
        "peak_current_a": peak_current_a,
    }


def calc_dc_voltage_drop_v(
    current_a: float,
    one_way_length_m: float,
    awg_gauge: int,
    supply_voltage_v: float = 13.8,
    temp_c: float = 25.0,
) -> dict[str, Any]:
    """Compute round-trip DC cable voltage drop, power loss, and ampacity margin by AWG gauge."""
    if current_a < 0.0 or one_way_length_m < 0.0:
        raise ValueError("current_a and one_way_length_m must be non-negative")
    if supply_voltage_v <= 0.0:
        raise ValueError("supply_voltage_v must be positive")
    if awg_gauge < 0 or awg_gauge > 28:
        raise ValueError("awg_gauge must be an integer between 0 and 28")
    if temp_c <= -THERMAL_KELVIN_ZERO_C:
        raise ValueError("temp_c must be above absolute zero")

    diameter_mm = 0.127 * (92.0 ** ((36.0 - float(awg_gauge)) / 39.0))
    diameter_m = diameter_mm * 1.0e-3
    area_m2 = 0.25 * PI_CONST * (diameter_m ** 2)
    resistivity_ohm_m = CU_RESISTIVITY_20C_OHM_M * (1.0 + CU_TEMP_COEFF_PER_C * (temp_c - 20.0))

    round_trip_m = 2.0 * one_way_length_m
    resistance_ohm = (resistivity_ohm_m * round_trip_m) / area_m2
    voltage_drop_v = current_a * resistance_ohm
    delivered_voltage_v = supply_voltage_v - voltage_drop_v
    drop_percent = (voltage_drop_v / supply_voltage_v) * 100.0
    power_loss_w = (current_a ** 2) * resistance_ohm

    area_mm2 = area_m2 * 1.0e6
    ampacity_a = AWG_AMPACITY_A.get(awg_gauge, area_mm2 * 8.0)
    return {
        "voltage_drop_v": voltage_drop_v,
        "delivered_voltage_v": delivered_voltage_v,
        "drop_percent": drop_percent,
        "resistance_ohm": resistance_ohm,
        "power_loss_w": power_loss_w,
        "area_mm2": area_mm2,
        "ampacity_a": ampacity_a,
        "ampacity_ok": current_a <= ampacity_a,
        "drop_ok": drop_percent <= 5.0,
    }


def calc_heatsink_junction_temp_c(
    dc_input_w: float,
    rf_output_w: float,
    ambient_c: float = 25.0,
    r_jc_c_per_w: float = 0.4,
    r_cs_c_per_w: float = 0.2,
    r_sa_c_per_w: float = 0.5,
    duty_cycle: float = 1.0,
) -> dict[str, float]:
    """Compute steady-state heatsink, case, and junction temperatures from PA thermal network."""
    if dc_input_w < 0.0 or rf_output_w < 0.0:
        raise ValueError("dc_input_w and rf_output_w must be non-negative")
    if rf_output_w > dc_input_w:
        raise ValueError("rf_output_w cannot exceed dc_input_w")
    if r_jc_c_per_w < 0.0 or r_cs_c_per_w < 0.0 or r_sa_c_per_w < 0.0:
        raise ValueError("thermal resistances must be non-negative")
    if duty_cycle <= 0.0 or duty_cycle > 1.0:
        raise ValueError("duty_cycle must be in (0.0, 1.0]")

    dissipated_peak_w = dc_input_w - rf_output_w
    dissipated_avg_w = dissipated_peak_w * duty_cycle
    r_ja_c_per_w = r_jc_c_per_w + r_cs_c_per_w + r_sa_c_per_w
    heatsink_temp_c = ambient_c + (dissipated_avg_w * r_sa_c_per_w)
    case_temp_c = heatsink_temp_c + (dissipated_avg_w * r_cs_c_per_w)
    junction_temp_c = case_temp_c + (dissipated_avg_w * r_jc_c_per_w)
    efficiency = (rf_output_w / dc_input_w) if dc_input_w > 0.0 else 0.0
    return {
        "junction_temp_c": junction_temp_c,
        "case_temp_c": case_temp_c,
        "heatsink_temp_c": heatsink_temp_c,
        "dissipated_avg_w": dissipated_avg_w,
        "dissipated_peak_w": dissipated_peak_w,
        "efficiency": efficiency,
        "r_ja_c_per_w": r_ja_c_per_w,
    }


def _load_bom_yaml(bom_data_or_path: dict[str, Any] | Path | str) -> dict[str, Any]:
    """Load BOM mapping directly or via yaml.safe_load from disk."""
    if isinstance(bom_data_or_path, dict):
        return bom_data_or_path
    resolved_path = Path(bom_data_or_path)
    with resolved_path.open("r", encoding="utf-8") as handle:
        loaded_data = yaml.safe_load(handle)
    if not isinstance(loaded_data, dict):
        raise ValueError(f"BOM YAML did not parse to a mapping: {resolved_path}")
    return loaded_data


def calc_full_tier_budget(bom_data_or_path: dict[str, Any] | Path | str) -> dict[str, Any]:
    """Aggregate cost, mass, power, and thermal limits across every slot in a BOM tier."""
    bom_data = _load_bom_yaml(bom_data_or_path)
    slots = bom_data.get("slots", [])

    min_cost_usd = 0.0
    max_cost_usd = 0.0
    nominal_cost_usd = 0.0
    total_mass_g = 0.0
    total_power_w = 0.0
    peak_power_w = 0.0
    min_thermal_limit_c: float | None = None
    alternative_count = 0

    for slot in slots:
        qty = float(slot["quantity"])
        alts = slot["alternatives"]
        if not alts:
            raise ValueError(f"Slot {slot.get('slot_id', 'unknown')} has no alternatives")
        prices = [float(alt["unit_usd"]) for alt in alts]
        alternative_count += len(alts)

        min_cost_usd += qty * min(prices)
        max_cost_usd += qty * max(prices)
        nominal_cost_usd += qty * (sum(prices) / float(len(prices)))
        total_mass_g += qty * float(slot["mass_g"])
        slot_power_w = float(slot["power_w"])
        slot_peak_w = float(slot.get("peak_power_w", slot_power_w))
        total_power_w += qty * slot_power_w
        peak_power_w += qty * slot_peak_w

        thermal_c = float(slot["thermal_limit_c"])
        if min_thermal_limit_c is None or thermal_c < min_thermal_limit_c:
            min_thermal_limit_c = thermal_c

    return {
        "tier_id": str(bom_data["tier_id"]),
        "tier_name": str(bom_data["tier_name"]),
        "power_class": str(bom_data["power_class"]),
        "build_class": str(bom_data["build_class"]),
        "slot_count": len(slots),
        "alternative_count": alternative_count,
        "min_cost_usd": round(min_cost_usd, 2),
        "max_cost_usd": round(max_cost_usd, 2),
        "nominal_cost_usd": round(nominal_cost_usd, 2),
        "total_mass_g": round(total_mass_g, 2),
        "total_power_w": round(total_power_w, 2),
        "peak_power_w": round(peak_power_w, 2),
        "min_thermal_limit_c": min_thermal_limit_c,
    }


def validate_bom_consistency(bom_path: Path | str) -> dict[str, Any]:
    """Validate BOM schema completeness, >= 2 sourced alternatives per slot, and declared totals."""
    bom_data = _load_bom_yaml(bom_path)
    errors: list[str] = []
    warnings: list[str] = []

    for top_key in REQUIRED_BOM_TOP_KEYS:
        if top_key not in bom_data:
            errors.append(f"missing_top_key:{top_key}")

    if errors:
        return {"valid": False, "errors": errors, "warnings": warnings, "tier_id": bom_data.get("tier_id", "unknown")}

    slots = bom_data["slots"]
    for slot_idx, slot in enumerate(slots):
        slot_label = str(slot.get("slot_id", f"slot_{slot_idx}"))
        for slot_key in REQUIRED_SLOT_KEYS:
            if slot_key not in slot:
                errors.append(f"{slot_label}:missing_{slot_key}")
        if any(f"{slot_label}:missing_" in err for err in errors):
            continue

        if float(slot["quantity"]) < 1.0:
            errors.append(f"{slot_label}:quantity_below_1")
        if float(slot["mass_g"]) < 0.0 or float(slot["power_w"]) < 0.0:
            errors.append(f"{slot_label}:negative_mass_or_power")
        if float(slot["thermal_limit_c"]) <= 0.0:
            errors.append(f"{slot_label}:nonpositive_thermal_limit")
        if not str(slot["connector"]).strip():
            errors.append(f"{slot_label}:empty_connector")

        alts = slot["alternatives"]
        if len(alts) < 2:
            errors.append(f"{slot_label}:fewer_than_2_alternatives")

        seen_vendors: set[str] = set()
        for alt_idx, alt in enumerate(alts):
            for alt_key in REQUIRED_ALT_KEYS:
                if alt_key not in alt or not str(alt[alt_key]).strip():
                    errors.append(f"{slot_label}:alt_{alt_idx}_missing_{alt_key}")
            if "unit_usd" in alt and float(alt["unit_usd"]) < 0.0:
                errors.append(f"{slot_label}:alt_{alt_idx}_negative_price")
            if "vendor" in alt:
                seen_vendors.add(str(alt["vendor"]).strip().lower())

        if len(seen_vendors) < 2:
            errors.append(f"{slot_label}:fewer_than_2_distinct_vendors")

    budget = calc_full_tier_budget(bom_data)
    declared_totals = bom_data["totals"]
    budget_range = bom_data["budget_range_usd"]

    if abs(float(declared_totals["min_cost_usd"]) - budget["min_cost_usd"]) > 0.05:
        errors.append("totals_mismatch:min_cost_usd")
    if abs(float(declared_totals["max_cost_usd"]) - budget["max_cost_usd"]) > 0.05:
        errors.append("totals_mismatch:max_cost_usd")
    if abs(float(declared_totals["total_mass_g"]) - budget["total_mass_g"]) > 0.5:
        errors.append("totals_mismatch:total_mass_g")
    if abs(float(declared_totals["total_power_w"]) - budget["total_power_w"]) > 0.1:
        errors.append("totals_mismatch:total_power_w")
    if "peak_power_w" in declared_totals and abs(float(declared_totals["peak_power_w"]) - budget["peak_power_w"]) > 0.1:
        errors.append("totals_mismatch:peak_power_w")
    if declared_totals.get("min_thermal_limit_c") != budget["min_thermal_limit_c"]:
        errors.append("totals_mismatch:min_thermal_limit_c")

    if budget["min_cost_usd"] < float(budget_range["min_usd"]):
        errors.append("budget_range_violation:min_cost_below_tier_floor")
    if budget["max_cost_usd"] > float(budget_range["max_usd"]):
        errors.append("budget_range_violation:max_cost_above_tier_ceiling")

    return {
        "valid": len(errors) == 0,
        "errors": errors,
        "warnings": warnings,
        **budget,
    }
