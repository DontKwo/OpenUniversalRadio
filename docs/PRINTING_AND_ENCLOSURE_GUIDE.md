# 3D Printing and Enclosure Guide

Every Open Universal Radio enclosure and modular accessory lives under [hardware/cad/stl/](../hardware/cad/stl/our_nano_base_sled.stl) as verified watertight binary `.stl` files and parametric OpenSCAD sources under [hardware/cad/scad/](../hardware/cad/scad/our_nano.scad). Every single printable piece fits a standard `220 x 220 x 220 mm` hobby 3D printer bed.

![OUR All Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

> **Important**: Files ending in `*_assembly.stl` (such as `our_field_assembly.stl`) are multi-body digital inspection assemblies. Print the individual split part files listed in the tables below, not the `*_assembly.stl` files.

---

## Recommended Slicer Settings & Fasteners

| Parameter | Standard Enclosures (`Nano`, `Field`, `Pro`, `Apex`, Accessories) | Handheld Pocket (`OUR-Pocket`) |
| :--- | :--- | :--- |
| **Filament Material** | PETG or ASA (avoid PLA: car cabins and SDR dongles deform PLA) | PETG or matte ASA |
| **Nozzle & Layer Height** | `0.40 mm` nozzle, `0.20 mm` layer height | `0.40 mm` nozzle, `0.16 mm` - `0.20 mm` layer height |
| **Walls / Perimeters** | `4` perimeters (`3.0 mm` nominal CAD walls) | `4` perimeters (`2.6 mm` nominal CAD walls) |
| **Infill & Top/Bottom** | `25%` gyroid infill, `4` top / `4` bottom solid layers | `30%` gyroid infill, `4` top / `4` bottom solid layers |
| **Dovetail Clearance** | `0.25 mm` per-side CAD offset (do not scale X/Y independently) | Snap/screw bosses verified in [cad_specs.py](../hardware/cad/cad_specs.py) |
| **Brass Inserts** | Press standard `M3 x 5.0 mm` heat-set inserts into `4.0 mm` bores (`8.4 mm` boss OD) | Same `M3` brass heat-set inserts + `M3 x 12 mm` socket cap screws |
| **Tripod Thread Mount** | `1/4-20` brass camera nut or heated insert into `8.2 mm` tripod boss | External cold-shoe or gimbal via `acc_phone_tablet_gimbal.stl` |

---

## Radio Enclosure Print Plates

### Tier 1/2: `OUR-Nano` (`128 x 78 x 34 mm` Assembled)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Supports | Fasteners Required |
| :--- | :--- | :--- | :--- | :--- |
| [our_nano_base_sled.stl](../hardware/cad/stl/our_nano_base_sled.stl) | `128.0 x 78.0 x 20.0` | Flat base down | None | 4x M3 heat-set inserts |
| [our_nano_top_guard.stl](../hardware/cad/stl/our_nano_top_guard.stl) | `128.0 x 78.0 x 18.0` | Top face down | None | 4x `M3 x 8 mm` socket screws |

### Tier 3 Class 3 Handheld: `OUR-Pocket` (`118 x 68 x 33 mm` Assembled)

![OUR-Pocket 4-View CAD](../assets/cad/cad_03_our_pocket_views.png)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Supports | Fasteners Required |
| :--- | :--- | :--- | :--- | :--- |
| [our_pocket_front_shell.stl](../hardware/cad/stl/our_pocket_front_shell.stl) | `118.0 x 68.0 x 15.0` | Display bezel face down | Touching buildplate (screen lip) | 4x M3 inserts |
| [our_pocket_rear_shell.stl](../hardware/cad/stl/our_pocket_rear_shell.stl) | `118.0 x 68.0 x 21.0` | Flat rear back down | None | 4x `M3 x 12 mm` socket screws |
| [our_pocket_vfo_knob.stl](../hardware/cad/stl/our_pocket_vfo_knob.stl) | `24.0 x 24.0 x 12.0` | Knurled top up | None | Press fit on `EC11` D-shaft |

### Tier 4 Portable Station: `OUR-Field` (`216 x 146 x 62 mm` Assembled)

![OUR-Field Exploded CAD](../assets/cad/cad_05_our_field_exploded.png)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Supports | Fasteners Required |
| :--- | :--- | :--- | :--- | :--- |
| [our_field_front_bezel.stl](../hardware/cad/stl/our_field_front_bezel.stl) | `216.0 x 146.0 x 22.0` | Bezel face down | None | 4x `M3 x 6 mm` LCD + 6x M3 perimeter inserts |
| [our_field_rear_chassis.stl](../hardware/cad/stl/our_field_rear_chassis.stl) | `216.0 x 146.0 x 40.0` | Rear wall down (dovetail vertical) | Minimal (side vents) | 6x `M3 x 14 mm` perimeter screws + SBC M3 standoffs |
| [our_field_kickstand.stl](../hardware/cad/stl/our_field_kickstand.stl) | `154.0 x 96.0 x 12.0` | Flat face down | None | 2x `M3 x 16 mm` hinge bolts + locknuts |
| [our_field_vfo_knob.stl](../hardware/cad/stl/our_field_vfo_knob.stl) | `38.0 x 38.0 x 16.0` | Top face up | None | `M3` set screw or press fit |

### Tier 5 100 W Go-Box: `OUR-Pro` (`340 x 250 x 135 mm` Chassis Split Panels `<= 215 mm`)

![OUR-Pro Go-Box CAD](../assets/cad/cad_06_our_pro_gobox_views.png)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Supports | Notes |
| :--- | :--- | :--- | :--- | :--- |
| [our_pro_front_panel.stl](../hardware/cad/stl/our_pro_front_panel.stl) | `208.0 x 126.0 x 26.0` | Front face down | None | Holds Powerpole bezel, DE-9 panel port, Arm switch, E-STOP |
| [our_pro_pa_duct.stl](../hardware/cad/stl/our_pro_pa_duct.stl) | `196.0 x 142.0 x 72.0` | Fan flange down | None | Channels forced airflow across P2 heatsink fins |
| [our_pro_battery_cradle.stl](../hardware/cad/stl/our_pro_battery_cradle.stl) | `188.0 x 114.0 x 68.0` | Flat base down | None | Clamps 20 Ah `12.8 V` LiFePO4 pack to 2020 extrusion rail |

### Tier 6 3U Base Rack: `OUR-Apex` (`482.6 x 320 x 132.5 mm` Split Panels `<= 215 mm`)

![OUR-Apex 3U Rack CAD](../assets/cad/cad_07_our_apex_rack3u_views.png)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Supports | Notes |
| :--- | :--- | :--- | :--- | :--- |
| [our_apex_rack_ear_left.stl](../hardware/cad/stl/our_apex_rack_ear_left.stl) | `135.3 x 142.0 x 132.5` | Front rack ear down | None | EIA-310 19-inch 3U left rack flange + side brace |
| [our_apex_rack_ear_right.stl](../hardware/cad/stl/our_apex_rack_ear_right.stl) | `135.3 x 142.0 x 132.5` | Front rack ear down | None | EIA-310 19-inch 3U right rack flange + handle lug |
| [our_apex_center_bezel.stl](../hardware/cad/stl/our_apex_center_bezel.stl) | `211.5 x 34.0 x 132.5` | Front face down | None | Bolts between left/right rack ears; mounts redundant safety switches |
| [our_apex_kraken_tray.stl](../hardware/cad/stl/our_apex_kraken_tray.stl) | `206.0 x 198.0 x 56.0` | Tray bottom down | None | Isolates 5-channel KrakenSDR + GPSDO + SMA array fans |

---

## Modular Station Accessories Print Plates

![Modular Accessories CAD Catalog](../assets/cad/cad_08_accessories_catalog.png)

| Printable STL File | Envelope (`W x D x H` mm) | Bed Orientation | Function & Fit Notes |
| :--- | :--- | :--- | :--- |
| [acc_safety_controller_box.stl](../hardware/cad/stl/acc_safety_controller_box.stl) | `115.0 x 78.0 x 38.0` | Base down | Houses RP2040, watchdog, analog SWR board, PC817, DE-9 port (`20.0 x 11.4 mm`), Arm/E-STOP switches |
| [acc_safety_controller_lid.stl](../hardware/cad/stl/acc_safety_controller_lid.stl) | `95.0 x 78.0 x 3.0` | Flat face down | Mates to `acc_safety_controller_box.stl` with aligned M3 screws |
| [acc_lpf_filter_bank.stl](../hardware/cad/stl/acc_lpf_filter_bank.stl) | `145.0 x 95.0 x 40.0` | Base down | Line internal compartments with adhesive copper foil tape for inter-filter RF shielding |
| [acc_swr_coupler_bridge.stl](../hardware/cad/stl/acc_swr_coupler_bridge.stl) | `86.0 x 54.0 x 32.0` | Base down | Mounts Stockton dual-toroid PCB with N-type connectors & `FWD`/`REF` SMA taps |
| [acc_vdipole_mast_hub.stl](../hardware/cad/stl/acc_vdipole_mast_hub.stl) | `92.0 x 74.0 x 42.0` | Tripod base down | Locks whip elements at `120 deg` (`60 deg` arms) for 137 MHz circular-ish reception |
| [acc_magloop_drive_bracket.stl](../hardware/cad/stl/acc_magloop_drive_bracket.stl) | `110.0 x 84.0 x 48.0` | Flat base down | Couples NEMA-17 stepper shaft via flexible jaw coupler to tuning capacitor |
| [acc_phone_tablet_gimbal.stl](../hardware/cad/stl/acc_phone_tablet_gimbal.stl) | `125.0 x 72.0 x 44.0` | Back rail down | Universal `1/4-20` + cold-shoe phone/tablet clamp for tethered portable field rigs |
| [acc_usb_pd_battery_sled.stl](../hardware/cad/stl/acc_usb_pd_battery_sled.stl) | `152.0 x 76.0 x 36.0` | Back rail flat | Precision `0.25 mm` dovetail mates cleanly with `OUR-Field` rear chassis rail |
| [acc_dummy_load_shroud.stl](../hardware/cad/stl/acc_dummy_load_shroud.stl) | `138.0 x 82.0 x 82.0` | Bottom bezel down | Print in **ASA** (higher glass transition temp than PETG) around hot finned resistors |

---

## Customizing CAD Parameters & Verifying Watertightness

1. Inspect [cad_specs.py](../hardware/cad/cad_specs.py) for shared tolerance constants (`SLIDING_CLEARANCE_MM = 0.25`, `MIN_WALL_MM = 2.4`, `PRINT_BED_MAX_MM = 220.0`).
2. Edit matching parametric OpenSCAD sources in [hardware/cad/scad/](../hardware/cad/scad/our_field.scad) or generator modules in [cad_radios.py](../hardware/cad/cad_radios.py) and [cad_accessories.py](../hardware/cad/cad_accessories.py).
3. Regenerate `.scad`, binary `.stl`, and `.png` sheets, then verify strictly watertight 2-manifold geometry and bed envelope compliance via [Developer Guide](DEVELOPMENT.md):

```bash
uv run --no-project --python "<python_exe>" python hardware/cad/generate_cad.py
uv run --no-project --python "<python_exe>" python -m pytest tests/test_cad_mechanical.py -v
```

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Accessories Guide](ACCESSORIES_GUIDE.md)
- [Designer Guide](DESIGNER_GUIDE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Security Policy](../SECURITY.md)
