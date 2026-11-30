"""Parametric mechanical dimensions and tolerances for Open Universal Radio."""

from dataclasses import dataclass
from typing import Final


PRINT_BED_MAX_MM: Final[float] = 220.0
SPLIT_PANEL_MAX_MM: Final[float] = 215.0
MIN_WALL_MM: Final[float] = 2.4
DEFAULT_WALL_MM: Final[float] = 3.0
POCKET_WALL_MM: Final[float] = 2.6
SLIDING_CLEARANCE_MM: Final[float] = 0.25
MIN_MATING_TOL_MM: Final[float] = 0.20
MAX_MATING_TOL_MM: Final[float] = 0.35
ASSEMBLY_SEAM_MM: Final[float] = 0.02

M3_INSERT_BORE_MM: Final[float] = 4.0
M3_INSERT_DEPTH_MM: Final[float] = 5.0
M3_BOSS_OUTER_MM: Final[float] = 8.4
M3_CLEARANCE_HOLE_MM: Final[float] = 3.4
TRIPOD_BOSS_HOLE_MM: Final[float] = 6.35
TRIPOD_INSERT_BORE_MM: Final[float] = 8.2
SMA_BULKHEAD_BORE_MM: Final[float] = 6.7
DE9_CUTOUT_W_MM: Final[float] = 20.0
DE9_CUTOUT_H_MM: Final[float] = 11.4
DE9_MOUNT_PITCH_MM: Final[float] = 25.0
DE9_SCREW_BORE_MM: Final[float] = 3.2

DOVETAIL_MALE_ROOT_MM: Final[float] = 34.0
DOVETAIL_HEIGHT_MM: Final[float] = 5.0
DOVETAIL_FLARE_DEG: Final[float] = 45.0
DOVETAIL_MALE_CREST_MM: Final[float] = DOVETAIL_MALE_ROOT_MM + 2.0 * DOVETAIL_HEIGHT_MM
DOVETAIL_LENGTH_MM: Final[float] = 88.0
DOVETAIL_FEMALE_OPEN_MM: Final[float] = DOVETAIL_MALE_ROOT_MM + 2.0 * SLIDING_CLEARANCE_MM
DOVETAIL_FEMALE_DEPTH_MM: Final[float] = DOVETAIL_HEIGHT_MM + SLIDING_CLEARANCE_MM
DOVETAIL_FEMALE_BASE_MM: Final[float] = DOVETAIL_FEMALE_OPEN_MM + 2.0 * DOVETAIL_FEMALE_DEPTH_MM

VDIPOLE_INCLUDED_ANGLE_DEG: Final[float] = 120.0
VDIPOLE_ARM_ANGLE_DEG: Final[float] = 60.0


@dataclass(frozen=True)
class EnvelopeSpec:
    """Nominal bounding dimensions and wall specs for one CAD component."""

    name: str
    width_mm: float
    depth_mm: float
    height_mm: float
    wall_mm: float
    is_assembly: bool
    printable_limit_mm: float = PRINT_BED_MAX_MM


RADIO_ASSEMBLIES: Final[dict[str, EnvelopeSpec]] = {
    "our_nano_assembly": EnvelopeSpec("our_nano_assembly", 128.0, 78.0, 34.0, DEFAULT_WALL_MM, True),
    "our_pocket_assembly": EnvelopeSpec("our_pocket_assembly", 118.0, 68.0, 33.0, POCKET_WALL_MM, True),
    "our_field_assembly": EnvelopeSpec("our_field_assembly", 216.0, 146.0, 62.0, DEFAULT_WALL_MM, True),
    "our_pro_assembly": EnvelopeSpec("our_pro_assembly", 340.0, 250.0, 135.0, DEFAULT_WALL_MM, True),
    "our_apex_assembly": EnvelopeSpec("our_apex_assembly", 482.6, 320.0, 132.5, DEFAULT_WALL_MM, True),
}

RADIO_PRINTABLE_PARTS: Final[dict[str, EnvelopeSpec]] = {
    "our_nano_base_sled": EnvelopeSpec("our_nano_base_sled", 128.0, 78.0, 20.0, DEFAULT_WALL_MM, False),
    "our_nano_top_guard": EnvelopeSpec("our_nano_top_guard", 128.0, 78.0, 18.0, DEFAULT_WALL_MM, False),
    "our_pocket_front_shell": EnvelopeSpec("our_pocket_front_shell", 118.0, 68.0, 15.0, POCKET_WALL_MM, False),
    "our_pocket_rear_shell": EnvelopeSpec("our_pocket_rear_shell", 118.0, 68.0, 21.0, POCKET_WALL_MM, False),
    "our_pocket_vfo_knob": EnvelopeSpec("our_pocket_vfo_knob", 24.0, 24.0, 12.0, POCKET_WALL_MM, False),
    "our_field_front_bezel": EnvelopeSpec("our_field_front_bezel", 216.0, 146.0, 22.0, DEFAULT_WALL_MM, False),
    "our_field_rear_chassis": EnvelopeSpec("our_field_rear_chassis", 216.0, 146.0, 40.0, DEFAULT_WALL_MM, False),
    "our_field_kickstand": EnvelopeSpec("our_field_kickstand", 154.0, 96.0, 12.0, DEFAULT_WALL_MM, False),
    "our_field_vfo_knob": EnvelopeSpec("our_field_vfo_knob", 38.0, 38.0, 16.0, DEFAULT_WALL_MM, False),
    "our_pro_front_panel": EnvelopeSpec("our_pro_front_panel", 208.0, 126.0, 26.0, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_pro_pa_duct": EnvelopeSpec("our_pro_pa_duct", 196.0, 142.0, 72.0, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_pro_battery_cradle": EnvelopeSpec("our_pro_battery_cradle", 188.0, 114.0, 68.0, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_apex_rack_ear_left": EnvelopeSpec("our_apex_rack_ear_left", 135.3, 142.0, 132.5, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_apex_rack_ear_right": EnvelopeSpec("our_apex_rack_ear_right", 135.3, 142.0, 132.5, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_apex_center_bezel": EnvelopeSpec("our_apex_center_bezel", 211.5, 34.0, 132.5, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
    "our_apex_kraken_tray": EnvelopeSpec("our_apex_kraken_tray", 206.0, 198.0, 56.0, DEFAULT_WALL_MM, False, SPLIT_PANEL_MAX_MM),
}

ACCESSORY_PARTS: Final[dict[str, EnvelopeSpec]] = {
    "acc_safety_controller_box": EnvelopeSpec("acc_safety_controller_box", 115.0, 78.0, 38.0, DEFAULT_WALL_MM, False),
    "acc_lpf_filter_bank": EnvelopeSpec("acc_lpf_filter_bank", 145.0, 95.0, 40.0, DEFAULT_WALL_MM, False),
    "acc_swr_coupler_bridge": EnvelopeSpec("acc_swr_coupler_bridge", 86.0, 54.0, 32.0, DEFAULT_WALL_MM, False),
    "acc_vdipole_mast_hub": EnvelopeSpec("acc_vdipole_mast_hub", 92.0, 74.0, 42.0, DEFAULT_WALL_MM, False),
    "acc_magloop_drive_bracket": EnvelopeSpec("acc_magloop_drive_bracket", 110.0, 84.0, 48.0, DEFAULT_WALL_MM, False),
    "acc_phone_tablet_gimbal": EnvelopeSpec("acc_phone_tablet_gimbal", 125.0, 72.0, 44.0, DEFAULT_WALL_MM, False),
    "acc_usb_pd_battery_sled": EnvelopeSpec("acc_usb_pd_battery_sled", 152.0, 76.0, 36.0, DEFAULT_WALL_MM, False),
    "acc_dummy_load_shroud": EnvelopeSpec("acc_dummy_load_shroud", 138.0, 82.0, 82.0, DEFAULT_WALL_MM, False),
}

EXTRA_PRINTABLE_PARTS: Final[dict[str, EnvelopeSpec]] = {
    "acc_safety_controller_lid": EnvelopeSpec("acc_safety_controller_lid", 95.0, 78.0, 3.0, DEFAULT_WALL_MM, False),
}
