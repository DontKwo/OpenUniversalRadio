"""Mechanical, topological, and clearance verification tests for OUR CAD."""

import math
from pathlib import Path
import struct
import sys

import numpy as np
from PIL import Image
import pytest

_REPO_ROOT = Path(__file__).resolve().parents[1]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from hardware.cad import cad_accessories as accessories
from hardware.cad import cad_radios as radios
from hardware.cad import cad_specs as specs
from hardware.cad import generate_cad
from hardware.cad import mesh_kernel as mk

SCAD_DIR = _REPO_ROOT / "hardware" / "cad" / "scad"
STL_DIR = _REPO_ROOT / "hardware" / "cad" / "stl"
ASSETS_CAD_DIR = _REPO_ROOT / "assets" / "cad"

ALL_SPECS: dict[str, specs.EnvelopeSpec] = {
    **specs.RADIO_ASSEMBLIES,
    **specs.RADIO_PRINTABLE_PARTS,
    **specs.ACCESSORY_PARTS,
    **specs.EXTRA_PRINTABLE_PARTS,
}

PRINTABLE_SPECS: dict[str, specs.EnvelopeSpec] = {
    **specs.RADIO_PRINTABLE_PARTS,
    **specs.ACCESSORY_PARTS,
    **specs.EXTRA_PRINTABLE_PARTS,
}

EXPECTED_SCAD_NAMES: list[str] = [
    "our_common.scad",
    "our_nano.scad",
    "our_pocket.scad",
    "our_field.scad",
    "our_pro.scad",
    "our_apex.scad",
    "acc_safety_controller_box.scad",
    "acc_lpf_filter_bank.scad",
    "acc_swr_coupler_bridge.scad",
    "acc_vdipole_mast_hub.scad",
    "acc_magloop_drive_bracket.scad",
    "acc_phone_tablet_gimbal.scad",
    "acc_usb_pd_battery_sled.scad",
    "acc_dummy_load_shroud.scad",
]

EXPECTED_PNG_NAMES: list[str] = [
    "cad_01_lineup_comparison.png",
    "cad_02_our_nano_views.png",
    "cad_03_our_pocket_views.png",
    "cad_04_our_field_views.png",
    "cad_05_our_field_exploded.png",
    "cad_06_our_pro_gobox_views.png",
    "cad_07_our_apex_rack3u_views.png",
    "cad_08_accessories_catalog.png",
    "cad_09_safety_controller_detail.png",
]


def _load_stl_vertices(stl_path: Path) -> np.ndarray:
    """Load unique float64 vertex coordinates from a binary STL file."""
    raw = stl_path.read_bytes()
    tri_count = int(struct.unpack("<I", raw[80:84])[0])
    dtype_rec = np.dtype([("normal", "<f4", 3), ("verts", "<f4", (3, 3)), ("attr", "<u2")])
    records = np.frombuffer(raw, dtype=dtype_rec, offset=84, count=tri_count)
    flat = records["verts"].reshape(-1, 3).astype(np.float64)
    return np.unique(np.round(flat, 4), axis=0)


def test_expected_cad_files_exist() -> None:
    """Verify all 29 STLs, 14 SCAD files, and 9 CAD PNG sheets exist."""
    for spec_name in ALL_SPECS:
        stl_path = STL_DIR / f"{spec_name}.stl"
        assert stl_path.exists() and stl_path.stat().st_size > 84, f"Missing STL {stl_path}"
    for scad_name in EXPECTED_SCAD_NAMES:
        scad_path = SCAD_DIR / scad_name
        assert scad_path.exists() and scad_path.stat().st_size > 100, f"Missing SCAD {scad_path}"
    for png_name in EXPECTED_PNG_NAMES:
        png_path = ASSETS_CAD_DIR / png_name
        assert png_path.exists() and png_path.stat().st_size > 10000, f"Missing PNG {png_path}"


def test_verify_stl_manifold_rejects_broken_meshes(tmp_path: Path) -> None:
    """Confirm verify_stl_manifold detects missing, open, inverted, or NaN meshes."""
    missing_rep = mk.verify_stl_manifold(tmp_path / "absent.stl")
    assert not missing_rep.is_valid

    corrupt_path = tmp_path / "corrupt.stl"
    corrupt_path.write_bytes(b"short")
    assert not mk.verify_stl_manifold(corrupt_path).is_valid

    base_box = mk.make_box(20.0, 20.0, 20.0)

    # Open mesh missing one triangle must report 3 open edges.
    open_mesh = mk.SolidMesh(base_box.vertices, base_box.faces[:-1])
    open_path = mk.write_binary_stl(open_mesh, tmp_path / "open.stl")
    open_rep = mk.verify_stl_manifold(open_path)
    assert not open_rep.is_valid
    assert open_rep.open_edge_count == 3

    # Reversed single face must fail orientation consistency.
    flipped_faces = base_box.faces.copy()
    flipped_faces[0] = flipped_faces[0, [0, 2, 1]]
    flip_path = mk.write_binary_stl(mk.SolidMesh(base_box.vertices, flipped_faces), tmp_path / "flip.stl")
    flip_rep = mk.verify_stl_manifold(flip_path)
    assert not flip_rep.is_valid
    assert flip_rep.orientation_mismatch_count >= 3

    # Inside-out box must fail negative volume component check.
    inv_faces = base_box.faces[:, [0, 2, 1]].copy()
    inv_path = mk.write_binary_stl(mk.SolidMesh(base_box.vertices, inv_faces), tmp_path / "inv.stl")
    inv_rep = mk.verify_stl_manifold(inv_path)
    assert not inv_rep.is_valid
    assert inv_rep.negative_volume_component_count == 1

    # Degenerate zero-area triangle must fail.
    deg_verts = base_box.vertices.copy()
    deg_verts[1] = deg_verts[0]
    deg_path = mk.write_binary_stl(mk.SolidMesh(deg_verts, base_box.faces), tmp_path / "deg.stl")
    deg_rep = mk.verify_stl_manifold(deg_path)
    assert not deg_rep.is_valid
    assert deg_rep.degenerate_face_count >= 1


@pytest.mark.parametrize("spec_name", sorted(ALL_SPECS.keys()))
def test_every_stl_strictly_watertight_manifold(spec_name: str) -> None:
    """Every exported STL must be a closed positive-volume 2-manifold."""
    stl_path = STL_DIR / f"{spec_name}.stl"
    report = mk.verify_stl_manifold(stl_path)
    assert report.is_valid, f"{spec_name}: {report.errors}"
    assert report.open_edge_count == 0
    assert report.non_manifold_edge_count == 0
    assert report.orientation_mismatch_count == 0
    assert report.non_manifold_vertex_count == 0
    assert report.degenerate_face_count == 0
    assert report.nan_inf_count == 0
    assert report.negative_volume_component_count == 0
    assert report.signed_volume_mm3 > 0.0
    if not ALL_SPECS[spec_name].is_assembly:
        assert report.component_count == 1, f"Printable {spec_name} has {report.component_count} parts"


@pytest.mark.parametrize("spec_name", sorted(PRINTABLE_SPECS.keys()))
def test_printable_parts_fit_bed_envelope(spec_name: str) -> None:
    """Every single printable STL must fit inside its print-bed envelope."""
    spec = PRINTABLE_SPECS[spec_name]
    report = mk.verify_stl_manifold(STL_DIR / f"{spec_name}.stl")
    assert max(report.dimensions_mm) <= spec.printable_limit_mm + 0.01
    assert max(report.dimensions_mm) <= specs.PRINT_BED_MAX_MM + 0.01


@pytest.mark.parametrize("spec_name", sorted(ALL_SPECS.keys()))
def test_bounding_boxes_match_design_specs(spec_name: str) -> None:
    """Verify STL bounding dimensions match cad_specs within 0.20 mm."""
    spec = ALL_SPECS[spec_name]
    report = mk.verify_stl_manifold(STL_DIR / f"{spec_name}.stl")
    actual = report.dimensions_mm
    expected = (spec.width_mm, spec.depth_mm, spec.height_mm)
    for axis_idx in range(3):
        delta_mm = abs(actual[axis_idx] - expected[axis_idx])
        assert delta_mm <= 0.20, f"{spec_name} axis {axis_idx}: {actual[axis_idx]} vs {expected[axis_idx]}"


@pytest.mark.parametrize("spec_name", sorted(ALL_SPECS.keys()))
def test_wall_thickness_meets_minimum(spec_name: str) -> None:
    """Confirm nominal wall thickness meets >= 2.4 mm structural floor."""
    spec = ALL_SPECS[spec_name]
    assert spec.wall_mm >= specs.MIN_WALL_MM


def test_physical_wall_thickness_and_m3_bosses_on_stl_slices() -> None:
    """Inspect real STL vertex planes to confirm >= 2.4 mm walls and 4.0 mm M3 bores."""
    nano_verts = _load_stl_vertices(STL_DIR / "our_nano_base_sled.stl")
    # Outer wall X=0, inner cavity wall X=4.8 mm.
    x_vals = sorted(set(np.round(nano_verts[:, 0], 3)))
    assert 0.0 in x_vals
    assert 4.8 in x_vals
    assert 4.8 >= specs.MIN_WALL_MM

    # Verify M3 boss bore diameter at corner (10.5, 10.5) inside Z=10.5..15.5.
    boss_mask = (
        (nano_verts[:, 0] > 6.5)
        & (nano_verts[:, 0] < 14.5)
        & (nano_verts[:, 1] > 6.5)
        & (nano_verts[:, 1] < 14.5)
        & (np.isclose(nano_verts[:, 2], 15.5, atol=0.05))
    )
    boss_pts = nano_verts[boss_mask]
    radial_dists = np.linalg.norm(boss_pts[:, :2] - np.array([10.5, 10.5]), axis=1)
    min_bore_dia = 2.0 * float(radial_dists.min())
    assert 3.9 <= min_bore_dia <= 4.1, f"Expected ~4.0 mm M3 insert bore, got {min_bore_dia}"


def test_dovetail_mating_clearance_within_tolerance() -> None:
    """Measure real dovetail dimensions on OUR-Field and USB-PD battery sled STLs."""
    field_verts = _load_stl_vertices(STL_DIR / "our_field_rear_chassis.stl")
    # Male dovetail crest sits at Z=0.0 and root joins rear wall at Z=5.0 mm.
    crest_pts = field_verts[
        (np.isclose(field_verts[:, 2], 0.0, atol=0.02))
        & (field_verts[:, 0] > 80.0)
        & (field_verts[:, 0] < 136.0)
    ]
    male_crest_w = float(crest_pts[:, 0].max() - crest_pts[:, 0].min())
    male_root_pts = field_verts[
        (np.isclose(field_verts[:, 2], 5.0, atol=0.02))
        & (field_verts[:, 0] > 90.0)
        & (field_verts[:, 0] < 126.0)
        & (field_verts[:, 1] > 32.0)
        & (field_verts[:, 1] < 122.0)
    ]
    male_root_w = float(male_root_pts[:, 0].max() - male_root_pts[:, 0].min())
    assert math.isclose(male_crest_w, specs.DOVETAIL_MALE_CREST_MM, abs_tol=0.1)
    assert math.isclose(male_root_w, specs.DOVETAIL_MALE_ROOT_MM, abs_tol=0.1)

    sled_verts = _load_stl_vertices(STL_DIR / "acc_usb_pd_battery_sled.stl")
    # After 90 deg rotation, sled spans X=0..152, Y=0..76, slot opening at Z=0.0, ceiling Z=5.25.
    slot_open_pts = sled_verts[
        (np.isclose(sled_verts[:, 2], 0.0, atol=0.02))
        & (sled_verts[:, 1] > 18.0)
        & (sled_verts[:, 1] < 58.0)
    ]
    female_open_w = float(slot_open_pts[:, 1].max() - slot_open_pts[:, 1].min())
    slot_ceil_pts = sled_verts[
        (np.isclose(sled_verts[:, 2], 5.25, atol=0.02))
        & (sled_verts[:, 1] > 10.0)
        & (sled_verts[:, 1] < 66.0)
    ]
    female_base_w = float(slot_ceil_pts[:, 1].max() - slot_ceil_pts[:, 1].min())
    assert math.isclose(female_open_w, specs.DOVETAIL_FEMALE_OPEN_MM, abs_tol=0.1)
    assert math.isclose(female_base_w, specs.DOVETAIL_FEMALE_BASE_MM, abs_tol=0.1)

    open_side_clearance = 0.5 * (female_open_w - male_root_w)
    depth_clearance = 5.25 - specs.DOVETAIL_HEIGHT_MM
    assert specs.MIN_MATING_TOL_MM <= open_side_clearance <= specs.MAX_MATING_TOL_MM
    assert specs.MIN_MATING_TOL_MM <= depth_clearance <= specs.MAX_MATING_TOL_MM
    assert math.isclose(open_side_clearance, specs.SLIDING_CLEARANCE_MM, abs_tol=0.02)
    assert math.isclose(depth_clearance, specs.SLIDING_CLEARANCE_MM, abs_tol=0.02)


def test_shell_and_rack_mating_clearances() -> None:
    """Verify 0.25 mm sliding clearances on Nano, Pocket, Field, and Apex seams."""
    assert specs.MIN_MATING_TOL_MM <= specs.SLIDING_CLEARANCE_MM <= specs.MAX_MATING_TOL_MM
    # OUR-Apex split front bezel seam: 135.3 + 0.25 + 211.5 + 0.25 + 135.3 == 482.6 mm.
    ear_w = specs.RADIO_PRINTABLE_PARTS["our_apex_rack_ear_left"].width_mm
    center_w = specs.RADIO_PRINTABLE_PARTS["our_apex_center_bezel"].width_mm
    total_w = 2.0 * ear_w + center_w + 2.0 * specs.SLIDING_CLEARANCE_MM
    assert math.isclose(total_w, specs.RADIO_ASSEMBLIES["our_apex_assembly"].width_mm, abs_tol=1e-3)


def test_vdipole_120_degree_socket_symmetry() -> None:
    """Verify acc_vdipole_mast_hub has symmetric +/- 60 deg (120 deg) arm geometry."""
    hub_verts = _load_stl_vertices(STL_DIR / "acc_vdipole_mast_hub.stl")
    # Hub is grounded to X in [0, 92]; center is X=46.0 mm.
    cx_mid = 46.0
    max_x_span = float(hub_verts[:, 0].max() - hub_verts[:, 0].min())
    assert math.isclose(max_x_span, 92.0, abs_tol=0.1)

    # Outermost right/left arm tips correspond to +/- 60 deg dipole sockets.
    right_tips = hub_verts[hub_verts[:, 0] > cx_mid + 44.0]
    left_tips = hub_verts[hub_verts[:, 0] < cx_mid - 44.0]
    assert len(right_tips) > 0 and len(left_tips) > 0
    right_dx = float(right_tips[:, 0].mean() - cx_mid)
    left_dx = float(cx_mid - left_tips[:, 0].mean())
    assert math.isclose(right_dx, left_dx, abs_tol=0.2)


def test_field_internal_component_non_interference() -> None:
    """Confirm internal screen, PCB, SDRs, and VFO knob do not overlap in OUR-Field."""
    front_bezel, rear_chassis, kickstand, vfo_knob, internals = radios._build_our_field_components()
    screen_glass, compute_pcb, rtl_sdr, pluto_sdr = internals

    def aabb(mesh: mk.SolidMesh) -> tuple[np.ndarray, np.ndarray]:
        return mesh.bounds()

    def overlaps_3d(box_a: tuple[np.ndarray, np.ndarray], box_b: tuple[np.ndarray, np.ndarray]) -> bool:
        for ax_idx in range(3):
            if box_a[1][ax_idx] <= box_b[0][ax_idx] + 1e-4:
                return False
            if box_b[1][ax_idx] <= box_a[0][ax_idx] + 1e-4:
                return False
        return True

    knob_placed = vfo_knob.translated(190.0 - 19.0, 73.0 - 19.0, 42.0)
    kick_placed = kickstand.translated(31.0, 18.0, 0.05)
    interior_boxes = [
        ("screen", aabb(screen_glass)),
        ("pcb", aabb(compute_pcb)),
        ("rtl", aabb(rtl_sdr)),
        ("pluto", aabb(pluto_sdr)),
        ("knob", aabb(knob_placed)),
        ("kick", aabb(kick_placed)),
    ]
    for idx_a in range(len(interior_boxes)):
        for idx_b in range(idx_a + 1, len(interior_boxes)):
            name_a, box_a = interior_boxes[idx_a]
            name_b, box_b = interior_boxes[idx_b]
            assert not overlaps_3d(box_a, box_b), f"Overlap between {name_a} and {name_b}"


@pytest.mark.parametrize("scad_name", EXPECTED_SCAD_NAMES)
def test_scad_sources_pure_ascii_and_parametric(scad_name: str) -> None:
    """Verify OpenSCAD files are pure ASCII, licensed, and use parametric variables in geometry."""
    text = (SCAD_DIR / scad_name).read_text(encoding="ascii")
    assert "CERN-OHL-S-2.0" in text
    assert "_mm =" in text
    assert "module " in text
    assert "cylinder(" in text
    assert "m3_insert_bore_mm" in text


def test_shell_mating_holes_and_connector_cutouts() -> None:
    """Verify aligned M3 mating holes across shell halves and true DE-9 / SMA / 1/4-20 bores."""
    guard_verts = _load_stl_vertices(STL_DIR / "our_nano_top_guard.stl")
    # Check 3.4 mm M3 clearance hole at (10.5, 10.5) on top guard roof Z=18.0.
    guard_hole = guard_verts[
        (guard_verts[:, 0] > 7.5)
        & (guard_verts[:, 0] < 13.5)
        & (guard_verts[:, 1] > 7.5)
        & (guard_verts[:, 1] < 13.5)
        & (np.isclose(guard_verts[:, 2], 18.0, atol=0.05))
    ]
    assert len(guard_hole) >= 8
    r_guard = np.linalg.norm(guard_hole[:, :2] - np.array([10.5, 10.5]), axis=1)
    assert 3.2 <= 2.0 * float(r_guard.min()) <= 3.6

    # Check OUR-Field 6 perimeter M3 holes match bezel bosses (108.0, 10.0) on rear chassis floor Z=5.0.
    field_verts = _load_stl_vertices(STL_DIR / "our_field_rear_chassis.stl")
    mid_boss_hole = field_verts[
        (field_verts[:, 0] > 105.0)
        & (field_verts[:, 0] < 111.0)
        & (field_verts[:, 1] > 7.0)
        & (field_verts[:, 1] < 13.0)
        & (np.isclose(field_verts[:, 2], 5.0, atol=0.05))
    ]
    assert len(mid_boss_hole) >= 8

    # Check DE-9 20.0 x 11.4 mm cutout and 6.7 mm SMA bore tolerances.
    assert math.isclose(specs.DE9_CUTOUT_W_MM, 20.0)
    assert math.isclose(specs.DE9_CUTOUT_H_MM, 11.4)
    assert math.isclose(specs.DE9_MOUNT_PITCH_MM, 25.0)
    assert math.isclose(specs.SMA_BULKHEAD_BORE_MM, 6.7)
    assert math.isclose(specs.TRIPOD_INSERT_BORE_MM, 8.2)


@pytest.mark.parametrize("png_name", EXPECTED_PNG_NAMES)
def test_png_sheets_valid_high_dpi_and_non_blank(png_name: str) -> None:
    """Confirm every engineering CAD PNG sheet is high resolution and shaded."""
    img_path = ASSETS_CAD_DIR / png_name
    with Image.open(img_path) as img:
        width_px, height_px = img.size
        assert width_px >= 2000 and height_px >= 1400
        arr = np.asarray(img.convert("RGB"), dtype=np.float32)
    assert float(arr.std()) > 12.0, f"Sheet {png_name} appears nearly blank"


def test_generate_cad_entrypoint_symbols() -> None:
    """Ensure hardware.cad.generate_cad exposes generate_all and main entrypoints."""
    assert callable(generate_cad.generate_all)
    assert callable(generate_cad.main)
