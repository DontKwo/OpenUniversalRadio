// acc_magloop_drive_bracket.scad - Modular Accessory Enclosure
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
width_mm = 110.000;
depth_mm = 84.000;
height_mm = 48.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
tripod_insert_bore_mm = 8.200;
use <our_common.scad>;

module acc_magloop_drive_bracket_body() {
    difference() {
        cube([width_mm, depth_mm, height_mm]);
        translate([wall_mm, wall_mm, wall_mm])
            cube([width_mm - 2 * wall_mm, depth_mm - 2 * wall_mm, height_mm]);
        for (mx = [wall_mm + 5.0, width_mm - wall_mm - 5.0]) {
            for (my = [wall_mm + 5.0, depth_mm - wall_mm - 5.0]) {
                translate([mx, my, height_mm - 6.0])
                    cylinder(d = m3_insert_bore_mm, h = 6.2);
            }
        }
        // Standard 1/4-20 tripod insert bore
        translate([width_mm * 0.5, depth_mm * 0.5, -0.1])
            cylinder(d = tripod_insert_bore_mm, h = wall_mm + 0.4);
    }
}

acc_magloop_drive_bracket_body();
