// acc_phone_tablet_gimbal.scad - Modular Accessory Enclosure
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
width_mm = 125.000;
depth_mm = 72.000;
height_mm = 44.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
use <our_common.scad>;

module acc_phone_tablet_gimbal_body() {
    difference() {
        cube([width_mm, depth_mm, height_mm]);
        translate([wall_mm, wall_mm, wall_mm])
            cube([width_mm - 2 * wall_mm, depth_mm - 2 * wall_mm, height_mm]);
    }
}

acc_phone_tablet_gimbal_body();
