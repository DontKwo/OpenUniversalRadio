# Build Guide: OUR-Apex (Tier 6/7 1.5 kW 3U Rack Station)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build an ultimate 1.5 kW base station and 5-channel coherent radio direction-finding rack for $5,070 to $10,290.

![OUR-Apex 3U Rack CAD](../../assets/cad/cad_07_our_apex_rack3u_views.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$4,900.00 - $10,500.00** (Verified BOM: **$5,070.00 - $10,290.00**) |
| **Assembly Time & Skill** | 4 to 6 hours (Moderate wiring; heavy-gauge 6 AWG crimping and vacuum relay plumbing) |
| **Form Factor & Power** | Standard EIA-310 19-inch 3U rack (483 x 133 x 460 mm, 38.6 kg, 208-240 VAC mains) |
| **Transmit Capabilities** | 1500 W clean RF output (1.8 - 54 MHz), 5-channel direction finding, GPSDO sub-ppb lock |
| **Upgrade Path** | Universal base station platform; interfaces with microwave dishes (QO-100) and satellite rotators |

---

## High-Power Safety & Mains Requirements

> [!WARNING]
> A 1.5 kW RF amplifier operates at lethal DC voltages (50 V @ 40 A = 2,000 W DC input) and produces intense RF electric fields.
> Strictly follow all mains isolation and interlock procedures before energizing.

---

## Quick Assembly Roadmap

1. **Mount Rack Chassis & PSU**: Install the 50 V 50 A regulated power supply and 3U aluminum internal chassis dividers.
2. **Plumb Vacuum RF Deck**: Mount the vacuum T/R relay, 1.5 kW 6-band LPF deck, and 7/16 DIN or N-type antenna bulkheads.
3. **Wire Dual Safety Controllers**: Connect redundant RS-485 RP2040 safety microcontrollers across interlocks and SWR sensors.
4. **Install Coherent Array**: Connect the 5-channel KrakenSDR array to the shared GPSDO local oscillator clock reference.

---

## Detailed Technical Specifications & RF Engineering

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Pricing</summary>

### Bill of Materials

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `ldmos_pa_deck` | 1.5 kW LDMOS power amplifier | RF-Kit B26 / W6PQL 1.5 kW LDMOS | Elecraft KPA1500 / SPE 1.5K-FA | $2,200.00 - $4,850.00 |
| `coherent_sdr` | 5-channel coherent array + GPSDO | KrakenSDR 5-Ch + GPSDO kit | Dual Ettus USRP B210 array | $450.00 - $890.00 |
| `mains_50v_psu` | 50 V 50 A regulated power supply | Mean Well RSP-2400-48 (2.4 kW) | Eltek Flatpack2 HE 48/3000 | $380.00 - $820.00 |
| `vacuum_rf_deck` | 1.5 kW LPF + vacuum T/R relay | Jennings vacuum relay + 1.5 kW LPF| Kilovac high-isolation relay | $390.00 - $780.00 |
| `rack_chassis` | EIA-310 19-inch 3U aluminum frame | Hammond 19-inch 3U extruded rack | Protocase custom 3U enclosure | $220.00 - $450.00 |
| `safety_mcu_dual`| Redundant RS-485 Safety Controllers | Dual RP2040 isolated controllers | Isolated PLC safety interlock | $75.00 - $140.00 |
| `dummy_load_high`| 1.5 kW 50-ohm oil/finned dummy load | Palstar DL1500 / Ameritron ADL | Bird 8890 2.5 kW load | $340.00 - $680.00 |
| `high_curr_dc` | 6 AWG cable + Anderson SB50 / PP75 | 6 AWG silicone + 60 A ANL fuse | 4 AWG welding lead + fuse | $125.00 - $240.00 |
| `satellite_deck` | Az/El rotator + 10 GHz QO-100 bias-T| Yaesu GS-232B + QO-100 LNB deck | AlfaSpid Az/El rotator deck | $240.00 - $440.00 |
| `rf_plumbing` | Silver-plated Teflon coax & N/7-16 | Huber+Suhner RG-214 + N-type | Times Microwave LMR-400 UF | $150.00 - $300.00 |
| **Total** | | | | **$5,070.00 - $10,290.00** |

BOM schema: [tier6_k6_k7_our_apex.yaml](../../hardware/bom/tier6_k6_k7_our_apex.yaml).

</details>

<details>
<summary>Click to view 240 VAC Mains & 50 V DC High-Current Power Engineering</summary>

### Electrical Specifications

1. **Dedicated Mains Circuit**: The 50 V 50 A power supply draws up to 2,688 W peak from the wall. It must connect to a dedicated 208-240 VAC / 16-20 A branch circuit with an industrial breaker.
2. **DC Voltage Drop Limits**: Running 40 A over 2.0 meters of 6 AWG wire limits round-trip drop to 0.211 V (0.42% of 50 V), well within our 1.0% engineering ceiling.
3. **Earth Bonding**: Bond the conductive 3U chassis to your station single-point ground with 6 AWG solid copper conductor.

</details>

<details>
<summary>Click to view Vacuum Relay RF Plumbing & Isolation</summary>

### Vacuum Relay Specifications

- Standard mechanical relays cannot break 1.5 kW RF arcs without destruction. `OUR-Apex` mandates high-vacuum relays (Jennings or Kilovac) with sub-1 ms switching times and >= 60 dB port isolation.
- Silver-plated Teflon coax (RG-214 or RG-393) connects the LDMOS output to the vacuum relay and per-band low-pass filters.

</details>

<details>
<summary>Click to view 5-Channel Phase-Coherent Direction Finding (KrakenSDR)</summary>

### Direction Finding Array Architecture

The integrated 5-channel KrakenSDR array locks all five receiver local oscillators to a single shared GPSDO clock reference:
- Calculates signal arrival bearing with +/- 1-degree accuracy using MUSIC (Multiple Signal Classification) and correlation algorithms.
- Operates across 20 MHz to 1.8 GHz for search-and-rescue beacon localization, interference hunting, and satellite tracking.

</details>

<details>
<summary>Click to view Redundant Dual Safety Controllers</summary>

### Redundant Safety Architecture

Two physically separated RP2040 microcontrollers communicate over an isolated differential RS-485 bus:
- Controller A monitors forward power, reverse SWR, and physical interlock loop continuity.
- Controller B monitors PA heatsink temperature, blower tachometer feedback, and 50 V DC bus current.
- If either controller detects an out-of-bounds parameter, keying is instantly de-asserted in under 1 ms.

</details>

<details>
<summary>Click to view Commissioning & High-Power Testing</summary>

### Verification Procedure

1. **Safety Loop Continuity**: Verify that opening any rack door switch or pressing the front-panel E-STOP breaks the interlock loop.
2. **Low-Power Calibration**: Key at 50 W into the 1.5 kW dummy load; calibrate directional coupler detector diodes.
3. **Full-Power Verification**: Gradually increase drive to 1500 W into the dummy load. Measure harmonic suppression (>= 60 dBc down) and verify heatsink thermal equilibrium.

</details>

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Regulatory and Safety Guide](../REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../../SECURITY.md)
