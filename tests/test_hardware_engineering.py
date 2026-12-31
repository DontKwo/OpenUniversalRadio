"""Automated verification tests for RF physics, BOM consistency, netlists, and wiring diagrams."""

import math
from pathlib import Path
import re
from typing import Any

from PIL import Image
import pytest
import yaml

from hardware.schematics import diagram_theme, generate_diagrams
from software.workbench import rf_engineering

REPO_ROOT = Path(__file__).resolve().parents[1]
BOM_DIR = REPO_ROOT / "hardware" / "bom"
NETLIST_DIR = REPO_ROOT / "hardware" / "schematics" / "netlists"
DIAGRAM_DIR = REPO_ROOT / "assets" / "diagrams"

EXPECTED_BOMS = (
    "tier0_k0_simulator.yaml",
    "tier1_k1_our_nano.yaml",
    "tier2_k2_our_bench.yaml",
    "tier3_k3_lite_our_pocket.yaml",
    "tier4_k3_our_field.yaml",
    "tier5_k4_k5_our_pro.yaml",
    "tier6_k6_k7_our_apex.yaml",
    "accessories.yaml",
)

EXPECTED_DIAGRAM_STEMS = (
    "01_system_architecture_tiers",
    "02_rf_signal_chain_p0_to_p4",
    "03_safety_controller_schematic",
    "04_amplifier_de9_harness",
    "05_power_distribution_wiring",
    "06_lite_mcu_pocket_wiring",
)


def test_friis_cascade_noise_figure_order_sensitivity() -> None:
    """Verify Friis cascade accurately penalizes pre-LNA passive filter insertion loss."""
    filter_stage = {"gain_db": -2.0, "noise_figure_db": 2.0}
    lna_stage = {"gain_db": 18.0, "noise_figure_db": 0.8}
    sdr_stage = {"gain_db": 0.0, "noise_figure_db": 6.0}

    nf_filter_first = rf_engineering.calc_cascade_noise_figure_db([filter_stage, lna_stage, sdr_stage])
    nf_lna_first = rf_engineering.calc_cascade_noise_figure_db([lna_stage, filter_stage, sdr_stage])

    assert nf_filter_first > nf_lna_first
    assert math.isclose(nf_filter_first, 2.9674, abs_tol=0.005)
    assert math.isclose(nf_lna_first, 1.0938, abs_tol=0.005)


def test_friis_cascade_noise_figure_invalid_inputs() -> None:
    """Reject empty stage lists and negative noise figures."""
    with pytest.raises(ValueError):
        rf_engineering.calc_cascade_noise_figure_db([])
    with pytest.raises(ValueError):
        rf_engineering.calc_cascade_noise_figure_db([{"gain_db": 10.0, "noise_figure_db": -0.5}])


def test_cascade_iip3_coherent_degradation_and_oip3_conversion() -> None:
    """Verify high-gain LNA lowers input-referred IIP3 while front-end attenuation raises it."""
    two_equal = [
        {"gain_db": 0.0, "iip3_dbm": 10.0},
        {"gain_db": 0.0, "iip3_dbm": 10.0},
    ]
    assert math.isclose(rf_engineering.calc_cascade_iip3_dbm(two_equal), 6.9897, abs_tol=0.01)

    lna_plus_mixer = [
        {"gain_db": 20.0, "oip3_dbm": 30.0},
        {"gain_db": 0.0, "iip3_dbm": 15.0},
    ]
    cascaded_iip3 = rf_engineering.calc_cascade_iip3_dbm(lna_plus_mixer)
    assert math.isclose(cascaded_iip3, -5.1352, abs_tol=0.01)

    atten_first = [{"gain_db": -3.0, "iip3_dbm": 100.0}] + lna_plus_mixer
    assert math.isclose(rf_engineering.calc_cascade_iip3_dbm(atten_first), cascaded_iip3 + 3.0, abs_tol=0.01)


def test_cascade_iip3_empty_raises() -> None:
    """Reject empty cascade lists in IIP3 helper."""
    with pytest.raises(ValueError):
        rf_engineering.calc_cascade_iip3_dbm([])


def test_drive_ladder_attenuation_and_overdrive_guards() -> None:
    """Verify safe DSA step selection and rejection of overdrive or impossible efficiency."""
    stages_p2 = [
        {"gain_db": 20.0, "max_input_dbm": 17.0, "max_output_w": 5.0, "dc_input_w": 12.0, "efficiency": 0.50},
        {"gain_db": 14.0, "max_input_dbm": 37.0, "max_output_w": 110.0, "dc_input_w": 260.0, "efficiency": 0.45},
    ]
    plan_ok = rf_engineering.calc_drive_ladder_attenuation_db(
        exciter_power_dbm=20.0,
        target_output_w=80.0,
        pa_stages=stages_p2,
        post_pa_loss_db=0.7,
        step_size_db=0.5,
    )
    assert plan_ok["achievable"] is True
    assert plan_ok["selected_attenuation_db"] >= plan_ok["required_attenuation_db"]
    assert plan_ok["delivered_antenna_w"] <= 80.0
    assert plan_ok["violations"] == []

    plan_low_drive = rf_engineering.calc_drive_ladder_attenuation_db(
        exciter_power_dbm=0.0,
        target_output_w=80.0,
        pa_stages=stages_p2,
    )
    assert plan_low_drive["achievable"] is False
    assert "insufficient_exciter_drive" in plan_low_drive["violations"]

    plan_bad_eff = rf_engineering.calc_drive_ladder_attenuation_db(
        exciter_power_dbm=20.0,
        target_output_w=100.0,
        pa_stages=[{"gain_db": 35.0, "max_input_dbm": 25.0, "max_output_w": 150.0, "dc_input_w": 120.0, "efficiency": 0.50}],
        post_pa_loss_db=0.0,
        step_size_db=0.0,
    )
    assert plan_bad_eff["achievable"] is False
    assert "stage_0_efficiency_ceiling_exceeded" in plan_bad_eff["violations"]


@pytest.mark.parametrize(
    ("power_w", "gain_dbi", "freq_mhz", "duty", "controlled", "expected_mpe", "expected_dist_m"),
    [
        (100.0, 2.15, 14.2, 0.20, False, 0.89268, 0.865),
        (100.0, 2.15, 14.074, 1.00, False, 0.90874, 1.918),
        (50.0, 6.00, 146.52, 1.00, False, 0.20000, 4.503),
        (50.0, 6.00, 146.52, 1.00, True, 1.00000, 2.014),
        (25.0, 8.00, 900.00, 1.00, False, 0.60000, 2.317),
        (10.0, 12.00, 2400.00, 1.00, False, 1.00000, 1.797),
        (100.0, 0.00, 1.00, 1.00, False, 100.00000, 0.143),
    ],
)
def test_rf_exposure_oet65_all_frequency_bands(
    power_w: float,
    gain_dbi: float,
    freq_mhz: float,
    duty: float,
    controlled: bool,
    expected_mpe: float,
    expected_dist_m: float,
) -> None:
    """Validate FCC OET-65 MPE limits and safe separation distances across all frequency regions."""
    result = rf_engineering.calc_rf_exposure_safe_distance_m(
        power_w=power_w,
        antenna_gain_dbi=gain_dbi,
        freq_mhz=freq_mhz,
        duty_cycle=duty,
        controlled=controlled,
        ground_reflection=True,
    )
    free_space = rf_engineering.calc_rf_exposure_safe_distance_m(
        power_w=power_w,
        antenna_gain_dbi=gain_dbi,
        freq_mhz=freq_mhz,
        duty_cycle=duty,
        controlled=controlled,
        ground_reflection=False,
    )
    assert math.isclose(result["mpe_limit_mw_cm2"], expected_mpe, rel_tol=0.01)
    assert math.isclose(result["safe_distance_m"], expected_dist_m, abs_tol=0.02)
    assert math.isclose(result["safe_distance_m"] / free_space["safe_distance_m"], 1.6, rel_tol=1e-6)


def test_battery_runtime_portable_and_100w_scenarios() -> None:
    """Verify portable USB-PD and 20 Ah LiFePO4 battery runtimes with duty cycle weighting."""
    field_pack = rf_engineering.calc_battery_runtime_hours(
        capacity_ah=24.0,
        nominal_voltage_v=3.6,
        load_power_w=20.65,
    )
    assert math.isclose(field_pack["runtime_hours"], 3.20, abs_tol=0.05)

    pro_keydown = rf_engineering.calc_battery_runtime_hours(
        capacity_ah=20.0,
        nominal_voltage_v=12.8,
        load_power_w=280.0,
    )
    pro_ssb = rf_engineering.calc_battery_runtime_hours(
        capacity_ah=20.0,
        nominal_voltage_v=12.8,
        load_power_w=280.0,
        duty_cycle=0.15,
        idle_power_w=25.0,
    )
    assert math.isclose(pro_keydown["runtime_hours"], 0.70, abs_tol=0.03)
    assert math.isclose(pro_ssb["runtime_hours"], 3.10, abs_tol=0.05)


def test_dc_voltage_drop_ampacity_and_thermal_coeff() -> None:
    """Verify Powerpole AWG drop thresholds, ampacity checks, and copper temperature rise."""
    drop_10awg = rf_engineering.calc_dc_voltage_drop_v(current_a=22.0, one_way_length_m=1.5, awg_gauge=10, supply_voltage_v=13.8)
    assert drop_10awg["ampacity_ok"] is True
    assert drop_10awg["drop_ok"] is True
    assert math.isclose(drop_10awg["voltage_drop_v"], 0.221, abs_tol=0.01)

    drop_6awg_50v = rf_engineering.calc_dc_voltage_drop_v(current_a=40.0, one_way_length_m=2.0, awg_gauge=6, supply_voltage_v=50.0)
    assert drop_6awg_50v["ampacity_ok"] is True
    assert drop_6awg_50v["drop_ok"] is True

    undersized = rf_engineering.calc_dc_voltage_drop_v(current_a=25.0, one_way_length_m=5.0, awg_gauge=18, supply_voltage_v=13.8)
    assert undersized["ampacity_ok"] is False
    assert undersized["drop_ok"] is False

    hot_wire = rf_engineering.calc_dc_voltage_drop_v(current_a=22.0, one_way_length_m=1.5, awg_gauge=10, temp_c=65.0)
    assert hot_wire["resistance_ohm"] > drop_10awg["resistance_ohm"]


def test_heatsink_junction_temp_and_conservation_guard() -> None:
    """Verify steady-state thermal ladder rise and conservation-of-energy ValueError."""
    therm_full = rf_engineering.calc_heatsink_junction_temp_c(
        dc_input_w=280.0,
        rf_output_w=100.0,
        ambient_c=25.0,
        r_jc_c_per_w=0.35,
        r_cs_c_per_w=0.15,
        r_sa_c_per_w=0.25,
        duty_cycle=1.0,
    )
    therm_half = rf_engineering.calc_heatsink_junction_temp_c(
        dc_input_w=280.0,
        rf_output_w=100.0,
        ambient_c=25.0,
        r_jc_c_per_w=0.35,
        r_cs_c_per_w=0.15,
        r_sa_c_per_w=0.25,
        duty_cycle=0.5,
    )
    assert math.isclose(therm_full["junction_temp_c"], 160.0, abs_tol=0.1)
    assert math.isclose(therm_half["junction_temp_c"], 92.5, abs_tol=0.1)

    with pytest.raises(ValueError):
        rf_engineering.calc_heatsink_junction_temp_c(dc_input_w=50.0, rf_output_w=100.0)


def test_all_bom_files_exist_valid_and_within_target_brackets() -> None:
    """Verify all 8 BOM YAML files pass schema, multi-vendor, thermal, and budget range rules."""
    for filename in EXPECTED_BOMS:
        bom_path = BOM_DIR / filename
        assert bom_path.is_file(), f"Missing BOM file {bom_path}"
        report = rf_engineering.validate_bom_consistency(bom_path)
        assert report["valid"] is True, f"BOM validation failed for {filename}: {report['errors']}"
        assert report["errors"] == []

    expected_ranges: dict[str, tuple[float, float]] = {
        "tier0_k0_simulator.yaml": (0.0, 0.0),
        "tier1_k1_our_nano.yaml": (55.0, 95.0),
        "tier3_k3_lite_our_pocket.yaml": (78.0, 135.0),
        "tier2_k2_our_bench.yaml": (115.0, 475.0),
        "tier4_k3_our_field.yaml": (640.0, 1050.0),
        "tier5_k4_k5_our_pro.yaml": (1380.0, 2450.0),
        "tier6_k6_k7_our_apex.yaml": (4900.0, 10500.0),
    }
    for filename, (floor_usd, ceil_usd) in expected_ranges.items():
        budget = rf_engineering.calc_full_tier_budget(BOM_DIR / filename)
        assert budget["min_cost_usd"] >= floor_usd
        assert budget["max_cost_usd"] <= ceil_usd


def test_validate_bom_detects_single_source_and_totals_mismatch(tmp_path: Path) -> None:
    """Confirm validate_bom_consistency rejects single-vendor slots and price total mismatches."""
    sample_bom: dict[str, Any] = {
        "tier_id": "bad_tier",
        "tier_name": "Bad-Tier",
        "kit_ids": ["K1"],
        "build_class": "class0_laptop",
        "power_class": "P0",
        "budget_range_usd": {"min_usd": 10.0, "max_usd": 50.0},
        "slots": [
            {
                "slot_id": "single_vendor_slot",
                "role": "Test slot",
                "quantity": 1,
                "mass_g": 20.0,
                "power_w": 1.0,
                "thermal_limit_c": 60.0,
                "connector": "SMA-F",
                "alternatives": [
                    {"part": "Part A", "vendor": "SameVendor", "sku": "A1", "unit_usd": 20.0, "source_url_or_ref": "refA"}
                ],
            }
        ],
        "totals": {"min_cost_usd": 99.0, "max_cost_usd": 99.0, "total_mass_g": 20.0, "total_power_w": 1.0, "min_thermal_limit_c": 60.0},
    }
    bad_path = tmp_path / "bad_bom.yaml"
    bad_path.write_text(yaml.safe_dump(sample_bom), encoding="utf-8")
    report = rf_engineering.validate_bom_consistency(bad_path)
    assert report["valid"] is False
    assert "single_vendor_slot:fewer_than_2_alternatives" in report["errors"]
    assert "single_vendor_slot:fewer_than_2_distinct_vendors" in report["errors"]
    assert "totals_mismatch:min_cost_usd" in report["errors"]


def test_netlists_valid_and_de9_has_all_9_pins() -> None:
    """Validate all 6 netlist YAMLs and confirm universal DE-9 harness covers pins 1 through 9."""
    for stem in EXPECTED_DIAGRAM_STEMS:
        netlist_path = NETLIST_DIR / f"{stem}.yaml"
        assert netlist_path.is_file(), f"Missing netlist {netlist_path}"
        netlist = generate_diagrams.load_netlist(netlist_path)
        assert len(netlist["components"]) >= 4
        assert len(netlist["nets"]) >= 6

    de9_netlist = generate_diagrams.load_netlist(NETLIST_DIR / "04_amplifier_de9_harness.yaml")
    comp_map = {comp["id"]: comp for comp in de9_netlist["components"]}
    j1_pins = {pin["pin"] for pin in comp_map["j1_ctrl"]["pins"]}
    j2_pins = {pin["pin"] for pin in comp_map["j2_pa"]["pins"]}
    expected_pins = {f"P{num}" for num in range(1, 10)}
    assert expected_pins.issubset(j1_pins)
    assert expected_pins.issubset(j2_pins)


def test_generated_diagrams_exist_crisp_and_overlap_free(tmp_path: Path) -> None:
    """Verify all 6 SVG and 6 high-DPI PNG artifacts exist, render cleanly, and pass zero-overlap check."""
    for stem in EXPECTED_DIAGRAM_STEMS:
        svg_path = DIAGRAM_DIR / f"{stem}.svg"
        png_path = DIAGRAM_DIR / f"{stem}.png"
        assert svg_path.is_file(), f"Missing SVG {svg_path}"
        assert png_path.is_file(), f"Missing PNG {png_path}"
        svg_text = svg_path.read_text(encoding="utf-8")
        assert "<svg" in svg_text and len(svg_text) > 5000
        with Image.open(png_path) as image:
            width_px, height_px = image.size
            assert width_px >= 3000
            assert height_px >= 1800

    render_results = generate_diagrams.generate_all_diagrams(netlist_dir=NETLIST_DIR, output_dir=tmp_path)
    assert len(render_results) == 6
    for result in render_results:
        assert result["overlaps"] == [], f"Overlapping labels in {result['diagram_id']}: {result['overlaps']}"


def test_no_hardcoded_hex_colors_outside_diagram_theme() -> None:
    """Confirm generate_diagrams.py delegates all colors to diagram_theme.py."""
    gen_source = (REPO_ROOT / "hardware" / "schematics" / "generate_diagrams.py").read_text(encoding="utf-8")
    hex_matches = re.findall(r"#[0-9A-Fa-f]{6}\b", gen_source)
    assert hex_matches == []
    assert len(diagram_theme.SIGNAL_STYLES) >= 9
