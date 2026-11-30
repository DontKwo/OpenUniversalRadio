// our_pocket.scad - OUR-Pocket Class 3 Lite-MCU Handheld
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
part = "assembly";
width_mm = 118.000;
depth_mm = 68.000;
height_mm = 33.000;
wall_mm = 2.600;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
print_bed_limit_mm = 220.000;
sma_bore_mm = 6.700;
de9_w_mm = 20.000;
de9_h_mm = 11.400;
de9_pitch_mm = 25.000;
use <our_common.scad>;

module our_pocket_shell(w_mm, d_mm, h_mm, t_mm) {
    difference() {
        cube([w_mm, d_mm, h_mm]);
        translate([t_mm, t_mm, t_mm])
            cube([w_mm - 2 * t_mm, d_mm - 2 * t_mm, h_mm]);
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
                cylinder(d = sma_bore_mm, h = t_mm + 0.4);
    }
}

module our_pocket_assembly() {
    union() {
        our_pocket_shell(width_mm, depth_mm, height_mm * 0.55, wall_mm);
        translate([0, 0, height_mm * 0.55 + clearance_mm * 0.08])
            our_pocket_shell(width_mm, depth_mm, height_mm * 0.45, wall_mm);
    }
}

if (part == "assembly") {
    our_pocket_assembly();
} else {
    our_pocket_shell(min(width_mm, print_bed_limit_mm), min(depth_mm, print_bed_limit_mm), height_mm * 0.5, wall_mm);
}
