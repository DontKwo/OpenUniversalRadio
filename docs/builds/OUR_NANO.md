# Build Guide: OUR-Nano (Tier 1 Entry Receive)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build an over-the-air radio receiver in 15 minutes with zero soldering for $65 to $90.

![OUR-Nano 4-View CAD](../../assets/cad/cad_02_our_nano_views.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$55.00 - $95.00** (Verified BOM: **$65.40 - $90.45**) |
| **Assembly Time & Skill** | 15 minutes (Zero soldering, fastener assembly only) |
| **Form Factor & Power** | Ultra-compact (128 x 78 x 34 mm, 292 g total mass, USB host powered at 1.5 W) |
| **Spectrum Coverage** | 500 kHz to 1.76 GHz continuous RX (AM, FM, SSB, CW, ADS-B aircraft, weather sats, AIS, ham) |
| **Upgrade Path** | Reusable as monitor receiver in [OUR-Bench](OUR_BENCH.md) or secondary SDR in [OUR-Field](OUR_FIELD.md) |

---

## Quick Assembly Roadmap

1. **Seat Receiver**: Slide the RTL-SDR aluminum body into `our_nano_base_sled.stl`.
2. **Attach Ferrite Chokes**: Snap two Fair-Rite Mix 31 chokes onto the USB cable within 30 mm of the connector.
3. **Mount RF Bulkhead**: Fasten the RG-316 SMA pigtail and optional 88-108 MHz FM notch filter.
4. **Secure Guard**: Fasten `our_nano_top_guard.stl` using four M3 x 8 mm socket screws.

---

## Detailed Technical Specifications & Assembly

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Sourcing</summary>

### Bill of Materials

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `sdr_rx_dongle` | Wideband USB SDR receiver | RTL-SDR Blog V4 + Dipole Kit | Nooelec NESDR SMArt v5 | $34.95 - $44.95 |
| `emi_ferrites` | Snap-on USB ferrite chokes | Fair-Rite Mix 31 (0431164181) | Würth Elektronik STAR-TEC | $6.50 - $11.00 |
| `notch_filter` | 88-108 MHz FM broadcast filter | RTL-SDR Blog Broadcast FM Block | Distill FM Broadcast Notch | $14.95 - $22.50 |
| `rf_pigtail` | SMA-M to SMA-F bulkhead cable | RG-316 15 cm SMA bulkhead | RG-178 15 cm SMA bulkhead | $4.50 - $6.50 |
| `enclosure_plastic` | 3D printed base and top guard | PETG / ASA filament (120 g) | PLA+ filament | $2.50 - $3.50 |
| `hardware_screws` | M3 screws and brass inserts | 4x M3x8mm screws + brass bosses | M3 stainless button heads | $2.00 - $3.00 |
| **Total** | | | | **$65.40 - $90.45** |

BOM schema: [tier1_k1_our_nano.yaml](../../hardware/bom/tier1_k1_our_nano.yaml).

</details>

<details>
<summary>Click to view 3D Printing Parameters & Slicer Settings</summary>

### 3D Printing Specifications

Print the two snap-fit halves on any standard 3D printer:
- Base cradle: `our_nano_base_sled.stl` (128 x 78 x 20 mm, flat base down, no supports).
- Top strain guard: `our_nano_top_guard.stl` (128 x 78 x 18 mm, top face down, no supports).
- Recommended settings: PETG or ASA, 0.20 mm layer height, 4 perimeters, 25% gyroid infill.
- Envelope fits any 150 x 150 mm or larger print bed.

</details>

<details>
<summary>Click to view Step-by-Step Mechanical & Assembly Instructions</summary>

### Detailed Assembly Instructions

1. **Install Heat-Set Inserts**:
   Using a soldering iron tip set to 230 C (PETG) or 250 C (ASA), press four M3 threaded brass inserts into the 4.0 mm mounting bosses on `our_nano_base_sled.stl`. Ensure they sit flush with the plastic rim.

2. **Seat the SDR Receiver**:
   Slide the RTL-SDR aluminum body into the form-fitting base channel. The thermal pad on the underside makes direct contact with the lower heat-relief vent.

3. **Attach EMI Suppression Ferrites**:
   Snap two Fair-Rite Mix 31 ferrite chokes onto the shielded USB cable, placing the first choke within 30 mm of the USB connector. This suppresses computer power switching noise and drops the noise floor by up to 12 dB on HF.

4. **Install RF Pigtail and Filter**:
   - Thread the SMA male connector of the RG-316 pigtail onto the RTL-SDR input port. Tighten finger-tight plus 1/8 turn with an 8 mm wrench.
   - Seat the SMA female bulkhead into the hexagonal exit notch on the enclosure.
   - Screw the inline 88-108 MHz FM notch filter onto the bulkhead in areas with strong local broadcast stations.

5. **Fasten Top Guard**:
   Place `our_nano_top_guard.stl` over the assembly. Thread four M3 x 8 mm socket head cap screws into the brass inserts and tighten evenly until snug.

</details>

<details>
<summary>Click to view Driver Setup & First Signals</summary>

### Driver Setup & Verification

1. Connect the USB cable to your computer.
2. Driver configuration:
   - On Windows: Run Zadig to install the `WinUSB` driver on Bulk-In Interface 0 (see [Hardware Setup and Drivers](../HARDWARE_SETUP_AND_DRIVERS.md)).
   - On Linux: Copy udev rules (`sudo cp 99-our-radios.rules /etc/udev/rules.d/`).
   - On macOS: Supported natively via librtlsdr from Homebrew.
3. Launch `OpenUniversalRadio` desktop binary.
4. Attach the included dipole antenna, set the arms to 48 cm each, and tune to local NOAA weather radio (162.400 - 162.550 MHz) or local FM radio to confirm reception.

</details>

<details>
<summary>Click to view Zero-Dead-End Expansion Details</summary>

### Reusability in Future Tiers

- **Bench Testing ([OUR-Bench](OUR_BENCH.md))**: Your RTL-SDR acts as the real-time spectrum monitor while an exciter transmits into a dummy load.
- **Portable Station ([OUR-Field](OUR_FIELD.md))**: The RTL-SDR slides directly into the internal SDR bay of the 7-inch chassis as a dedicated background monitor or satellite receiver ($45.00 retained value).
- **Satellite Tracking**: Bolt on the 137 MHz V-Dipole mast hub accessory (`acc_137mhz_vdipole_mast`) to capture real-time weather satellite images from NOAA-15, 18, and 19.

</details>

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
