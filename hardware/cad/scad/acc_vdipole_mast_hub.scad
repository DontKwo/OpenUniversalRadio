// acc_vdipole_mast_hub.scad - Modular Accessory Enclosure
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
width_mm = 92.000;
depth_mm = 74.000;
height_mm = 42.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
included_angle_deg = 120.000;
element_socket_dia_mm = 10.200;
mast_saddle_dia_mm = 28.000;
tripod_insert_bore_mm = 8.200;
use <our_common.scad>;

module acc_vdipole_mast_hub_body() {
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
        for (sgn = [-1, 1]) {
            translate([width_mm * 0.5, depth_mm * 0.5, height_mm * 0.5])
                rotate([0, 90, sgn * (included_angle_deg * 0.5)])
                    cylinder(d = element_socket_dia_mm, h = width_mm * 0.5);
        }
    }
}

acc_vdipole_mast_hub_body();
