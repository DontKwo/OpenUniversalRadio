// our_common.scad - Shared Mechanical Modules
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
wall_min_mm = 2.400;
sliding_clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
m3_insert_depth_mm = 5.000;
m3_boss_outer_mm = 8.400;
tripod_hole_mm = 6.350;
dovetail_root_mm = 34.000;
dovetail_height_mm = 5.000;
module m3_heatset_boss(height_mm = 10.0) {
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
