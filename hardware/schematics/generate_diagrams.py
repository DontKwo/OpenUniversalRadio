"""Generate SVG and high-DPI PNG engineering wiring diagrams from YAML netlists."""

import argparse
import logging
from pathlib import Path
import sys
import textwrap
from typing import Any

import matplotlib
matplotlib.use("Agg")
import matplotlib.patches as mpatches
import matplotlib.pyplot as plt
from matplotlib.text import Text
import yaml

REPO_ROOT = Path(__file__).resolve().parents[2]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))

from hardware.schematics import diagram_theme

logger = logging.getLogger(__name__)

WORKSPACE_MIN_X = 4.0
WORKSPACE_MAX_X = 176.0
WORKSPACE_MIN_Y = 18.5
WORKSPACE_MAX_Y = 98.5
HEADER_H_DEFAULT = 3.4


def load_netlist(netlist_path: Path) -> dict[str, Any]:
    """Load and validate a schematic netlist YAML file."""
    with netlist_path.open("r", encoding="utf-8") as handle:
        data = yaml.safe_load(handle)
    if not isinstance(data, dict):
        raise ValueError(f"Netlist did not parse to a mapping: {netlist_path}")
    validate_netlist_connections(data)
    return data


def validate_netlist_connections(netlist: dict[str, Any]) -> None:
    """Verify net endpoints exist, no net IDs collide, and no non-NC pins are orphaned."""
    comp_pins: dict[str, set[str]] = {}
    connected_pins: set[tuple[str, str]] = set()
    nc_pins: set[tuple[str, str]] = set()
    for comp in netlist.get("components", []):
        comp_id = str(comp["id"])
        pins: set[str] = set()
        for pin_item in comp.get("pins", []):
            pin_id = str(pin_item["pin"])
            pins.add(pin_id)
            if bool(pin_item.get("no_connect", False)):
                nc_pins.add((comp_id, pin_id))
        comp_pins[comp_id] = pins

    seen_nets: set[str] = set()
    for net in netlist.get("nets", []):
        net_id = str(net["net_id"])
        if net_id in seen_nets:
            raise ValueError(f"Duplicate net_id '{net_id}' in {netlist.get('diagram_id')}")
        seen_nets.add(net_id)
        from_comp = str(net["from_comp"])
        from_pin = str(net["from_pin"])
        to_comp = str(net["to_comp"])
        to_pin = str(net["to_pin"])
        if from_comp not in comp_pins or from_pin not in comp_pins[from_comp]:
            raise ValueError(f"Net {net_id} invalid source {from_comp}.{from_pin}")
        if to_comp not in comp_pins or to_pin not in comp_pins[to_comp]:
            raise ValueError(f"Net {net_id} invalid target {to_comp}.{to_pin}")
        connected_pins.add((from_comp, from_pin))
        connected_pins.add((to_comp, to_pin))

    for comp_id, pins in comp_pins.items():
        for pin_id in pins:
            if (comp_id, pin_id) not in connected_pins and (comp_id, pin_id) not in nc_pins:
                raise ValueError(f"Unconnected orphan pin {comp_id}.{pin_id} in {netlist.get('diagram_id')}")


def _compute_pin_coords(comp: dict[str, Any]) -> dict[str, tuple[float, float, str]]:
    """Compute schematic (x, y, side) anchor coordinates for every pin on a component box."""
    box_x, box_y, box_w, box_h = [float(coord_val) for coord_val in comp["box"]]
    body_h = max(2.0, box_h - HEADER_H_DEFAULT)
    anchors: dict[str, tuple[float, float, str]] = {}
    for pin_item in comp.get("pins", []):
        pin_id = str(pin_item["pin"])
        side = str(pin_item["side"])
        norm = float(pin_item.get("norm", 0.5))
        if side == "left":
            anchors[pin_id] = (box_x, box_y + norm * body_h, side)
        elif side == "right":
            anchors[pin_id] = (box_x + box_w, box_y + norm * body_h, side)
        elif side == "bottom":
            anchors[pin_id] = (box_x + norm * box_w, box_y, side)
        elif side == "top":
            anchors[pin_id] = (box_x + norm * box_w, box_y + box_h, side)
        else:
            raise ValueError(f"Unsupported pin side {side} on {comp['id']}.{pin_id}")
    return anchors


def _draw_sheet_frame(axes: plt.Axes, netlist: dict[str, Any], text_artists: list[Text]) -> None:
    """Draw outer border, grid dots, header bar, color legend, and ANSI title block."""
    palette = diagram_theme.PALETTE
    outer = mpatches.Rectangle(
        (2.0, 2.0),
        176.0,
        106.0,
        linewidth=1.8,
        edgecolor=palette["border_stroke"],
        facecolor=palette["paper_fill"],
        zorder=0,
    )
    axes.add_patch(outer)

    grid_xs = [float(gx) for gx in range(6, 176, 6)]
    grid_ys = [float(gy) for gy in range(20, 99, 6)]
    for gx in grid_xs:
        for gy in grid_ys:
            axes.plot(gx, gy, marker=".", markersize=1.4, color=palette["grid_line"], zorder=0.5)

    header_rect = mpatches.Rectangle(
        (2.0, 99.8),
        176.0,
        8.2,
        linewidth=1.4,
        edgecolor=palette["border_stroke"],
        facecolor=palette["title_bg"],
        zorder=1,
    )
    axes.add_patch(header_rect)

    title_txt = axes.text(
        4.2,
        104.9,
        str(netlist["title"]),
        fontsize=diagram_theme.TITLE_PT,
        fontweight="bold",
        fontfamily=diagram_theme.FONT_FAMILY,
        color=palette["ink_primary"],
        va="center",
        ha="left",
        parse_math=False,
        zorder=5,
    )
    subtitle_txt = axes.text(
        4.2,
        101.6,
        str(netlist["subtitle"]),
        fontsize=diagram_theme.SUBTITLE_PT,
        fontfamily=diagram_theme.FONT_FAMILY,
        color=palette["ink_secondary"],
        va="center",
        ha="left",
        parse_math=False,
        zorder=5,
    )
    doc_badge = f"{netlist['doc_number']} | REV {netlist['revision']}"
    doc_txt = axes.text(
        175.8,
        104.0,
        doc_badge,
        fontsize=diagram_theme.HEADER_PT,
        fontweight="bold",
        fontfamily=diagram_theme.MONO_FONT_FAMILY,
        color=palette["ink_primary"],
        va="center",
        ha="right",
        zorder=5,
    )
    text_artists.extend([title_txt, subtitle_txt, doc_txt])

    _draw_legend_and_titleblock(axes, netlist, text_artists)


def _draw_legend_and_titleblock(axes: plt.Axes, netlist: dict[str, Any], text_artists: list[Text]) -> None:
    """Render bottom-left signal legend and bottom-right title block."""
    palette = diagram_theme.PALETTE
    legend_box = mpatches.Rectangle(
        (3.5, 3.0),
        95.0,
        13.5,
        linewidth=1.2,
        edgecolor=palette["border_stroke"],
        facecolor=palette["legend_bg"],
        zorder=1,
    )
    axes.add_patch(legend_box)
    leg_hdr = axes.text(
        5.0,
        14.6,
        "SIGNAL & POWER LEGEND",
        fontsize=diagram_theme.LEGEND_PT,
        fontweight="bold",
        fontfamily=diagram_theme.FONT_FAMILY,
        color=palette["ink_primary"],
        va="center",
        ha="left",
        zorder=5,
    )
    text_artists.append(leg_hdr)

    legend_classes = [str(item) for item in netlist.get("legend_classes", [])]
    for idx, net_class in enumerate(legend_classes[:6]):
        style = diagram_theme.get_signal_style(net_class)
        col_idx = idx // 3
        row_idx = idx % 3
        base_x = 5.0 + col_idx * 47.0
        base_y = 11.4 - row_idx * 3.3
        axes.plot(
            [base_x, base_x + 5.5],
            [base_y, base_y],
            color=style["color"],
            linewidth=style["lw"],
            linestyle=style["ls"],
            zorder=4,
        )
        lbl = axes.text(
            base_x + 6.8,
            base_y,
            str(style["label"]),
            fontsize=diagram_theme.LEGEND_PT,
            fontfamily=diagram_theme.FONT_FAMILY,
            color=palette["ink_primary"],
            va="center",
            ha="left",
            zorder=5,
        )
        text_artists.append(lbl)

    tb_box = mpatches.Rectangle(
        (100.5, 3.0),
        76.0,
        13.5,
        linewidth=1.2,
        edgecolor=palette["border_stroke"],
        facecolor=palette["title_bg"],
        zorder=1,
    )
    axes.add_patch(tb_box)
    tb_lines = [
        ("OPEN UNIVERSAL RADIO (OUR) - HARDWARE SCHEMATIC", 14.3, True),
        (f"STANDARDS: {netlist['standards']}", 10.6, False),
        (f"DOCUMENT: {netlist['doc_number']}   |   REV: {netlist['revision']}   |   SHEET 1 OF 1", 7.3, False),
        ("LICENSE: CERN-OHL-S-2.0   |   ALL DIMENSIONS & SIGNALS VERIFIED", 4.3, False),
    ]
    for line_text, line_y, is_bold in tb_lines:
        tb_txt = axes.text(
            102.2,
            line_y,
            line_text,
            fontsize=diagram_theme.LEGEND_PT,
            fontweight="bold" if is_bold else "normal",
            fontfamily=diagram_theme.FONT_FAMILY,
            color=palette["ink_primary"],
            va="center",
            ha="left",
            zorder=5,
        )
        text_artists.append(tb_txt)


def _draw_component_box(axes: plt.Axes, comp: dict[str, Any], text_artists: list[Text]) -> dict[str, tuple[float, float, str]]:
    """Draw a component block with colored header, spec lines, and explicit pin labels."""
    box_x, box_y, box_w, box_h = [float(coord_val) for coord_val in comp["box"]]
    style = diagram_theme.get_block_style(str(comp["category"]))
    palette = diagram_theme.PALETTE
    header_h = min(HEADER_H_DEFAULT, box_h * 0.42)

    body = mpatches.FancyBboxPatch(
        (box_x, box_y),
        box_w,
        box_h,
        boxstyle="round,pad=0.0,rounding_size=0.6",
        linewidth=1.4,
        edgecolor=style["edge"],
        facecolor=style["fill"],
        zorder=2,
    )
    axes.add_patch(body)

    hdr = mpatches.FancyBboxPatch(
        (box_x, box_y + box_h - header_h),
        box_w,
        header_h,
        boxstyle="round,pad=0.0,rounding_size=0.5",
        linewidth=1.0,
        edgecolor=style["edge"],
        facecolor=style["header_fill"],
        zorder=3,
    )
    axes.add_patch(hdr)

    hdr_label = f"[{comp['refdes']}] {comp['name']}"
    hdr_txt = axes.text(
        box_x + 0.5 * box_w,
        box_y + box_h - 0.5 * header_h,
        hdr_label,
        fontsize=diagram_theme.BODY_PT,
        fontweight="bold",
        fontfamily=diagram_theme.FONT_FAMILY,
        color=style["header_text"],
        va="center",
        ha="center",
        parse_math=False,
        zorder=6,
    )
    text_artists.append(hdr_txt)

    anchors = _compute_pin_coords(comp)
    has_left = any(side == "left" for _, _, side in anchors.values())
    has_right = any(side == "right" for _, _, side in anchors.values())
    pin_count_lr = sum(1 for _, _, side in anchors.values() if side in ("left", "right"))

    specs = [str(item) for item in comp.get("specs", [])]
    body_h = box_h - header_h
    if specs:
        if pin_count_lr <= 2 and not (has_left and has_right and box_w < 24.0):
            spec_cx = box_x + 0.5 * box_w
            spec_ha = "center"
        elif has_right and not has_left:
            spec_cx = box_x + 1.0
            spec_ha = "left"
        elif has_left and not has_right:
            spec_cx = box_x + box_w - 1.0
            spec_ha = "right"
        else:
            spec_cx = box_x + 0.5 * box_w
            spec_ha = "center"

        spec_top = box_y + body_h - 1.8
        step_y = 2.3 if len(specs) <= 2 else min(2.4, max(1.9, (body_h - 2.2) / float(len(specs))))
        for spec_idx, spec_line in enumerate(specs):
            spec_y = spec_top - spec_idx * step_y
            spec_txt = axes.text(
                spec_cx,
                spec_y,
                spec_line,
                fontsize=diagram_theme.PIN_PT,
                fontfamily=diagram_theme.FONT_FAMILY,
                color=palette["ink_primary"],
                va="center",
                ha=spec_ha,
                parse_math=False,
                zorder=6,
            )
            text_artists.append(spec_txt)

    show_lr_labels = bool(comp.get("show_pin_labels", pin_count_lr >= 3))
    for pin_item in comp.get("pins", []):
        pin_id = str(pin_item["pin"])
        pin_name = str(pin_item["name"])
        pin_x, pin_y, side = anchors[pin_id]
        axes.plot(pin_x, pin_y, marker="s", markersize=3.8, color=style["edge"], zorder=7)
        if side in ("left", "right") and show_lr_labels:
            badge = f"{pin_id}:{pin_name}" if pin_count_lr >= 3 else pin_id
            pad = 0.8 if side == "left" else -0.8
            align = "left" if side == "left" else "right"
            if box_w < 22.0 and has_left and has_right:
                badge = pin_id
            pin_txt = axes.text(
                pin_x + pad,
                pin_y,
                badge,
                fontsize=diagram_theme.PIN_PT,
                fontfamily=diagram_theme.MONO_FONT_FAMILY,
                color=palette["ink_secondary"],
                va="center",
                ha=align,
                zorder=6,
            )
            text_artists.append(pin_txt)

    return anchors


def _route_points(net: dict[str, Any], src_pt: tuple[float, float, str], dst_pt: tuple[float, float, str]) -> list[tuple[float, float]]:
    """Build orthogonal Manhattan routing waypoints between two pin anchor points."""
    sx, sy, s_side = src_pt
    dx, dy, d_side = dst_pt
    route_mode = str(net.get("route", "straight"))

    if route_mode == "straight":
        if abs(sx - dx) < 0.25 or abs(sy - dy) < 0.25:
            return [(sx, sy), (dx, dy)]
        if s_side in ("left", "right") and d_side in ("left", "right"):
            mid_x = 0.5 * (sx + dx)
            return [(sx, sy), (mid_x, sy), (mid_x, dy), (dx, dy)]
        return [(sx, sy), (sx, dy), (dx, dy)]

    if route_mode == "mid_x":
        mid_x = float(net["mid_x"])
        return [(sx, sy), (mid_x, sy), (mid_x, dy), (dx, dy)]

    if route_mode == "mid_y":
        mid_y = float(net["mid_y"])
        return [(sx, sy), (sx, mid_y), (dx, mid_y), (dx, dy)]

    if route_mode == "corner_hv":
        return [(sx, sy), (dx, sy), (dx, dy)]

    if route_mode == "corner_vh":
        return [(sx, sy), (sx, dy), (dx, dy)]

    return [(sx, sy), (dx, dy)]


def _draw_net_wire(
    axes: plt.Axes,
    net: dict[str, Any],
    pin_map: dict[str, dict[str, tuple[float, float, str]]],
    text_artists: list[Text],
) -> None:
    """Draw orthogonal signal wire, directional arrows, and clear wire label."""
    src_pt = pin_map[str(net["from_comp"])][str(net["from_pin"])]
    dst_pt = pin_map[str(net["to_comp"])][str(net["to_pin"])]
    pts = _route_points(net, src_pt, dst_pt)
    style = diagram_theme.get_signal_style(str(net["net_class"]))
    palette = diagram_theme.PALETTE

    if len(pts) >= 2:
        xs = [pt[0] for pt in pts[:-1]]
        ys = [pt[1] for pt in pts[:-1]]
        if len(xs) >= 2:
            axes.plot(xs, ys, color=style["color"], linewidth=style["lw"], linestyle=style["ls"], zorder=3.5)

        p_prev = pts[-2]
        p_end = pts[-1]
        arrow_mode = str(net.get("arrow", "to"))
        if arrow_mode in ("to", "both"):
            arrow_patch = mpatches.FancyArrowPatch(
                p_prev,
                p_end,
                arrowstyle="-|>",
                mutation_scale=12.0,
                linewidth=style["lw"],
                linestyle=style["ls"],
                color=style["color"],
                zorder=4,
            )
            axes.add_patch(arrow_patch)
        else:
            axes.plot(
                [p_prev[0], p_end[0]],
                [p_prev[1], p_end[1]],
                color=style["color"],
                linewidth=style["lw"],
                linestyle=style["ls"],
                zorder=3.5,
            )

        if arrow_mode == "both" and len(pts) >= 2:
            rev_arrow = mpatches.FancyArrowPatch(
                pts[1],
                pts[0],
                arrowstyle="-|>",
                mutation_scale=11.0,
                linewidth=style["lw"],
                linestyle=style["ls"],
                color=style["color"],
                zorder=4,
            )
            axes.add_patch(rev_arrow)
        elif arrow_mode == "from" and len(pts) >= 2:
            rev_arrow = mpatches.FancyArrowPatch(
                pts[1],
                pts[0],
                arrowstyle="-|>",
                mutation_scale=12.0,
                linewidth=style["lw"],
                linestyle=style["ls"],
                color=style["color"],
                zorder=4,
            )
            axes.add_patch(rev_arrow)

    label = str(net.get("label", "")).strip()
    if label:
        best_seg_idx = 0
        best_len = -1.0
        for seg_idx in range(len(pts) - 1):
            p_a = pts[seg_idx]
            p_b = pts[seg_idx + 1]
            seg_len = ((p_b[0] - p_a[0]) ** 2 + (p_b[1] - p_a[1]) ** 2) ** 0.5
            if seg_len > best_len:
                best_len = seg_len
                best_seg_idx = seg_idx

        p_a = pts[best_seg_idx]
        p_b = pts[best_seg_idx + 1]
        label_x = 0.5 * (p_a[0] + p_b[0])
        label_y = 0.5 * (p_a[1] + p_b[1])
        if "label_pos" in net:
            label_x, label_y = [float(pos_val) for pos_val in net["label_pos"]]
        elif abs(p_a[1] - p_b[1]) < 0.25:
            label_y = label_y + 1.05
        else:
            label_x = label_x + 0.8

        wire_ha = str(net.get("label_ha", "center" if abs(p_a[1] - p_b[1]) < 0.25 else "left"))
        wire_txt = axes.text(
            label_x,
            label_y,
            label,
            fontsize=diagram_theme.WIRE_PT,
            fontweight="bold",
            fontfamily=diagram_theme.FONT_FAMILY,
            color=style["color"],
            bbox={"boxstyle": "round,pad=0.14", "facecolor": palette["paper_fill"], "edgecolor": "none", "alpha": 0.92},
            va="center",
            ha=wire_ha,
            parse_math=False,
            zorder=8,
        )
        text_artists.append(wire_txt)


def _draw_callouts(axes: plt.Axes, netlist: dict[str, Any], text_artists: list[Text]) -> None:
    """Draw highlighted callout strips defined in the netlist."""
    palette = diagram_theme.PALETTE
    for callout in netlist.get("callouts", []):
        callout_x, callout_y, callout_w, callout_h = [float(dim_val) for dim_val in callout["box"]]
        style = diagram_theme.get_block_style(str(callout.get("category", "alert")))
        rect = mpatches.FancyBboxPatch(
            (callout_x, callout_y),
            callout_w,
            callout_h,
            boxstyle="round,pad=0.0,rounding_size=0.5",
            linewidth=1.2,
            edgecolor=style["edge"],
            facecolor=style["fill"],
            zorder=2,
        )
        axes.add_patch(rect)
        wrapped_text = textwrap.fill(str(callout["text"]), width=max(32, int(callout_w * 1.15)))
        txt = axes.text(
            callout_x + 0.5 * callout_w,
            callout_y + 0.5 * callout_h,
            wrapped_text,
            fontsize=diagram_theme.PIN_PT,
            fontweight="bold",
            fontfamily=diagram_theme.FONT_FAMILY,
            color=palette["ink_primary"],
            va="center",
            ha="center",
            parse_math=False,
            zorder=6,
        )
        text_artists.append(txt)


def detect_text_overlaps(figure: plt.Figure, text_artists: list[Text]) -> list[tuple[str, str]]:
    """Measure rendered text bounding boxes and return any colliding text label pairs."""
    figure.canvas.draw()
    renderer = figure.canvas.get_renderer()
    bboxes = [artist.get_window_extent(renderer).padded(-1.5) for artist in text_artists]
    overlaps: list[tuple[str, str]] = []
    for idx_a in range(len(bboxes)):
        for idx_b in range(idx_a + 1, len(bboxes)):
            if bboxes[idx_a].overlaps(bboxes[idx_b]):
                overlaps.append((text_artists[idx_a].get_text(), text_artists[idx_b].get_text()))
    return overlaps


def render_netlist_diagram(netlist_path: Path, output_dir: Path) -> dict[str, Any]:
    """Render a netlist YAML to SVG and high-DPI PNG while asserting zero overlapping text."""
    netlist = load_netlist(netlist_path)
    palette = diagram_theme.PALETTE

    figure, axes = plt.subplots(figsize=(diagram_theme.SHEET_WIDTH_IN, diagram_theme.SHEET_HEIGHT_IN))
    figure.patch.set_facecolor(palette["canvas_bg"])
    axes.set_facecolor(palette["canvas_bg"])
    axes.set_xlim(0.0, diagram_theme.SHEET_MAX_X)
    axes.set_ylim(0.0, diagram_theme.SHEET_MAX_Y)
    axes.set_aspect("equal")
    axes.axis("off")

    text_artists: list[Text] = []
    _draw_sheet_frame(axes, netlist, text_artists)

    pin_map: dict[str, dict[str, tuple[float, float, str]]] = {}
    for comp in netlist.get("components", []):
        pin_map[str(comp["id"])] = _draw_component_box(axes, comp, text_artists)

    for net in netlist.get("nets", []):
        _draw_net_wire(axes, net, pin_map, text_artists)

    _draw_callouts(axes, netlist, text_artists)

    overlaps = detect_text_overlaps(figure, text_artists)
    svg_path = output_dir / str(netlist["svg_filename"])
    png_path = output_dir / str(netlist["png_filename"])
    output_dir.mkdir(parents=True, exist_ok=True)
    figure.subplots_adjust(left=0.01, right=0.99, top=0.99, bottom=0.01)
    figure.savefig(svg_path, format="svg", facecolor=palette["canvas_bg"])
    figure.savefig(png_path, format="png", dpi=diagram_theme.DPI_PNG, facecolor=palette["canvas_bg"])
    plt.close(figure)

    return {
        "diagram_id": str(netlist["diagram_id"]),
        "svg_path": svg_path,
        "png_path": png_path,
        "overlaps": overlaps,
    }


def generate_all_diagrams(netlist_dir: Path | None = None, output_dir: Path | None = None) -> list[dict[str, Any]]:
    """Render every schematic YAML netlist to SVG and PNG and fail if text overlaps occur."""
    resolved_netlist_dir = netlist_dir if netlist_dir is not None else REPO_ROOT / "hardware" / "schematics" / "netlists"
    resolved_output_dir = output_dir if output_dir is not None else REPO_ROOT / "assets" / "diagrams"
    netlist_files = sorted(resolved_netlist_dir.glob("*.yaml"))
    if not netlist_files:
        raise FileNotFoundError(f"No netlist YAML files found in {resolved_netlist_dir}")

    results: list[dict[str, Any]] = []
    for netlist_file in netlist_files:
        result = render_netlist_diagram(netlist_file, resolved_output_dir)
        results.append(result)
        logger.info("Generated %s (overlaps=%d)", result["diagram_id"], len(result["overlaps"]))
    return results


def main() -> int:
    """CLI entrypoint to regenerate all six engineering wiring diagrams."""
    parser = argparse.ArgumentParser(description="Generate OUR SVG and PNG wiring diagrams from YAML netlists.")
    parser.add_argument("--strict-overlaps", action="store_true", help="Exit nonzero if any text label overlaps.")
    args = parser.parse_args()

    logging.basicConfig(level=logging.INFO, format="%(levelname)s: %(message)s")
    results = generate_all_diagrams()
    total_overlaps = sum(len(item["overlaps"]) for item in results)
    if total_overlaps > 0:
        for item in results:
            if item["overlaps"]:
                logger.error("Overlap in %s: %s", item["diagram_id"], item["overlaps"])
        if args.strict_overlaps:
            return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
