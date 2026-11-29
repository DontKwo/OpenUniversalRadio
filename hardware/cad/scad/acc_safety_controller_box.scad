// acc_safety_controller_box.scad - Modular Accessory Enclosure
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
width_mm = 115.000;
depth_mm = 78.000;
height_mm = 38.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
estop_bore_dia_mm = 22.200;
arm_switch_dia_mm = 12.200;
de9_cutout_w_mm = 25.000;
de9_cutout_h_mm = 13.000;
use <our_common.scad>;

module acc_safety_controller_box_body() {
    difference() {
        cube([width_mm, depth_mm, height_mm]);
        translate([wall_mm, wall_mm, wall_mm])
            cube([width_mm - 2 * wall_mm, depth_mm - 2 * wall_mm, height_mm]);
    }
}

acc_safety_controller_box_body();
