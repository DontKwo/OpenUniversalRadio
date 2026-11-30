# Build Guide: OUR-Nano (Tier 1 Entry Receive)

Build a real over-the-air radio receiver in 15 minutes with zero soldering for $65 to $90.

![OUR-Nano 4-View CAD](../../assets/cad/cad_02_our_nano_views.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Nano (Kit Class K1, Power Class P0-RX) |
| **Why Pick This One** | Lowest entry cost for real radio reception. Requires zero soldering and assembles in 15 minutes. Perfect for beginners, travelers, students, and emergency grab-bags. |
| **Target Budget** | $55.00 - $95.00 (Verified BOM: $65.40 - $90.45) |
| **BOM Source** | [tier1_k1_our_nano.yaml](../../hardware/bom/tier1_k1_our_nano.yaml) |
| **Parts Used** | RTL-SDR Blog V4 kit with dipole, Fair-Rite Mix-31 USB ferrites, 88-108 MHz FM notch filter, SMA bulkhead pigtail, 3D-printed enclosure, M3 hardware |
| **Capabilities** | 500 kHz to 1.76 GHz continuous coverage. AM, FM, SSB, CW, ADS-B aircraft tracking, NOAA/Meteor weather satellite imaging, marine AIS, ham radio nets |
| **Portability** | Ultra-compact (128 x 78 x 34 mm, 292 g total). Runs entirely from host USB power (1.5 W continuous) |
| **Assembly Time** | 15 minutes |
| **Soldering Required** | None |
| **Expandability** | 100% reusable. When upgrading to [OUR-Bench](OUR_BENCH.md) or [OUR-Field](OUR_FIELD.md), this SDR becomes your monitor receiver or auxiliary channel. |

---

## Bill of Materials

Every component has verified multi-vendor sourcing:

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `sdr_rx_dongle` | Wideband USB SDR receiver | RTL-SDR Blog V4 + Dipole Kit | Nooelec NESDR SMArt v5 | $34.95 - $44.95 |
| `emi_ferrites` | Snap-on USB ferrite chokes | Fair-Rite Mix 31 (0431164181) | Würth Elektronik STAR-TEC | $6.50 - $11.00 |
| `notch_filter` | 88-108 MHz FM broadcast filter | RTL-SDR Blog Broadcast FM Block | Distill FM Broadcast Notch | $14.95 - $22.50 |
| `rf_pigtail` | SMA-M to SMA-F bulkhead cable | RG-316 15 cm SMA bulkhead | RG-178 15 cm SMA bulkhead | $4.50 - $6.50 |
| `enclosure_plastic` | 3D printed base and top guard | PETG / ASA filament (120 g) | PLA+ filament | $2.50 - $3.50 |
| `hardware_screws` | M3 screws and brass inserts | 4x M3x8mm screws + brass bosses | M3 stainless button heads | $2.00 - $3.00 |
| **Total** | | | | **$65.40 - $90.45** |

---

## 3D Printing the Enclosure

Print the two snap-fit halves on any standard 3D printer:
- Base cradle: `our_nano_base_sled.stl`
- Top strain guard: `our_nano_top_guard.stl`
- Recommended settings: PETG or ASA, 0.20 mm layer height, 3 perimeters, 25% gyroid infill, no supports required.
- Dimensions: 128 mm length x 78 mm width x 34 mm height, fitting any 150 x 150 mm or larger print bed.

---

## Step-by-Step Assembly Instructions

### 1. Install Heat-Set Inserts
Using a soldering iron tip set to 230 C (for PETG) or 250 C (for ASA), gently press four M3 threaded brass inserts into the 4.0 mm mounting bosses on `our_nano_base_sled.stl`. Ensure they sit flush with the plastic rim.

### 2. Seat the SDR Receiver
Slide the RTL-SDR aluminum body into the form-fitting base channel. The thermal pad on the underside of the receiver makes direct contact with the lower heat-relief vent.

### 3. Attach EMI Suppression Ferrites
Snap two Fair-Rite Mix 31 ferrite chokes onto the shielded USB cable, placing the first choke within 30 mm of the USB connector. This suppresses laptop power supply switching noise and drops the receiver noise floor by up to 12 dB on HF.

### 4. Install RF Pigtail and Filter
1. Thread the SMA male connector of the RG-316 pigtail onto the RTL-SDR input port. Tighten finger-tight plus one-eighth turn with an 8 mm wrench.
2. Seat the SMA female bulkhead into the hexagonal exit notch on the enclosure.
3. If you live in an urban area with strong broadcast stations, screw the inline 88-108 MHz FM notch filter onto the bulkhead.

### 5. Fasten Top Guard
Place `our_nano_top_guard.stl` over the assembly. Thread four M3 x 8 mm socket head cap screws into the brass inserts and tighten evenly until snug.

---

## Driver Setup & First Signals

1. Connect the USB cable to your laptop or PC.
2. Configure drivers:
   - On Windows, run Zadig to install the `WinUSB` driver on Bulk-In Interface 0 (see [Hardware Setup and Drivers](../HARDWARE_SETUP_AND_DRIVERS.md)).
   - On Linux, install standard udev rules (`sudo cp 99-our-radios.rules /etc/udev/rules.d/`).
   - On macOS, devices are supported natively through librtlsdr via Homebrew.
3. Launch `OpenUniversalRadio` desktop binary.
4. Open the application at `http://127.0.0.1:8080`.
5. Attach the included dipole antenna, set the arms to 48 cm each, and tune to your local NOAA weather broadcast (162.400 - 162.550 MHz) or local FM radio to confirm crystal-clear reception.

---

## The Zero-Dead-End Expansion Guarantee

When you are ready to expand your station, your `OUR-Nano` hardware is never thrown away:

1. Add transmit capability: add the [OUR-Bench](OUR_BENCH.md) kit. Your RTL-SDR acts as the real-time spectrum monitor while an exciter transmits into a dummy load.
2. Build a standalone touchscreen radio: when building [OUR-Field](OUR_FIELD.md), the RTL-SDR slides directly into the internal SDR bay of the 7-inch chassis as a dedicated background monitor or satellite receiver.
3. Add satellite antennas: bolt on the 137 MHz V-Dipole mast hub accessory (`acc_137mhz_vdipole_mast`) to capture real-time weather satellite images from NOAA-15, 18, and 19.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Bench Build Guide](OUR_BENCH.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [Hardware Setup and Drivers](../HARDWARE_SETUP_AND_DRIVERS.md)
- [3D Printing Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Security Policy](../../SECURITY.md)
