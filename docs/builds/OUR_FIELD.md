# Build Guide: OUR-Field (Tier 4 Standalone 7-Inch Portable)

Build a self-contained 7-inch touchscreen SDR transceiver with 4-hour battery and zero soldering for $678 to $1,045.

![OUR-Field CAD Views](../../assets/cad/cad_04_our_field_views.png)

![OUR-Field Exploded CAD Assembly](../../assets/cad/cad_05_our_field_exploded.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Field (Kit Class K1-K3, Power Class P0-P1) |
| **Why Pick This One** | The flagship portable radio. Combines a 7-inch touchscreen, embedded single-board computer, dual SDRs (transceiver + background monitor), GNSS positioning, and a quick-swap battery bank into one rugged field unit. |
| **Target Budget** | $640.00 - $1,050.00 (Verified BOM: $678.00 - $1,045.00) |
| **BOM Source** | [tier4_k3_our_field.yaml](../../hardware/bom/tier4_k3_our_field.yaml) |
| **Parts Used** | Intel N100 mini-PC or Raspberry Pi 4B, 7-inch 800x480 touchscreen, ADALM-Pluto / HackRF, RTL-SDR V4, GNSS puck, 86 Wh USB-PD battery sled, RP2040 Safety Controller |
| **Capabilities** | Standalone portable transceiver, dual-channel receive, offline GPS mapping, APRS/FT8/voice, battery fuel gauge, hardware safety interlocks |
| **Portability** | Integrated field package (238 x 162 x 62 mm, 2,288 g total with battery). Delivers 3.2 to 4.5 hours continuous field runtime |
| **Assembly Time** | 45 minutes |
| **Soldering Required** | None |
| **Expandability** | 100% expandable. Includes rear dovetail accessory rail, 1/4-20 tripod socket, and external DE-9 port that drives the [OUR-Pro](OUR_PRO.md) 100 W amplifier. |

---

## Bill of Materials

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

---

## 3D Printing the Field Chassis

All printable parts fit within a standard 220 x 220 mm bed:
- Front touch bezel: `our_field_front_bezel.stl`
- Rear main chassis: `our_field_rear_chassis.stl`
- Folding kickstand: `our_field_kickstand.stl`
- Rotary VFO knob: `our_field_vfo_knob.stl`
- Quick-swap battery sled: `acc_usb_pd_battery_sled.stl`
- Recommended settings: PETG or ASA, 0.20 mm layers, 4 perimeters, 25% gyroid infill (5 perimeters for kickstand).

---

## Step-by-Step Assembly Instructions

### 1. Front Bezel Preparation
1. Press four M3 brass heat-set inserts into the interior display mounting bosses of `our_field_front_bezel.stl`.
2. Secure the 7-inch capacitive touchscreen panel using four M3 x 6 mm screws.
3. Install the EC11 rotary optical encoder into the dedicated bezel boss and press `our_field_vfo_knob.stl` onto the shaft.

### 2. Main Chassis Board Mounting
1. Press M3 brass inserts into the computer and SDR standoffs inside `our_field_rear_chassis.stl`.
2. Mount the Intel N100 or Raspberry Pi 4 board onto the center standoffs using four M3 x 6 mm screws.
3. Fasten the ADALM-Pluto and RTL-SDR Blog V4 into the lower dual-SDR cradle.
4. Mount the internal USB 3.0 hub and connect short right-angle USB leads from the SDRs, GNSS puck, and rotary encoder to the hub.
5. Connect short RG-316 coaxial pigtails from the SDR ports to the top bulkhead SMA ports on the chassis deck.

### 3. Power Distribution & Safety Controller
1. Mount the RP2040 Hardware Safety Controller board in the isolated side bay.
2. Connect the external DE-9 control connector to the Safety Controller header.
3. Connect the USB-PD trigger board to the 12 V buck converter input through an inline 5 A ATO fuse.
4. Route the regulated 12 V / 5 V power leads to the compute board and display.

### 4. Final Enclosure Closure
1. Connect the HDMI/DSI video cable and USB touch cable between the compute board and front display.
2. Join the front bezel and rear chassis using six M3 x 14 mm socket head cap screws.
3. Attach `our_field_kickstand.stl` to the rear hinge points using two M3 x 20 mm pivot screws.

### 5. Battery Sled Attachment
1. Strap your USB-PD battery bank into `acc_usb_pd_battery_sled.stl`.
2. Slide the sled down the rear dovetail rail until the spring latch clicks into position. The rail uses a precision 0.25 mm sliding clearance.
3. Plug the short USB-C cable from the battery bank into the chassis DC power port.

---

## Field Power & Runtime Performance

- Station power consumption: 20.65 W continuous with both SDRs active and screen at 100% brightness.
- Battery capacity: 86.4 Wh nominal (Anker/Baseus bank).
- Usable runtime: 3.20 hours continuous dual-SDR full brightness; 4.10 hours with screen dimmed; 6.50 hours standby.
- Hot-swap capability: plug in a secondary USB-PD bank or 12 V vehicle lead before removing the primary battery to swap without rebooting.

---

## The Zero-Dead-End Expansion Guarantee

`OUR-Field` operates as the primary station controller across your entire workbench:

1. Connect directly to [OUR-Pro](OUR_PRO.md) 100 W Go-Box: connect the rear DE-9 control harness and SMA RF lead. `OUR-Field` acts as the digital exciter, waterfall display, and safety monitor for 100 W operations.
2. Mount to any tripod: the underside features a standard 1/4-20 brass tripod nut to secure the radio onto a camera tripod next to your antenna mast.
3. Attach rear dovetail accessories: swap between battery sleds, phone/tablet brackets (`acc_phone_tablet_gimbal`), or vehicle clips on the common rail.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Bench Build Guide](OUR_BENCH.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Accessories Guide](../ACCESSORIES_GUIDE.md)
- [3D Printing Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Security Policy](../../SECURITY.md)
