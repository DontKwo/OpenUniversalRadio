# Accessories Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Every accessory below shares Open Universal Radio mounting rails, standard RF connectors (SMA for receive/low-power, N-type/SO-239 above 5 W), and parametric CAD files under `hardware/cad/`.

![Modular Accessories CAD Catalog](../assets/cad/cad_08_accessories_catalog.png)

---

## Accessories Catalog at a Glance

| Accessory | Role | Estimated Cost | Print Model | Connector / Interface | Compatibility |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Safety Controller** | Mandatory P1-P4 amplifier interlock | $28 - $42 | `acc_safety_controller_box` | USB-C, SMA sense, DE-9 | All transmitting tiers |
| **6-Band LPF Bank** | Strips harmonics to meet FCC masks | $32 - $58 | `acc_lpf_filter_bank` | SMA in/out, 4-bit BCD | `OUR-Pocket`, `Bench`, `Field` |
| **Directional Coupler** | Forward and reflected power sensing | $24 - $45 | `acc_swr_coupler_bridge` | N-type in/out, SMA sense | `OUR-Bench`, `Field`, `Pro` |
| **137 MHz V-Dipole** | NOAA and Meteor-M satellite reception | $12 - $18 | `acc_vdipole_mast_hub` | 1/4-20 tripod, SMA | `OUR-Nano`, `Pocket`, `Field` |
| **Magnetic Loop Drive** | Geared vernier drive for loop antennas | $18 - $30 | `acc_magloop_drive_bracket` | 1/4-20 mount, SO-239 | `OUR-Nano`, `Bench`, `Field` |
| **Phone/Tablet Gimbal** | Clamps mobile screen to rig | $8 - $14 | `acc_phone_tablet_gimbal` | Cold shoe, 1/4-20 | `OUR-Nano`, `Bench` |
| **USB-PD Battery Sled** | Dovetail cradle for 20 Ah power banks | $6 - $12 | `acc_usb_pd_battery_sled` | Rear dovetail rail | `OUR-Field`, `OUR-Bench` |
| **100W Dummy Shroud** | Fan tunnel for sustained key-down test | $14 - $22 | `acc_dummy_load_shroud` | 40 mm fan, N-type/SMA | `OUR-Bench`, `OUR-Pro` |
| **NanoVNA / ESP32 Bridge** | Antenna tuning and drone remote ID | $45 - $65 | Commercial hardware | USB-C / USB Serial | All tiers |

<details>
<summary>Click to view Safety Controller details and wiring</summary>

### 1. Standalone P1-P4 Safety Controller (`acc_safety_controller_box`)

![Safety Controller CAD Detail](../assets/cad/cad_09_safety_controller_detail.png)

![Safety Controller Schematic](../assets/diagrams/03_safety_controller_schematic.png)

- Purpose: Mandatory protection unit for any external amplifier (`P1` 5 W through `P4` 1.5 kW+).
- How to Wire: Connect between your SDR/exciter USB port, the directional SWR coupler (`FWD` / `REF` SMA sense ports), and your PA via the universal [DE-9 Amplifier Harness](../assets/diagrams/04_amplifier_de9_harness.png).
- Hardware Failsafes: Uses an analog LM393 comparator and CD4013 flip-flop latch to trip PA keying in under 1 ms on high SWR without waiting for software. The physical series interlock loop (door switch, thermal switch, E-STOP mushroom switch, Arm keyswitch) drops keying even if microcontroller firmware halts.

</details>

<details>
<summary>Click to view 6-Band Low-Pass Filter Bank details</summary>

### 2. 6-Band Low-Pass Filter Bank (`acc_lpf_filter_bank`)

- Purpose: Strips 2nd, 3rd, and higher transmitter harmonics so SDR outputs (`HackRF Pro`, `ADALM-Pluto`, driver modules) meet clean spectral masks before reaching an amplifier or antenna.
- Assembly: Print the housing (`145 x 95 x 40 mm`) in PETG/ASA with copper-tape or CNC-milled shield septums separating each toroidal filter bay; wire the 4-bit BCD control header to DE-9 Pin 7 (`BAND_DATA`) or a manual rotary selector (`20.0 x 11.4 mm` DE-9 cutout with `25.0 mm` M3 flange holes).

</details>

<details>
<summary>Click to view Directional SWR and Power Coupler details</summary>

### 3. Directional SWR & Power Coupler (`acc_swr_coupler_bridge`)

- Purpose: Dual-port N-type directional coupler (`86 x 54 x 32 mm`) installed nearest the antenna after the T/R relay and LPF bank so it measures true forward and reflected antenna power.
- Usage: Connect its `FWD` and `REF` SMA outputs directly to the Safety Controller analog comparator inputs.

</details>

<details>
<summary>Click to view Satellite, Antenna, and Mechanical Mounting Accessories</summary>

### 4. 137 MHz V-Dipole Weather Satellite Mast Hub (`acc_vdipole_mast_hub`)

- Purpose: Rigid 120-degree V-dipole center hub with 1/4-20 tripod thread and balun pocket for receiving NOAA APT (137 MHz) and Meteor-M LRPT imagery.
- Usage: Set each telescopic whip to 53.4 cm (21 in), point the V-apex north/south roughly 50 cm above ground, and launch the Weather Sat LRPT task in the Listen tab.

### 5. Magnetic Loop Drive Bracket (`acc_magloop_drive_bracket`)

- Purpose: Mounts a stepper motor or geared vernier capacitor drive (`110 x 84 x 48 mm`) onto portable HF magnetic loop antennas (3 - 30 MHz), reducing urban local noise indoors.
- Usage: Tune carefully for peak noise floor in the Explore waterfall before transmitting (magnetic loops exhibit narrow high-Q bandwidth).

### 6. Phone / Tablet Gimbal (`acc_phone_tablet_gimbal`)

- Purpose: Cold-shoe and 1/4-20 tripod bracket (`125 x 72 x 44 mm`) clamping a smartphone or tablet onto a tethered `OUR-Nano` or `OUR-Bench` field rig.
- Usage: Connect over USB OTG or local Wi-Fi hotspot to run the full web UI on your phone screen with zero extra display cost.

### 7. Quick-Release USB-PD Battery Sled (`acc_usb_pd_battery_sled`)

- Purpose: Dovetail cradle (`152 x 76 x 36 mm`) sized for standard 20,000 mAh USB-PD power banks (roughly 60 Wh usable). Slides directly onto the rear dovetail rail of `OUR-Field` with 0.25 mm print clearance.
- Usage: Power an N100 mini PC or Raspberry Pi 4 plus two SDRs for over 4 hours using a 15 V / 20 V USB-PD trigger and 12 V buck converter (avoiding banks lacking a 12 V PDO).

### 8. 100W Dummy Load Thermal Shroud (`acc_dummy_load_shroud`)

- Purpose: Open-ended 40 mm fan tunnel shroud (`138 x 82 x 82 mm`, 32 mm fan mounting pitch) protecting hands from burns during sustained P1/P2 key-down dummy-load calibration tests.
- Usage: Leave clear airflow top and bottom; verify RF power drops cleanly into the dummy load before engaging any outdoor antenna.

### 9. Measurement & Bridge Add-Ons (NanoVNA & ESP32 Remote ID)

- NanoVNA-H4: Measure real antenna SWR and feed-point impedance, export `.s1p` Touchstone files, and import them into Station Digital Twin so the planner warns before you key into a mismatched band.
- ESP32-S3 Bridge: Connects over USB serial using the Bridge HAL backend to capture Wi-Fi Beacon and Bluetooth Remote ID frames from nearby drones inside the Look Up map and table.

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [BOM and Budgets](BOM_AND_BUDGETS.md)
- [Hardware Engineering Guide](HARDWARE_ENGINEERING.md)
- [User Guide](USER_GUIDE.md)
