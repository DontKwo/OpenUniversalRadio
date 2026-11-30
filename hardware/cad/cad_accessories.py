"""Parametric 3D solid builders for all 8 Open Universal Radio accessories."""

import math

import numpy as np

from hardware.cad import cad_specs as specs
from hardware.cad import cad_theme as theme
from hardware.cad.mesh_kernel import (
    RectilinearManifoldBuilder,
    SolidMesh,
    combine_disjoint_solids,
    ear_clip_triangulate,
    make_box,
    make_cylinder,
)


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


def build_safety_controller_box() -> SolidMesh:
    """Build acc_safety_controller_box (115 x 78 x 38 mm) printable enclosure."""
    width_mm = 115.0
    depth_mm = 78.0
    height_mm = 38.0
    ear_w = 10.0
    wall_mm = specs.DEFAULT_WALL_MM

    box_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "acc_safety_controller_box")
    # Main enclosure shell (X: 10..105, Y: 0..78, Z: 0..38) plus mounting flange ears.
    box_b.fill_box(ear_w, width_mm - ear_w, 0.0, depth_mm, 0.0, height_mm)
    box_b.fill_box(0.0, ear_w, 12.0, depth_mm - 12.0, 0.0, 6.0)
    box_b.fill_box(width_mm - ear_w, width_mm, 12.0, depth_mm - 12.0, 0.0, 6.0)
    box_b.carve_box(
        ear_w + wall_mm, width_mm - ear_w - wall_mm, wall_mm, depth_mm - wall_mm, 0.0, 34.5
    )
    # Flange ear M3 mounting holes.
    for cx_mm, cy_mm in ((5.0, 22.0), (5.0, 56.0), (110.0, 22.0), (110.0, 56.0)):
        box_b.add_z_bore(cx_mm, cy_mm, 1.7, 0.0, 6.0, pad_half_mm=2.8)
    # Top panel: 22.2 mm E-STOP bore, 12.2 mm ARM bore, 8.0 mm RESET bore, 4 LED windows.
    box_b.add_z_bore(36.0, 39.0, 11.1, 34.5, height_mm, pad_half_mm=14.0)
    box_b.add_z_bore(70.0, 24.0, 6.1, 34.5, height_mm, pad_half_mm=8.5)
    box_b.add_z_bore(70.0, 54.0, 4.0, 34.5, height_mm, pad_half_mm=6.0)
    for led_idx in range(4):
        ly0 = 16.0 + led_idx * 13.0
        box_b.carve_box(88.0, 94.0, ly0, ly0 + 4.0, 34.5, height_mm)
    # Front DE-9 cutouts (20.0 x 11.4 mm + 25.0 mm flanking 3.2 mm bores) + PP45 + SMA sense + USB-C.
    for de9_cx in (34.5, 76.5):
        box_b.carve_box(de9_cx - 10.0, de9_cx + 10.0, 0.0, wall_mm, 12.8, 24.2)
        box_b.add_y_bore(de9_cx - 12.5, 18.5, 0.5 * specs.DE9_SCREW_BORE_MM, 0.0, wall_mm, pad_half_mm=2.0)
        box_b.add_y_bore(de9_cx + 12.5, 18.5, 0.5 * specs.DE9_SCREW_BORE_MM, 0.0, wall_mm, pad_half_mm=2.0)
    box_b.carve_box(22.0, 38.0, depth_mm - wall_mm, depth_mm, 12.0, 22.0)
    box_b.add_y_bore(64.0, 18.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, depth_mm - wall_mm, depth_mm, pad_half_mm=5.5)
    box_b.add_y_bore(84.0, 18.0, 0.5 * specs.SMA_BULKHEAD_BORE_MM, depth_mm - wall_mm, depth_mm, pad_half_mm=5.5)
    box_b.carve_box(width_mm - ear_w - wall_mm, width_mm - ear_w, 33.0, 45.0, 14.0, 21.0)
    # 4 internal M3 brass heat-set bosses open at Z=0 for bottom cover plate.
    for cx_mm, cy_mm in ((18.0, 8.0), (97.0, 8.0), (18.0, 70.0), (97.0, 70.0)):
        box_b.fill_box(cx_mm - 4.2, cx_mm + 4.2, cy_mm - 4.2, cy_mm + 4.2, 0.0, 34.5)
        box_b.add_z_bore(cx_mm, cy_mm, 2.0, 0.0, 5.5, pad_half_mm=3.0)
    return box_b.build()


def build_safety_controller_lid() -> SolidMesh:
    """Build acc_safety_controller_lid (95 x 78 x 3 mm) bolted bottom plate."""
    lid_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "acc_safety_controller_lid")
    lid_b.fill_box(0.0, 95.0, 0.0, 78.0, 0.0, 3.0)
    for cx_mm, cy_mm in ((8.0, 8.0), (87.0, 8.0), (8.0, 70.0), (87.0, 70.0)):
        lid_b.add_z_bore(cx_mm, cy_mm, 0.5 * specs.M3_CLEARANCE_HOLE_MM, 0.0, 3.0, pad_half_mm=3.2)
    return lid_b.build()


def build_safety_controller_populated() -> SolidMesh:
    """Build multi-material populated Safety Controller for CAD detail sheets."""
    housing = build_safety_controller_box()
    estop_collar = make_cylinder(
        13.5, 4.0, origin=(36.0, 39.0, 38.02), material_id=theme.MAT_SAFETY_AMBER
    )
    estop_stem = make_cylinder(
        7.0, 8.0, origin=(36.0, 39.0, 42.04), material_id=theme.MAT_BEZEL_DARK
    )
    estop_cap = make_cylinder(
        18.0, 10.0, origin=(36.0, 39.0, 50.06), material_id=theme.MAT_SAFETY_RED
    )
    arm_guard = make_box(
        16.0, 20.0, 14.0, origin=(62.0, 14.0, 38.02), material_id=theme.MAT_SAFETY_AMBER
    )
    arm_bat = make_cylinder(
        2.5, 16.0, origin=(70.0, 24.0, 38.04), material_id=theme.MAT_STEEL_HARDWARE
    )
    reset_btn = make_cylinder(
        4.2, 6.0, origin=(70.0, 54.0, 38.02), material_id=theme.MAT_ACCENT_BLUE
    )
    de9_a = make_box(
        20.0, 8.0, 11.2, origin=(24.5, -5.0, 12.9), material_id=theme.MAT_STEEL_HARDWARE
    )
    de9_b = make_box(
        20.0, 8.0, 11.2, origin=(66.5, -5.0, 12.9), material_id=theme.MAT_STEEL_HARDWARE
    )
    sma_fwd = (
        make_cylinder(3.2, 12.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_x(-90.0)
        .translated(64.0, 74.0, 18.0)
    )
    sma_rev = (
        make_cylinder(3.2, 12.0, material_id=theme.MAT_BRASS_INSERT)
        .rotated_x(-90.0)
        .translated(84.0, 74.0, 18.0)
    )
    led_blocks: list[SolidMesh] = []
    for led_idx in range(4):
        ly0 = 16.2 + led_idx * 13.0
        mat = theme.MAT_SAFETY_RED if led_idx == 0 else theme.MAT_PCB_SOLDERMASK
        led_blocks.append(make_box(5.6, 3.6, 4.0, origin=(88.2, ly0, 34.8), material_id=mat))
    return combine_disjoint_solids(
        [
            housing,
            estop_collar,
            estop_stem,
            estop_cap,
            arm_guard,
            arm_bat,
            reset_btn,
            de9_a,
            de9_b,
            sma_fwd,
            sma_rev,
        ]
        + led_blocks,
        name="acc_safety_controller_populated",
    )


def build_lpf_filter_bank() -> SolidMesh:
    """Build acc_lpf_filter_bank (145 x 95 x 40 mm) 6-band shielded box."""
    width_mm = 145.0
    depth_mm = 95.0
    height_mm = 40.0
    wall_mm = specs.DEFAULT_WALL_MM

    lpf_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "acc_lpf_filter_bank")
    lpf_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, height_mm)
    lpf_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 3.0, height_mm)
    # 5 internal RF shield partition ribs forming 6 toroidal filter bays.
    for rib_idx in range(5):
        rx0 = 24.0 + rib_idx * 22.0
        lpf_b.fill_box(rx0, rx0 + 2.5, 10.0, depth_mm - 10.0, 3.0, 31.0)
    # End N-type RF IN/OUT circular bores and DE-9 band-select cutout (20x11.4 + 25mm M3).
    lpf_b.add_x_bore(47.5, 21.5, 8.1, 0.0, wall_mm, pad_half_mm=11.0)
    lpf_b.add_x_bore(47.5, 21.5, 8.1, width_mm - wall_mm, width_mm, pad_half_mm=11.0)
    lpf_b.carve_box(62.5, 82.5, 0.0, wall_mm, 14.8, 26.2)
    lpf_b.add_y_bore(60.0, 20.5, 0.5 * specs.DE9_SCREW_BORE_MM, 0.0, wall_mm, pad_half_mm=2.0)
    lpf_b.add_y_bore(85.0, 20.5, 0.5 * specs.DE9_SCREW_BORE_MM, 0.0, wall_mm, pad_half_mm=2.0)
    for cx_mm, cy_mm in ((8.0, 8.0), (137.0, 8.0), (8.0, 87.0), (137.0, 87.0)):
        _add_m3_boss(lpf_b, cx_mm, cy_mm, 3.0, 35.0)
    return lpf_b.build()


def build_swr_coupler_bridge() -> SolidMesh:
    """Build acc_swr_coupler_bridge (86 x 54 x 32 mm) tandem-match housing."""
    width_mm = 86.0
    depth_mm = 54.0
    height_mm = 32.0
    wall_mm = specs.DEFAULT_WALL_MM

    swr_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "acc_swr_coupler_bridge")
    swr_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, height_mm)
    swr_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 3.0, height_mm)
    # Internal shield separating coax core chamber from diode sense bay.
    swr_b.fill_box(14.0, 72.0, 25.5, 28.5, 3.0, 26.0)
    swr_b.add_x_bore(40.0, 16.0, 8.1, 0.0, wall_mm, pad_half_mm=10.8)
    swr_b.add_x_bore(40.0, 16.0, 8.1, width_mm - wall_mm, width_mm, pad_half_mm=10.8)
    swr_b.add_y_bore(26.0, 16.0, 3.2, 0.0, wall_mm, pad_half_mm=4.6)
    swr_b.add_y_bore(60.0, 16.0, 3.2, 0.0, wall_mm, pad_half_mm=4.6)
    for cx_mm, cy_mm in ((7.5, 7.5), (78.5, 7.5), (7.5, 46.5), (78.5, 46.5)):
        _add_m3_boss(swr_b, cx_mm, cy_mm, 3.0, 28.0)
    return swr_b.build()


def _stitch_quad_socket(
    verts: list[list[float]],
    faces: list[list[int]],
    v_r0: int,
    v_r1: int,
    v_r2: int,
    v_r3: int,
    inward_dir: tuple[float, float, float],
    socket_radius_mm: float,
    socket_depth_mm: float,
) -> None:
    """Replace an exposed side quad with a 16-sided recessed circular socket."""
    pts_arr = np.array([verts[v_r0], verts[v_r1], verts[v_r2], verts[v_r3]], dtype=np.float64)
    center = pts_arr.mean(axis=0)
    axis_u = pts_arr[1] - pts_arr[0]
    axis_u = axis_u / np.linalg.norm(axis_u)
    axis_v = pts_arr[3] - pts_arr[0]
    axis_v = axis_v / np.linalg.norm(axis_v)
    in_vec = np.array(inward_dir, dtype=np.float64)
    in_vec = in_vec / np.linalg.norm(in_vec)

    # 16-gon aligned so index 0=+u, 4=+v, 8=-u, 12=-v.
    ring_count = 16
    front_vids: list[int] = []
    back_vids: list[int] = []
    for seg_idx in range(ring_count):
        ang = 2.0 * math.pi * seg_idx / ring_count
        pt_front = center + socket_radius_mm * (math.cos(ang) * axis_u + math.sin(ang) * axis_v)
        pt_back = pt_front + socket_depth_mm * in_vec
        front_vids.append(len(verts))
        verts.append([float(pt_front[0]), float(pt_front[1]), float(pt_front[2])])
        back_vids.append(len(verts))
        verts.append([float(pt_back[0]), float(pt_back[1]), float(pt_back[2])])

    floor_center_vid = len(verts)
    pt_floor = center + socket_depth_mm * in_vec
    verts.append([float(pt_floor[0]), float(pt_floor[1]), float(pt_floor[2])])

    # Stitch outer quad corners to 16-gon opening without edge splits.
    faces.append([v_r0, v_r1, front_vids[12]])
    for step_idx in range(12, 16):
        nxt = (step_idx + 1) % ring_count
        faces.append([v_r1, front_vids[nxt], front_vids[step_idx]])
    faces.append([v_r1, v_r2, front_vids[0]])
    for step_idx in range(0, 4):
        faces.append([v_r2, front_vids[step_idx + 1], front_vids[step_idx]])
    faces.append([v_r2, v_r3, front_vids[4]])
    for step_idx in range(4, 8):
        faces.append([v_r3, front_vids[step_idx + 1], front_vids[step_idx]])
    faces.append([v_r3, v_r0, front_vids[8]])
    for step_idx in range(8, 12):
        faces.append([v_r0, front_vids[step_idx + 1], front_vids[step_idx]])

    # Cylindrical socket bore wall and blind floor cap.
    for seg_idx in range(ring_count):
        nxt = (seg_idx + 1) % ring_count
        faces.append([front_vids[seg_idx], front_vids[nxt], back_vids[nxt]])
        faces.append([front_vids[seg_idx], back_vids[nxt], back_vids[seg_idx]])
        faces.append([floor_center_vid, back_vids[seg_idx], back_vids[nxt]])


def build_vdipole_mast_hub() -> SolidMesh:
    """Build acc_vdipole_mast_hub (92 x 74 x 42 mm) with 120-deg element sockets."""
    height_mm = 42.0
    arm_ang = math.radians(specs.VDIPOLE_ARM_ANGLE_DEG)
    ux = math.sin(arm_ang)
    uy = math.cos(arm_ang)
    px = -uy
    py = ux
    arm_len = 47.92
    half_end = 9.0

    # Right arm end face corners (orthogonal to +60 deg dipole axis).
    r_outer = (arm_len * ux - half_end * px, arm_len * uy - half_end * py)
    r_inner = (arm_len * ux + half_end * px, arm_len * uy + half_end * py)
    l_inner = (-r_inner[0], r_inner[1])
    l_outer = (-r_outer[0], r_outer[1])

    # Closed CCW 2D XY silhouette spanning 92 x 74 mm with rear mast saddle.
    poly_xy: list[tuple[float, float]] = [
        (-24.0, -37.0),
        (-14.0, -37.0),
        (-14.0, -24.0),
        (-7.0, -17.0),
        (7.0, -17.0),
        (14.0, -24.0),
        (14.0, -37.0),
        (24.0, -37.0),
        (24.0, -2.0),
        r_outer,
        r_inner,
        (14.0, 24.0),
        (10.0, 37.0),
        (-10.0, 37.0),
        (-14.0, 24.0),
        l_inner,
        l_outer,
        (-24.0, -2.0),
    ]
    pts, cap_tris = ear_clip_triangulate(poly_xy)
    count = len(pts)
    verts: list[list[float]] = [[pt[0], pt[1], 0.0] for pt in pts] + [
        [pt[0], pt[1], height_mm] for pt in pts
    ]
    faces: list[list[int]] = []
    for tri in cap_tris:
        faces.append([tri[0], tri[2], tri[1]])
    for tri in cap_tris:
        faces.append([count + tri[0], count + tri[1], count + tri[2]])

    # Identify exact side edge indices for +60 deg, -60 deg, and front SMA feed faces.
    socket_edges: dict[int, tuple[tuple[float, float, float], float, float]] = {}
    for idx in range(count):
        nxt = (idx + 1) % count
        pa = pts[idx]
        pb = pts[nxt]
        if abs(pa[0] - r_outer[0]) < 1e-3 and abs(pb[0] - r_inner[0]) < 1e-3:
            socket_edges[idx] = ((-ux, -uy, 0.0), 5.1, 16.0)
        elif abs(pa[0] - l_inner[0]) < 1e-3 and abs(pb[0] - l_outer[0]) < 1e-3:
            socket_edges[idx] = ((ux, -uy, 0.0), 5.1, 16.0)
        elif abs(pa[1] - 37.0) < 1e-3 and abs(pb[1] - 37.0) < 1e-3:
            socket_edges[idx] = ((0.0, -1.0, 0.0), 3.2, 10.0)

    for idx in range(count):
        nxt = (idx + 1) % count
        if idx in socket_edges:
            in_dir, rad_mm, depth_mm = socket_edges[idx]
            _stitch_quad_socket(
                verts,
                faces,
                idx,
                nxt,
                count + nxt,
                count + idx,
                in_dir,
                rad_mm,
                depth_mm,
            )
        else:
            faces.append([idx, nxt, count + nxt])
            faces.append([idx, count + nxt, count + idx])

    return SolidMesh(
        np.array(verts, dtype=np.float64),
        np.array(faces, dtype=np.int64),
        name="acc_vdipole_mast_hub",
    ).with_material(theme.MAT_ACCENT_BLUE).grounded_at_zero()


def build_magloop_drive_bracket() -> SolidMesh:
    """Build acc_magloop_drive_bracket (110 x 84 x 48 mm) NEMA-17 coupler mount."""
    width_mm = 110.0
    depth_mm = 84.0
    height_mm = 48.0

    mag_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_SLATE, "acc_magloop_drive_bracket")
    # Rigid horizontal deck + NEMA-17 end plate + capacitor bearing flange + side gussets.
    mag_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, 6.0)
    mag_b.fill_box(0.0, 6.0, 0.0, depth_mm, 6.0, height_mm)
    mag_b.fill_box(width_mm - 6.0, width_mm, 0.0, depth_mm, 6.0, height_mm)
    mag_b.fill_box(6.0, width_mm - 6.0, 0.0, 6.0, 6.0, 28.0)
    mag_b.fill_box(6.0, width_mm - 6.0, depth_mm - 6.0, depth_mm, 6.0, 28.0)
    # 22.2 mm NEMA-17 pilot bore + 4 M3 mounting holes on X=0..6 flange.
    mag_b.add_x_bore(42.0, 27.0, 11.1, 0.0, 6.0, pad_half_mm=12.6)
    for my in (26.5, 57.5):
        for mz in (11.5, 42.5):
            mag_b.add_x_bore(my, mz, 1.7, 0.0, 6.0, pad_half_mm=2.2)
    # 12.0 mm capacitor shaft bore on opposite flange + 8.2 mm 1/4-20 tripod insert hole in deck.
    mag_b.add_x_bore(42.0, 27.0, 6.0, width_mm - 6.0, width_mm, pad_half_mm=8.5)
    mag_b.add_z_bore(55.0, 42.0, 0.5 * specs.TRIPOD_INSERT_BORE_MM, 0.0, 6.0, pad_half_mm=5.6)
    return mag_b.build()


def build_phone_tablet_gimbal() -> SolidMesh:
    """Build acc_phone_tablet_gimbal (125 x 72 x 44 mm) articulated display clamp."""
    width_mm = 125.0
    depth_mm = 72.0
    height_mm = 44.0

    gim_b = RectilinearManifoldBuilder(theme.MAT_CHASSIS_CHARCOAL, "acc_phone_tablet_gimbal")
    gim_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, height_mm)
    # Carve jaw cradle channel leaving rigid back spine + top/bottom padded lip jaws.
    gim_b.carve_box(0.0, width_mm, 8.0, depth_mm - 8.0, 10.0, height_mm)
    gim_b.carve_box(12.0, width_mm - 12.0, 0.0, 8.0, 16.0, height_mm)
    gim_b.carve_box(38.0, 87.0, depth_mm - 8.0, depth_mm, 14.0, 32.0)
    # 8.2 mm 1/4-20 tripod brass insert bore in center spine.
    gim_b.add_z_bore(62.5, 36.0, 0.5 * specs.TRIPOD_INSERT_BORE_MM, 0.0, 10.0, pad_half_mm=5.6)
    return gim_b.build()


def build_usb_pd_battery_sled() -> SolidMesh:
    """Build acc_usb_pd_battery_sled (152 x 76 x 36 mm) mating 0.25 mm dovetail."""
    # Build along Y=0..152, X=0..76 so Z=0 female dovetail opens cleanly at Y=0.
    sled_b = RectilinearManifoldBuilder(theme.MAT_ACCENT_BLUE, "acc_usb_pd_battery_sled")
    sled_b.fill_box(0.0, 76.0, 0.0, 152.0, 0.0, 36.0)
    # Carve upper battery cradle cavity + strap slots + USB-C cable relief.
    sled_b.carve_box(4.5, 71.5, 6.0, 146.0, 12.0, 36.0)
    sled_b.carve_box(22.0, 54.0, 0.0, 6.0, 18.0, 36.0)
    for sy0 in (28.0, 104.0):
        sled_b.carve_box(0.0, 4.5, sy0, sy0 + 20.0, 16.0, 30.0)
        sled_b.carve_box(71.5, 76.0, sy0, sy0 + 20.0, 16.0, 30.0)
    # Female dovetail slot at 0.25 mm sliding clearance (34.50 mm open, 5.25 mm deep).
    sled_b.add_dovetail_slot_y(
        38.0,
        specs.DOVETAIL_FEMALE_OPEN_MM,
        specs.DOVETAIL_FEMALE_DEPTH_MM,
        0.0,
        95.0,
        z_face_mm=0.0,
        flare_angle_deg=specs.DOVETAIL_FLARE_DEG,
    )
    sled = sled_b.build()
    return sled.rotated_z(90.0).grounded_at_zero()


def build_dummy_load_shroud() -> SolidMesh:
    """Build acc_dummy_load_shroud (138 x 82 x 82 mm) open-ended 40mm fan tunnel shroud."""
    width_mm = 138.0
    depth_mm = 82.0
    height_mm = 82.0
    wall_mm = specs.DEFAULT_WALL_MM

    load_b = RectilinearManifoldBuilder(theme.MAT_BEZEL_DARK, "acc_dummy_load_shroud")
    load_b.fill_box(0.0, width_mm, 0.0, depth_mm, 0.0, height_mm)
    load_b.carve_box(wall_mm, width_mm - wall_mm, wall_mm, depth_mm - wall_mm, 4.0, height_mm - 4.0)
    # Internal 50-ohm resistor heatsink fins aligned along X airflow axis (stop at 100 mm).
    for fin_idx in range(6):
        fy0 = 13.0 + fin_idx * 10.5
        load_b.fill_box(18.0, 100.0, fy0, fy0 + 3.0, 4.0, 54.0)
    # Top and side convection louvers + rear exhaust window.
    for slot_idx in range(5):
        sx0 = 16.0 + slot_idx * 23.0
        load_b.carve_box(sx0, sx0 + 11.0, 12.0, 70.0, height_mm - 4.0, height_mm)
        load_b.carve_box(sx0, sx0 + 11.0, 0.0, wall_mm, 14.0, 68.0)
        load_b.carve_box(sx0, sx0 + 11.0, depth_mm - wall_mm, depth_mm, 14.0, 68.0)
    # 40 mm fan intake aperture (36 mm cross-window) + 4x 32 mm pitch M3 fan mount bores at X=0.
    load_b.carve_box(0.0, wall_mm, 29.0, 53.0, 23.0, 59.0)
    load_b.carve_box(0.0, wall_mm, 23.0, 59.0, 29.0, 53.0)
    for fy in (25.0, 57.0):
        for fz in (25.0, 57.0):
            load_b.add_x_bore(fy, fz, 0.5 * specs.M3_CLEARANCE_HOLE_MM, 0.0, wall_mm, pad_half_mm=2.1)
    # Open rear exhaust port + N-type coax bulkhead bore in unobstructed termination bay.
    load_b.carve_box(width_mm - wall_mm, width_mm, 12.0, 70.0, 20.0, 68.0)
    load_b.add_z_bore(118.0, 41.0, 8.1, 0.0, 4.0, pad_half_mm=8.5)
    load_b.carve_box(width_mm - wall_mm, width_mm, 34.0, 48.0, 6.0, 14.0)
    return load_b.build()


def build_all_accessories() -> dict[str, SolidMesh]:
    """Build all 8 Open Universal Radio modular accessory printable STLs plus controller lid."""
    return {
        "acc_safety_controller_box": build_safety_controller_box(),
        "acc_safety_controller_lid": build_safety_controller_lid(),
        "acc_lpf_filter_bank": build_lpf_filter_bank(),
        "acc_swr_coupler_bridge": build_swr_coupler_bridge(),
        "acc_vdipole_mast_hub": build_vdipole_mast_hub(),
        "acc_magloop_drive_bracket": build_magloop_drive_bracket(),
        "acc_phone_tablet_gimbal": build_phone_tablet_gimbal(),
        "acc_usb_pd_battery_sled": build_usb_pd_battery_sled(),
        "acc_dummy_load_shroud": build_dummy_load_shroud(),
    }
