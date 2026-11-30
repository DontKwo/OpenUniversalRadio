# Build Guide: OUR-Pro (Tier 5 100 W Field Go-Box)

Build a high-dynamic-range 100 W HF/VHF go-box with hardware safety interlocks for $1,420 to $2,431.

![OUR-Pro 100W Go-Box CAD](../../assets/cad/cad_06_our_pro_gobox_views.png)

![Amplifier DE-9 Harness](../../assets/diagrams/04_amplifier_de9_harness.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Pro (Kit Class K4-K5, Power Class P2 100 W) |
| **Why Pick This One** | Long-distance emergency communications, field day, and amateur DX contesting. Delivers 100 W clean RF output with sub-1 ms hardware SWR protection and multi-hour battery power in a rugged go-box frame. |
| **Target Budget** | $1,380.00 - $2,450.00 (Verified BOM: $1,420.00 - $2,431.00) |
| **BOM Source** | [tier5_k4_k5_our_pro.yaml](../../hardware/bom/tier5_k4_k5_our_pro.yaml) |
| **Parts Used** | 2020 extrusion frame, Hermes-Lite 2 or Hamlib transceiver, 100 W PA, 6-band LPF, Stockton SWR bridge, RP2040 Safety Controller, 20 Ah LiFePO4 battery, Anderson Powerpole bus |
| **Capabilities** | 1.8 to 54 MHz continuous 100 W transmit, sub-1 ms hardware SWR fault latch, physical series safety loop, 6-band automated harmonic filtering, high-contrast go-box front panel |
| **Portability** | Rugged field go-box (340 x 240 x 180 mm, 10.36 kg with internal 20 Ah battery). Delivers 3.1 hours typical SSB field operation |
| **Assembly Time** | 2 to 3 hours |
| **Soldering Required** | Light (Powerpole crimping, DE-9 control harness, and DC lead termination) |
| **Expandability** | 100% modular. Driven directly by [OUR-Field](OUR_FIELD.md) or a laptop. Components migrate directly into a 19-inch rack for [OUR-Apex](OUR_APEX.md). |

---

## Bill of Materials

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `transceiver_core` | High-dynamic-range HF core | Hermes-Lite 2 + N2ADR LPF | Hamlib Yaesu FT-891 bridge | $249.00 - $675.00 |
| `power_amplifier` | 100 W linear RF power amplifier | RM Italy HLA-150V Plus | Xiegu XPA125B 100 W PA | $385.00 - $590.00 |
| `lpf_bank` | 6-band relay-switched 100 W LPF | QRP Labs 6-band relay LPF | W6PQL 100 W harmonic filter | $34.00 - $68.00 |
| `swr_coupler` | Stockton tandem match coupler | Stockton directional coupler | N-type tandem match bridge | $18.50 - $36.00 |
| `safety_controller`| RP2040 Safety Controller + interlock| RP2040 Safety Controller board | Isolated MCU interlock box | $26.50 - $44.00 |
| `gobox_frame` | 2020 aluminum extrusion + panels | 2020 T-slot kit + PETG panels | 4U ABS molded rack case | $45.00 - $85.00 |
| `dc_power_supply` | 13.8 V 30 A regulated power supply | Mean Well LRS-350-12 (tuned 13.8V)| Powerwerx SS-30DV supply | $55.00 - $125.00 |
| `battery_pack` | 12.8 V 20 Ah LiFePO4 battery pack | Bioenno BLF-1220A (256 Wh) | Miady 12V 20Ah LiFePO4 | $65.00 - $115.00 |
| `power_bus` | Anderson Powerpole 30 A bus + fuses| West Mountain Radio RigRunner | DIY 10 AWG 4-way PP block | $35.00 - $65.00 |
| `dummy_load_100w`| 100 W 50-ohm dummy load + shroud | Calibrated 100 W N-type load | Bird 100 W coaxial load | $24.00 - $49.00 |
| `cabling_harness` | Shielded DE-9 + 10 AWG DC harness | Shielded DE-9 + RG-400 coax | Belden 9539 + RG-142 | $25.00 - $45.00 |
| **Total** | | | | **$1,420.00 - $2,431.00** |

---

## Power Distribution & Safety Standards

![Power Distribution Wiring](../../assets/diagrams/05_power_distribution_wiring.png)

High power demands strict separation of RF, DC power, and logic:

1. **Independent DC Power Bus**: The 100 W power amplifier draws up to 22 A at 13.8 V key-down. It must be wired through dedicated 10 AWG silicone wire directly to an Anderson Powerpole block protected by a 30 A ATO fuse. **Never power the PA through compute board rails.**
2. **Master Battery Fuse**: Fit a 40 A master fuse within 15 cm of the battery positive terminal.
3. **Universal DE-9 Control Harness**: Keep the shielded DE-9 control cable at least 50 mm away from coaxial lines. Clamp Fair-Rite Mix 31/43 ferrites on both ends.

### Universal DE-9 Pinout Specification

| Pin | Designation | Direction | Electrical Standard | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| **Pin 1** | `KEY_OUT+` | Controller -> PA | Open collector / 12 V opto | PTT keying command |
| **Pin 2** | `KEY_OUT-` | Controller -> PA | Ground return | Isolated keying return |
| **Pin 3** | `FWD_V` | Coupler -> Controller | 0 - 3.3 V analog | Forward power voltage |
| **Pin 4** | `REV_V` | Coupler -> Controller | 0 - 3.3 V analog | Reverse power voltage (SWR) |
| **Pin 5** | `INTERLOCK_A`| Series loop | Contact loop (< 24 V, 50 mA)| Physical series loop input |
| **Pin 6** | `INTERLOCK_B`| Series loop | Contact loop return | Physical series loop return |
| **Pin 7** | `BAND_A` | Controller -> LPF | 3.3 V / 5 V logic | BCD band select bit 0 |
| **Pin 8** | `BAND_B` | Controller -> LPF | 3.3 V / 5 V logic | BCD band select bit 1 |
| **Pin 9** | `SHIELD_GND` | Chassis ground | Braided shield tie | EMI suppression ground |

---

## The Physical Series Interlock Loop

In `OUR-Pro`, high-voltage PA DC bias routes through a physical series safety circuit:
- Front-panel red twist-release E-STOP button.
- Physical key switch required to arm transmission.
- Chassis lid microswitch that opens if the enclosure is opened.
- Thermal bimetal switch that snaps open at 75 C on the PA heatsink.

If any of these contacts open, or if the sub-1 ms hardware SWR comparator trips, PTT is immediately cut at the hardware level without waiting for software.

---

## 4-Stage Zero-Smoke Commissioning Checklist

Before connecting an outdoor antenna, execute the mandatory commissioning sequence:

1. Continuity and Isolation Audit:
   - Verify zero ohms between all metal chassis components and `SHIELD_GND`.
   - Verify infinity between 13.8 V DC positive rail and chassis ground.
   - Confirm opening any interlock switch breaks continuity across DE-9 pins 5 and 6.
2. Logic and Subsystem Self-Test:
   - Power logic rails with PA DC disconnected.
   - Run `our-daemon` and confirm the Safety Controller reports `STATUS_OK`.
   - Verify that BCD band switching changes relays on the 6-band LPF board.
3. 50-Ohm Dummy Load Verification:
   - Attach the calibrated 100 W dummy load to the antenna port.
   - Start at minimum drive (5 W output). Verify forward power reads accurately and reflected power reads < 0.2 W (SWR < 1.15:1).
   - Advance power to 100 W key-down into dummy load for 30 seconds. Verify heatsink temperature rise remains within calculation.
4. Antenna Changeover:
   - Review [Regulatory and Safety Guide](../REGULATORY_AND_SAFETY_GUIDE.md) and confirm FCC OET-65 minimum safe RF exposure distance.
   - Connect antenna through lightning arrestor and initiate low-power SWR check before operating at 100 W.

---

## The Zero-Dead-End Expansion Guarantee

Your `OUR-Pro` components follow standard commercial form factors:
- Plug in [OUR-Field](OUR_FIELD.md) or [OUR-Bench](OUR_BENCH.md) as your exciter with zero modifications.
- The internal 6-band LPF, SWR coupler, Safety Controller, and Powerpole bus transfer directly into a 19-inch 3U rack chassis if you build [OUR-Apex](OUR_APEX.md).
- Remove the internal battery to connect directly to a vehicle 12 V battery system through the rear Powerpole connector.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [OUR-Apex Build Guide](OUR_APEX.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Regulatory and Safety Guide](../REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../../SECURITY.md)
