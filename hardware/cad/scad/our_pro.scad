// our_pro.scad - OUR-Pro K4/K5 100W Portable Go-Box
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
part = "assembly";
width_mm = 340.000;
depth_mm = 250.000;
height_mm = 135.000;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
print_bed_limit_mm = 220.000;
front_panel_w_mm = 208.000;
pa_duct_w_mm = 196.000;
battery_cradle_w_mm = 188.000;
use <our_common.scad>;

module our_pro_shell(w_mm, d_mm, h_mm, t_mm) {
    difference() {
        cube([w_mm, d_mm, h_mm]);
        translate([t_mm, t_mm, t_mm])
            cube([w_mm - 2 * t_mm, d_mm - 2 * t_mm, h_mm]);
    }
}

module our_pro_assembly() {
    union() {
        our_pro_shell(width_mm, depth_mm, height_mm * 0.55, wall_mm);
        translate([0, 0, height_mm * 0.55])
            our_pro_shell(width_mm, depth_mm, height_mm * 0.45, wall_mm);
    }
}

if (part == "assembly") {
    our_pro_assembly();
} else {
    our_pro_shell(min(width_mm, print_bed_limit_mm), min(depth_mm, print_bed_limit_mm), height_mm * 0.5, wall_mm);
}
