// our_nano.scad - OUR-Nano K1/K2 Desktop SDR Sled
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
part = "assembly";
width_mm = 128.000;
depth_mm = 78.000;
height_mm = 34.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
print_bed_limit_mm = 220.000;
use <our_common.scad>;

module our_nano_shell(w_mm, d_mm, h_mm, t_mm) {
    difference() {
        cube([w_mm, d_mm, h_mm]);
        translate([t_mm, t_mm, t_mm])
            cube([w_mm - 2 * t_mm, d_mm - 2 * t_mm, h_mm]);
    }
}

module our_nano_assembly() {
    union() {
        our_nano_shell(width_mm, depth_mm, height_mm * 0.55, wall_mm);
        translate([0, 0, height_mm * 0.55])
            our_nano_shell(width_mm, depth_mm, height_mm * 0.45, wall_mm);
    }
}

if (part == "assembly") {
    our_nano_assembly();
} else {
    our_nano_shell(min(width_mm, print_bed_limit_mm), min(depth_mm, print_bed_limit_mm), height_mm * 0.5, wall_mm);
}
