"""Parametric OpenSCAD source generator for Open Universal Radio hardware."""

from pathlib import Path

from hardware.cad import cad_specs as specs
from hardware.cad.mesh_kernel import format_scad_header, format_scad_params, write_scad_file


def _write_common_library(scad_dir: Path) -> Path:
    """Write shared OpenSCAD mechanical modules (dovetail, knurl, M3 boss)."""
    header = format_scad_header("our_common.scad - Shared Mechanical Modules")
    params = format_scad_params(
        {
            "wall_min_mm": specs.MIN_WALL_MM,
            "sliding_clearance_mm": specs.SLIDING_CLEARANCE_MM,
            "m3_insert_bore_mm": specs.M3_INSERT_BORE_MM,
            "m3_insert_depth_mm": specs.M3_INSERT_DEPTH_MM,
            "m3_boss_outer_mm": specs.M3_BOSS_OUTER_MM,
            "tripod_hole_mm": specs.TRIPOD_BOSS_HOLE_MM,
            "dovetail_root_mm": specs.DOVETAIL_MALE_ROOT_MM,
            "dovetail_height_mm": specs.DOVETAIL_HEIGHT_MM,
        }
    )
    body = """module m3_heatset_boss(height_mm = 10.0) {
    difference() {
        cylinder(d = m3_boss_outer_mm, h = height_mm);
        translate([0, 0, height_mm - m3_insert_depth_mm])
            cylinder(d = m3_insert_bore_mm, h = m3_insert_depth_mm + 0.1);
    }
}

module dovetail_male_rail(length_mm = 88.0, root_mm = dovetail_root_mm, height_mm = dovetail_height_mm) {
    half_r = root_mm / 2.0;
    half_c = half_r + height_mm;
    rotate([90, 0, 0])
    translate([0, 0, -length_mm])
    linear_extrude(height = length_mm)
        polygon(points = [
            [-half_r, 0],
            [half_r, 0],
            [half_c, height_mm],
            [-half_c, height_mm]
        ]);
}

module dovetail_female_slot(length_mm = 95.0, clear_mm = sliding_clearance_mm) {
    open_w = dovetail_root_mm + 2.0 * clear_mm;
    depth_h = dovetail_height_mm + clear_mm;
    half_o = open_w / 2.0;
    half_b = half_o + depth_h;
    rotate([-90, 0, 0])
    linear_extrude(height = length_mm)
        polygon(points = [
            [-half_o, -0.05],
            [half_o, -0.05],
            [half_b, depth_h],
            [-half_b, depth_h]
        ]);
}

module knurled_vfo_knob(outer_dia_mm = 38.0, height_mm = 16.0, knurl_count = 32) {
    difference() {
        union() {
            cylinder(d = outer_dia_mm - 1.2, h = height_mm);
            for (tooth_idx = [0 : knurl_count - 1]) {
                rotate([0, 0, tooth_idx * 360.0 / knurl_count])
                    translate([outer_dia_mm / 2.0 - 0.8, -0.5, 2.0])
                        cube([1.0, 1.0, height_mm - 3.2]);
            }
        }
        translate([0, 0, -0.1])
            cylinder(d = 6.3, h = height_mm * 0.65);
    }
}
"""
    return write_scad_file(scad_dir / "our_common.scad", header + params + body)


def _write_radio_scad(scad_dir: Path, slug: str, title: str, spec_key: str) -> Path:
    """Write parametric OpenSCAD source for one of the 5 radio configurations."""
    env = specs.RADIO_ASSEMBLIES[spec_key]
    header = format_scad_header(f"{slug}.scad - {title}")
    param_map: dict[str, float | str] = {
        "part": "assembly",
        "width_mm": env.width_mm,
        "depth_mm": env.depth_mm,
        "height_mm": env.height_mm,
        "wall_mm": env.wall_mm,
        "clearance_mm": specs.SLIDING_CLEARANCE_MM,
        "m3_insert_bore_mm": specs.M3_INSERT_BORE_MM,
        "print_bed_limit_mm": specs.PRINT_BED_MAX_MM,
    }
    if slug == "our_field":
        param_map["dovetail_root_mm"] = specs.DOVETAIL_MALE_ROOT_MM
        param_map["dovetail_height_mm"] = specs.DOVETAIL_HEIGHT_MM
        param_map["dovetail_length_mm"] = specs.DOVETAIL_LENGTH_MM
        param_map["screen_cutout_w_mm"] = 154.0
        param_map["screen_cutout_h_mm"] = 92.0
    elif slug == "our_pro":
        param_map["front_panel_w_mm"] = specs.RADIO_PRINTABLE_PARTS["our_pro_front_panel"].width_mm
        param_map["pa_duct_w_mm"] = specs.RADIO_PRINTABLE_PARTS["our_pro_pa_duct"].width_mm
        param_map["battery_cradle_w_mm"] = specs.RADIO_PRINTABLE_PARTS["our_pro_battery_cradle"].width_mm
    elif slug == "our_apex":
        param_map["rack_u_height_mm"] = 132.5
        param_map["center_bezel_w_mm"] = specs.RADIO_PRINTABLE_PARTS["our_apex_center_bezel"].width_mm
        param_map["rack_ear_w_mm"] = specs.RADIO_PRINTABLE_PARTS["our_apex_rack_ear_left"].width_mm
    param_map["sma_bore_mm"] = specs.SMA_BULKHEAD_BORE_MM
    param_map["de9_w_mm"] = specs.DE9_CUTOUT_W_MM
    param_map["de9_h_mm"] = specs.DE9_CUTOUT_H_MM
    param_map["de9_pitch_mm"] = specs.DE9_MOUNT_PITCH_MM

    params = format_scad_params(param_map)
    feature_block = """
        // Corner M3 fastener bores and ventilation relief
        for (mx = [wall_mm + 5.5, w_mm - wall_mm - 5.5]) {
            for (my = [wall_mm + 5.5, d_mm - wall_mm - 5.5]) {
                translate([mx, my, -0.1])
                    cylinder(d = m3_insert_bore_mm, h = h_mm + 0.2);
            }
        }
        // Standard SMA panel mount bore (6.7 mm)
        translate([-0.1, d_mm * 0.35, h_mm * 0.5])
            rotate([0, 90, 0])
                cylinder(d = sma_bore_mm, h = t_mm + 0.4);"""
    if slug in ("our_field", "our_pro", "our_apex"):
        feature_block += """
        // Panel-mount DE-9 cutout (20.0 x 11.4 mm) + 25.0 mm flanking jackscrew bores
        translate([w_mm - t_mm - 0.1, d_mm * 0.5 - de9_w_mm * 0.5, h_mm * 0.5 - de9_h_mm * 0.5])
            cube([t_mm + 0.4, de9_w_mm, de9_h_mm]);
        for (dy = [-de9_pitch_mm * 0.5, de9_pitch_mm * 0.5]) {
            translate([w_mm - t_mm - 0.1, d_mm * 0.5 + dy, h_mm * 0.5])
                rotate([0, 90, 0])
                    cylinder(d = 3.2, h = t_mm + 0.4);
        }"""

    body = f"""use <our_common.scad>;

module {slug}_shell(w_mm, d_mm, h_mm, t_mm) {{
    difference() {{
        cube([w_mm, d_mm, h_mm]);
        translate([t_mm, t_mm, t_mm])
            cube([w_mm - 2 * t_mm, d_mm - 2 * t_mm, h_mm]);{feature_block}
    }}
}}

module {slug}_assembly() {{
    union() {{
        {slug}_shell(width_mm, depth_mm, height_mm * 0.55, wall_mm);
        translate([0, 0, height_mm * 0.55 + clearance_mm * 0.08])
            {slug}_shell(width_mm, depth_mm, height_mm * 0.45, wall_mm);
    }}
}}

if (part == "assembly") {{
    {slug}_assembly();
}} else {{
    {slug}_shell(min(width_mm, print_bed_limit_mm), min(depth_mm, print_bed_limit_mm), height_mm * 0.5, wall_mm);
}}
"""
    return write_scad_file(scad_dir / f"{slug}.scad", header + params + body)


def _write_accessory_scad(scad_dir: Path, slug: str, env: specs.EnvelopeSpec) -> Path:
    """Write parametric OpenSCAD source for one modular accessory."""
    header = format_scad_header(f"{slug}.scad - Modular Accessory Enclosure")
    param_map: dict[str, float | str] = {
        "width_mm": env.width_mm,
        "depth_mm": env.depth_mm,
        "height_mm": env.height_mm,
        "wall_mm": env.wall_mm,
        "clearance_mm": specs.SLIDING_CLEARANCE_MM,
        "m3_insert_bore_mm": specs.M3_INSERT_BORE_MM,
    }
    if slug == "acc_vdipole_mast_hub":
        param_map["included_angle_deg"] = specs.VDIPOLE_INCLUDED_ANGLE_DEG
        param_map["element_socket_dia_mm"] = 10.2
        param_map["mast_saddle_dia_mm"] = 28.0
    elif slug == "acc_usb_pd_battery_sled":
        param_map["dovetail_open_mm"] = specs.DOVETAIL_FEMALE_OPEN_MM
        param_map["dovetail_depth_mm"] = specs.DOVETAIL_FEMALE_DEPTH_MM
        param_map["dovetail_stop_mm"] = 95.0
    elif slug == "acc_safety_controller_box":
        param_map["estop_bore_dia_mm"] = 22.2
        param_map["arm_switch_dia_mm"] = 12.2
        param_map["de9_cutout_w_mm"] = specs.DE9_CUTOUT_W_MM
        param_map["de9_cutout_h_mm"] = specs.DE9_CUTOUT_H_MM
        param_map["de9_pitch_mm"] = specs.DE9_MOUNT_PITCH_MM
    param_map["tripod_insert_bore_mm"] = specs.TRIPOD_INSERT_BORE_MM

    params = format_scad_params(param_map)
    acc_cutouts = """
        for (mx = [wall_mm + 5.0, width_mm - wall_mm - 5.0]) {
            for (my = [wall_mm + 5.0, depth_mm - wall_mm - 5.0]) {
                translate([mx, my, height_mm - 6.0])
                    cylinder(d = m3_insert_bore_mm, h = 6.2);
            }
        }
        // Standard 1/4-20 tripod insert bore
        translate([width_mm * 0.5, depth_mm * 0.5, -0.1])
            cylinder(d = tripod_insert_bore_mm, h = wall_mm + 0.4);"""
    if slug == "acc_safety_controller_box":
        acc_cutouts += """
        translate([width_mm * 0.35, depth_mm * 0.5, height_mm - wall_mm - 0.1])
            cylinder(d = estop_bore_dia_mm, h = wall_mm + 0.4);
        translate([width_mm * 0.65, depth_mm * 0.35, height_mm - wall_mm - 0.1])
            cylinder(d = arm_switch_dia_mm, h = wall_mm + 0.4);
        translate([width_mm * 0.5 - de9_cutout_w_mm * 0.5, -0.1, height_mm * 0.5 - de9_cutout_h_mm * 0.5])
            cube([de9_cutout_w_mm, wall_mm + 0.4, de9_cutout_h_mm]);"""
    elif slug == "acc_usb_pd_battery_sled":
        acc_cutouts += """
        translate([width_mm * 0.5, dovetail_stop_mm * 0.5, -0.05])
            cube([dovetail_open_mm, dovetail_stop_mm, dovetail_depth_mm], center = true);"""
    elif slug == "acc_vdipole_mast_hub":
        acc_cutouts += """
        for (sgn = [-1, 1]) {
            translate([width_mm * 0.5, depth_mm * 0.5, height_mm * 0.5])
                rotate([0, 90, sgn * (included_angle_deg * 0.5)])
                    cylinder(d = element_socket_dia_mm, h = width_mm * 0.5);
        }"""

    body = f"""use <our_common.scad>;

module {slug}_body() {{
    difference() {{
        cube([width_mm, depth_mm, height_mm]);
        translate([wall_mm, wall_mm, wall_mm])
            cube([width_mm - 2 * wall_mm, depth_mm - 2 * wall_mm, height_mm]);{acc_cutouts}
    }}
}}

{slug}_body();
"""
    return write_scad_file(scad_dir / f"{slug}.scad", header + params + body)


def generate_all_scad_files(scad_dir: Path) -> list[Path]:
    """Generate shared OpenSCAD library plus all 5 radio and 8 accessory sources."""
    written: list[Path] = [_write_common_library(scad_dir)]
    radio_meta = [
        ("our_nano", "OUR-Nano K1/K2 Desktop SDR Sled", "our_nano_assembly"),
        ("our_pocket", "OUR-Pocket Class 3 Lite-MCU Handheld", "our_pocket_assembly"),
        ("our_field", "OUR-Field K3 7-Inch Portable Transceiver", "our_field_assembly"),
        ("our_pro", "OUR-Pro K4/K5 100W Portable Go-Box", "our_pro_assembly"),
        ("our_apex", "OUR-Apex K6/K7 19-Inch 3U Base Rack", "our_apex_assembly"),
    ]
    for slug, title, spec_key in radio_meta:
        written.append(_write_radio_scad(scad_dir, slug, title, spec_key))
    for slug, env in specs.ACCESSORY_PARTS.items():
        written.append(_write_accessory_scad(scad_dir, slug, env))
    return written
