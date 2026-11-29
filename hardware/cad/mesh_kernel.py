"""Constructive watertight 2-manifold mesh kernel and binary STL verifier."""

from collections import defaultdict, deque
from dataclasses import dataclass
import logging
import math
from pathlib import Path
import struct
from typing import Sequence

import numpy as np

from hardware.cad.cad_theme import MAT_ALUMINUM_RAW, MAT_CHASSIS_CHARCOAL

LOGGER = logging.getLogger(__name__)

_EPS_AREA: float = 1e-8
_EPS_NORMAL: float = 0.995
_GRID_SNAP_MM: float = 1e-4


@dataclass
class ManifoldReport:
    """Topology and geometric audit summary for a binary STL file."""

    path: str
    is_valid: bool
    triangle_count: int
    unique_vertex_count: int
    open_edge_count: int
    non_manifold_edge_count: int
    orientation_mismatch_count: int
    non_manifold_vertex_count: int
    degenerate_face_count: int
    nan_inf_count: int
    component_count: int
    negative_volume_component_count: int
    signed_volume_mm3: float
    bbox_min_mm: tuple[float, float, float]
    bbox_max_mm: tuple[float, float, float]
    dimensions_mm: tuple[float, float, float]
    errors: list[str]


class SolidMesh:
    """Closed triangle surface mesh carrying per-face material tokens."""

    def __init__(
        self,
        vertices: np.ndarray,
        faces: np.ndarray,
        face_materials: np.ndarray | None = None,
        name: str = "solid",
    ) -> None:
        self.vertices = np.asarray(vertices, dtype=np.float64)
        self.faces = np.asarray(faces, dtype=np.int64)
        if face_materials is None:
            self.face_materials = np.full(
                len(self.faces), MAT_CHASSIS_CHARCOAL, dtype=np.int32
            )
        else:
            self.face_materials = np.asarray(face_materials, dtype=np.int32)
        self.name = name

    def copy(self) -> "SolidMesh":
        """Return a deep copy of this solid mesh."""
        return SolidMesh(
            self.vertices.copy(),
            self.faces.copy(),
            self.face_materials.copy(),
            self.name,
        )

    def with_material(self, material_id: int) -> "SolidMesh":
        """Return a copy with uniform face material ID applied."""
        cloned = self.copy()
        cloned.face_materials.fill(material_id)
        return cloned

    def translated(self, dx_mm: float, dy_mm: float, dz_mm: float) -> "SolidMesh":
        """Return a copy shifted by millimeter offsets."""
        offset = np.array([dx_mm, dy_mm, dz_mm], dtype=np.float64)
        return SolidMesh(
            self.vertices + offset,
            self.faces.copy(),
            self.face_materials.copy(),
            self.name,
        )

    def rotated_x(self, angle_deg: float) -> "SolidMesh":
        """Return a copy rotated around the X axis."""
        rad = math.radians(angle_deg)
        cos_a = math.cos(rad)
        sin_a = math.sin(rad)
        rot = np.array(
            [[1.0, 0.0, 0.0], [0.0, cos_a, -sin_a], [0.0, sin_a, cos_a]],
            dtype=np.float64,
        )
        return SolidMesh(
            self.vertices @ rot.T,
            self.faces.copy(),
            self.face_materials.copy(),
            self.name,
        )

    def rotated_y(self, angle_deg: float) -> "SolidMesh":
        """Return a copy rotated around the Y axis."""
        rad = math.radians(angle_deg)
        cos_a = math.cos(rad)
        sin_a = math.sin(rad)
        rot = np.array(
            [[cos_a, 0.0, sin_a], [0.0, 1.0, 0.0], [-sin_a, 0.0, cos_a]],
            dtype=np.float64,
        )
        return SolidMesh(
            self.vertices @ rot.T,
            self.faces.copy(),
            self.face_materials.copy(),
            self.name,
        )

    def rotated_z(self, angle_deg: float) -> "SolidMesh":
        """Return a copy rotated around the Z axis."""
        rad = math.radians(angle_deg)
        cos_a = math.cos(rad)
        sin_a = math.sin(rad)
        rot = np.array(
            [[cos_a, -sin_a, 0.0], [sin_a, cos_a, 0.0], [0.0, 0.0, 1.0]],
            dtype=np.float64,
        )
        return SolidMesh(
            self.vertices @ rot.T,
            self.faces.copy(),
            self.face_materials.copy(),
            self.name,
        )

    def mirrored_x(self, pivot_x_mm: float = 0.0) -> "SolidMesh":
        """Mirror geometry across X = pivot while preserving outward winding."""
        new_verts = self.vertices.copy()
        new_verts[:, 0] = 2.0 * pivot_x_mm - new_verts[:, 0]
        new_faces = self.faces[:, [0, 2, 1]].copy()
        return SolidMesh(new_verts, new_faces, self.face_materials.copy(), self.name)

    def grounded_at_zero(self) -> "SolidMesh":
        """Translate mesh so minimum coordinates sit at Z=0 and X/Y origin."""
        bmin, _ = self.bounds()
        return self.translated(-float(bmin[0]), -float(bmin[1]), -float(bmin[2]))

    def bounds(self) -> tuple[np.ndarray, np.ndarray]:
        """Return minimum and maximum XYZ bounds in millimeters."""
        return (self.vertices.min(axis=0), self.vertices.max(axis=0))

    def size_mm(self) -> tuple[float, float, float]:
        """Return bounding box dimensions (dx, dy, dz) in millimeters."""
        bmin, bmax = self.bounds()
        span = bmax - bmin
        return (float(span[0]), float(span[1]), float(span[2]))

    def signed_volume_mm3(self) -> float:
        """Compute closed signed mesh volume via divergence theorem."""
        tri_pts = self.vertices[self.faces]
        cross_prod = np.cross(tri_pts[:, 1], tri_pts[:, 2])
        vol = float(np.sum(tri_pts[:, 0] * cross_prod) / 6.0)
        return vol


def combine_disjoint_solids(
    solids: Sequence[SolidMesh], name: str = "assembly"
) -> SolidMesh:
    """Merge non-overlapping closed solids into one multi-shell mesh."""
    if not solids:
        raise ValueError("combine_disjoint_solids requires at least one mesh")
    vert_blocks: list[np.ndarray] = []
    face_blocks: list[np.ndarray] = []
    mat_blocks: list[np.ndarray] = []
    vert_offset = 0
    for item in solids:
        vert_blocks.append(item.vertices)
        face_blocks.append(item.faces + vert_offset)
        mat_blocks.append(item.face_materials)
        vert_offset += len(item.vertices)
    return SolidMesh(
        np.vstack(vert_blocks),
        np.vstack(face_blocks),
        np.concatenate(mat_blocks),
        name=name,
    )


def _polygon_signed_area_2d(poly_xy: Sequence[tuple[float, float]]) -> float:
    """Compute signed shoelace area of a 2D polygon."""
    count = len(poly_xy)
    area_acc = 0.0
    for idx in range(count):
        pt_a = poly_xy[idx]
        pt_b = poly_xy[(idx + 1) % count]
        area_acc += pt_a[0] * pt_b[1] - pt_b[0] * pt_a[1]
    return 0.5 * area_acc


def _point_in_triangle_2d(
    pt: tuple[float, float],
    tri_a: tuple[float, float],
    tri_b: tuple[float, float],
    tri_c: tuple[float, float],
) -> bool:
    """Return True when point lies inside or on edge of triangle ABC."""
    dx_ab = tri_b[0] - tri_a[0]
    dy_ab = tri_b[1] - tri_a[1]
    dx_bc = tri_c[0] - tri_b[0]
    dy_bc = tri_c[1] - tri_b[1]
    dx_ca = tri_a[0] - tri_c[0]
    dy_ca = tri_a[1] - tri_c[1]
    cross1 = dx_ab * (pt[1] - tri_a[1]) - dy_ab * (pt[0] - tri_a[0])
    cross2 = dx_bc * (pt[1] - tri_b[1]) - dy_bc * (pt[0] - tri_b[0])
    cross3 = dx_ca * (pt[1] - tri_c[1]) - dy_ca * (pt[0] - tri_c[0])
    tol = -1e-10
    return cross1 >= tol and cross2 >= tol and cross3 >= tol


def ear_clip_triangulate(
    poly_xy: Sequence[tuple[float, float]],
) -> tuple[list[tuple[float, float]], list[tuple[int, int, int]]]:
    """Triangulate a simple 2D polygon in CCW winding via ear clipping."""
    pts = [(float(pair[0]), float(pair[1])) for pair in poly_xy]
    if _polygon_signed_area_2d(pts) < 0.0:
        pts.reverse()
    count = len(pts)
    if count < 3:
        raise ValueError("Polygon requires at least 3 vertices")
    remaining = list(range(count))
    triangles: list[tuple[int, int, int]] = []
    guard = 0
    max_iters = count * count + 10
    while len(remaining) > 3:
        guard += 1
        if guard > max_iters:
            raise ValueError("Ear clipping failed on self-intersecting polygon")
        found_ear = False
        rem_len = len(remaining)
        for pos in range(rem_len):
            idx_prev = remaining[(pos - 1) % rem_len]
            idx_curr = remaining[pos]
            idx_next = remaining[(pos + 1) % rem_len]
            pt_prev = pts[idx_prev]
            pt_curr = pts[idx_curr]
            pt_next = pts[idx_next]
            dx_pc = pt_curr[0] - pt_prev[0]
            dy_pc = pt_curr[1] - pt_prev[1]
            dx_pn = pt_next[0] - pt_prev[0]
            dy_pn = pt_next[1] - pt_prev[1]
            cross_val = dx_pc * dy_pn - dy_pc * dx_pn
            if cross_val <= 1e-11:
                continue
            blocked = False
            for test_idx in remaining:
                if test_idx in (idx_prev, idx_curr, idx_next):
                    continue
                if _point_in_triangle_2d(pts[test_idx], pt_prev, pt_curr, pt_next):
                    blocked = True
                    break
            if not blocked:
                triangles.append((idx_prev, idx_curr, idx_next))
                del remaining[pos]
                found_ear = True
                break
        if not found_ear:
            raise ValueError("No valid ear found in polygon triangulation")
    triangles.append((remaining[0], remaining[1], remaining[2]))
    return (pts, triangles)


def make_box(
    width_mm: float,
    depth_mm: float,
    height_mm: float,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    centered_xy: bool = False,
    material_id: int = MAT_CHASSIS_CHARCOAL,
    name: str = "box",
) -> SolidMesh:
    """Create a closed axis-aligned rectangular prism."""
    ox_mm, oy_mm, oz_mm = origin
    if centered_xy:
        x0_mm = ox_mm - 0.5 * width_mm
        x1_mm = ox_mm + 0.5 * width_mm
        y0_mm = oy_mm - 0.5 * depth_mm
        y1_mm = oy_mm + 0.5 * depth_mm
    else:
        x0_mm = ox_mm
        x1_mm = ox_mm + width_mm
        y0_mm = oy_mm
        y1_mm = oy_mm + depth_mm
    z0_mm = oz_mm
    z1_mm = oz_mm + height_mm
    verts = np.array(
        [
            [x0_mm, y0_mm, z0_mm],
            [x1_mm, y0_mm, z0_mm],
            [x1_mm, y1_mm, z0_mm],
            [x0_mm, y1_mm, z0_mm],
            [x0_mm, y0_mm, z1_mm],
            [x1_mm, y0_mm, z1_mm],
            [x1_mm, y1_mm, z1_mm],
            [x0_mm, y1_mm, z1_mm],
        ],
        dtype=np.float64,
    )
    faces = np.array(
        [
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ],
        dtype=np.int64,
    )
    return SolidMesh(verts, faces, name=name).with_material(material_id)


def make_prism(
    polygon_xy: Sequence[tuple[float, float]],
    z_min_mm: float,
    z_max_mm: float,
    material_id: int = MAT_CHASSIS_CHARCOAL,
    name: str = "prism",
) -> SolidMesh:
    """Extrude a simple 2D polygon along Z into a watertight 2-manifold solid."""
    pts, cap_tris = ear_clip_triangulate(polygon_xy)
    count = len(pts)
    bot_verts = [[pt[0], pt[1], z_min_mm] for pt in pts]
    top_verts = [[pt[0], pt[1], z_max_mm] for pt in pts]
    verts = np.array(bot_verts + top_verts, dtype=np.float64)
    face_list: list[list[int]] = []
    for tri in cap_tris:
        face_list.append([tri[0], tri[2], tri[1]])
    for tri in cap_tris:
        face_list.append([count + tri[0], count + tri[1], count + tri[2]])
    for idx in range(count):
        nxt = (idx + 1) % count
        face_list.append([idx, nxt, count + nxt])
        face_list.append([idx, count + nxt, count + idx])
    return SolidMesh(verts, np.array(face_list, dtype=np.int64), name=name).with_material(
        material_id
    )


def _chamfer_rect_points(
    x0_mm: float,
    y0_mm: float,
    x1_mm: float,
    y1_mm: float,
    chamfer_mm: float,
) -> list[tuple[float, float]]:
    """Return CCW vertices of a rectangle with optional 45-degree corner chamfers."""
    if chamfer_mm <= 1e-6:
        return [(x0_mm, y0_mm), (x1_mm, y0_mm), (x1_mm, y1_mm), (x0_mm, y1_mm)]
    ch_mm = min(chamfer_mm, 0.35 * min(x1_mm - x0_mm, y1_mm - y0_mm))
    return [
        (x0_mm + ch_mm, y0_mm),
        (x1_mm - ch_mm, y0_mm),
        (x1_mm, y0_mm + ch_mm),
        (x1_mm, y1_mm - ch_mm),
        (x1_mm - ch_mm, y1_mm),
        (x0_mm + ch_mm, y1_mm),
        (x0_mm, y1_mm - ch_mm),
        (x0_mm, y0_mm + ch_mm),
    ]


def make_hollow_shell_box(
    outer_w_mm: float,
    outer_d_mm: float,
    outer_h_mm: float,
    wall_mm: float,
    floor_mm: float | None = None,
    corner_chamfer_mm: float = 0.0,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    material_id: int = MAT_CHASSIS_CHARCOAL,
    name: str = "hollow_shell_box",
) -> SolidMesh:
    """Build an open-top hollow enclosure shell with stitched annular rim."""
    floor_t = wall_mm if floor_mm is None else floor_mm
    ox_mm, oy_mm, oz_mm = origin
    ox_max = ox_mm + outer_w_mm
    oy_max = oy_mm + outer_d_mm
    outer_xy = _chamfer_rect_points(ox_mm, oy_mm, ox_max, oy_max, corner_chamfer_mm)
    inner_chamfer = max(0.0, corner_chamfer_mm - wall_mm * 0.4142) if corner_chamfer_mm > 0.0 else 0.0
    inner_xy = _chamfer_rect_points(
        ox_mm + wall_mm,
        oy_mm + wall_mm,
        ox_mm + outer_w_mm - wall_mm,
        oy_mm + outer_d_mm - wall_mm,
        inner_chamfer,
    )
    outer_pts, outer_tris = ear_clip_triangulate(outer_xy)
    inner_pts, inner_tris = ear_clip_triangulate(inner_xy)
    ring_len = len(outer_pts)
    z_bot = oz_mm
    z_top = oz_mm + outer_h_mm
    z_floor = oz_mm + floor_t
    # Rings: 0=outer_bot, 1=outer_top, 2=inner_top, 3=inner_floor.
    verts_list: list[list[float]] = []
    for pt in outer_pts:
        verts_list.append([pt[0], pt[1], z_bot])
    for pt in outer_pts:
        verts_list.append([pt[0], pt[1], z_top])
    for pt in inner_pts:
        verts_list.append([pt[0], pt[1], z_top])
    for pt in inner_pts:
        verts_list.append([pt[0], pt[1], z_floor])
    faces: list[list[int]] = []
    for tri in outer_tris:
        faces.append([tri[0], tri[2], tri[1]])
    for tri in inner_tris:
        faces.append([3 * ring_len + tri[0], 3 * ring_len + tri[1], 3 * ring_len + tri[2]])
    for idx in range(ring_len):
        nxt = (idx + 1) % ring_len
        # Outer vertical wall.
        faces.append([idx, nxt, ring_len + nxt])
        faces.append([idx, ring_len + nxt, ring_len + idx])
        # Continuous top annular rim bridging outer_top to inner_top.
        o0 = ring_len + idx
        o1 = ring_len + nxt
        i0 = 2 * ring_len + idx
        i1 = 2 * ring_len + nxt
        faces.append([o0, o1, i1])
        faces.append([o0, i1, i0])
        # Inner cavity wall facing inward.
        f0 = 3 * ring_len + idx
        f1 = 3 * ring_len + nxt
        faces.append([i0, i1, f1])
        faces.append([i0, f1, f0])
    return SolidMesh(
        np.array(verts_list, dtype=np.float64),
        np.array(faces, dtype=np.int64),
        name=name,
    ).with_material(material_id)


def make_frustum(
    radius_bottom_mm: float,
    radius_top_mm: float,
    height_mm: float,
    segments: int = 32,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    centered_xy: bool = True,
    material_id: int = MAT_ALUMINUM_RAW,
    name: str = "frustum",
) -> SolidMesh:
    """Create a closed circular frustum, cylinder, or cone along +Z."""
    ox_mm, oy_mm, oz_mm = origin
    if not centered_xy:
        ox_mm += max(radius_bottom_mm, radius_top_mm)
        oy_mm += max(radius_bottom_mm, radius_top_mm)
    angles = np.linspace(0.0, 2.0 * math.pi, segments, endpoint=False)
    cos_vals = np.cos(angles)
    sin_vals = np.sin(angles)
    verts_list: list[list[float]] = []
    # Bottom ring: indices 0..segments-1, bottom center: segments.
    for seg_idx in range(segments):
        verts_list.append(
            [
                ox_mm + radius_bottom_mm * cos_vals[seg_idx],
                oy_mm + radius_bottom_mm * sin_vals[seg_idx],
                oz_mm,
            ]
        )
    bot_center_idx = len(verts_list)
    verts_list.append([ox_mm, oy_mm, oz_mm])
    faces: list[list[int]] = []
    for seg_idx in range(segments):
        nxt = (seg_idx + 1) % segments
        faces.append([bot_center_idx, nxt, seg_idx])
    if radius_top_mm > 1e-6:
        top_start = len(verts_list)
        for seg_idx in range(segments):
            verts_list.append(
                [
                    ox_mm + radius_top_mm * cos_vals[seg_idx],
                    oy_mm + radius_top_mm * sin_vals[seg_idx],
                    oz_mm + height_mm,
                ]
            )
        top_center_idx = len(verts_list)
        verts_list.append([ox_mm, oy_mm, oz_mm + height_mm])
        for seg_idx in range(segments):
            nxt = (seg_idx + 1) % segments
            faces.append([top_center_idx, top_start + seg_idx, top_start + nxt])
            faces.append([seg_idx, nxt, top_start + nxt])
            faces.append([seg_idx, top_start + nxt, top_start + seg_idx])
    else:
        apex_idx = len(verts_list)
        verts_list.append([ox_mm, oy_mm, oz_mm + height_mm])
        for seg_idx in range(segments):
            nxt = (seg_idx + 1) % segments
            faces.append([seg_idx, nxt, apex_idx])
    return SolidMesh(
        np.array(verts_list, dtype=np.float64),
        np.array(faces, dtype=np.int64),
        name=name,
    ).with_material(material_id)


def make_cylinder(
    radius_mm: float,
    height_mm: float,
    segments: int = 32,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    centered_xy: bool = True,
    material_id: int = MAT_ALUMINUM_RAW,
    name: str = "cylinder",
) -> SolidMesh:
    """Create a closed circular cylinder along +Z."""
    return make_frustum(
        radius_mm,
        radius_mm,
        height_mm,
        segments=segments,
        origin=origin,
        centered_xy=centered_xy,
        material_id=material_id,
        name=name,
    )


def make_tube(
    outer_radius_mm: float,
    inner_radius_mm: float,
    height_mm: float,
    segments: int = 32,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    centered_xy: bool = True,
    material_id: int = MAT_ALUMINUM_RAW,
    name: str = "tube",
) -> SolidMesh:
    """Create a closed annular hollow cylinder along +Z."""
    ox_mm, oy_mm, oz_mm = origin
    if not centered_xy:
        ox_mm += outer_radius_mm
        oy_mm += outer_radius_mm
    angles = np.linspace(0.0, 2.0 * math.pi, segments, endpoint=False)
    cos_vals = np.cos(angles)
    sin_vals = np.sin(angles)
    verts: list[list[float]] = []
    # Rings: 0=outer_bot, 1=outer_top, 2=inner_top, 3=inner_bot.
    for z_val, rad in (
        (oz_mm, outer_radius_mm),
        (oz_mm + height_mm, outer_radius_mm),
        (oz_mm + height_mm, inner_radius_mm),
        (oz_mm, inner_radius_mm),
    ):
        for seg_idx in range(segments):
            verts.append(
                [ox_mm + rad * cos_vals[seg_idx], oy_mm + rad * sin_vals[seg_idx], z_val]
            )
    faces: list[list[int]] = []
    for ring_idx in range(4):
        next_ring = (ring_idx + 1) % 4
        base_a = ring_idx * segments
        base_b = next_ring * segments
        for seg_idx in range(segments):
            nxt = (seg_idx + 1) % segments
            faces.append([base_a + seg_idx, base_a + nxt, base_b + nxt])
            faces.append([base_a + seg_idx, base_b + nxt, base_b + seg_idx])
    return SolidMesh(
        np.array(verts, dtype=np.float64),
        np.array(faces, dtype=np.int64),
        name=name,
    ).with_material(material_id)


def make_knurled_knob(
    outer_radius_mm: float,
    height_mm: float,
    bore_radius_mm: float = 3.15,
    bore_depth_mm: float = 8.0,
    knurl_count: int = 24,
    knurl_depth_mm: float = 0.65,
    chamfer_mm: float = 1.2,
    material_id: int = MAT_CHASSIS_CHARCOAL,
    name: str = "knurled_knob",
) -> SolidMesh:
    """Create a watertight knurled rotary VFO knob with bottom shaft bore."""
    ring_count = 2 * knurl_count
    angles = np.linspace(0.0, 2.0 * math.pi, ring_count, endpoint=False)
    cos_vals = np.cos(angles)
    sin_vals = np.sin(angles)
    knurl_r = np.array(
        [
            outer_radius_mm if idx % 2 == 0 else outer_radius_mm - knurl_depth_mm
            for idx in range(ring_count)
        ],
        dtype=np.float64,
    )
    skirt_h = min(2.2, 0.2 * height_mm)
    bevel_r = outer_radius_mm - knurl_depth_mm - chamfer_mm
    top_center_r = max(1.0, bevel_r * 0.45)
    # Profile loops from bore center out around bottom, wall, bevel, to top cap.
    rings: list[tuple[np.ndarray, float]] = [
        (np.full(ring_count, bore_radius_mm), bore_depth_mm),
        (np.full(ring_count, bore_radius_mm), 0.0),
        (np.full(ring_count, outer_radius_mm), 0.0),
        (np.full(ring_count, outer_radius_mm), skirt_h),
        (knurl_r, skirt_h + 0.5),
        (knurl_r, height_mm - chamfer_mm),
        (np.full(ring_count, bevel_r), height_mm),
        (np.full(ring_count, top_center_r), height_mm - 0.5),
    ]
    verts: list[list[float]] = []
    for radii, z_val in rings:
        for seg_idx in range(ring_count):
            verts.append(
                [radii[seg_idx] * cos_vals[seg_idx], radii[seg_idx] * sin_vals[seg_idx], z_val]
            )
    bore_cap_idx = len(verts)
    verts.append([0.0, 0.0, bore_depth_mm])
    top_cap_idx = len(verts)
    verts.append([0.0, 0.0, height_mm - 0.5])
    faces: list[list[int]] = []
    # Cap bore ceiling (facing -Z into bore).
    for seg_idx in range(ring_count):
        nxt = (seg_idx + 1) % ring_count
        faces.append([bore_cap_idx, nxt, seg_idx])
    # Stitch consecutive profile rings.
    for r_idx in range(len(rings) - 1):
        base_a = r_idx * ring_count
        base_b = (r_idx + 1) * ring_count
        for seg_idx in range(ring_count):
            nxt = (seg_idx + 1) % ring_count
            faces.append([base_a + seg_idx, base_a + nxt, base_b + nxt])
            faces.append([base_a + seg_idx, base_b + nxt, base_b + seg_idx])
    # Cap dished top center (facing +Z).
    last_base = (len(rings) - 1) * ring_count
    for seg_idx in range(ring_count):
        nxt = (seg_idx + 1) % ring_count
        faces.append([top_cap_idx, last_base + seg_idx, last_base + nxt])
    return SolidMesh(
        np.array(verts, dtype=np.float64),
        np.array(faces, dtype=np.int64),
        name=name,
    ).with_material(material_id)


def make_dovetail_rail(
    length_mm: float,
    root_width_mm: float,
    height_mm: float,
    flare_angle_deg: float = 45.0,
    base_plate_thickness_mm: float = 0.0,
    material_id: int = MAT_CHASSIS_CHARCOAL,
    name: str = "dovetail_rail",
) -> SolidMesh:
    """Create a 45-degree trapezoidal dovetail rail centered in X."""
    flare_dx = height_mm * math.tan(math.radians(flare_angle_deg))
    half_root = 0.5 * root_width_mm
    half_crest = half_root + flare_dx
    if base_plate_thickness_mm > 0.0:
        half_plate = half_crest + 6.0
        poly_xz = [
            (-half_plate, 0.0),
            (half_plate, 0.0),
            (half_plate, base_plate_thickness_mm),
            (half_root, base_plate_thickness_mm),
            (half_crest, base_plate_thickness_mm + height_mm),
            (-half_crest, base_plate_thickness_mm + height_mm),
            (-half_root, base_plate_thickness_mm),
            (-half_plate, base_plate_thickness_mm),
        ]
    else:
        poly_xz = [
            (-half_root, 0.0),
            (half_root, 0.0),
            (half_crest, height_mm),
            (-half_crest, height_mm),
        ]
    mesh_xy = make_prism(poly_xz, 0.0, length_mm, material_id=material_id, name=name)
    # Rotate XZ prism extruded along +Z into XY rail extruded along +Y.
    return mesh_xy.rotated_x(90.0).translated(0.0, length_mm, 0.0)


def make_l_bracket(
    width_mm: float,
    leg_a_mm: float,
    leg_b_mm: float,
    thickness_mm: float,
    gusset_mm: float = 0.0,
    material_id: int = MAT_ALUMINUM_RAW,
    name: str = "l_bracket",
) -> SolidMesh:
    """Create an L-shaped structural bracket with optional corner gusset."""
    poly_xz: list[tuple[float, float]] = [
        (0.0, 0.0),
        (leg_a_mm, 0.0),
        (leg_a_mm, thickness_mm),
    ]
    if gusset_mm > 0.0:
        poly_xz.append((thickness_mm + gusset_mm, thickness_mm))
        poly_xz.append((thickness_mm, thickness_mm + gusset_mm))
    else:
        poly_xz.append((thickness_mm, thickness_mm))
    poly_xz.extend([(thickness_mm, leg_b_mm), (0.0, leg_b_mm)])
    prism = make_prism(poly_xz, 0.0, width_mm, material_id=material_id, name=name)
    return prism.rotated_x(90.0).translated(0.0, width_mm, 0.0)


@dataclass(frozen=True)
class _GridBoreSpec:
    """Internal cylindrical bore descriptor bound to a rectilinear grid."""

    axis: str
    center_a: float
    center_b: float
    radius_mm: float
    span_min: float
    span_max: float
    pad_half_mm: float


@dataclass(frozen=True)
class _DovetailPatchSpec:
    """Internal extruded male dovetail patch bound to Z=0 or Z=max face."""

    x0_mm: float
    x1_mm: float
    y0_mm: float
    y1_mm: float
    z_face_mm: float
    direction_z: float
    flare_dx_mm: float
    height_mm: float


@dataclass(frozen=True)
class _DovetailSlotSpec:
    """Internal female trapezoidal dovetail channel opening on Y=0 and Z=0."""

    x_mid_mm: float
    open_width_mm: float
    depth_mm: float
    flare_dx_mm: float
    y_start_mm: float
    y_stop_mm: float
    z_face_mm: float


class RectilinearManifoldBuilder:
    """Constructs unified 1-shell watertight enclosures with bores and cutouts."""

    def __init__(self, material_id: int = MAT_CHASSIS_CHARCOAL, name: str = "grid") -> None:
        self._ops: list[tuple[bool, float, float, float, float, float, float]] = []
        self._bores: list[_GridBoreSpec] = []
        self._dovetails: list[_DovetailPatchSpec] = []
        self._dovetail_slots: list[_DovetailSlotSpec] = []
        self._material_id = material_id
        self._name = name

    def fill_box(
        self,
        x0_mm: float,
        x1_mm: float,
        y0_mm: float,
        y1_mm: float,
        z0_mm: float,
        z1_mm: float,
    ) -> None:
        """Add a solid rectangular volume."""
        self._ops.append((True, x0_mm, x1_mm, y0_mm, y1_mm, z0_mm, z1_mm))

    def carve_box(
        self,
        x0_mm: float,
        x1_mm: float,
        y0_mm: float,
        y1_mm: float,
        z0_mm: float,
        z1_mm: float,
    ) -> None:
        """Remove a rectangular cutout or cavity."""
        self._ops.append((False, x0_mm, x1_mm, y0_mm, y1_mm, z0_mm, z1_mm))

    def add_z_bore(
        self,
        cx_mm: float,
        cy_mm: float,
        radius_mm: float,
        z0_mm: float,
        z1_mm: float,
        pad_half_mm: float | None = None,
    ) -> None:
        """Register a smooth circular Z-axis bore stitched directly into the grid."""
        pad = radius_mm * 1.35 if pad_half_mm is None else pad_half_mm
        self._bores.append(_GridBoreSpec("z", cx_mm, cy_mm, radius_mm, z0_mm, z1_mm, pad))

    def add_x_bore(
        self,
        cy_mm: float,
        cz_mm: float,
        radius_mm: float,
        x0_mm: float,
        x1_mm: float,
        pad_half_mm: float | None = None,
    ) -> None:
        """Register a smooth circular X-axis bore stitched directly into the grid."""
        pad = radius_mm * 1.35 if pad_half_mm is None else pad_half_mm
        self._bores.append(_GridBoreSpec("x", cy_mm, cz_mm, radius_mm, x0_mm, x1_mm, pad))

    def add_y_bore(
        self,
        cx_mm: float,
        cz_mm: float,
        radius_mm: float,
        y0_mm: float,
        y1_mm: float,
        pad_half_mm: float | None = None,
    ) -> None:
        """Register a smooth circular Y-axis bore stitched directly into the grid."""
        pad = radius_mm * 1.35 if pad_half_mm is None else pad_half_mm
        self._bores.append(_GridBoreSpec("y", cz_mm, cx_mm, radius_mm, y0_mm, y1_mm, pad))

    def add_dovetail_patch(
        self,
        x0_mm: float,
        x1_mm: float,
        y0_mm: float,
        y1_mm: float,
        z_face_mm: float,
        direction_z: float,
        height_mm: float,
        flare_angle_deg: float = 45.0,
    ) -> None:
        """Extrude a seamless trapezoidal dovetail rail from an exterior Z patch."""
        flare_dx = height_mm * math.tan(math.radians(flare_angle_deg))
        self._dovetails.append(
            _DovetailPatchSpec(
                x0_mm, x1_mm, y0_mm, y1_mm, z_face_mm, direction_z, flare_dx, height_mm
            )
        )

    def add_dovetail_slot_y(
        self,
        x_mid_mm: float,
        open_width_mm: float,
        depth_mm: float,
        y_start_mm: float,
        y_stop_mm: float,
        z_face_mm: float = 0.0,
        flare_angle_deg: float = 45.0,
    ) -> None:
        """Carve a female trapezoidal dovetail channel opening at Y=y_start, Z=z_face."""
        flare_dx = depth_mm * math.tan(math.radians(flare_angle_deg))
        self._dovetail_slots.append(
            _DovetailSlotSpec(
                x_mid_mm, open_width_mm, depth_mm, flare_dx, y_start_mm, y_stop_mm, z_face_mm
            )
        )

    @staticmethod
    def _unique_sorted(coords: list[float]) -> np.ndarray:
        """Deduplicate floating coordinates while keeping >= 0.05 mm steps."""
        ordered = sorted(coords)
        cleaned: list[float] = []
        for coord_mm in ordered:
            if not cleaned or abs(coord_mm - cleaned[-1]) > _GRID_SNAP_MM:
                cleaned.append(round(coord_mm, 5))
        return np.array(cleaned, dtype=np.float64)

    @staticmethod
    def _index_of(axis_vals: np.ndarray, target: float) -> int:
        """Find exact grid plane index for a coordinate."""
        diffs = np.abs(axis_vals - target)
        idx = int(np.argmin(diffs))
        if diffs[idx] > 1e-3:
            raise ValueError(f"Coordinate {target} missing from grid planes")
        return idx

    def _collect_axes(self) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """Collect all unique X, Y, Z grid coordinates from ops and bores."""
        xs: list[float] = []
        ys: list[float] = []
        zs: list[float] = []
        for _, x0, x1, y0, y1, z0, z1 in self._ops:
            xs.extend([x0, x1])
            ys.extend([y0, y1])
            zs.extend([z0, z1])
        for bore in self._bores:
            a_pts = [
                bore.center_a - bore.pad_half_mm,
                bore.center_a - 0.5 * bore.pad_half_mm,
                bore.center_a,
                bore.center_a + 0.5 * bore.pad_half_mm,
                bore.center_a + bore.pad_half_mm,
            ]
            b_pts = [
                bore.center_b - bore.pad_half_mm,
                bore.center_b - 0.5 * bore.pad_half_mm,
                bore.center_b,
                bore.center_b + 0.5 * bore.pad_half_mm,
                bore.center_b + bore.pad_half_mm,
            ]
            if bore.axis == "z":
                xs.extend(a_pts)
                ys.extend(b_pts)
                zs.extend([bore.span_min, bore.span_max])
            elif bore.axis == "x":
                ys.extend(a_pts)
                zs.extend(b_pts)
                xs.extend([bore.span_min, bore.span_max])
            else:
                zs.extend(a_pts)
                xs.extend(b_pts)
                ys.extend([bore.span_min, bore.span_max])
        for patch in self._dovetails:
            xs.extend([patch.x0_mm, patch.x1_mm])
            ys.extend([patch.y0_mm, patch.y1_mm])
            zs.append(patch.z_face_mm)
        for slot in self._dovetail_slots:
            half_open = 0.5 * slot.open_width_mm
            half_base = half_open + slot.flare_dx_mm
            xs.extend(
                [
                    slot.x_mid_mm - half_base,
                    slot.x_mid_mm - half_open,
                    slot.x_mid_mm + half_open,
                    slot.x_mid_mm + half_base,
                ]
            )
            ys.extend([slot.y_start_mm, slot.y_stop_mm])
            zs.extend([slot.z_face_mm, slot.z_face_mm + slot.depth_mm])
        return (
            self._unique_sorted(xs),
            self._unique_sorted(ys),
            self._unique_sorted(zs),
        )

    @staticmethod
    def _validate_grid_manifold(occ: np.ndarray) -> None:
        """Reject diagonal edge-only or vertex-only checkerboard pinches."""
        nx, ny, nz = occ.shape
        padded = np.zeros((nx + 2, ny + 2, nz + 2), dtype=bool)
        padded[1:-1, 1:-1, 1:-1] = occ
        # Check 4-voxel edge neighborhoods along X, Y, Z axes.
        for iy in range(1, ny + 2):
            for iz in range(1, nz + 2):
                cell_a = padded[1:-1, iy - 1, iz - 1]
                cell_b = padded[1:-1, iy, iz - 1]
                cell_c = padded[1:-1, iy, iz]
                cell_d = padded[1:-1, iy - 1, iz]
                if np.any(
                    (cell_a & (~cell_b) & cell_c & (~cell_d))
                    | ((~cell_a) & cell_b & (~cell_c) & cell_d)
                ):
                    raise ValueError("Non-manifold X-edge pinch in rectilinear grid")
        for ix in range(1, nx + 2):
            for iz in range(1, nz + 2):
                cell_a = padded[ix - 1, 1:-1, iz - 1]
                cell_b = padded[ix, 1:-1, iz - 1]
                cell_c = padded[ix, 1:-1, iz]
                cell_d = padded[ix - 1, 1:-1, iz]
                if np.any(
                    (cell_a & (~cell_b) & cell_c & (~cell_d))
                    | ((~cell_a) & cell_b & (~cell_c) & cell_d)
                ):
                    raise ValueError("Non-manifold Y-edge pinch in rectilinear grid")
        for ix in range(1, nx + 2):
            for iy in range(1, ny + 2):
                cell_a = padded[ix - 1, iy - 1, 1:-1]
                cell_b = padded[ix, iy - 1, 1:-1]
                cell_c = padded[ix, iy, 1:-1]
                cell_d = padded[ix - 1, iy, 1:-1]
                if np.any(
                    (cell_a & (~cell_b) & cell_c & (~cell_d))
                    | ((~cell_a) & cell_b & (~cell_c) & cell_d)
                ):
                    raise ValueError("Non-manifold Z-edge pinch in rectilinear grid")

    def build(self) -> SolidMesh:
        """Extract unified outward-wound closed 2-manifold triangle mesh."""
        xs, ys, zs = self._collect_axes()
        nx = len(xs) - 1
        ny = len(ys) - 1
        nz = len(zs) - 1
        occ = np.zeros((nx, ny, nz), dtype=bool)
        for is_fill, x0, x1, y0, y1, z0, z1 in self._ops:
            ix0, ix1 = self._index_of(xs, x0), self._index_of(xs, x1)
            iy0, iy1 = self._index_of(ys, y0), self._index_of(ys, y1)
            iz0, iz1 = self._index_of(zs, z0), self._index_of(zs, z1)
            occ[ix0:ix1, iy0:iy1, iz0:iz1] = is_fill
        self._validate_grid_manifold(occ)

        # Build vertex table anchored by grid corners, appending circular bore points.
        vert_coords: list[list[float]] = []
        grid_vid = np.full((len(xs), len(ys), len(zs)), -1, dtype=np.int64)

        def get_grid_vid(ix: int, iy: int, iz: int) -> int:
            existing = int(grid_vid[ix, iy, iz])
            if existing >= 0:
                return existing
            new_id = len(vert_coords)
            vert_coords.append([float(xs[ix]), float(ys[iy]), float(zs[iz])])
            grid_vid[ix, iy, iz] = new_id
            return new_id

        def add_free_vert(px: float, py: float, pz: float) -> int:
            new_id = len(vert_coords)
            vert_coords.append([float(px), float(py), float(pz)])
            return new_id

        # Track suppressed rectangular cap patches replaced by bores or dovetails.
        suppressed_x_lo: set[tuple[int, int, int]] = set()
        suppressed_x_hi: set[tuple[int, int, int]] = set()
        suppressed_y_lo: set[tuple[int, int, int]] = set()
        suppressed_y_hi: set[tuple[int, int, int]] = set()
        suppressed_z_lo: set[tuple[int, int, int]] = set()
        suppressed_z_hi: set[tuple[int, int, int]] = set()

        faces: list[list[int]] = []

        def emit_quad(v0: int, v1: int, v2: int, v3: int) -> None:
            faces.append([v0, v1, v2])
            faces.append([v0, v2, v3])

        # Process bores first so suppressed caps are recorded before standard grid faces.
        for bore in self._bores:
            self._emit_bore(
                bore,
                xs,
                ys,
                zs,
                occ,
                get_grid_vid,
                add_free_vert,
                emit_quad,
                faces,
                suppressed_x_lo,
                suppressed_x_hi,
                suppressed_y_lo,
                suppressed_y_hi,
                suppressed_z_lo,
                suppressed_z_hi,
            )

        # Process extruded male dovetail rail patches on exterior Z faces.
        for patch in self._dovetails:
            self._emit_dovetail_patch(
                patch,
                xs,
                ys,
                zs,
                occ,
                get_grid_vid,
                add_free_vert,
                emit_quad,
                faces,
                suppressed_z_lo,
                suppressed_z_hi,
            )

        # Process female dovetail slots opening on bottom Z and entry Y=0 faces.
        for slot in self._dovetail_slots:
            self._emit_dovetail_slot(
                slot,
                xs,
                ys,
                zs,
                get_grid_vid,
                add_free_vert,
                emit_quad,
                faces,
                suppressed_y_lo,
                suppressed_z_lo,
            )

        # Emit standard exposed boundary faces across the 3D occupancy grid.
        for ix in range(nx):
            for iy in range(ny):
                for iz in range(nz):
                    if not occ[ix, iy, iz]:
                        continue
                    if (ix == 0 or not occ[ix - 1, iy, iz]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_x_lo:
                        emit_quad(
                            get_grid_vid(ix, iy, iz),
                            get_grid_vid(ix, iy, iz + 1),
                            get_grid_vid(ix, iy + 1, iz + 1),
                            get_grid_vid(ix, iy + 1, iz),
                        )
                    if (ix == nx - 1 or not occ[ix + 1, iy, iz]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_x_hi:
                        emit_quad(
                            get_grid_vid(ix + 1, iy, iz),
                            get_grid_vid(ix + 1, iy + 1, iz),
                            get_grid_vid(ix + 1, iy + 1, iz + 1),
                            get_grid_vid(ix + 1, iy, iz + 1),
                        )
                    if (iy == 0 or not occ[ix, iy - 1, iz]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_y_lo:
                        emit_quad(
                            get_grid_vid(ix, iy, iz),
                            get_grid_vid(ix + 1, iy, iz),
                            get_grid_vid(ix + 1, iy, iz + 1),
                            get_grid_vid(ix, iy, iz + 1),
                        )
                    if (iy == ny - 1 or not occ[ix, iy + 1, iz]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_y_hi:
                        emit_quad(
                            get_grid_vid(ix, iy + 1, iz),
                            get_grid_vid(ix, iy + 1, iz + 1),
                            get_grid_vid(ix + 1, iy + 1, iz + 1),
                            get_grid_vid(ix + 1, iy + 1, iz),
                        )
                    if (iz == 0 or not occ[ix, iy, iz - 1]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_z_lo:
                        emit_quad(
                            get_grid_vid(ix, iy, iz),
                            get_grid_vid(ix, iy + 1, iz),
                            get_grid_vid(ix + 1, iy + 1, iz),
                            get_grid_vid(ix + 1, iy, iz),
                        )
                    if (iz == nz - 1 or not occ[ix, iy, iz + 1]) and (
                        ix,
                        iy,
                        iz,
                    ) not in suppressed_z_hi:
                        emit_quad(
                            get_grid_vid(ix, iy, iz + 1),
                            get_grid_vid(ix + 1, iy, iz + 1),
                            get_grid_vid(ix + 1, iy + 1, iz + 1),
                            get_grid_vid(ix, iy + 1, iz + 1),
                        )

        return SolidMesh(
            np.array(vert_coords, dtype=np.float64),
            np.array(faces, dtype=np.int64),
            name=self._name,
        ).with_material(self._material_id)

    def _emit_bore(
        self,
        bore: _GridBoreSpec,
        xs: np.ndarray,
        ys: np.ndarray,
        zs: np.ndarray,
        occ: np.ndarray,
        get_grid_vid: object,
        add_free_vert: object,
        emit_quad: object,
        faces: list[list[int]],
        suppressed_x_lo: set[tuple[int, int, int]],
        suppressed_x_hi: set[tuple[int, int, int]],
        suppressed_y_lo: set[tuple[int, int, int]],
        suppressed_y_hi: set[tuple[int, int, int]],
        suppressed_z_lo: set[tuple[int, int, int]],
        suppressed_z_hi: set[tuple[int, int, int]],
    ) -> None:
        """Stitch a smooth circular bore into a flat grid wall or boss."""
        if bore.axis == "z":
            u_arr, v_arr, w_arr = xs, ys, zs
            sup_lo, sup_hi = suppressed_z_lo, suppressed_z_hi
        elif bore.axis == "x":
            u_arr, v_arr, w_arr = ys, zs, xs
            sup_lo, sup_hi = suppressed_x_lo, suppressed_x_hi
        else:
            u_arr, v_arr, w_arr = zs, xs, ys
            sup_lo, sup_hi = suppressed_y_lo, suppressed_y_hi

        def map_xyz(u_val: float, v_val: float, w_val: float) -> tuple[float, float, float]:
            if bore.axis == "z":
                return (u_val, v_val, w_val)
            if bore.axis == "x":
                return (w_val, u_val, v_val)
            return (v_val, w_val, u_val)

        def map_ijk(
            iu_val: int | slice, iv_val: int | slice, iw_val: int | slice
        ) -> tuple[int | slice, int | slice, int | slice]:
            if bore.axis == "z":
                return (iu_val, iv_val, iw_val)
            if bore.axis == "x":
                return (iw_val, iu_val, iv_val)
            return (iv_val, iw_val, iu_val)

        iu0 = self._index_of(u_arr, bore.center_a - bore.pad_half_mm)
        iu1 = self._index_of(u_arr, bore.center_a + bore.pad_half_mm)
        iv0 = self._index_of(v_arr, bore.center_b - bore.pad_half_mm)
        iv1 = self._index_of(v_arr, bore.center_b + bore.pad_half_mm)
        iw0 = self._index_of(w_arr, bore.span_min)
        iw1 = self._index_of(w_arr, bore.span_max)
        nw = len(w_arr) - 1

        # Determine which ends of the bore column are exposed to air.
        open_lo = iw0 == 0 or not bool(np.any(occ[map_ijk(slice(iu0, iu1), slice(iv0, iv1), iw0 - 1)]))
        open_hi = iw1 == nw or not bool(np.any(occ[map_ijk(slice(iu0, iu1), slice(iv0, iv1), iw1)]))
        if not open_lo and not open_hi:
            raise ValueError("Circular bore must open onto at least one exposed surface")

        # Collect CCW perimeter grid indices (iu, iv) around [iu0..iu1] x [iv0..iv1].
        perim_uv: list[tuple[int, int]] = []
        for iu in range(iu0, iu1):
            perim_uv.append((iu, iv0))
        for iv in range(iv0, iv1):
            perim_uv.append((iu1, iv))
        for iu in range(iu1, iu0, -1):
            perim_uv.append((iu, iv1))
        for iv in range(iv1, iv0, -1):
            perim_uv.append((iu0, iv))

        ring_len = len(perim_uv)
        circle_uv: list[tuple[float, float]] = []
        for iu, iv in perim_uv:
            ang = math.atan2(v_arr[iv] - bore.center_b, u_arr[iu] - bore.center_a)
            circle_uv.append(
                (
                    bore.center_a + bore.radius_mm * math.cos(ang),
                    bore.center_b + bore.radius_mm * math.sin(ang),
                )
            )

        c_lo_vids = [
            add_free_vert(*map_xyz(cu, cv, w_arr[iw0])) for cu, cv in circle_uv
        ]
        c_hi_vids = [
            add_free_vert(*map_xyz(cu, cv, w_arr[iw1])) for cu, cv in circle_uv
        ]

        # Cylinder bore wall facing inward toward bore centerline.
        for idx in range(ring_len):
            nxt = (idx + 1) % ring_len
            emit_quad(c_hi_vids[idx], c_hi_vids[nxt], c_lo_vids[nxt], c_lo_vids[idx])

        # Handle hi end cap (either open annulus or blind floor cap).
        if open_hi:
            for iu in range(iu0, iu1):
                for iv in range(iv0, iv1):
                    sup_hi.add(map_ijk(iu, iv, iw1 - 1))
            p_hi_vids = [get_grid_vid(*map_ijk(iu, iv, iw1)) for iu, iv in perim_uv]
            for idx in range(ring_len):
                nxt = (idx + 1) % ring_len
                emit_quad(p_hi_vids[idx], p_hi_vids[nxt], c_hi_vids[nxt], c_hi_vids[idx])
        else:
            center_hi = add_free_vert(*map_xyz(bore.center_a, bore.center_b, w_arr[iw1]))
            for idx in range(ring_len):
                nxt = (idx + 1) % ring_len
                faces.append([center_hi, c_hi_vids[nxt], c_hi_vids[idx]])

        # Handle lo end cap (either open annulus or blind floor cap).
        if open_lo:
            for iu in range(iu0, iu1):
                for iv in range(iv0, iv1):
                    sup_lo.add(map_ijk(iu, iv, iw0))
            p_lo_vids = [get_grid_vid(*map_ijk(iu, iv, iw0)) for iu, iv in perim_uv]
            for idx in range(ring_len):
                nxt = (idx + 1) % ring_len
                emit_quad(c_lo_vids[idx], c_lo_vids[nxt], p_lo_vids[nxt], p_lo_vids[idx])
        else:
            center_lo = add_free_vert(*map_xyz(bore.center_a, bore.center_b, w_arr[iw0]))
            for idx in range(ring_len):
                nxt = (idx + 1) % ring_len
                faces.append([center_lo, c_lo_vids[idx], c_lo_vids[nxt]])

    def _emit_dovetail_patch(
        self,
        patch: _DovetailPatchSpec,
        xs: np.ndarray,
        ys: np.ndarray,
        zs: np.ndarray,
        occ: np.ndarray,
        get_grid_vid: object,
        add_free_vert: object,
        emit_quad: object,
        faces: list[list[int]],
        suppressed_z_lo: set[tuple[int, int, int]],
        suppressed_z_hi: set[tuple[int, int, int]],
    ) -> None:
        """Extrude a seamless male trapezoidal dovetail rail from a flat Z face."""
        ix0 = self._index_of(xs, patch.x0_mm)
        ix1 = self._index_of(xs, patch.x1_mm)
        iy0 = self._index_of(ys, patch.y0_mm)
        iy1 = self._index_of(ys, patch.y1_mm)
        iz = self._index_of(zs, patch.z_face_mm)
        is_neg_z = patch.direction_z < 0.0
        for ix in range(ix0, ix1):
            for iy in range(iy0, iy1):
                if is_neg_z:
                    suppressed_z_lo.add((ix, iy, iz))
                else:
                    suppressed_z_hi.add((ix, iy, iz - 1))

        # Collect CCW base perimeter vertices on the Z face.
        perim_xy: list[tuple[int, int]] = []
        for ix in range(ix0, ix1):
            perim_xy.append((ix, iy0))
        for iy in range(iy0, iy1):
            perim_xy.append((ix1, iy))
        for ix in range(ix1, ix0, -1):
            perim_xy.append((ix, iy1))
        for iy in range(iy1, iy0, -1):
            perim_xy.append((ix0, iy))

        z_crest = patch.z_face_mm + patch.direction_z * patch.height_mm
        x_mid = 0.5 * (patch.x0_mm + patch.x1_mm)
        x_span_half = 0.5 * (patch.x1_mm - patch.x0_mm)
        scale_x = (x_span_half + patch.flare_dx_mm) / x_span_half

        base_vids = [get_grid_vid(ix, iy, iz) for ix, iy in perim_xy]
        crest_pts: list[tuple[float, float]] = []
        for ix, iy in perim_xy:
            crest_x = x_mid + (float(xs[ix]) - x_mid) * scale_x
            crest_pts.append((crest_x, float(ys[iy])))
        crest_vids = [add_free_vert(px, py, z_crest) for px, py in crest_pts]

        ring_len = len(perim_xy)
        for idx in range(ring_len):
            nxt = (idx + 1) % ring_len
            if is_neg_z:
                emit_quad(base_vids[nxt], base_vids[idx], crest_vids[idx], crest_vids[nxt])
            else:
                emit_quad(base_vids[idx], base_vids[nxt], crest_vids[nxt], crest_vids[idx])

        # Cap the outer trapezoidal crest face.
        _, cap_tris = ear_clip_triangulate(crest_pts)
        for tri in cap_tris:
            if is_neg_z:
                faces.append([crest_vids[tri[0]], crest_vids[tri[2]], crest_vids[tri[1]]])
            else:
                faces.append([crest_vids[tri[0]], crest_vids[tri[1]], crest_vids[tri[2]]])

    def _emit_dovetail_slot(
        self,
        slot: _DovetailSlotSpec,
        xs: np.ndarray,
        ys: np.ndarray,
        zs: np.ndarray,
        get_grid_vid: object,
        add_free_vert: object,
        emit_quad: object,
        faces: list[list[int]],
        suppressed_y_lo: set[tuple[int, int, int]],
        suppressed_z_lo: set[tuple[int, int, int]],
    ) -> None:
        """Carve a female 45-degree dovetail channel on Z=0 open at Y=y_start."""
        half_open = 0.5 * slot.open_width_mm
        half_base = half_open + slot.flare_dx_mm
        ix_blo = self._index_of(xs, slot.x_mid_mm - half_base)
        ix_olo = self._index_of(xs, slot.x_mid_mm - half_open)
        ix_ohi = self._index_of(xs, slot.x_mid_mm + half_open)
        ix_bhi = self._index_of(xs, slot.x_mid_mm + half_base)
        iy_start = self._index_of(ys, slot.y_start_mm)
        iy_stop = self._index_of(ys, slot.y_stop_mm)
        iz_face = self._index_of(zs, slot.z_face_mm)
        iz_top = self._index_of(zs, slot.z_face_mm + slot.depth_mm)

        for ix in range(ix_olo, ix_ohi):
            for iy in range(iy_start, iy_stop):
                suppressed_z_lo.add((ix, iy, iz_face))
        for ix in range(ix_blo, ix_bhi):
            for iz in range(iz_face, iz_top):
                suppressed_y_lo.add((ix, iy_start, iz))

        # Build ceiling grid vertices across (ix_blo..ix_bhi, iy_start..iy_stop) at z_top.
        ceil_vids: dict[tuple[int, int], int] = {}
        for ix in range(ix_blo, ix_bhi + 1):
            ceil_vids[(ix, iy_start)] = get_grid_vid(ix, iy_start, iz_top)
            for iy in range(iy_start + 1, iy_stop + 1):
                ceil_vids[(ix, iy)] = add_free_vert(float(xs[ix]), float(ys[iy]), float(zs[iz_top]))

        # Front entry cheeks on Y=y_start bridging [ix_blo..ix_olo] and [ix_ohi..ix_bhi].
        left_wing_pts: list[tuple[float, float]] = []
        left_wing_vids: list[int] = []
        for ix in range(ix_blo, ix_olo + 1):
            left_wing_pts.append((float(xs[ix]), float(zs[iz_face])))
            left_wing_vids.append(get_grid_vid(ix, iy_start, iz_face))
        for iz in range(iz_top, iz_face, -1):
            left_wing_pts.append((float(xs[ix_blo]), float(zs[iz])))
            left_wing_vids.append(get_grid_vid(ix_blo, iy_start, iz))
        if _polygon_signed_area_2d(left_wing_pts) < 0.0:
            left_wing_pts.reverse()
            left_wing_vids.reverse()
        _, left_tris = ear_clip_triangulate(left_wing_pts)
        for tri in left_tris:
            faces.append([left_wing_vids[tri[0]], left_wing_vids[tri[1]], left_wing_vids[tri[2]]])

        right_wing_pts: list[tuple[float, float]] = []
        right_wing_vids: list[int] = []
        for ix in range(ix_ohi, ix_bhi + 1):
            right_wing_pts.append((float(xs[ix]), float(zs[iz_face])))
            right_wing_vids.append(get_grid_vid(ix, iy_start, iz_face))
        for iz in range(iz_face + 1, iz_top + 1):
            right_wing_pts.append((float(xs[ix_bhi]), float(zs[iz])))
            right_wing_vids.append(get_grid_vid(ix_bhi, iy_start, iz))
        if _polygon_signed_area_2d(right_wing_pts) < 0.0:
            right_wing_pts.reverse()
            right_wing_vids.reverse()
        _, right_tris = ear_clip_triangulate(right_wing_pts)
        for tri in right_tris:
            faces.append([right_wing_vids[tri[0]], right_wing_vids[tri[1]], right_wing_vids[tri[2]]])

        # Channel floor (at z_top facing -Z) and 45-deg side slopes along Y.
        for iy in range(iy_start, iy_stop):
            for ix in range(ix_blo, ix_bhi):
                emit_quad(
                    ceil_vids[(ix, iy)],
                    ceil_vids[(ix, iy + 1)],
                    ceil_vids[(ix + 1, iy + 1)],
                    ceil_vids[(ix + 1, iy)],
                )
            v_lo_a = get_grid_vid(ix_olo, iy, iz_face)
            v_lo_b = get_grid_vid(ix_olo, iy + 1, iz_face)
            emit_quad(v_lo_a, v_lo_b, ceil_vids[(ix_blo, iy + 1)], ceil_vids[(ix_blo, iy)])

            v_ro_a = get_grid_vid(ix_ohi, iy, iz_face)
            v_ro_b = get_grid_vid(ix_ohi, iy + 1, iz_face)
            emit_quad(ceil_vids[(ix_bhi, iy)], ceil_vids[(ix_bhi, iy + 1)], v_ro_b, v_ro_a)

        # Solid stop cap closing the back end of the dovetail channel at Y=y_stop.
        stop_pts: list[tuple[float, float]] = []
        stop_vids: list[int] = []
        for ix in range(ix_olo, ix_ohi + 1):
            stop_pts.append((float(xs[ix]), float(zs[iz_face])))
            stop_vids.append(get_grid_vid(ix, iy_stop, iz_face))
        for ix in range(ix_bhi, ix_blo - 1, -1):
            stop_pts.append((float(xs[ix]), float(zs[iz_top])))
            stop_vids.append(ceil_vids[(ix, iy_stop)])
        if _polygon_signed_area_2d(stop_pts) < 0.0:
            stop_pts.reverse()
            stop_vids.reverse()
        _, stop_tris = ear_clip_triangulate(stop_pts)
        for tri in stop_tris:
            faces.append([stop_vids[tri[0]], stop_vids[tri[1]], stop_vids[tri[2]]])


def make_finned_heatsink(
    base_w_mm: float,
    base_d_mm: float,
    base_h_mm: float,
    fin_count: int,
    fin_h_mm: float,
    fin_t_mm: float,
    origin: tuple[float, float, float] = (0.0, 0.0, 0.0),
    material_id: int = MAT_ALUMINUM_RAW,
    name: str = "finned_heatsink",
) -> SolidMesh:
    """Create a unified manifold extruded finned heatsink along X fins."""
    ox_mm, oy_mm, oz_mm = origin
    builder = RectilinearManifoldBuilder(material_id=material_id, name=name)
    builder.fill_box(ox_mm, ox_mm + base_w_mm, oy_mm, oy_mm + base_d_mm, oz_mm, oz_mm + base_h_mm)
    if fin_count >= 2:
        pitch_mm = (base_w_mm - fin_t_mm) / float(fin_count - 1)
        for fin_idx in range(fin_count):
            fx0 = ox_mm + fin_idx * pitch_mm
            fx1 = fx0 + fin_t_mm
            builder.fill_box(
                fx0,
                fx1,
                oy_mm,
                oy_mm + base_d_mm,
                oz_mm + base_h_mm,
                oz_mm + base_h_mm + fin_h_mm,
            )
    elif fin_count == 1:
        mid_x = ox_mm + 0.5 * base_w_mm
        builder.fill_box(
            mid_x - 0.5 * fin_t_mm,
            mid_x + 0.5 * fin_t_mm,
            oy_mm,
            oy_mm + base_d_mm,
            oz_mm + base_h_mm,
            oz_mm + base_h_mm + fin_h_mm,
        )
    return builder.build()


def write_binary_stl(
    mesh: SolidMesh,
    output_path: Path | str,
    header_text: str = "Open Universal Radio CERN-OHL-S-2.0 Binary STL",
) -> Path:
    """Serialize a SolidMesh to a standard binary STL file."""
    out_file = Path(output_path)
    out_file.parent.mkdir(parents=True, exist_ok=True)
    verts_f32 = mesh.vertices.astype(np.float32) + np.float32(0.0)
    tri_pts = verts_f32[mesh.faces]
    edge_a = tri_pts[:, 1] - tri_pts[:, 0]
    edge_b = tri_pts[:, 2] - tri_pts[:, 0]
    raw_normals = np.cross(edge_a.astype(np.float64), edge_b.astype(np.float64))
    norms = np.linalg.norm(raw_normals, axis=1, keepdims=True)
    safe_norms = np.where(norms > 1e-12, norms, 1.0)
    unit_normals = (raw_normals / safe_norms).astype(np.float32) + np.float32(0.0)

    tri_count = len(mesh.faces)
    record_dtype = np.dtype(
        [("normal", "<f4", 3), ("verts", "<f4", (3, 3)), ("attr", "<u2")]
    )
    records = np.empty(tri_count, dtype=record_dtype)
    records["normal"] = unit_normals
    records["verts"] = tri_pts
    records["attr"] = 0

    header_bytes = header_text.encode("ascii", errors="ignore")[:80].ljust(80, b" ")
    with out_file.open("wb") as handle:
        handle.write(header_bytes)
        handle.write(struct.pack("<I", tri_count))
        handle.write(records.tobytes())
    return out_file


def _count_non_manifold_vertices(
    unique_count: int,
    faces: np.ndarray,
    edge_to_faces: dict[tuple[int, int], list[int]],
) -> int:
    """Count vertices whose incident triangles do not form one closed fan."""
    vert_faces: list[list[int]] = [[] for _ in range(unique_count)]
    for face_idx, tri in enumerate(faces):
        vert_faces[int(tri[0])].append(face_idx)
        vert_faces[int(tri[1])].append(face_idx)
        vert_faces[int(tri[2])].append(face_idx)

    bad_verts = 0
    for vert_idx in range(unique_count):
        inc = vert_faces[vert_idx]
        if not inc:
            continue
        inc_set = set(inc)
        visited: set[int] = set()
        queue: deque[int] = deque([inc[0]])
        visited.add(inc[0])
        while queue:
            cur_f = queue.popleft()
            tri = faces[cur_f]
            for pos in range(3):
                v_a = int(tri[pos])
                v_b = int(tri[(pos + 1) % 3])
                if v_a != vert_idx and v_b != vert_idx:
                    continue
                edge_key = (v_a, v_b) if v_a < v_b else (v_b, v_a)
                for nbr_f in edge_to_faces.get(edge_key, ()):
                    if nbr_f in inc_set and nbr_f not in visited:
                        visited.add(nbr_f)
                        queue.append(nbr_f)
        if len(visited) != len(inc_set):
            bad_verts += 1
    return bad_verts


def verify_stl_manifold(stl_path: Path | str) -> ManifoldReport:
    """Verify binary STL for strict watertight 2-manifold topology and normals."""
    path_obj = Path(stl_path)
    errors: list[str] = []
    if not path_obj.exists():
        return ManifoldReport(
            str(path_obj),
            False,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0.0,
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            ["STL file does not exist"],
        )

    raw_bytes = path_obj.read_bytes()
    if len(raw_bytes) < 84:
        errors.append("Binary STL smaller than 84-byte header")
        return ManifoldReport(
            str(path_obj),
            False,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0.0,
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            errors,
        )

    tri_count = int(struct.unpack("<I", raw_bytes[80:84])[0])
    expected_bytes = 84 + 50 * tri_count
    if len(raw_bytes) != expected_bytes or tri_count == 0:
        errors.append(f"Invalid STL byte length {len(raw_bytes)} vs {expected_bytes}")
        return ManifoldReport(
            str(path_obj),
            False,
            tri_count,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0.0,
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            errors,
        )

    record_dtype = np.dtype(
        [("normal", "<f4", 3), ("verts", "<f4", (3, 3)), ("attr", "<u2")]
    )
    records = np.frombuffer(raw_bytes, dtype=record_dtype, offset=84, count=tri_count)
    stored_normals = records["normal"].astype(np.float64)
    raw_verts = records["verts"]
    nan_verts = int(np.sum(~np.isfinite(raw_verts)))
    nan_norms = int(np.sum(~np.isfinite(stored_normals)))
    nan_inf_count = nan_verts + nan_norms
    if nan_inf_count > 0:
        errors.append(f"Found {nan_inf_count} NaN/Inf values")

    flat_verts = (raw_verts.reshape(-1, 3) + np.float32(0.0)).astype(np.float32)
    unique_verts, inverse_idx = np.unique(flat_verts, axis=0, return_inverse=True)
    faces = inverse_idx.reshape(tri_count, 3)
    unique_f64 = unique_verts.astype(np.float64)

    # Check degenerate triangles and stored normal alignment.
    tri_pts = unique_f64[faces]
    cross_prod = np.cross(tri_pts[:, 1] - tri_pts[:, 0], tri_pts[:, 2] - tri_pts[:, 0])
    areas = 0.5 * np.linalg.norm(cross_prod, axis=1)
    repeated_vert = (
        (faces[:, 0] == faces[:, 1])
        | (faces[:, 1] == faces[:, 2])
        | (faces[:, 2] == faces[:, 0])
    )
    degenerate_face_count = int(np.sum(repeated_vert | (areas <= _EPS_AREA)))
    geom_normals = cross_prod / np.where(areas[:, None] > 1e-12, 2.0 * areas[:, None], 1.0)
    normal_dots = np.sum(geom_normals * stored_normals, axis=1)
    bad_normals = int(np.sum(normal_dots < _EPS_NORMAL))
    if degenerate_face_count > 0:
        errors.append(f"Found {degenerate_face_count} degenerate triangles")
    if bad_normals > 0:
        errors.append(f"Found {bad_normals} facet normal mismatches")

    # Build directed half-edges and undirected edge incidence counts.
    half_edges = np.empty((tri_count * 3, 2), dtype=np.int64)
    half_edges[0::3] = faces[:, [0, 1]]
    half_edges[1::3] = faces[:, [1, 2]]
    half_edges[2::3] = faces[:, [2, 0]]
    u_edges = np.sort(half_edges, axis=1)
    is_forward = half_edges[:, 0] < half_edges[:, 1]
    _, inverse_edge, edge_counts = np.unique(
        u_edges, axis=0, return_inverse=True, return_counts=True
    )
    open_edge_count = int(np.sum(edge_counts == 1))
    non_manifold_edge_count = int(np.sum(edge_counts > 2))

    # Verify opposite orientation across every paired edge.
    forward_sum = np.bincount(inverse_edge, weights=is_forward.astype(np.int64))
    paired_mask = edge_counts == 2
    orientation_mismatch_count = int(np.sum(paired_mask & (forward_sum != 1)))

    if open_edge_count > 0:
        errors.append(f"Found {open_edge_count} open boundary edges")
    if non_manifold_edge_count > 0:
        errors.append(f"Found {non_manifold_edge_count} non-manifold edges")
    if orientation_mismatch_count > 0:
        errors.append(f"Found {orientation_mismatch_count} orientation mismatches")

    # Build edge-to-face adjacency to extract connected components and vertex fans.
    edge_to_faces: dict[tuple[int, int], list[int]] = defaultdict(list)
    for half_idx in range(len(u_edges)):
        face_idx = half_idx // 3
        edge_key = (int(u_edges[half_idx, 0]), int(u_edges[half_idx, 1]))
        edge_to_faces[edge_key].append(face_idx)

    non_manifold_vertex_count = _count_non_manifold_vertices(
        len(unique_verts), faces, edge_to_faces
    )
    if non_manifold_vertex_count > 0:
        errors.append(f"Found {non_manifold_vertex_count} non-manifold vertices")

    # Traverse connected face components and verify each has positive signed volume.
    visited = np.zeros(tri_count, dtype=bool)
    component_count = 0
    negative_volume_component_count = 0
    total_volume = 0.0
    face_vols = np.sum(tri_pts[:, 0] * cross_prod, axis=1) / 6.0

    for start_f in range(tri_count):
        if visited[start_f]:
            continue
        component_count += 1
        comp_vol = 0.0
        queue: deque[int] = deque([start_f])
        visited[start_f] = True
        while queue:
            cur_f = queue.popleft()
            comp_vol += float(face_vols[cur_f])
            tri = faces[cur_f]
            for pos in range(3):
                va = int(tri[pos])
                vb = int(tri[(pos + 1) % 3])
                key = (va, vb) if va < vb else (vb, va)
                for nbr in edge_to_faces[key]:
                    if not visited[nbr]:
                        visited[nbr] = True
                        queue.append(nbr)
        total_volume += comp_vol
        if comp_vol <= 0.0:
            negative_volume_component_count += 1

    if negative_volume_component_count > 0:
        errors.append(
            f"Found {negative_volume_component_count} inside-out shell components"
        )
    if total_volume <= 0.0:
        errors.append(f"Non-positive total signed volume {total_volume}")

    bmin = unique_f64.min(axis=0)
    bmax = unique_f64.max(axis=0)
    dims = bmax - bmin
    is_valid = len(errors) == 0

    return ManifoldReport(
        path=str(path_obj),
        is_valid=is_valid,
        triangle_count=tri_count,
        unique_vertex_count=len(unique_verts),
        open_edge_count=open_edge_count,
        non_manifold_edge_count=non_manifold_edge_count,
        orientation_mismatch_count=orientation_mismatch_count,
        non_manifold_vertex_count=non_manifold_vertex_count,
        degenerate_face_count=degenerate_face_count,
        nan_inf_count=nan_inf_count,
        component_count=component_count,
        negative_volume_component_count=negative_volume_component_count,
        signed_volume_mm3=float(total_volume),
        bbox_min_mm=(float(bmin[0]), float(bmin[1]), float(bmin[2])),
        bbox_max_mm=(float(bmax[0]), float(bmax[1]), float(bmax[2])),
        dimensions_mm=(float(dims[0]), float(dims[1]), float(dims[2])),
        errors=errors,
    )


def format_scad_header(title: str) -> str:
    """Return canonical CERN-OHL-S-2.0 OpenSCAD file header."""
    lines = [
        f"// {title}",
        "// Open Universal Radio (OUR) Parametric Mechanical Design",
        "// License: CERN-OHL-S-2.0 (Copyright 2026 DontKwo and Contributors)",
        "// Units: millimeters (mm)",
        "",
        "$fn = 48;",
        "",
    ]
    return "\n".join(lines)


def format_scad_params(params: dict[str, float | str]) -> str:
    """Format parametric millimeter variables for OpenSCAD top-level block."""
    lines: list[str] = []
    for param_name, param_value in params.items():
        if isinstance(param_value, str):
            lines.append(f'{param_name} = "{param_value}";')
        else:
            lines.append(f"{param_name} = {param_value:.3f};")
    lines.append("")
    return "\n".join(lines)


def write_scad_file(output_path: Path | str, content: str) -> Path:
    """Write pure-ASCII OpenSCAD parametric source file."""
    out_file = Path(output_path)
    out_file.parent.mkdir(parents=True, exist_ok=True)
    ascii_text = content.encode("ascii", errors="strict").decode("ascii")
    out_file.write_text(ascii_text, encoding="ascii")
    return out_file
