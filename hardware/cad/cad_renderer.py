"""High-DPI Z-buffer triangle renderer and engineering drawing generator."""

import logging
import math
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.patches as mpatches
import matplotlib.pyplot as plt
import numpy as np

from hardware.cad import cad_accessories as accessories
from hardware.cad import cad_radios as radios
from hardware.cad import cad_specs as specs
from hardware.cad import cad_theme as theme
from hardware.cad.mesh_kernel import SolidMesh, combine_disjoint_solids

LOGGER = logging.getLogger(__name__)


def build_palette_lut() -> np.ndarray:
    """Build RGB float32 lookup table indexed by material token ID."""
    max_id = max(theme.MATERIAL_HEX_MAP.keys()) + 1
    lut = np.zeros((max_id, 3), dtype=np.float32)
    for mat_id in range(max_id):
        lut[mat_id] = np.array(theme.get_material_rgb(mat_id), dtype=np.float32)
    return lut


def view_rotation_matrix(elev_deg: float, azim_deg: float) -> np.ndarray:
    """Build right-handed camera matrix mapping world (X,Y,Z) to (sx, sy, depth)."""
    az_rad = math.radians(azim_deg)
    el_rad = math.radians(elev_deg)
    cos_a = math.cos(az_rad)
    sin_a = math.sin(az_rad)
    cos_e = math.cos(el_rad)
    sin_e = math.sin(el_rad)
    rot_z = np.array(
        [[cos_a, -sin_a, 0.0], [sin_a, cos_a, 0.0], [0.0, 0.0, 1.0]], dtype=np.float64
    )
    tilt_x = np.array(
        [[1.0, 0.0, 0.0], [0.0, sin_e, cos_e], [0.0, -cos_e, sin_e]], dtype=np.float64
    )
    return tilt_x @ rot_z


def _normalize_vec(vec: np.ndarray) -> np.ndarray:
    """Return unit-length float32 vector."""
    norm_val = float(np.linalg.norm(vec))
    return (vec / max(norm_val, 1e-12)).astype(np.float32)


def rasterize_mesh(
    mesh: SolidMesh,
    rot_cam: np.ndarray,
    img_w: int,
    img_h: int,
    px_per_mm: float | None = None,
    bg_hex: str = theme.PANEL_BG_HEX,
    margin_frac: float = 0.84,
) -> tuple[np.ndarray, dict[str, float]]:
    """Rasterize a SolidMesh via exact Z-buffer shading and edge ink detection."""
    bg_rgb = np.array(theme.hex_to_rgb_float(bg_hex), dtype=np.float32)
    color_buf = np.broadcast_to(bg_rgb, (img_h, img_w, 3)).copy()
    depth_buf = np.full((img_h, img_w), -1e9, dtype=np.float32)
    norm_buf = np.zeros((img_h, img_w, 3), dtype=np.float32)

    pts_cam = mesh.vertices @ rot_cam.T
    min_xy = pts_cam[:, :2].min(axis=0)
    max_xy = pts_cam[:, :2].max(axis=0)
    span_x = max(float(max_xy[0] - min_xy[0]), 1.0)
    span_y = max(float(max_xy[1] - min_xy[1]), 1.0)
    center_x = 0.5 * float(min_xy[0] + max_xy[0])
    center_y = 0.5 * float(min_xy[1] + max_xy[1])

    if px_per_mm is None:
        scale_x = (img_w * margin_frac) / span_x
        scale_y = (img_h * margin_frac) / span_y
        scale = min(scale_x, scale_y)
    else:
        scale = px_per_mm

    tri_cam = pts_cam[mesh.faces]
    edge_a = tri_cam[:, 1] - tri_cam[:, 0]
    edge_b = tri_cam[:, 2] - tri_cam[:, 0]
    raw_norms = np.cross(edge_a, edge_b)
    norm_len = np.linalg.norm(raw_norms, axis=1)
    front_mask = (raw_norms[:, 2] > 0.0) & (norm_len > 1e-10)

    vis_tris = tri_cam[front_mask]
    vis_norms = (raw_norms[front_mask] / norm_len[front_mask, None]).astype(np.float32)
    vis_mats = mesh.face_materials[front_mask]

    # Compute 3-point CAD studio lighting (key, fill, and specular highlight).
    lut = build_palette_lut()
    base_colors = lut[np.clip(vis_mats, 0, len(lut) - 1)]
    key_dir = _normalize_vec(np.array([-0.42, 0.58, 0.69], dtype=np.float32))
    fill_dir = _normalize_vec(np.array([0.55, -0.30, 0.58], dtype=np.float32))
    half_dir = _normalize_vec(key_dir + np.array([0.0, 0.0, 1.0], dtype=np.float32))

    diff_key = np.maximum(0.0, np.sum(vis_norms * key_dir, axis=1))
    diff_fill = np.maximum(0.0, np.sum(vis_norms * fill_dir, axis=1))
    spec_dot = np.maximum(0.0, np.sum(vis_norms * half_dir, axis=1))
    spec_term = np.power(spec_dot, 20.0) * 0.18
    shade = (0.28 + 0.54 * diff_key + 0.18 * diff_fill)[:, None]
    lit_colors = np.clip(base_colors * shade + spec_term[:, None], 0.0, 1.0).astype(np.float32)

    # Project triangle vertices into image coordinates (row 0 at top).
    sx = (vis_tris[:, :, 0] - center_x) * scale + 0.5 * img_w
    sy = 0.5 * img_h - (vis_tris[:, :, 1] - center_y) * scale
    sz = vis_tris[:, :, 2].astype(np.float32)

    # Sort front-to-back or rasterize exact pixel Z-buffer per triangle bounding box.
    tri_count = len(vis_tris)
    for tri_idx in range(tri_count):
        ax = float(sx[tri_idx, 0])
        bx = float(sx[tri_idx, 1])
        cx = float(sx[tri_idx, 2])
        ay = float(sy[tri_idx, 0])
        by = float(sy[tri_idx, 1])
        cy = float(sy[tri_idx, 2])

        x0 = max(0, int(math.floor(min(ax, bx, cx))))
        x1 = min(img_w - 1, int(math.ceil(max(ax, bx, cx))))
        y0 = max(0, int(math.floor(min(ay, by, cy))))
        y1 = min(img_h - 1, int(math.ceil(max(ay, by, cy))))
        if x1 < x0 or y1 < y0:
            continue

        # Notice screen Y points downward, so signed area sign matches (-2 * area).
        denom = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
        if abs(denom) < 1e-6:
            continue
        inv_denom = 1.0 / denom

        xs_grid = np.arange(x0, x1 + 1, dtype=np.float32) + 0.5
        ys_grid = np.arange(y0, y1 + 1, dtype=np.float32) + 0.5
        dx_mat = xs_grid[None, :]
        dy_mat = ys_grid[:, None]

        w0 = ((bx - dx_mat) * (cy - dy_mat) - (by - dy_mat) * (cx - dx_mat)) * inv_denom
        w1 = ((cx - dx_mat) * (ay - dy_mat) - (cy - dy_mat) * (ax - dx_mat)) * inv_denom
        w2 = 1.0 - w0 - w1
        inside = (w0 >= -1e-4) & (w1 >= -1e-4) & (w2 >= -1e-4)
        if not np.any(inside):
            continue

        z_interp = w0 * sz[tri_idx, 0] + w1 * sz[tri_idx, 1] + w2 * sz[tri_idx, 2]
        sub_depth = depth_buf[y0 : y1 + 1, x0 : x1 + 1]
        hit = inside & (z_interp > sub_depth)
        if not np.any(hit):
            continue

        sub_depth[hit] = z_interp[hit]
        color_buf[y0 : y1 + 1, x0 : x1 + 1][hit] = lit_colors[tri_idx]
        norm_buf[y0 : y1 + 1, x0 : x1 + 1][hit] = vis_norms[tri_idx]

    # Detect crisp silhouette and crease edges from depth and normal buffers.
    valid_px = depth_buf > -1e8
    depth_span = max(float(depth_buf[valid_px].max() - depth_buf[valid_px].min()), 1.0) if np.any(valid_px) else 1.0
    sil_thresh = max(1.8, 0.015 * depth_span)

    edge_sil = np.zeros((img_h, img_w), dtype=bool)
    edge_crease = np.zeros((img_h, img_w), dtype=bool)
    for dy_step, dx_step in ((0, 1), (1, 0)):
        ys_a = slice(0, img_h - dy_step)
        xs_a = slice(0, img_w - dx_step)
        ys_b = slice(dy_step, img_h)
        xs_b = slice(dx_step, img_w)

        va = valid_px[ys_a, xs_a]
        vb = valid_px[ys_b, xs_b]
        both = va & vb
        sil_jump = (va != vb) | (both & (np.abs(depth_buf[ys_a, xs_a] - depth_buf[ys_b, xs_b]) > sil_thresh))
        norm_dot = np.sum(norm_buf[ys_a, xs_a] * norm_buf[ys_b, xs_b], axis=2)
        crease_jump = both & (norm_dot < 0.82)
        edge_sil[ys_a, xs_a] |= sil_jump
        edge_crease[ys_a, xs_a] |= crease_jump & (~sil_jump)

    sil_rgb = np.array(theme.hex_to_rgb_float(theme.SILHOUETTE_EDGE_HEX), dtype=np.float32)
    crease_rgb = np.array(theme.hex_to_rgb_float(theme.CREASE_EDGE_HEX), dtype=np.float32)
    color_buf[edge_crease] = 0.45 * color_buf[edge_crease] + 0.55 * crease_rgb
    color_buf[edge_sil] = 0.20 * color_buf[edge_sil] + 0.80 * sil_rgb

    proj_meta = {
        "scale": float(scale),
        "center_x": center_x,
        "center_y": center_y,
        "min_sx": (float(min_xy[0]) - center_x) * scale + 0.5 * img_w,
        "max_sx": (float(max_xy[0]) - center_x) * scale + 0.5 * img_w,
        "min_sy": 0.5 * img_h - (float(max_xy[1]) - center_y) * scale,
        "max_sy": 0.5 * img_h - (float(min_xy[1]) - center_y) * scale,
    }
    return (color_buf, proj_meta)


def _draw_dim_arrow(
    axes_obj: plt.Axes,
    x0: float,
    y0: float,
    x1: float,
    y1: float,
    label: str,
    offset_x: float = 0.0,
    offset_y: float = 0.0,
    color_hex: str = theme.DIM_LINE_HEX,
) -> None:
    """Draw engineering dimension extension lines, double arrow, and mm text."""
    axes_obj.plot([x0, x0 + offset_x], [y0, y0 + offset_y], color=color_hex, lw=0.9, ls="--", alpha=0.8)
    axes_obj.plot([x1, x1 + offset_x], [y1, y1 + offset_y], color=color_hex, lw=0.9, ls="--", alpha=0.8)
    axes_obj.annotate(
        "",
        xy=(x1 + offset_x, y1 + offset_y),
        xytext=(x0 + offset_x, y0 + offset_y),
        arrowprops={"arrowstyle": "<->", "color": color_hex, "lw": 1.3, "shrinkA": 0, "shrinkB": 0},
    )
    mid_x = 0.5 * (x0 + x1) + offset_x
    mid_y = 0.5 * (y0 + y1) + offset_y
    axes_obj.text(
        mid_x,
        mid_y,
        label,
        color=color_hex,
        fontsize=8.5,
        fontweight="bold",
        ha="center",
        va="center",
        bbox={"boxstyle": "round,pad=0.18", "fc": theme.PANEL_BG_HEX, "ec": color_hex, "lw": 0.7},
    )


def _apply_sheet_chrome(
    fig: plt.Figure,
    title: str,
    subtitle: str,
    sheet_code: str,
) -> None:
    """Apply standardized OUR CAD engineering title header and footer."""
    fig.patch.set_facecolor(theme.CANVAS_BG_HEX)
    fig.suptitle(
        title,
        x=0.03,
        y=0.972,
        ha="left",
        fontsize=15.0,
        fontweight="bold",
        color=theme.TITLE_TEXT_HEX,
    )
    fig.text(0.03, 0.940, subtitle, ha="left", fontsize=9.8, color=theme.SUBTITLE_TEXT_HEX)
    fig.text(
        0.97,
        0.962,
        f"OPEN UNIVERSAL RADIO  |  {sheet_code}  |  UNITS: mm  |  CERN-OHL-S-2.0",
        ha="right",
        fontsize=8.5,
        fontweight="bold",
        color=theme.CALLOUT_ACCENT_HEX,
    )


def _orient_upright(radio_key: str, mesh: SolidMesh) -> SolidMesh:
    """Orient radio mesh upright with front controls facing -Y for CAD views."""
    if radio_key == "our_pocket":
        return mesh.rotated_z(90.0).rotated_x(90.0).grounded_at_zero()
    if radio_key == "our_field":
        return mesh.rotated_x(90.0).grounded_at_zero()
    return mesh.grounded_at_zero()


def _render_four_up_sheet(
    mesh: SolidMesh,
    title: str,
    subtitle: str,
    sheet_code: str,
    out_path: Path,
    dim_w_mm: float,
    dim_d_mm: float,
    dim_h_mm: float,
    extra_notes: list[str] | None = None,
    airflow_overlay: bool = False,
    body_height_frac: float = 1.0,
    safety_annotations: bool = False,
) -> Path:
    """Render 4-up (ISO + Front + Top + Side) shaded engineering drawing."""
    fig, axes = plt.subplots(2, 2, figsize=(13.5, 9.6), dpi=200)
    _apply_sheet_chrome(fig, title, subtitle, sheet_code)
    fig.subplots_adjust(left=0.04, right=0.96, top=0.90, bottom=0.07, wspace=0.10, hspace=0.14)

    views = [
        ("ISOMETRIC 3/4 VIEW", 26.0, -38.0, "iso"),
        ("FRONT ELEVATION (-Y)", 0.0, 0.0, "front"),
        ("TOP PLAN VIEW (+Z)", 90.0, 0.0, "top"),
        ("RIGHT SIDE ELEVATION (+X)", 0.0, -90.0, "side"),
    ]
    view_w = 760
    view_h = 520

    for ax_item, (view_title, elev_deg, azim_deg, view_tag) in zip(axes.flat, views):
        rot_cam = view_rotation_matrix(elev_deg, azim_deg)
        img, meta = rasterize_mesh(
            mesh, rot_cam, view_w, view_h, bg_hex=theme.PANEL_BG_HEX, margin_frac=0.72
        )
        ax_item.imshow(img)
        ax_item.set_xlim(0, view_w)
        ax_item.set_ylim(view_h, 0)
        ax_item.set_xticks([])
        ax_item.set_yticks([])
        for spine in ax_item.spines.values():
            spine.set_edgecolor(theme.PANEL_BORDER_HEX)
            spine.set_linewidth(1.2)
        ax_item.text(
            14,
            24,
            view_title,
            color=theme.TITLE_TEXT_HEX,
            fontsize=9.5,
            fontweight="bold",
            bbox={"boxstyle": "round,pad=0.22", "fc": theme.CANVAS_BG_HEX, "ec": theme.PANEL_BORDER_HEX},
        )

        sx0, sx1 = meta["min_sx"], meta["max_sx"]
        sy0, sy1 = meta["min_sy"], meta["max_sy"]
        sy_box_top = sy1 - body_height_frac * (sy1 - sy0)
        if view_tag == "front":
            _draw_dim_arrow(ax_item, sx0, sy1, sx1, sy1, f"{dim_w_mm:.1f} mm", offset_y=28.0)
            _draw_dim_arrow(ax_item, sx1, sy_box_top, sx1, sy1, f"{dim_h_mm:.1f} mm", offset_x=42.0)
        elif view_tag == "top":
            _draw_dim_arrow(ax_item, sx0, sy1, sx1, sy1, f"{dim_w_mm:.1f} mm", offset_y=36.0)
            _draw_dim_arrow(ax_item, sx1, sy0, sx1, sy1, f"{dim_d_mm:.1f} mm", offset_x=42.0)
            if airflow_overlay:
                ax_item.annotate(
                    "INTAKE (60mm FAN)",
                    xy=(sx0 + 0.34 * (sx1 - sx0), sy0 + 0.56 * (sy1 - sy0)),
                    xytext=(sx0 + 0.14 * (sx1 - sx0), sy1 + 14.0),
                    color=theme.AIRFLOW_COOL_HEX,
                    fontsize=7.8,
                    fontweight="bold",
                    ha="center",
                    arrowprops={"arrowstyle": "->", "color": theme.AIRFLOW_COOL_HEX, "lw": 2.2},
                )
                ax_item.annotate(
                    "PA EXHAUST (HOT AIR)",
                    xy=(sx0 + 0.34 * (sx1 - sx0), sy0 - 24.0),
                    xytext=(sx0 + 0.34 * (sx1 - sx0), sy0 + 0.25 * (sy1 - sy0)),
                    color=theme.AIRFLOW_HOT_HEX,
                    fontsize=7.8,
                    fontweight="bold",
                    ha="center",
                    arrowprops={"arrowstyle": "->", "color": theme.AIRFLOW_HOT_HEX, "lw": 2.2},
                )
            if safety_annotations:
                ax_item.annotate(
                    "22.2mm E-STOP",
                    xy=(sx0 + 0.31 * (sx1 - sx0), sy0 + 0.50 * (sy1 - sy0)),
                    xytext=(sx0 - 14.0, sy0 - 12.0),
                    color=theme.AIRFLOW_HOT_HEX,
                    fontsize=7.8,
                    fontweight="bold",
                    arrowprops={"arrowstyle": "->", "color": theme.AIRFLOW_HOT_HEX, "lw": 1.3},
                )
                ax_item.annotate(
                    "DE-9 PA + INTERLOCK",
                    xy=(sx0 + 0.45 * (sx1 - sx0), sy1 - 2.0),
                    xytext=(sx0 + 0.05 * (sx1 - sx0), sy1 + 16.0),
                    color=theme.CALLOUT_ACCENT_HEX,
                    fontsize=7.6,
                    fontweight="bold",
                    arrowprops={"arrowstyle": "->", "color": theme.CALLOUT_ACCENT_HEX, "lw": 1.2},
                )
                ax_item.annotate(
                    "BNC FWD/REV",
                    xy=(sx0 + 0.65 * (sx1 - sx0), sy0 + 6.0),
                    xytext=(sx0 + 0.68 * (sx1 - sx0), sy0 - 16.0),
                    color=theme.DIM_HIGHLIGHT_HEX,
                    fontsize=7.6,
                    fontweight="bold",
                    arrowprops={"arrowstyle": "->", "color": theme.DIM_HIGHLIGHT_HEX, "lw": 1.2},
                )
        elif view_tag == "side":
            _draw_dim_arrow(ax_item, sx0, sy1, sx1, sy1, f"{dim_d_mm:.1f} mm", offset_y=28.0)
            _draw_dim_arrow(ax_item, sx1, sy_box_top, sx1, sy1, f"{dim_h_mm:.1f} mm", offset_x=42.0)
            if airflow_overlay:
                ax_item.annotate(
                    "FORCED PA DUCT FLOW",
                    xy=(sx1 - 6.0, 0.5 * (sy0 + sy1)),
                    xytext=(sx0 + 18.0, 0.5 * (sy0 + sy1)),
                    color=theme.AIRFLOW_HOT_HEX,
                    fontsize=8.0,
                    fontweight="bold",
                    va="center",
                    arrowprops={"arrowstyle": "->", "color": theme.AIRFLOW_HOT_HEX, "lw": 2.0},
                )

    if extra_notes:
        note_line = "   |   ".join(extra_notes)
        fig.text(
            0.5,
            0.025,
            note_line,
            ha="center",
            fontsize=8.8,
            color=theme.SUBTITLE_TEXT_HEX,
            bbox={"boxstyle": "round,pad=0.3", "fc": theme.PANEL_BG_HEX, "ec": theme.PANEL_BORDER_HEX},
        )

    out_path.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_path, dpi=200)
    plt.close(fig)
    return out_path


def render_cad_01_lineup(radio_sets: dict[str, radios.RadioModelSet], out_path: Path) -> Path:
    """Render cad_01_lineup_comparison.png showing all 5 radios to identical scale."""
    order = [
        ("our_nano", "OUR-Nano\nK1/K2 Sled\n128 x 78 x 34 mm"),
        ("our_pocket", "OUR-Pocket\nClass 3 Handheld\n118 x 68 x 29 mm"),
        ("our_field", "OUR-Field\n7-In Portable\n216 x 146 x 58 mm"),
        ("our_pro", "OUR-Pro\n100W Go-Box\n340 x 250 x 135 mm"),
        ("our_apex", "OUR-Apex\n19-In 3U Rack\n482.6 x 132.5 x 320 mm"),
    ]
    staged_meshes: list[SolidMesh] = []
    label_centers_x: list[float] = []
    cursor_x = 0.0
    gap_mm = 88.0
    for rkey, _ in order:
        oriented = _orient_upright(rkey, radio_sets[rkey].assembly)
        bmin, bmax = oriented.bounds()
        width_x = float(bmax[0] - bmin[0])
        staged_meshes.append(oriented.translated(cursor_x, 0.0, 0.0))
        label_centers_x.append(cursor_x + 0.5 * width_x)
        cursor_x += width_x + gap_mm

    unified_lineup = combine_disjoint_solids(staged_meshes, name="lineup_to_scale")

    fig, (ax_iso, ax_front) = plt.subplots(
        2, 1, figsize=(15.0, 9.6), dpi=200, gridspec_kw={"height_ratios": [1.0, 1.0]}
    )
    _apply_sheet_chrome(
        fig,
        "Open Universal Radio Mechanical Lineup (True 1:1 Relative Scale)",
        "All 5 Hardware Tiers: Desktop Sled -> Handheld -> Field 7-In -> 100W Go-Box -> 3U 19-In Base Rack",
        "CAD-01",
    )
    fig.subplots_adjust(left=0.03, right=0.97, top=0.90, bottom=0.05, hspace=0.12)

    img_w = 1900
    img_h = 540
    rot_iso = view_rotation_matrix(22.0, -24.0)
    iso_buf, _ = rasterize_mesh(unified_lineup, rot_iso, img_w, img_h, bg_hex=theme.PANEL_BG_HEX, margin_frac=0.88)
    ax_iso.imshow(iso_buf)
    ax_iso.set_xlim(0, img_w)
    ax_iso.set_ylim(img_h, 0)
    ax_iso.set_xticks([])
    ax_iso.set_yticks([])
    for spine in ax_iso.spines.values():
        spine.set_edgecolor(theme.PANEL_BORDER_HEX)
    ax_iso.text(
        18,
        28,
        "UNIFIED 3D ISOMETRIC SCALE COMPARISON",
        fontsize=9.5,
        fontweight="bold",
        color=theme.TITLE_TEXT_HEX,
        bbox={"boxstyle": "round,pad=0.22", "fc": theme.CANVAS_BG_HEX, "ec": theme.PANEL_BORDER_HEX},
    )

    rot_front = view_rotation_matrix(0.0, 0.0)
    front_buf, front_meta = rasterize_mesh(
        unified_lineup, rot_front, img_w, img_h, bg_hex=theme.PANEL_BG_HEX, margin_frac=0.84
    )
    ax_front.imshow(front_buf)
    ax_front.set_xlim(0, img_w)
    ax_front.set_ylim(img_h, 0)
    ax_front.set_xticks([])
    ax_front.set_yticks([])
    for spine in ax_front.spines.values():
        spine.set_edgecolor(theme.PANEL_BORDER_HEX)
    ax_front.text(
        18,
        28,
        "ORTHOGRAPHIC FRONT ELEVATION (SHARED PIXEL/MM SCALE)",
        fontsize=9.5,
        fontweight="bold",
        color=theme.TITLE_TEXT_HEX,
        bbox={"boxstyle": "round,pad=0.22", "fc": theme.CANVAS_BG_HEX, "ec": theme.PANEL_BORDER_HEX},
    )

    scale_f = front_meta["scale"]
    cx_f = front_meta["center_x"]
    base_y = front_meta["max_sy"] + 16.0
    for center_mm, (_, label_text) in zip(label_centers_x, order):
        px_x = (center_mm - cx_f) * scale_f + 0.5 * img_w
        ax_front.text(
            px_x,
            base_y + 10.0,
            label_text,
            ha="center",
            va="top",
            fontsize=7.6,
            fontweight="bold",
            color=theme.TITLE_TEXT_HEX,
            bbox={"boxstyle": "round,pad=0.2", "fc": theme.CANVAS_BG_HEX, "ec": theme.DIM_LINE_HEX, "lw": 0.8},
        )

    out_path.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_path, dpi=200)
    plt.close(fig)
    return out_path


def render_cad_05_field_exploded(out_path: Path) -> Path:
    """Render cad_05_our_field_exploded.png exploded assembly stack."""
    items = radios.build_our_field_exploded_items()
    exploded_mesh = combine_disjoint_solids([pair[1] for pair in items], name="field_exploded")
    # Tilt model slightly so vertical Z explosion reads clearly in 3/4 view.
    rot_cam = view_rotation_matrix(24.0, -40.0)
    img_w = 1380
    img_h = 1120
    buf, meta = rasterize_mesh(exploded_mesh, rot_cam, img_w, img_h, bg_hex=theme.PANEL_BG_HEX, margin_frac=0.80)

    fig, ax_main = plt.subplots(figsize=(13.5, 10.5), dpi=200)
    _apply_sheet_chrome(
        fig,
        "OUR-Field Exploded Mechanical Assembly & Battery Dovetail Stack",
        "Printable Split Bezel / Chassis (<= 220 mm Bed, 3.0 mm Walls) + 0.25 mm Dovetail Battery Sled",
        "CAD-05",
    )
    fig.subplots_adjust(left=0.04, right=0.96, top=0.90, bottom=0.05)
    ax_main.imshow(buf)
    ax_main.set_xlim(0, img_w)
    ax_main.set_ylim(img_h, 0)
    ax_main.set_xticks([])
    ax_main.set_yticks([])
    for spine in ax_main.spines.values():
        spine.set_edgecolor(theme.PANEL_BORDER_HEX)

    scale_val = meta["scale"]
    cx_val = meta["center_x"]
    cy_val = meta["center_y"]
    for idx, (part_label, part_mesh) in enumerate(items):
        bmin, bmax = part_mesh.bounds()
        anchor_3d = np.array([bmax[0], 0.5 * (bmin[1] + bmax[1]), 0.5 * (bmin[2] + bmax[2])])
        pt_cam = anchor_3d @ rot_cam.T
        px_x = (float(pt_cam[0]) - cx_val) * scale_val + 0.5 * img_w
        px_y = 0.5 * img_h - (float(pt_cam[1]) - cy_val) * scale_val
        text_x = img_w - 40.0 if idx % 2 == 0 else 40.0
        align_ha = "right" if idx % 2 == 0 else "left"
        ax_main.annotate(
            part_label,
            xy=(px_x, px_y),
            xytext=(text_x, px_y),
            ha=align_ha,
            va="center",
            fontsize=9.5,
            fontweight="bold",
            color=theme.TITLE_TEXT_HEX,
            arrowprops={"arrowstyle": "-|>", "color": theme.DIM_LINE_HEX, "lw": 1.3},
            bbox={"boxstyle": "round,pad=0.28", "fc": theme.CANVAS_BG_HEX, "ec": theme.DIM_LINE_HEX, "lw": 1.0},
        )

    out_path.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_path, dpi=200)
    plt.close(fig)
    return out_path


def render_cad_08_accessories_catalog(
    acc_meshes: dict[str, SolidMesh], out_path: Path
) -> Path:
    """Render cad_08_accessories_catalog.png 8-panel shaded catalog sheet."""
    catalog_info = [
        ("acc_safety_controller_box", "1. Safety Controller Box", "115 x 78 x 38 mm | E-STOP + Dual DE-9"),
        ("acc_lpf_filter_bank", "2. 6-Band LPF Filter Bank", "145 x 95 x 40 mm | Shielded 6-Bay"),
        ("acc_swr_coupler_bridge", "3. SWR Coupler Bridge", "86 x 54 x 32 mm | Tandem Sense"),
        ("acc_vdipole_mast_hub", "4. 137 MHz V-Dipole Hub", "92 x 74 x 42 mm | 120-Deg Sockets"),
        ("acc_magloop_drive_bracket", "5. Mag-Loop Stepper Mount", "110 x 84 x 48 mm | NEMA-17 Pilot"),
        ("acc_phone_tablet_gimbal", "6. Phone / Tablet Gimbal", "125 x 72 x 44 mm | 1/4-20 Tripod"),
        ("acc_usb_pd_battery_sled", "7. USB-PD Battery Sled", "152 x 76 x 36 mm | 0.25 mm Dovetail"),
        ("acc_dummy_load_shroud", "8. 100W Dummy Load Shroud", "138 x 82 x 82 mm | Finned Guard"),
    ]
    fig, axes = plt.subplots(2, 4, figsize=(15.5, 9.2), dpi=200)
    _apply_sheet_chrome(
        fig,
        "Modular Accessories Parametric CAD Catalog (All Printable <= 220 mm Bed)",
        "Common M3 Heat-Set Bosses, 1/4-20 Tripod Mounts, DE-9 / Powerpole Interfaces, 0.25 mm Dovetail",
        "CAD-08",
    )
    fig.subplots_adjust(left=0.03, right=0.97, top=0.89, bottom=0.04, wspace=0.08, hspace=0.14)
    rot_iso = view_rotation_matrix(28.0, -36.0)
    view_w = 560
    view_h = 460

    for ax_item, (key, title_txt, sub_txt) in zip(axes.flat, catalog_info):
        mesh = acc_meshes[key]
        if key == "acc_safety_controller_box":
            mesh = accessories.build_safety_controller_populated()
        elif key == "acc_vdipole_mast_hub":
            mesh = mesh.rotated_z(135.0)
        img, _ = rasterize_mesh(mesh, rot_iso, view_w, view_h, bg_hex=theme.PANEL_BG_HEX, margin_frac=0.76)
        ax_item.imshow(img)
        ax_item.set_xlim(0, view_w)
        ax_item.set_ylim(view_h, 0)
        ax_item.set_xticks([])
        ax_item.set_yticks([])
        for spine in ax_item.spines.values():
            spine.set_edgecolor(theme.PANEL_BORDER_HEX)
        ax_item.set_title(title_txt, fontsize=9.8, fontweight="bold", color=theme.TITLE_TEXT_HEX, pad=4)
        ax_item.text(
            0.5 * view_w,
            view_h - 14.0,
            sub_txt,
            ha="center",
            va="bottom",
            fontsize=7.7,
            color=theme.SUBTITLE_TEXT_HEX,
            bbox={"boxstyle": "round,pad=0.2", "fc": theme.CANVAS_BG_HEX, "ec": theme.PANEL_BORDER_HEX},
        )

    out_path.parent.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_path, dpi=200)
    plt.close(fig)
    return out_path


def render_cad_09_safety_controller_detail(out_path: Path) -> Path:
    """Render cad_09_safety_controller_detail.png 4-up safety controller detail."""
    pop_mesh = accessories.build_safety_controller_populated()
    env = specs.ACCESSORY_PARTS["acc_safety_controller_box"]
    _, bmax_pop = pop_mesh.bounds()
    bmin_pop, _ = pop_mesh.bounds()
    pop_h = float(bmax_pop[2] - bmin_pop[2])
    box_frac = env.height_mm / pop_h
    return _render_four_up_sheet(
        pop_mesh,
        "Hardware Safety Controller Enclosure & Interlock Detail",
        "22.2 mm Mushroom E-STOP, Guarded ARM Toggle, Dual DE-9 PA/Interlock Ports, BNC Forward/Reflected Sense",
        "CAD-09",
        out_path,
        env.width_mm,
        env.depth_mm,
        env.height_mm,
        extra_notes=[
            "Box Body: 115.0 x 78.0 x 38.0 mm (wall >= 3.0 mm)",
            "E-STOP Cutout: 22.2 mm | ARM Toggle: 12.2 mm | Reset: 8.0 mm",
            "Ports: 2x DE-9 (20.0x11.4 + 25mm M3) + 2x SMA (6.7mm) + USB-C + PP45",
        ],
        body_height_frac=box_frac,
        safety_annotations=True,
    )


def generate_all_cad_sheets(
    assets_cad_dir: Path,
    radio_sets: dict[str, radios.RadioModelSet],
    acc_meshes: dict[str, SolidMesh],
) -> list[Path]:
    """Generate all 9 high-DPI engineering PNG sheets in assets/cad/."""
    outputs: list[Path] = []
    outputs.append(render_cad_01_lineup(radio_sets, assets_cad_dir / "cad_01_lineup_comparison.png"))

    nano_env = specs.RADIO_ASSEMBLIES["our_nano_assembly"]
    outputs.append(
        _render_four_up_sheet(
            _orient_upright("our_nano", radio_sets["our_nano"].assembly),
            "OUR-Nano Desktop SDR Sled (Kit K1/K2) Views",
            "Dual SDR Bay (RTL-SDR V4 + Pluto) | 4x M3 Brass Heat-Set Inserts | 1/4-20 Tripod Boss",
            "CAD-02",
            assets_cad_dir / "cad_02_our_nano_views.png",
            nano_env.width_mm,
            nano_env.depth_mm,
            nano_env.height_mm,
            extra_notes=["Printable Split: base_sled (128x78x20) + top_guard (128x78x18)", "0.25 mm Lip Clearance"],
        )
    )

    pocket_env = specs.RADIO_ASSEMBLIES["our_pocket_assembly"]
    outputs.append(
        _render_four_up_sheet(
            _orient_upright("our_pocket", radio_sets["our_pocket"].assembly),
            "OUR-Pocket Class 3 Lite-MCU Handheld Views",
            "ESP32-S3 / RP2040 + Si4732 + SX1262 | 2.8-In IPS Window | Recessed Knurled VFO Dial",
            "CAD-03",
            assets_cad_dir / "cad_03_our_pocket_views.png",
            pocket_env.depth_mm,
            pocket_env.height_mm,
            pocket_env.width_mm,
            extra_notes=["Envelope: 118 x 68 x 29 mm (2.6 mm Walls)", "Dual SMA Whip Ports + USB-C"],
        )
    )

    field_env = specs.RADIO_ASSEMBLIES["our_field_assembly"]
    outputs.append(
        _render_four_up_sheet(
            _orient_upright("our_field", radio_sets["our_field"].assembly),
            "OUR-Field 7-Inch Portable Transceiver Views",
            "7-In Touchscreen + 38 mm Knurled VFO + Rear 45-Deg Dovetail Rail + Folding Kickstand",
            "CAD-04",
            assets_cad_dir / "cad_04_our_field_views.png",
            field_env.width_mm,
            field_env.height_mm,
            field_env.depth_mm,
            extra_notes=[
                "Envelope: 216 x 146 x 58 mm (Print Bed <= 220 mm)",
                "Dovetail: 34.0 mm Root / 44.0 mm Crest / 0.25 mm Battery Sled Fit",
            ],
        )
    )

    outputs.append(render_cad_05_field_exploded(assets_cad_dir / "cad_05_our_field_exploded.png"))

    pro_env = specs.RADIO_ASSEMBLIES["our_pro_assembly"]
    outputs.append(
        _render_four_up_sheet(
            _orient_upright("our_pro", radio_sets["our_pro"].assembly),
            "OUR-Pro 100W Portable Go-Box & Thermal PA Duct Views",
            "Split Modular Control Deck (<= 215 mm) + Forced-Air 7-Fin PA Duct + 20Ah LiFePO4 Cradle",
            "CAD-06",
            assets_cad_dir / "cad_06_our_pro_gobox_views.png",
            pro_env.width_mm,
            pro_env.depth_mm,
            pro_env.height_mm,
            extra_notes=[
                "Go-Box: 340 x 250 x 135 mm",
                "Printable Modules: Front Panel (208 mm), PA Duct (196 mm), Battery Cradle (188 mm)",
            ],
            airflow_overlay=True,
        )
    )

    apex_env = specs.RADIO_ASSEMBLIES["our_apex_assembly"]
    outputs.append(
        _render_four_up_sheet(
            _orient_upright("our_apex", radio_sets["our_apex"].assembly),
            "OUR-Apex 19-Inch 3U Base Rack System Views",
            "Split EIA-310 3U Rack Ears + Center Bezel (211.5 mm) + Dual KrakenSDR Coherent Trays",
            "CAD-07",
            assets_cad_dir / "cad_07_our_apex_rack3u_views.png",
            apex_env.width_mm,
            apex_env.depth_mm,
            apex_env.height_mm,
            extra_notes=[
                "Rack Envelope: 482.6 (19 in) x 132.5 (3U) x 320.0 mm",
                "All Printable Panels <= 215 mm with 0.25 mm Tongue-and-Groove Seams",
            ],
        )
    )

    outputs.append(
        render_cad_08_accessories_catalog(
            acc_meshes, assets_cad_dir / "cad_08_accessories_catalog.png"
        )
    )
    outputs.append(
        render_cad_09_safety_controller_detail(
            assets_cad_dir / "cad_09_safety_controller_detail.png"
        )
    )
    return outputs
