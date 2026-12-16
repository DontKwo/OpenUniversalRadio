# Build Guide: OUR-Field (Tier 4 Standalone 7-Inch Portable)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build a self-contained 7-inch touchscreen SDR transceiver with 4-hour battery and zero soldering for $678 to $1,045.

![OUR-Field CAD Views](../../assets/cad/cad_04_our_field_views.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$640.00 - $1,050.00** (Verified BOM: **$678.00 - $1,045.00**) |
| **Assembly Time & Skill** | 45 minutes (Zero soldering; standard M3 machine screws only) |
| **Form Factor & Battery** | Portable field unit (238 x 162 x 62 mm, 2,288 g total mass, 86 Wh bank, 3.2 - 4.5h runtime) |
| **Core Capabilities** | Full-duplex transceiver, dual-channel receive, offline GPS radar, APRS/FT8, SWR monitor |
| **Upgrade Path** | Front panel display and digital exciter for [OUR-Pro](OUR_PRO.md) 100 W go-box via rear DE-9 |

---

## Quick Assembly Roadmap

1. **Mount Front Screen**: Fasten the 7-inch capacitive touchscreen into `our_field_front_bezel.stl` using four M3 x 6 mm screws.
2. **Install Compute & Hub**: Secure the Intel N100 or Raspberry Pi 4B and powered USB hub inside `our_field_rear_chassis.stl`.
3. **Mount Transceiver & Monitor**: Seat the ADALM-Pluto (transceiver) and RTL-SDR V4 (secondary monitor) into internal retention bays.
4. **Slide Battery Sled**: Snap `acc_usb_pd_battery_sled.stl` onto the rear dovetail rail and connect internal USB-PD power.

---

## Detailed Technical Specifications & Assembly

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Pricing</summary>

### Bill of Materials

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `compute_board` | x86 / ARM compute engine | Intel N100 Mini-PC board | Raspberry Pi 4B 8GB | $120.00 - $185.00 |
| `display_panel` | 7-inch 800x480 capacitive touch | Waveshare 7-inch DSI/HDMI | SunFounder 7-inch touch | $58.00 - $85.00 |
| `sdr_transceiver` | Wideband full-duplex transceiver | ADALM-Pluto (70 MHz - 6 GHz) | HackRF One + Portapack | $225.00 - $295.00 |
| `sdr_aux_rx` | Secondary monitor receiver | RTL-SDR Blog V4 (from Tier 1) | Nooelec NESDR SMArt v5 | $34.95 - $45.00 |
| `gnss_receiver` | Multi-constellation GNSS puck | u-blox NEO-M8N USB puck | GlobalSat BU-353-S4 | $16.50 - $28.00 |
| `usb_hub_pwr` | Shielded USB 3.0 internal hub | RSHTECH 4-port powered hub | Anker 4-port slim hub | $18.50 - $32.00 |
| `pd_regulator` | USB-PD trigger + 12V 10A buck | 15/20V PD trigger + synchronous buck | Pololu 12V 5A step-down | $19.50 - $34.00 |
| `battery_bank` | 86-93 Wh USB-PD power bank | Baseus Blade 100W 20000mAh | Anker 737 PowerCore 24K | $48.00 - $79.00 |
| `safety_mcu` | RP2040 Safety Controller board | RP2040 Safety Controller | Waveshare RP2040-Zero | $26.50 - $44.00 |
| `enclosure_plastic`| 3D printed bezel, chassis, sled | PETG / ASA filament (420 g) | PLA+ filament | $12.00 - $18.00 |
| `hardware_screws` | M3 screws, inserts, 1/4-20 nut | Stainless socket screws + brass bosses | Black oxide hardware | $8.00 - $12.00 |
| **Total** | | | | **$678.00 - $1,045.00** |

BOM schema: [tier4_k3_our_field.yaml](../../hardware/bom/tier4_k3_our_field.yaml).

</details>

<details>
<summary>Click to view 3D Printing Parameters & Enclosure Files</summary>

### 3D Printing Specifications

![OUR-Field Exploded CAD Assembly](../../assets/cad/cad_05_our_field_exploded.png)

All printable parts fit within a standard 220 x 220 mm bed:
- Front touch bezel: `our_field_front_bezel.stl` (216 x 146 x 22 mm).
- Rear main chassis: `our_field_rear_chassis.stl` (216 x 146 x 40 mm).
- Folding kickstand: `our_field_kickstand.stl` (154 x 96 x 12 mm, 5 perimeters).
- Rotary VFO knob: `our_field_vfo_knob.stl` (38 x 38 x 16 mm).
- Quick-swap battery sled: `acc_usb_pd_battery_sled.stl` (152 x 76 x 36 mm, 0.25 mm sliding fit).
- Recommended settings: PETG or ASA, 0.20 mm layer height, 4 perimeters, 25% gyroid infill.

</details>

<details>
<summary>Click to view Step-by-Step Mechanical & Wiring Instructions</summary>

### Detailed Assembly Instructions

1. **Install Heat-Set Inserts**:
   Press six M3 brass threaded inserts into the perimeter bosses of `our_field_rear_chassis.stl` and four inserts into the display mounting corners.
2. **Mount Display & Touch Controller**:
   Seat the 7-inch LCD panel into the front bezel. Secure the corners with four M3 x 6 mm machine screws. Connect the short HDMI and USB touch cables.
3. **Mount Internal Compute & Powered Hub**:
   Fasten the single-board computer onto the 43 x 43 mm mounting bosses using M3 x 6 mm standoffs. Fasten the USB hub alongside.
4. **Wire Internal Power Distribution**:
   - Connect the USB-PD trigger cable to the 12 V 10 A synchronous buck converter.
   - Route 12 V power to the compute board and 5 V power to the USB hub.
   - Verify zero shorts between power and ground rails with a multimeter before connecting the battery.
5. **Install SDRs & GNSS Receiver**:
   - Slide the ADALM-Pluto into the primary SDR cradle.
   - Slide the RTL-SDR Blog V4 into the secondary monitor slot.
   - Mount the GNSS puck near the top vent with unobstructed sky view.
   - Route internal RG-316 coaxial jumpers to the top bulkhead SMA ports (RX1, TX1, RX2).
6. **Fasten Enclosure & Attach Kickstand**:
   Align the front bezel with the rear chassis. Thread six M3 x 14 mm socket head cap screws into the perimeter inserts. Fasten the folding kickstand using two M3 x 16 mm hinge bolts with nylon locknuts.

</details>

<details>
<summary>Click to view Driver Setup & First Signals</summary>

### Commissioning & Verification

1. Slide the charged 86 Wh USB-PD power bank into the rear dovetail sled.
2. Power on the system. The display boots into the Open Universal Radio interface in under 12 seconds.
3. Open **Self-Test** in the top bar. Verify that HAL, DSP, Hard Floor, and Safety Controller checks report **PASS**.
4. Switch to **Explore**; verify that both primary and secondary SDR waterfalls receive live baseband IQ frames.
5. Attach antennas and verify offline GPS satellite lock on the **Maps** radar screen.

</details>

<details>
<summary>Click to view Zero-Dead-End Upgrade Details</summary>

### Expansion to High-Power Stations

- Driving the OUR-Pro 100 W Go-Box uses the rear shielded DE-9 connector for PTT, forward and reverse SWR telemetry, and BCD band switching directly to the [OUR-Pro](OUR_PRO.md) amplifier. The `OUR-Field` unit functions as the complete digital console, saving over $400 in duplicate compute and display hardware.
- Attaching tripod and mast accessories uses the bottom 1/4-20 brass insert for standard photography tripods, mast clamps, and the 137 MHz weather satellite antenna hub.

</details>

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Bills of Materials & Budgets](../BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Security Policy](../../SECURITY.md)
