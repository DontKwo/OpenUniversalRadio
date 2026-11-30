// our_apex.scad - OUR-Apex K6/K7 19-Inch 3U Base Rack
// Open Universal Radio (OUR) Parametric Mechanical Design
// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)
// Units: millimeters (mm)

$fn = 48;
part = "assembly";
width_mm = 482.600;
depth_mm = 320.000;
height_mm = 132.500;
wall_mm = 3.000;
clearance_mm = 0.250;
m3_insert_bore_mm = 4.000;
print_bed_limit_mm = 220.000;
rack_u_height_mm = 132.500;
center_bezel_w_mm = 211.500;
rack_ear_w_mm = 135.300;
sma_bore_mm = 6.700;
de9_w_mm = 20.000;
de9_h_mm = 11.400;
de9_pitch_mm = 25.000;
use <our_common.scad>;

module our_apex_shell(w_mm, d_mm, h_mm, t_mm) {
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
        // Panel-mount DE-9 cutout (20.0 x 11.4 mm) + 25.0 mm flanking jackscrew bores
        translate([w_mm - t_mm - 0.1, d_mm * 0.5 - de9_w_mm * 0.5, h_mm * 0.5 - de9_h_mm * 0.5])
            cube([t_mm + 0.4, de9_w_mm, de9_h_mm]);
        for (dy = [-de9_pitch_mm * 0.5, de9_pitch_mm * 0.5]) {
            translate([w_mm - t_mm - 0.1, d_mm * 0.5 + dy, h_mm * 0.5])
                rotate([0, 90, 0])
                    cylinder(d = 3.2, h = t_mm + 0.4);
        }
    }
}

module our_apex_assembly() {
    union() {
        our_apex_shell(width_mm, depth_mm, height_mm * 0.55, wall_mm);
        translate([0, 0, height_mm * 0.55 + clearance_mm * 0.08])
            our_apex_shell(width_mm, depth_mm, height_mm * 0.45, wall_mm);
    }
}

if (part == "assembly") {
    our_apex_assembly();
} else {
    our_apex_shell(min(width_mm, print_bed_limit_mm), min(depth_mm, print_bed_limit_mm), height_mm * 0.5, wall_mm);
}
