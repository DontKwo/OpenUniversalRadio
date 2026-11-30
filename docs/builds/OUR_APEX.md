# Build Guide: OUR-Apex (Tier 6/7 1.5 kW 3U Rack Station)

Build an ultimate 1.5 kW base station and 5-channel coherent radio direction-finding rack for $5,070 to $10,290.

![OUR-Apex 3U Rack CAD](../../assets/cad/cad_07_our_apex_rack3u_views.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Apex (Kit Class K6-K7, Power Class P3-P4 1.5 kW) |
| **Why Pick This One** | The pinnacle amateur base station, emergency operations center (EOC) hub, and radio astronomy / direction-finding array. Full 1.5 kW legal limit transmit combined with 5-channel coherent signal triangulation. |
| **Target Budget** | $4,900.00 - $10,500.00 (Verified BOM: $5,070.00 - $10,290.00) |
| **BOM Source** | [tier6_k6_k7_our_apex.yaml](../../hardware/bom/tier6_k6_k7_our_apex.yaml) |
| **Parts Used** | 19-inch 3U rack chassis, 1.5 kW LDMOS PA, 50 V 50 A supply, vacuum T/R relay, 5-channel KrakenSDR array, GPSDO, dual RS-485 safety controllers, 1.5 kW dummy load |
| **Capabilities** | 1500 W clean RF output (1.8 - 54 MHz), 5-channel phase-coherent direction finding, sub-ppb GPSDO frequency lock, redundant dual hardware safety controllers, satellite tracking |
| **Portability** | Fixed base station (Standard EIA-310 19-inch 3U rack, 483 x 133 x 460 mm, 38.6 kg). Requires dedicated 208-240 VAC / 16-20 A mains circuit |
| **Assembly Time** | 4 to 6 hours |
| **Soldering Required** | Moderate (heavy-gauge 6 AWG Powerpole crimping, vacuum relay RF plumbing, shielded control harnesses) |
| **Expandability** | Universal base station platform. Interfaces with satellite dishes (QO-100), Az/El antenna rotators, EME moonbounce preamplifiers, and remote web control. |

---

## Bill of Materials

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

---

## High-Power Safety & Mains Requirements

> [!WARNING]
> A 1.5 kW RF amplifier operates at lethal DC voltages (50 V @ 40 A = 2,000 W DC input) and produces intense RF electric fields.
> Strictly follow all mains isolation and interlock procedures before energizing.

1. **Dedicated Mains Circuit**: The 50 V 50 A power supply draws up to 2,688 W peak from the wall. It **must** be connected to a dedicated 208-240 VAC / 16-20 A branch circuit with an industrial breaker.
2. **DC Voltage Drop Limits**: Running 40 A over 2.0 meters of 6 AWG wire results in a round-trip drop of only 0.211 V (0.42% of 50 V), well within our 1.0% engineering margin.
3. **RF Isolation & Vacuum Relays**: Mechanical contacts cannot break 1.5 kW RF arcs without destruction. `OUR-Apex` mandates high-vacuum relays (Jennings or Kilovac) with sub-1 ms switching times and >= 60 dB port isolation.
4. **Redundant Safety Controllers**: Two physically separated RP2040 microcontrollers communicate over an isolated differential RS-485 bus. If either controller detects high SWR, over-temperature (> 75 C), high drive (> 65 W), or an open interlock, the keying line is instantly de-asserted.

---

## 5-Channel Phase-Coherent Direction Finding

The integrated 5-channel KrakenSDR array locks all five receiver local oscillators to a single shared GPSDO clock reference. This enables real-time radio direction finding across 20 MHz to 1.8 GHz:
- Calculates signal arrival bearing with +/- 1-degree accuracy using MUSIC (Multiple Signal Classification) and correlation algorithms.
- Bearings plot directly onto the offline **Maps** radar view in `our-daemon` to track aircraft, locate emergency beacons, or pinpoint interference sources.

---

## 4-Stage High-Power Commissioning

1. Cold Resistance & Interlock Audit:
   - Measure 50 V DC rail resistance to ground (must be > 100 kOhms).
   - Test E-STOP pushbutton, rear panel door switches, and PA cover switches. Confirm both RS-485 safety controllers report `INTERLOCK_OPEN` when any switch is triggered.
2. Mains & 50 V PSU Power-On (PA Keying Disabled):
   - Apply 240 VAC power with PA bias disabled.
   - Verify 50.0 V DC +/- 0.2 V across the main bus.
   - Confirm cooling blowers spin up and achieve positive airflow across the LDMOS heatsink tunnel.
3. 1.5 kW Dummy Load Verification:
   - Connect the oil-cooled 1.5 kW dummy load via double-shielded RG-214 or 7/16 DIN cable.
   - Begin at low exciter drive (5 W output). Verify forward power, reflected power (< 0.2 W), and SWR (< 1.10:1).
   - Advance exciter drive in 100 W increments up to full 1,500 W output. Verify harmonic suppression is > 60 dBc across all bands.
4. Antenna Changeover & Exposure Safety:
   - Execute the **FCC OET-65 RF Exposure Calculator** in the Engineering tab.
   - Ensure the minimum safe distance for uncontrolled environments (typically >= 18 meters for a 1.5 kW station with a directional beam) is respected before connecting outdoor feedlines.

---

## The Zero-Dead-End Expansion Guarantee

`OUR-Apex` expands directly into auxiliary RF systems:
- Connect the Az/El rotor interface to track low-earth-orbit satellites or QO-100 geostationary transponders.
- Plug [OUR-Field](OUR_FIELD.md) directly into the rack front panel to serve as a touch-driven front-end cockpit.
- Securely access the station over local Ethernet using the Axum Web UI.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Regulatory and Safety Guide](../REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../../SECURITY.md)
