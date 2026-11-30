"""Parametric 3D solid builders for all 5 Open Universal Radio tiers."""

from dataclasses import dataclass

from hardware.cad import cad_specs as specs
from hardware.cad import cad_theme as theme
from hardware.cad.mesh_kernel import (
    RectilinearManifoldBuilder,
    SolidMesh,
    combine_disjoint_solids,
    make_box,
    make_cylinder,
    make_finned_heatsink,
    make_knurled_knob,
)


@dataclass
class RadioModelSet:
    """Collection of printable STL solids and full assembly for one radio."""

    assembly: SolidMesh
    printable_parts: dict[str, SolidMesh]


def _add_m3_boss(
    builder: RectilinearManifoldBuilder,
    cx_mm: float,
    cy_mm: float,
    z_floor_mm: float,
    z_top_mm: float,
) -> None:
    """Add a square M3 brass heat-set boss with a blind 4.0 mm circular bore."""
    half_outer = 0.5 * specs.M3_BOSS_OUTER_MM
    bore_rad = 0.5 * specs.M3_INSERT_BORE_MM
    bore_bot = z_top_mm - specs.M3_INSERT_DEPTH_MM
    builder.fill_box(
        cx_mm - half_outer,
        cx_mm + half_outer,
        cy_mm - half_outer,
        cy_mm + half_outer,
        z_floor_mm,
        z_top_mm,
    )
    builder.add_z_bore(cx_mm, cy_mm, bore_rad, bore_bot, z_top_mm, pad_half_mm=3.0)


def build_our_nano() -> RadioModelSet:
    """Build OUR-Nano (K1/K2 desktop sled) printable shells and assembly."""
    wall_mm = 4.8
    step_out_mm = 2.65
    sled_h = 20.0
    guard_h = 18.0
    width_mm = 128.0
    depth_mm = 78.0

    # Base sled: 128 x 78 x 20 mm with stepped mating tongue at Z=15.98..20 mm.
    sled_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "our_nano_base_sled")
    sled_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, sled_h)
    sled_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 3.0, sled_h)
    sled_b.carve_box(0.0, step_out_mm, 0.0, depth_mm, 15.98, sled_h)
    sled_b.carve_box(width_mm - step_out_mm, width_mm, 0.0, depth_mm, 15.98, sled_h)
    sled_b.carve_box(step_out_mm, width_mm - step_out_mm, 0.0, step_out_mm, 15.98, sled_h)
    sled_b.carve_box(
        step_out_mm, width_mm - step_out_mm, depth_mm - step_out_mm, depth_mm, 15.98, sled_h
    )
    # Horizontal bay divider rib and 1/4-20 heat-set tripod insert boss (8.2 mm bore).
    sled_b.fill_box(16.0, 112.0, 43.0, 46.0, 3.0, 11.0)
    sled_b.fill_box(56.0, 72.0, 31.0, 47.0, 0.0, 8.5)
    sled_b.add_z_bore(64.0, 39.0, 0.5 * specs.TRIPOD_INSERT_BORE_MM, 0.0, 6.5, pad_half_mm=5.6)
    for cx_mm, cy_mm in ((10.5, 10.5), (117.5, 10.5), (10.5, 67.5), (117.5, 67.5)):
        _add_m3_boss(sled_b, cx_mm, cy_mm, 3.0, 15.5)
    sled_b.add_x_bore(26.0, 10.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, 0.0, wall_mm, pad_half_mm=4.6)
    sled_b.add_x_bore(52.0, 10.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, width_mm - wall_mm, width_mm, pad_half_mm=4.6)
    sled_b.carve_box(30.0, 44.0, depth_mm - wall_mm, depth_mm, 7.0, 13.0)
    sled_b.carve_box(84.0, 98.0, depth_mm - wall_mm, depth_mm, 7.0, 13.0)
    base_sled = sled_b.build()

    # Top guard: 128 x 78 x 18 mm ventilated lid with 0.25 mm skirt + 4 matching M3 bores.
    skirt_t = step_out_mm - specs.SLIDING_CLEARANCE_MM
    guard_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "our_nano_top_guard")
    guard_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, guard_h)
    guard_b.carve_box(skirt_t, width_mm - skirt_t, skirt_t, depth_mm - skirt_t, 0.0, 4.02)
    guard_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 4.02, 15.0)
    for cx_mm, cy_mm in ((10.5, 10.5), (117.5, 10.5), (10.5, 67.5), (117.5, 67.5)):
        guard_b.add_z_bore(cx_mm, cy_mm, 0.5 * specs.M3_CLEARANCE_HOLE_MM, 15.0, guard_h, pad_half_mm=3.2)
    for slot_idx in range(4):
        sy0 = 20.0 + slot_idx * 10.0
        guard_b.carve_box(24.0, 104.0, sy0, sy0 + 4.0, 15.0, guard_h)
    top_guard = guard_b.build()

    # Populate assembly with realistic RTL-SDR Blog V4 (68x26x12) + Pluto/Hub and brass SMA connectors.
    v4_sdr = make_box(68.0, 26.0, 12.0, origin=(16.0, 15.0, 3.5), material_id=theme.MAT_ALUMINUM_RAW)
    pluto_sdr = make_box(
        48.0, 22.0, 11.0, origin=(52.0, 48.0, 3.5), material_id=theme.MAT_ACCENT_BLUE
    )
    sma_rx = (
        make_cylinder(3.1, 7.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_y(90.0)
        .translated(0.02, 26.0, 10.0)
    )
    sma_tx = (
        make_cylinder(3.1, 7.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_y(-90.0)
        .translated(127.98, 52.0, 10.0)
    )
    guard_seated = top_guard.translated(0.0, 0.0, 16.0)
    assembly = combine_disjoint_solids(
        [base_sled, guard_seated, v4_sdr, pluto_sdr, sma_rx, sma_tx],
        name="our_nano_assembly",
    ).grounded_at_zero()

    return RadioModelSet(
        assembly=assembly,
        printable_parts={
            "our_nano_base_sled": base_sled,
            "our_nano_top_guard": top_guard,
        },
    )


def build_our_pocket() -> RadioModelSet:
    """Build OUR-Pocket (Class 3 handheld) printable shells, knob, and assembly."""
    width_mm = 118.0
    depth_mm = 68.0
    wall_mm = specs.POCKET_WALL_MM
    front_h = 15.0
    rear_h = 21.0
    collar_clear = wall_mm + specs.SLIDING_CLEARANCE_MM

    # Front shell: 118 x 68 x 15 mm with 2.8" display cutout and VFO well.
    front_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "our_pocket_front_shell")
    front_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, front_h)
    front_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 3.0, front_h)
    # Recessed thumb-dial pocket (Z=0..12.2) with 2.8 mm walls and shaft deck.
    front_b.fill_box(77.2, 110.8, 17.2, 50.8, 3.0, 15.0)
    front_b.carve_box(80.0, 108.0, 20.0, 48.0, 0.0, 12.2)
    front_b.add_z_bore(94.0, 34.0, 3.6, 12.2, 15.0, pad_half_mm=5.0)
    # 2.8-inch IPS screen window (58 x 44 mm) and speaker louver slots.
    front_b.carve_box(14.0, 72.0, 12.0, 56.0, 0.0, 3.0)
    for slot_idx in range(3):
        sy0 = 20.0 + slot_idx * 11.0
        front_b.carve_box(6.0, 11.0, sy0, sy0 + 4.0, 0.0, 3.0)
    for cx_mm, cy_mm in ((8.0, 8.0), (110.0, 8.0), (8.0, 60.0), (110.0, 60.0)):
        _add_m3_boss(front_b, cx_mm, cy_mm, 3.0, 11.0)
    front_shell = front_b.build()

    # Rear shell: 118 x 68 x 21 mm (103450 LiPo clearance) + 4 matching M3 holes + PTT/Kill/Audio cutouts.
    rear_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "our_pocket_rear_shell")
    rear_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, 17.98)
    rear_b.fill_box(
        collar_clear, width_mm - collar_clear, collar_clear, depth_mm - collar_clear, 17.98, rear_h
    )
    rear_b.carve_box(
        collar_clear + wall_mm,
        width_mm - collar_clear - wall_mm,
        collar_clear + wall_mm,
        depth_mm - collar_clear - wall_mm,
        3.0,
        rear_h,
    )
    for cx_mm, cy_mm in ((8.0, 8.0), (110.0, 8.0), (8.0, 60.0), (110.0, 60.0)):
        rear_b.fill_box(cx_mm - 4.4, cx_mm + 4.4, cy_mm - 4.4, cy_mm + 4.4, 3.0, 17.5)
        rear_b.add_z_bore(cx_mm, cy_mm, 0.5 * specs.M3_CLEARANCE_HOLE_MM, 0.0, 17.5, pad_half_mm=2.5)
    rear_b.add_x_bore(22.0, 10.5, 0.5 * specs.SMA_BULKHEAD_BORE_MM, width_mm - wall_mm - collar_clear, width_mm, pad_half_mm=4.6)
    rear_b.add_x_bore(46.0, 10.5, 0.5 * specs.SMA_BULKHEAD_BORE_MM, width_mm - wall_mm - collar_clear, width_mm, pad_half_mm=4.6)
    rear_b.carve_box(0.0, wall_mm + collar_clear, 28.0, 40.0, 7.5, 13.0)
    rear_b.add_y_bore(42.0, 10.5, 3.1, 0.0, wall_mm + collar_clear, pad_half_mm=4.2)
    rear_b.carve_box(62.0, 72.0, 0.0, wall_mm + collar_clear, 7.0, 13.0)
    rear_b.carve_box(84.0, 94.0, 0.0, wall_mm + collar_clear, 7.0, 13.0)
    rear_shell = rear_b.build()

    vfo_knob = make_knurled_knob(
        outer_radius_mm=12.0,
        height_mm=12.0,
        bore_radius_mm=3.15,
        bore_depth_mm=8.0,
        knurl_count=20,
        knurl_depth_mm=0.6,
        material_id=theme.MAT_ACCENT_BLUE,
        name="our_pocket_vfo_knob",
    ).grounded_at_zero()

    # Flip front shell face-up at Z=18..33 mm; 103450 LiPo (50x34x10) + PCB sit cleanly below TFT.
    front_flipped = front_shell.rotated_x(180.0).translated(0.0, depth_mm, 33.0)
    lcd_panel = make_box(
        58.0, 44.0, 3.0, origin=(14.0, 12.0, 26.8), material_id=theme.MAT_DISPLAY_ACTIVE
    )
    mcu_pcb = make_box(
        82.0, 44.0, 2.0, origin=(16.0, 12.0, 14.5), material_id=theme.MAT_PCB_SOLDERMASK
    )
    lipo_pack = make_box(
        50.0, 34.0, 10.0, origin=(18.0, 17.0, 3.5), material_id=theme.MAT_ACCENT_BLUE
    )
    knob_seated = vfo_knob.translated(94.0 - 12.0, 34.0 - 12.0, 20.95)
    sma_a = (
        make_cylinder(3.1, 7.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_y(90.0)
        .translated(110.98, 22.0, 10.5)
    )
    sma_b = (
        make_cylinder(3.1, 7.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_y(90.0)
        .translated(110.98, 46.0, 10.5)
    )
    assembly = combine_disjoint_solids(
        [rear_shell, front_flipped, lcd_panel, mcu_pcb, lipo_pack, knob_seated, sma_a, sma_b],
        name="our_pocket_assembly",
    ).grounded_at_zero()

    return RadioModelSet(
        assembly=assembly,
        printable_parts={
            "our_pocket_front_shell": front_shell,
            "our_pocket_rear_shell": rear_shell,
            "our_pocket_vfo_knob": vfo_knob,
        },
    )


def _build_our_field_components() -> tuple[
    SolidMesh, SolidMesh, SolidMesh, SolidMesh, list[SolidMesh]
]:
    """Construct OUR-Field printable shells plus internal electronics sub-solids."""
    width_mm = 216.0
    depth_mm = 146.0
    step_wall = 5.5
    lip_inset = 3.25
    collar_outer = lip_inset - specs.SLIDING_CLEARANCE_MM

    # Front bezel (216 x 146 x 22 mm, screen cutout + recessed VFO pocket + 3 mm collar).
    bezel_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "our_field_front_bezel")
    bezel_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, 22.0)
    bezel_b.carve_box(step_wall, width_mm - step_wall, step_wall, depth_mm - step_wall, 3.2, 22.0)
    bezel_b.carve_box(0.0, collar_outer, 0.0, depth_mm, 18.98, 22.0)
    bezel_b.carve_box(width_mm - collar_outer, width_mm, 0.0, depth_mm, 18.98, 22.0)
    bezel_b.carve_box(collar_outer, width_mm - collar_outer, 0.0, collar_outer, 18.98, 22.0)
    bezel_b.carve_box(
        collar_outer, width_mm - collar_outer, depth_mm - collar_outer, depth_mm, 18.98, 22.0
    )
    # Recessed VFO well (Z=0..13.02) with 3.0 mm walls and 3.18 mm shaft flange.
    bezel_b.fill_box(167.0, 210.5, 49.0, 97.0, 3.2, 16.2)
    bezel_b.carve_box(170.0, 210.0, 52.0, 94.0, 0.0, 13.02)
    bezel_b.add_z_bore(190.0, 73.0, 4.0, 13.02, 16.2, pad_half_mm=5.5)
    # 7-inch touchscreen cutout (154 x 92 mm) and front status louvers.
    bezel_b.carve_box(13.0, 167.0, 27.0, 119.0, 0.0, 3.2)
    for idx in range(3):
        bx0 = 178.0 + idx * 9.0
        bezel_b.carve_box(bx0, bx0 + 4.5, 27.0, 36.0, 0.0, 3.2)
        bezel_b.carve_box(bx0, bx0 + 4.5, 110.0, 119.0, 0.0, 3.2)
    for cx_mm, cy_mm in (
        (10.0, 10.0), (108.0, 10.0), (206.0, 10.0),
        (10.0, 136.0), (108.0, 136.0), (206.0, 136.0),
    ):
        _add_m3_boss(bezel_b, cx_mm, cy_mm, 3.2, 18.0)
    front_bezel = bezel_b.build()

    # Rear chassis (216 x 146 x 40 mm: Z=0..5 dovetail, Z=5..40 deep body + 6 aligned M3 holes).
    rear_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "our_field_rear_chassis")
    rear_b.fill_box(0.0, width_mm, 0.0, depth_mm, 5.0, 40.0)
    rear_b.carve_box(lip_inset, width_mm - lip_inset, lip_inset, depth_mm - lip_inset, 36.98, 40.0)
    rear_b.carve_box(step_wall, width_mm - step_wall, step_wall, depth_mm - step_wall, 8.5, 36.98)
    # Male 45-degree trapezoidal dovetail rail centered at X=108 mm on rear face Z=5 mm.
    half_root = 0.5 * specs.DOVETAIL_MALE_ROOT_MM
    rear_b.add_dovetail_patch(
        108.0 - half_root,
        108.0 + half_root,
        33.0,
        33.0 + specs.DOVETAIL_LENGTH_MM,
        5.0,
        -1.0,
        specs.DOVETAIL_HEIGHT_MM,
        specs.DOVETAIL_FLARE_DEG,
    )
    # Recessed kickstand pockets along Z=5..12.5 inside chassis floor bump.
    rear_b.fill_box(28.0, 48.0, 16.0, 116.0, 8.5, 15.5)
    rear_b.fill_box(168.0, 188.0, 16.0, 116.0, 8.5, 15.5)
    rear_b.fill_box(48.0, 168.0, 16.0, 32.0, 8.5, 15.5)
    rear_b.carve_box(30.5, 43.5, 17.5, 114.5, 5.0, 12.2)
    rear_b.carve_box(172.5, 185.5, 17.5, 114.5, 5.0, 12.2)
    rear_b.carve_box(43.5, 172.5, 17.5, 30.5, 5.0, 12.2)
    # Left/right 6.7 mm SMA bores + DE-9 (20.0x11.4 + 25mm M3 screws) + USB-C cutouts.
    rear_b.add_x_bore(45.0, 23.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, 0.0, step_wall, pad_half_mm=4.6)
    rear_b.add_x_bore(100.0, 23.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, 0.0, step_wall, pad_half_mm=4.6)
    rear_b.carve_box(width_mm - step_wall, width_mm, 38.5, 58.5, 17.3, 28.7)
    rear_b.add_x_bore(36.0, 23.0, 0.5 * specs.DE9_SCREW_BORE_MM, width_mm - step_wall, width_mm, pad_half_mm=2.0)
    rear_b.add_x_bore(61.0, 23.0, 0.5 * specs.DE9_SCREW_BORE_MM, width_mm - step_wall, width_mm, pad_half_mm=2.0)
    rear_b.carve_box(width_mm - step_wall, width_mm, 82.0, 96.0, 19.0, 26.0)
    for idx in range(3):
        vx0 = 56.0 + idx * 14.0
        rear_b.carve_box(vx0, vx0 + 5.0, 40.0, 110.0, 5.0, 8.5)
        rear_b.carve_box(width_mm - vx0 - 5.0, width_mm - vx0, 40.0, 110.0, 5.0, 8.5)
    for cx_mm, cy_mm in (
        (10.0, 10.0), (108.0, 10.0), (206.0, 10.0),
        (10.0, 136.0), (108.0, 136.0), (206.0, 136.0),
    ):
        rear_b.fill_box(cx_mm - 4.2, cx_mm + 4.2, cy_mm - 4.2, cy_mm + 4.2, 8.5, 36.98)
        rear_b.add_z_bore(cx_mm, cy_mm, 0.5 * specs.M3_CLEARANCE_HOLE_MM, 5.0, 36.98, pad_half_mm=2.8)
    rear_chassis = rear_b.build()

    # Folding U-frame kickstand (154 x 96 x 12 mm).
    kick_b = RectilinearManifoldBuilder(theme.MAT_STEEL_HARDWARE, "our_field_kickstand")
    kick_b.fill_box(0.0, 12.0, 0.0, 96.0, 0.0, 12.0)
    kick_b.fill_box(142.0, 154.0, 0.0, 96.0, 0.0, 12.0)
    kick_b.fill_box(12.0, 142.0, 0.0, 12.0, 0.0, 12.0)
    kick_b.add_x_bore(88.0, 6.0, 2.1, 0.0, 12.0, pad_half_mm=3.2)
    kick_b.add_x_bore(88.0, 6.0, 2.1, 142.0, 154.0, pad_half_mm=3.2)
    kickstand = kick_b.build()

    vfo_knob = make_knurled_knob(
        outer_radius_mm=19.0,
        height_mm=16.0,
        bore_radius_mm=3.15,
        bore_depth_mm=11.0,
        knurl_count=32,
        knurl_depth_mm=0.75,
        material_id=theme.MAT_ACCENT_BLUE,
        name="our_field_vfo_knob",
    ).grounded_at_zero()

    screen_glass = make_box(
        154.0, 92.0, 4.0, origin=(13.0, 27.0, 51.0), material_id=theme.MAT_DISPLAY_ACTIVE
    )
    compute_pcb = make_box(
        110.0, 76.0, 2.5, origin=(54.0, 36.0, 28.0), material_id=theme.MAT_PCB_SOLDERMASK
    )
    rtl_sdr = make_box(
        56.0, 26.0, 11.0, origin=(54.0, 38.0, 14.0), material_id=theme.MAT_ALUMINUM_RAW
    )
    pluto_sdr = make_box(
        54.0, 34.0, 11.0, origin=(54.0, 76.0, 14.0), material_id=theme.MAT_ACCENT_BLUE
    )
    internals = [screen_glass, compute_pcb, rtl_sdr, pluto_sdr]
    return (front_bezel, rear_chassis, kickstand, vfo_knob, internals)


def build_our_field() -> RadioModelSet:
    """Build OUR-Field (7-inch portable with dovetail) parts and assembly."""
    front_bezel, rear_chassis, kickstand, vfo_knob, internals = _build_our_field_components()
    bezel_seated = front_bezel.rotated_x(180.0).translated(0.0, 146.0, 59.0)
    knob_seated = vfo_knob.translated(190.0 - 19.0, 73.0 - 19.0, 46.0)
    kick_seated = kickstand.translated(31.0, 18.0, 0.05)
    assembly = combine_disjoint_solids(
        [rear_chassis, bezel_seated, knob_seated, kick_seated] + internals,
        name="our_field_assembly",
    ).grounded_at_zero()

    return RadioModelSet(
        assembly=assembly,
        printable_parts={
            "our_field_front_bezel": front_bezel,
            "our_field_rear_chassis": rear_chassis,
            "our_field_kickstand": kickstand,
            "our_field_vfo_knob": vfo_knob,
        },
    )


def build_our_field_exploded_items() -> list[tuple[str, SolidMesh]]:
    """Return Z-exploded components of OUR-Field plus mating battery sled."""
    front_bezel, rear_chassis, kickstand, vfo_knob, internals = _build_our_field_components()
    from hardware.cad.cad_accessories import build_usb_pd_battery_sled

    sled_part = (
        build_usb_pd_battery_sled()
        .rotated_z(-90.0)
        .grounded_at_zero()
        .with_material(theme.MAT_ACCENT_BLUE)
    )
    bezel_upright = front_bezel.rotated_x(180.0).translated(0.0, 146.0, 22.0)
    items: list[tuple[str, SolidMesh]] = [
        ("1. VFO Dial Knob (38 mm)", vfo_knob.translated(190.0 - 19.0, 73.0 - 19.0, 235.0)),
        ("2. Front Bezel Shell", bezel_upright.translated(0.0, 0.0, 185.0)),
        ("3. 7-In Touchscreen", internals[0].translated(0.0, 0.0, 102.0)),
        ("4. N100 / Pi4 Compute PCB", internals[1].translated(0.0, 0.0, 82.0)),
        (
            "5. Dual SDRs (V4 + Pluto)",
            combine_disjoint_solids([internals[2], internals[3]]).translated(0.0, 0.0, 48.0),
        ),
        ("6. Rear Chassis + Dovetail", rear_chassis.translated(0.0, 0.0, 8.0)),
        ("7. Folding Kickstand", kickstand.translated(31.0, 18.0, -45.0)),
        ("8. USB-PD Battery Sled", sled_part.translated(70.0, -3.0, -105.0)),
    ]
    return items


def build_our_pro() -> RadioModelSet:
    """Build OUR-Pro (100W portable go-box) printable panels and assembly."""
    # Front panel (208 x 126 x 26 mm <= 215 mm).
    panel_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "our_pro_front_panel")
    panel_b.fill_box(0.0, 208.0, 0.0, 126.0, 0.0, 26.0)
    panel_b.carve_box(4.0, 204.0, 4.0, 122.0, 4.0, 26.0)
    panel_b.carve_box(12.0, 166.0, 17.0, 109.0, 0.0, 4.0)
    panel_b.add_z_bore(187.0, 86.0, 4.2, 0.0, 4.0, pad_half_mm=6.0)
    panel_b.add_z_bore(187.0, 46.0, 6.2, 0.0, 4.0, pad_half_mm=8.5)
    panel_b.carve_box(174.0, 199.0, 15.0, 28.0, 0.0, 4.0)
    for cx_mm, cy_mm in ((8.0, 8.0), (200.0, 8.0), (8.0, 118.0), (200.0, 118.0)):
        _add_m3_boss(panel_b, cx_mm, cy_mm, 4.0, 22.0)
    front_panel = panel_b.build()

    # Forced-air 100W PA cooling duct (196 x 142 x 72 mm <= 215 mm).
    duct_b = RectilinearManifoldBuilder(theme.MAT_ALUMINUM_RAW, "our_pro_pa_duct")
    duct_b.fill_box(0.0, 196.0, 0.0, 142.0, 0.0, 72.0)
    duct_b.carve_box(4.0, 192.0, 4.0, 138.0, 4.0, 68.0)
    for fin_idx in range(7):
        fx0 = 18.0 + fin_idx * 25.0
        duct_b.fill_box(fx0, fx0 + 4.0, 10.0, 132.0, 4.0, 36.0)
    duct_b.add_y_bore(98.0, 36.0, 26.0, 0.0, 4.0, pad_half_mm=29.5)
    for slot_idx in range(5):
        sx0 = 24.0 + slot_idx * 32.0
        duct_b.carve_box(sx0, sx0 + 18.0, 138.0, 142.0, 14.0, 58.0)
    pa_duct = duct_b.build()

    # 20Ah LiFePO4 battery cradle (188 x 114 x 68 mm <= 215 mm).
    bat_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "our_pro_battery_cradle")
    bat_b.fill_box(0.0, 188.0, 0.0, 114.0, 0.0, 68.0)
    bat_b.carve_box(4.0, 184.0, 4.0, 110.0, 4.0, 68.0)
    for slot_idx in range(2):
        sx0 = 42.0 + slot_idx * 80.0
        bat_b.carve_box(sx0, sx0 + 24.0, 0.0, 4.0, 24.0, 56.0)
        bat_b.carve_box(sx0, sx0 + 24.0, 110.0, 114.0, 24.0, 56.0)
    bat_b.carve_box(184.0, 188.0, 44.0, 70.0, 32.0, 46.0)
    battery_cradle = bat_b.build()

    # Assemble 340 x 250 x 135 mm recessed-bezel go-box around printable modules.
    shell_b = RectilinearManifoldBuilder(theme.MAT_BEZEL_DARK, "our_pro_outer_frame")
    shell_b.fill_box(0.0, 340.0, 0.0, 250.0, 0.0, 135.0)
    shell_b.carve_box(6.0, 334.0, 16.0, 244.0, 6.0, 135.0)
    shell_b.carve_box(20.0, 228.0, 0.0, 16.0, 4.5, 130.5)
    shell_b.add_y_bore(290.0, 68.0, 8.1, 0.0, 16.0, pad_half_mm=12.0)
    shell_b.add_y_bore(260.0, 38.0, 26.0, 244.0, 250.0, pad_half_mm=31.0)
    outer_case = shell_b.build()

    # Place front panel recessed at Y=16.02..42.02 so knob and N-connector sit inside 250 mm.
    panel_upright = front_panel.rotated_x(-90.0).translated(20.0, 16.02, 130.5)
    duct_placed = pa_duct.translated(12.0, 92.0, 10.0)
    cradle_placed = battery_cradle.translated(140.0, 122.0, 10.0)
    lpf_board = make_box(
        92.0, 56.0, 18.0, origin=(234.0, 36.0, 12.0), material_id=theme.MAT_PCB_SOLDERMASK
    )
    lfp_pack = make_box(
        172.0, 98.0, 56.0, origin=(148.0, 130.0, 16.0), material_id=theme.MAT_ACCENT_BLUE
    )
    screen_pro = make_box(
        152.0, 3.0, 90.0, origin=(33.0, 20.5, 22.0), material_id=theme.MAT_DISPLAY_ACTIVE
    )
    knob_pro = (
        make_knurled_knob(16.0, 14.0, material_id=theme.MAT_ACCENT_BLUE)
        .rotated_x(90.0)
        .translated(207.0, 15.98, 90.5)
    )
    n_conn = (
        make_cylinder(8.0, 15.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_x(90.0)
        .translated(290.0, 15.98, 68.0)
    )
    assembly = combine_disjoint_solids(
        [
            outer_case,
            panel_upright,
            duct_placed,
            cradle_placed,
            lpf_board,
            lfp_pack,
            screen_pro,
            knob_pro,
            n_conn,
        ],
        name="our_pro_assembly",
    ).grounded_at_zero()

    return RadioModelSet(
        assembly=assembly,
        printable_parts={
            "our_pro_front_panel": front_panel,
            "our_pro_pa_duct": pa_duct,
            "our_pro_battery_cradle": battery_cradle,
        },
    )


def build_our_apex() -> RadioModelSet:
    """Build OUR-Apex (19-inch 3U base rack) split panels, tray, and assembly."""
    rack_h = 132.5
    ear_w = 135.3
    center_w = 211.5
    seam_gap = specs.SLIDING_CLEARANCE_MM

    # Left 3U rack ear (135.3 x 142.0 x 132.5 mm <= 215 mm) with EIA-310 465.1 mm pitch slots.
    ear_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "our_apex_rack_ear_left")
    ear_b.fill_box(0.0, ear_w, 0.0, 26.0, 0.0, rack_h)
    ear_b.fill_box(19.05, 29.0, 26.0, 142.0, 0.0, rack_h)
    ear_b.fill_box(29.0, 56.0, 26.0, 110.0, 0.0, 10.0)
    ear_b.fill_box(29.0, 56.0, 26.0, 110.0, rack_h - 10.0, rack_h)
    for sz_mid in (15.9, 66.25, 116.6):
        ear_b.carve_box(4.25, 13.25, 0.0, 26.0, sz_mid - 3.4, sz_mid + 3.4)
    ear_b.carve_box(52.0, 84.0, 0.0, 26.0, 48.0, 84.0)
    ear_b.add_y_bore(106.0, 45.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, 0.0, 26.0, pad_half_mm=5.0)
    ear_b.add_y_bore(106.0, 86.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, 0.0, 26.0, pad_half_mm=5.0)
    for mx_z in (22.0, 110.5):
        ear_b.add_x_bore(18.0, mx_z, 0.5 * specs.M3_CLEARANCE_HOLE_MM, ear_w - 6.0, ear_w, pad_half_mm=3.0)
    ear_b.carve_box(ear_w - 6.0, ear_w, 0.0, 12.0, 0.0, rack_h)
    rack_ear_left = ear_b.build()

    rack_ear_right = rack_ear_left.mirrored_x(pivot_x_mm=0.5 * ear_w).grounded_at_zero()
    rack_ear_right.name = "our_apex_rack_ear_right"

    # Center 3U control bezel (211.5 x 34.0 x 132.5 mm <= 215 mm).
    c_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "our_apex_center_bezel")
    c_b.fill_box(0.0, center_w, 0.0, 34.0, 0.0, rack_h)
    c_b.carve_box(6.0, center_w - 6.0, 4.5, 34.0, 6.0, rack_h - 6.0)
    c_b.carve_box(18.0, 126.0, 0.0, 4.5, 24.0, 108.0)
    c_b.add_y_bore(166.0, 66.0, 4.2, 0.0, 4.5, pad_half_mm=6.2)
    for ch_idx in range(5):
        cx_mm = 28.0 + ch_idx * 22.0
        c_b.add_y_bore(cx_mm, 13.0, 3.2, 0.0, 4.5, pad_half_mm=4.6)
    center_bezel = c_b.build()

    # Coherent KrakenSDR + GPSDO slide-in rack tray (206 x 198 x 56 mm <= 215 mm).
    tray_b = RectilinearManifoldBuilder(theme.MAT_ALUMINUM_RAW, "our_apex_kraken_tray")
    tray_b.fill_box(0.0, 206.0, 0.0, 198.0, 0.0, 56.0)
    tray_b.carve_box(4.0, 202.0, 4.0, 194.0, 4.0, 56.0)
    for ch_idx in range(5):
        cx_mm = 32.0 + ch_idx * 35.0
        tray_b.add_y_bore(cx_mm, 28.0, 3.3, 0.0, 4.0, pad_half_mm=4.8)
    for slot_idx in range(4):
        sy0 = 26.0 + slot_idx * 40.0
        tray_b.carve_box(22.0, 184.0, sy0, sy0 + 18.0, 0.0, 4.0)
    kraken_tray = tray_b.build()

    # Full 482.6 x 320.0 x 132.5 mm 3U rack assembly with recessed front VFO zone.
    rear_b = RectilinearManifoldBuilder(theme.MAT_BEZEL_DARK, "our_apex_rear_chassis")
    rear_b.fill_box(29.5, 453.1, 35.0, 320.0, 0.0, rack_h)
    rear_b.carve_box(34.0, 448.6, 35.0, 315.5, 4.0, 128.5)
    rear_b.add_y_bore(380.0, 66.0, 28.0, 315.5, 320.0, pad_half_mm=34.0)
    rear_chassis = rear_b.build()

    # Keep front plane at Y=0..34 with 0.25 mm sliding clearance on both seams.
    center_placed = center_bezel.translated(ear_w + seam_gap, 16.0, 0.0)
    right_placed = rack_ear_right.translated(ear_w + center_w + 2.0 * seam_gap, 0.0, 0.0)
    tray_left = kraken_tray.translated(35.0, 54.0, 6.0)
    tray_right = kraken_tray.translated(242.0, 54.0, 6.0)
    kraken_pcb = make_box(
        180.0, 160.0, 2.5, origin=(48.0, 70.0, 14.0), material_id=theme.MAT_PCB_SOLDERMASK
    )
    pa_heatsink = make_finned_heatsink(
        160.0,
        110.0,
        8.0,
        9,
        32.0,
        3.5,
        origin=(260.0, 195.0, 12.0),
        material_id=theme.MAT_ALUMINUM_RAW,
    )
    oled_glass = make_box(
        106.0, 2.0, 82.0, origin=(154.0, 17.5, 25.0), material_id=theme.MAT_DISPLAY_ACTIVE
    )
    vfo_apex = (
        make_knurled_knob(20.0, 15.8, material_id=theme.MAT_ACCENT_BLUE)
        .rotated_x(90.0)
        .translated(ear_w + seam_gap + 166.0, 15.8, 66.0)
    )
    assembly = combine_disjoint_solids(
        [
            rack_ear_left,
            center_placed,
            right_placed,
            rear_chassis,
            tray_left,
            tray_right,
            kraken_pcb,
            pa_heatsink,
            oled_glass,
            vfo_apex,
        ],
        name="our_apex_assembly",
    ).grounded_at_zero()

    return RadioModelSet(
        assembly=assembly,
        printable_parts={
            "our_apex_rack_ear_left": rack_ear_left,
            "our_apex_rack_ear_right": rack_ear_right,
            "our_apex_center_bezel": center_bezel,
            "our_apex_kraken_tray": kraken_tray,
        },
    )


def build_all_radios() -> dict[str, RadioModelSet]:
    """Build all 5 Open Universal Radio mechanical models."""
    return {
        "our_nano": build_our_nano(),
        "our_pocket": build_our_pocket(),
        "our_field": build_our_field(),
        "our_pro": build_our_pro(),
        "our_apex": build_our_apex(),
    }
