# 3D Printing and Enclosure Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Every Open Universal Radio enclosure and modular accessory lives under [hardware/cad/stl/](../hardware/cad/stl/our_nano_base_sled.stl) as verified watertight binary `.stl` files and parametric OpenSCAD sources under [hardware/cad/scad/](../hardware/cad/scad/our_nano.scad). Every printable piece fits a standard `220 x 220 x 220 mm` hobby 3D printer bed.

![OUR All Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

> **Important**: Files ending in `*_assembly.stl` are multi-body digital CAD inspection models. Print the individual split part files listed in the tables below, not the `*_assembly.stl` models.

---

## Print Plates at a Glance

| Configuration | Split Part Count | Recommended Material | Max Part Envelope | Supports Required? |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Nano** | 2 parts (Base + Top Guard) | PETG or ASA | 128 x 78 x 20 mm | None |
| **OUR-Pocket** | 3 parts (Front + Rear + Knob) | PETG or matte ASA | 118 x 68 x 21 mm | Touching buildplate only |
| **OUR-Field** | 4 parts (Bezel + Chassis + Kickstand + Knob) | PETG or ASA | 216 x 146 x 40 mm | Minimal (chassis side vents) |
| **OUR-Pro** | 4 split panels for 2020 frame | PETG or ASA | 215 x 165 x 4 mm | None |
| **OUR-Apex** | 3 parts (3U brackets + guides) | PETG or ASA | 133 x 120 x 35 mm | None |
| **Accessories** | 8 modular accessory housings | PETG or ASA | 152 x 76 x 36 mm | None |

---

## 3 Core Printing & Mechanical Rules

1. **Material Selection**: Use PETG or ASA. Avoid standard PLA; solar heating in field deployment or vehicle dashboards deforms PLA enclosures above 50 C.
2. **Standard M3 Heat-Set Inserts**: All screw bosses use 4.0 mm bore diameters with 8.4 mm outer diameter bosses sized for standard M3 x 5.0 mm threaded brass heat-set inserts.
3. **Verified 0.25 mm Dovetail Fit**: Dovetail rails and battery sleds use a verified 0.25 mm per-side sliding clearance. Do not scale X/Y dimensions independently.

---

## Detailed Slicer Settings & STL Manifests

<details>
<summary>Click to view Complete Slicer & Machine Settings</summary>

### Recommended Slicer Parameters

| Parameter | Standard Enclosures (`Nano`, `Field`, `Pro`, `Apex`, Accessories) | Handheld Pocket (`OUR-Pocket`) |
| :--- | :--- | :--- |
| **Filament Material** | PETG or ASA | PETG or matte ASA |
| **Nozzle & Layer Height** | 0.40 mm nozzle, 0.20 mm layer height | 0.40 mm nozzle, 0.16 mm - 0.20 mm |
| **Walls / Perimeters** | 4 perimeters (3.0 mm nominal CAD walls) | 4 perimeters (2.6 mm nominal CAD walls) |
| **Infill & Top/Bottom** | 25% gyroid infill, 4 top / 4 bottom solid layers | 30% gyroid infill, 4 top / 4 bottom layers |
| **Dovetail Clearance** | 0.25 mm per-side offset | Snap and screw bosses verified in `cad_specs.py` |
| **Brass Inserts** | Standard M3 x 5.0 mm inserts into 4.0 mm bores | Same M3 brass inserts + M3 x 12 mm screws |
| **Tripod Thread Mount** | 1/4-20 brass camera nut into 8.2 mm boss | Cold-shoe / gimbal via `acc_phone_tablet_gimbal.stl` |

</details>

<details>
<summary>Click to view OUR-Nano STL Print Manifest</summary>

### OUR-Nano Print Plate (128 x 78 x 34 mm Assembled)

| Printable STL File | Envelope (mm) | Bed Orientation | Fasteners Required |
| :--- | :--- | :--- | :--- |
| [our_nano_base_sled.stl](../hardware/cad/stl/our_nano_base_sled.stl) | 128 x 78 x 20 | Flat base down | 4x M3 heat-set inserts |
| [our_nano_top_guard.stl](../hardware/cad/stl/our_nano_top_guard.stl) | 128 x 78 x 18 | Top face down | 4x M3 x 8 mm socket screws |

</details>

<details>
<summary>Click to view OUR-Pocket STL Print Manifest</summary>

### OUR-Pocket Print Plate (118 x 68 x 33 mm Assembled)

![OUR-Pocket 4-View CAD](../assets/cad/cad_03_our_pocket_views.png)

| Printable STL File | Envelope (mm) | Bed Orientation | Fasteners Required |
| :--- | :--- | :--- | :--- |
| [our_pocket_front_shell.stl](../hardware/cad/stl/our_pocket_front_shell.stl) | 118 x 68 x 15 | Bezel face down | 4x M3 heat-set inserts |
| [our_pocket_rear_shell.stl](../hardware/cad/stl/our_pocket_rear_shell.stl) | 118 x 68 x 21 | Flat rear down | 4x M3 x 12 mm socket screws |
| [our_pocket_vfo_knob.stl](../hardware/cad/stl/our_pocket_vfo_knob.stl) | 24 x 24 x 12 | Knurled top up | Press fit on EC11 D-shaft |

</details>

<details>
<summary>Click to view OUR-Field STL Print Manifest</summary>

### OUR-Field Print Plate (216 x 146 x 62 mm Assembled)

![OUR-Field Exploded CAD](../assets/cad/cad_05_our_field_exploded.png)

| Printable STL File | Envelope (mm) | Bed Orientation | Fasteners Required |
| :--- | :--- | :--- | :--- |
| [our_field_front_bezel.stl](../hardware/cad/stl/our_field_front_bezel.stl) | 216 x 146 x 22 | Bezel face down | 4x M3 x 6 mm LCD + 6x M3 inserts |
| [our_field_rear_chassis.stl](../hardware/cad/stl/our_field_rear_chassis.stl) | 216 x 146 x 40 | Rear wall down | 6x M3 x 14 mm perimeter screws |
| [our_field_kickstand.stl](../hardware/cad/stl/our_field_kickstand.stl) | 154 x 96 x 12 | Flat face down | 2x M3 x 16 mm hinge bolts + locknuts |
| [our_field_vfo_knob.stl](../hardware/cad/stl/our_field_vfo_knob.stl) | 38 x 38 x 16 | Top face up | M3 set screw or press fit |

</details>

<details>
<summary>Click to view OUR-Pro Split Panels Manifest</summary>

### OUR-Pro Print Plate (Fits 2020 Aluminum Frame)

![OUR-Pro Go-Box CAD](../assets/cad/cad_06_our_pro_gobox_views.png)

| Printable STL File | Envelope (mm) | Bed Orientation | Notes |
| :--- | :--- | :--- | :--- |
| [our_pro_front_panel.stl](../hardware/cad/stl/our_pro_front_panel.stl) | 165 x 135 x 6 | Bezel face down | Front panel with RF, E-STOP & DE-9 ports |
| [our_pro_battery_cradle.stl](../hardware/cad/stl/our_pro_battery_cradle.stl) | 165 x 135 x 24 | Flat face down | Powerpole DC and LiFePO4 battery cradle |
| [our_pro_pa_duct.stl](../hardware/cad/stl/our_pro_pa_duct.stl) | 120 x 80 x 45 | Flat face down | Power amplifier cooling tunnel duct |
| [our_pro_assembly.stl](../hardware/cad/stl/our_pro_assembly.stl) | 210 x 180 x 95 | Reference view | Complete assembled go-box reference |

</details>

<details>
<summary>Click to view Modular Accessories STL Print Manifest</summary>

### Modular Accessories (8 Verified Binary STLs)

| Accessory Name | File Path | Envelope (mm) | Purpose |
| :--- | :--- | :--- | :--- |
| **Safety Controller Box** | [acc_safety_controller_box.stl](../hardware/cad/stl/acc_safety_controller_box.stl) | 92 x 62 x 34 | RP2040 Safety MCU enclosure |
| **6-Band LPF Enclosure** | [acc_lpf_filter_bank.stl](../hardware/cad/stl/acc_lpf_filter_bank.stl) | 145 x 95 x 40 | Shielded 100 W harmonic filter housing |
| **SWR Coupler Housing** | [acc_swr_coupler_bridge.stl](../hardware/cad/stl/acc_swr_coupler_bridge.stl) | 86 x 54 x 32 | Stockton SWR bridge shield case |
| **137 MHz V-Dipole Mast** | [acc_vdipole_mast_hub.stl](../hardware/cad/stl/acc_vdipole_mast_hub.stl) | 90 x 90 x 45 | Weather sat antenna mast hub |
| **Magnetic Loop Drive** | [acc_magloop_drive_bracket.stl](../hardware/cad/stl/acc_magloop_drive_bracket.stl) | 110 x 84 x 48 | NEMA-17 stepper drive mount |
| **Phone/Tablet Gimbal** | [acc_phone_tablet_gimbal.stl](../hardware/cad/stl/acc_phone_tablet_gimbal.stl) | 125 x 72 x 44 | Universal 1/4-20 device clamp |
| **USB-PD Battery Sled** | [acc_usb_pd_battery_sled.stl](../hardware/cad/stl/acc_usb_pd_battery_sled.stl) | 152 x 76 x 36 | 0.25 mm sliding dovetail battery holder |
| **100 W Dummy Load Shroud** | [acc_dummy_load_shroud.stl](../hardware/cad/stl/acc_dummy_load_shroud.stl) | 120 x 78 x 52 | 40 mm fan cooling shroud for 100 W load |

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Bills of Materials & Budgets](BOM_AND_BUDGETS.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Accessories Guide](ACCESSORIES_GUIDE.md)
- [Security Policy](../SECURITY.md)
