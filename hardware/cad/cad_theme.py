"""Color and material theme tokens for Open Universal Radio CAD."""

from typing import Final


CANVAS_BG_HEX: Final[str] = "#F4F6F9"
PANEL_BG_HEX: Final[str] = "#FFFFFF"
PANEL_BORDER_HEX: Final[str] = "#CBD5E1"
GRID_LINE_HEX: Final[str] = "#E2E8F0"
TITLE_TEXT_HEX: Final[str] = "#0F172A"
SUBTITLE_TEXT_HEX: Final[str] = "#475569"
DIM_LINE_HEX: Final[str] = "#1D4ED8"
DIM_HIGHLIGHT_HEX: Final[str] = "#D97706"
CALLOUT_ACCENT_HEX: Final[str] = "#0F766E"
AIRFLOW_COOL_HEX: Final[str] = "#0284C7"
AIRFLOW_HOT_HEX: Final[str] = "#DC2626"
SILHOUETTE_EDGE_HEX: Final[str] = "#1E293B"
CREASE_EDGE_HEX: Final[str] = "#334155"

MAT_CHASSIS_CHARCOAL: Final[int] = 0
MAT_CHASSIS_SLATE: Final[int] = 1
MAT_BEZEL_DARK: Final[int] = 2
MAT_ALUMINUM_RAW: Final[int] = 3
MAT_COPPER_RF: Final[int] = 4
MAT_BRASS_INSERT: Final[int] = 5
MAT_PCB_SOLDERMASK: Final[int] = 6
MAT_DISPLAY_GLASS: Final[int] = 7
MAT_DISPLAY_ACTIVE: Final[int] = 8
MAT_ACCENT_BLUE: Final[int] = 9
MAT_SAFETY_RED: Final[int] = 10
MAT_SAFETY_AMBER: Final[int] = 11
MAT_STEEL_HARDWARE: Final[int] = 12

MATERIAL_HEX_MAP: Final[dict[int, str]] = {
    MAT_CHASSIS_CHARCOAL: "#3A424E",
    MAT_CHASSIS_SLATE: "#525D6D",
    MAT_BEZEL_DARK: "#242B35",
    MAT_ALUMINUM_RAW: "#B8C4D0",
    MAT_COPPER_RF: "#C87533",
    MAT_BRASS_INSERT: "#D4A037",
    MAT_PCB_SOLDERMASK: "#1B6B44",
    MAT_DISPLAY_GLASS: "#111827",
    MAT_DISPLAY_ACTIVE: "#1E3A5F",
    MAT_ACCENT_BLUE: "#2563EB",
    MAT_SAFETY_RED: "#DC2626",
    MAT_SAFETY_AMBER: "#F59E0B",
    MAT_STEEL_HARDWARE: "#8A95A5",
}


def hex_to_rgb_float(hex_color: str) -> tuple[float, float, float]:
    """Convert a #RRGGBB hex string to normalized RGB floats."""
    cleaned = hex_color.lstrip("#")
    red_val = int(cleaned[0:2], 16) / 255.0
    green_val = int(cleaned[2:4], 16) / 255.0
    blue_val = int(cleaned[4:6], 16) / 255.0
    return (red_val, green_val, blue_val)


def get_material_rgb(material_id: int) -> tuple[float, float, float]:
    """Return normalized RGB float tuple for a CAD material token ID."""
    hex_code = MATERIAL_HEX_MAP.get(material_id, MATERIAL_HEX_MAP[MAT_CHASSIS_CHARCOAL])
    return hex_to_rgb_float(hex_code)
