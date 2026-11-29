"""Central theme tokens for Open Universal Radio engineering wiring diagrams."""

from typing import Any

FONT_FAMILY = "DejaVu Sans"
MONO_FONT_FAMILY = "DejaVu Sans Mono"

SHEET_WIDTH_IN = 18.0
SHEET_HEIGHT_IN = 11.0
SHEET_MAX_X = 180.0
SHEET_MAX_Y = 110.0
DPI_PNG = 200

TITLE_PT = 14.5
SUBTITLE_PT = 10.0
HEADER_PT = 10.8
BODY_PT = 9.5
PIN_PT = 9.0
WIRE_PT = 9.0
LEGEND_PT = 9.2

PALETTE: dict[str, str] = {
    "canvas_bg": "#F8FAFC",
    "paper_fill": "#FFFFFF",
    "border_stroke": "#1E293B",
    "grid_line": "#E2E8F0",
    "title_bg": "#EFF6FF",
    "legend_bg": "#F1F5F9",
    "callout_bg": "#FEF3C7",
    "callout_edge": "#B45309",
    "ink_primary": "#0F172A",
    "ink_secondary": "#334155",
    "ink_muted": "#475569",
    "ink_white": "#FFFFFF",
}

SIGNAL_STYLES: dict[str, dict[str, Any]] = {
    "rf_tx": {
        "color": "#DC2626",
        "lw": 2.4,
        "ls": "-",
        "label": "RF TX Path (50 ohm Coax)",
    },
    "rf_rx": {
        "color": "#0369A1",
        "lw": 2.0,
        "ls": "-",
        "label": "RF RX Path (50 ohm Low-Noise)",
    },
    "safety_interlock": {
        "color": "#C2410C",
        "lw": 2.3,
        "ls": "-",
        "label": "Safety Interlock / Keying Loop",
    },
    "power_hv": {
        "color": "#6D28D9",
        "lw": 2.6,
        "ls": "-",
        "label": "50V DC / Mains High Power",
    },
    "power_13v8": {
        "color": "#B45309",
        "lw": 2.4,
        "ls": "-",
        "label": "13.8V DC Station Rail (PP45)",
    },
    "power_5v": {
        "color": "#0F766E",
        "lw": 2.0,
        "ls": "-",
        "label": "5V / 12V USB-PD Rail",
    },
    "power_3v3": {
        "color": "#0D9488",
        "lw": 1.8,
        "ls": "-",
        "label": "3.3V / 3.7V LiPo Logic Rail",
    },
    "logic_digital": {
        "color": "#15803D",
        "lw": 1.7,
        "ls": "-",
        "label": "Digital Control (GPIO / SPI / I2C / BCD)",
    },
    "analog_sense": {
        "color": "#7E22CE",
        "lw": 1.7,
        "ls": "--",
        "label": "Analog Sense (FWD / REV SWR / NTC)",
    },
    "ground": {
        "color": "#334155",
        "lw": 2.0,
        "ls": "-",
        "label": "Ground / Shield Drain / Earth",
    },
}

BLOCK_FILLS: dict[str, dict[str, str]] = {
    "compute": {
        "fill": "#EFF6FF",
        "edge": "#1D4ED8",
        "header_fill": "#1E40AF",
        "header_text": "#FFFFFF",
    },
    "rf_tx": {
        "fill": "#FEF2F2",
        "edge": "#B91C1C",
        "header_fill": "#991B1B",
        "header_text": "#FFFFFF",
    },
    "rf_rx": {
        "fill": "#F0F9FF",
        "edge": "#0369A1",
        "header_fill": "#075985",
        "header_text": "#FFFFFF",
    },
    "safety": {
        "fill": "#FFF7ED",
        "edge": "#C2410C",
        "header_fill": "#9A3412",
        "header_text": "#FFFFFF",
    },
    "power": {
        "fill": "#FAF5FF",
        "edge": "#6D28D9",
        "header_fill": "#5B21B6",
        "header_text": "#FFFFFF",
    },
    "passive": {
        "fill": "#F0FDF4",
        "edge": "#15803D",
        "header_fill": "#166534",
        "header_text": "#FFFFFF",
    },
    "connector": {
        "fill": "#F1F5F9",
        "edge": "#334155",
        "header_fill": "#1E293B",
        "header_text": "#FFFFFF",
    },
    "alert": {
        "fill": "#FEF3C7",
        "edge": "#B45309",
        "header_fill": "#92400E",
        "header_text": "#FFFFFF",
    },
}


def get_signal_style(net_class: str) -> dict[str, Any]:
    """Return stroke color, width, linestyle, and legend label for a net class."""
    return SIGNAL_STYLES.get(net_class, SIGNAL_STYLES["logic_digital"])


def get_block_style(category: str) -> dict[str, str]:
    """Return fill, border edge, and header colors for a schematic block category."""
    return BLOCK_FILLS.get(category, BLOCK_FILLS["connector"])
