# Build Guide: OUR-Pro (Tier 5 100 W Field Go-Box)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build a 100 W HF/VHF field go-box with hardware safety interlocks for $1,420 to $2,431.

![OUR-Pro 100W Go-Box CAD](../../assets/cad/cad_06_our_pro_gobox_views.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$1,380.00 - $2,450.00** (Verified BOM: **$1,420.00 - $2,431.00**) |
| **Assembly Time & Skill** | 2 to 3 hours (Light harness; Powerpole crimping and DE-9 soldering) |
| **Form Factor & Battery** | Rugged go-box (340 x 240 x 180 mm, 10.36 kg with 20 Ah LiFePO4, 3.1h typical SSB runtime) |
| **Transmit Capabilities** | 1.8 to 54 MHz 100 W transmit, sub-1 ms hardware SWR cutoff, 6-band automated LPF |
| **Upgrade Path** | Driven by [OUR-Field](OUR_FIELD.md); LPF, coupler, and controller transfer into [OUR-Apex](OUR_APEX.md) |

---

## Quick Assembly Roadmap

1. **Assemble 2020 Frame**: Fasten 2020 aluminum extrusion rails into a 340 x 240 x 180 mm go-box skeleton using corner brackets.
2. **Mount DC Power Bus**: Install the Anderson Powerpole 13.8 V distribution block, 30 A PA fuse, and master 40 A battery fuse.
3. **Wire Safety Controller**: Connect the RP2040 Safety Controller board to Stockton SWR bridge, E-STOP, and DE-9 control harness.
4. **Plumb RF Signal Chain**: Connect exciter input, 100 W PA deck, 6-band LPF, fail-safe T/R relay, and antenna coupler in strict sequence.

---

## Detailed Technical Specifications & Schematics

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Pricing</summary>

### Bill of Materials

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

BOM schema: [tier5_k4_k5_our_pro.yaml](../../hardware/bom/tier5_k4_k5_our_pro.yaml).

</details>

<details>
<summary>Click to view Power Distribution & 13.8 V DC Bus Sizing</summary>

### DC Power Distribution Specifications

![Power Distribution Wiring](../../assets/diagrams/05_power_distribution_wiring.png)

1. **Independent DC Power Bus**: The 100 W power amplifier draws up to 22 A at 13.8 V key-down. It must be wired through dedicated 10 AWG silicone wire directly to an Anderson Powerpole block protected by a 30 A ATO fuse. **Avoid powering the PA through compute rails.**
2. **Master Battery Fuse**: Fit a 40 A master fuse within 15 cm of the battery positive terminal.
3. **DC Voltage Drop Limits**: Running 22 A over 1.5 m of 10 AWG wire limits round-trip drop to 0.221 V (1.60%), maintaining full PA linearity under heavy speech peaks.

</details>

<details>
<summary>Click to view Universal DE-9 Harness Pinout & Interlocks</summary>

### DE-9 Pinout Specification

![Amplifier DE-9 Harness](../../assets/diagrams/04_amplifier_de9_harness.png)

| Pin | Designation | Direction | Electrical Standard | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `PTT_CMD` | Output | Open-collector to GND (50 V / 500 mA) | Active keying line to amplifier |
| 2 | `INTLK_RET` | Return | Chassis / signal ground | Safety interlock return |
| 3 | `FWD_PWR` | Input | 0 to 3.3 V DC analog | Forward power voltage from directional coupler |
| 4 | `REV_SWR` | Input | 0 to 3.3 V DC analog | Reflected power voltage to LM393 SWR trip |
| 5 | `INTLK_IN` | Input | Current-loop sense (+12 V / 20 mA) | Series interlock loop input |
| 6 | `INTLK_OUT` | Output | Series loop contact | Passes to lid microswitch, thermal switch, E-STOP |
| 7 | `BAND_DATA` | Output | 4-bit BCD (0 to 5 V logic) | Automated band low-pass filter selection |
| 8 | `ALC_VOLT` | Input | 0 to -4 V DC analog | Automatic Level Control feedback to exciter |
| 9 | `AUX_TEMP` | Input | 10k NTC thermistor | Power amplifier heatsink temperature |

</details>

<details>
<summary>Click to view Step-by-Step Mechanical & RF Assembly Instructions</summary>

### Detailed Assembly Instructions

1. **Frame Construction**: Cut 2020 extrusion to specified lengths. Fasten using M5 button head screws and cast corner brackets. Install rubber feet on the bottom rails.
2. **Mounting Power Electronics**: Mount the 13.8 V 30 A power supply and 20 Ah LiFePO4 battery securely on the lower tier using aluminum retention brackets.
3. **Plumbing RF Signal Chain**:
   - Install double-shielded RG-400 coaxial jumper between exciter output and PA input.
   - Route PA output through the 6-band relay low-pass filter bank.
   - Route filter output through the fail-safe T/R relay (normally closed to the 100 W dummy load).
   - Place the Stockton directional SWR coupler immediately before the rear N-type antenna bulkhead.
4. **Wiring Safety Controller**:
   - Connect Stockton forward and reverse sense leads to DE-9 Pins 3 and 4.
   - Wire the physical E-STOP mushroom switch and enclosure microswitches in series across DE-9 Pins 5 and 6.
   - Calibrate the LM393 SWR trip trimpot so keying drops in under 1 ms whenever SWR exceeds 2.5:1.

</details>

<details>
<summary>Click to view 4-Stage Zero-Smoke Commissioning Procedure</summary>

### Commissioning Checklist

Follow the [4-Stage Commissioning Checklist](../WIRING_AND_COMMISSIONING_GUIDE.md#4-stage-zero-smoke-commissioning-checklist) before connecting live antennas:
1. **Continuity Audit**: Confirm zero power-rail shorts and verify that opening any interlock switch breaks continuity across DE-9 Pins 5 and 6.
2. **Logic Self-Test**: Launch `our-daemon`, click **Self-Test**, and verify that all 7 checks display **PASS**.
3. **Receiver Sensitivity**: Tune local VHF/HF stations to confirm clean reception without spurious noise from the DC buck supply.
4. **Dummy-Load Transmit Test**: Key into the 100 W dummy load at 5 W drive, verify SWR <= 1.15:1, then ramp to 100 W while monitoring PA heatsink temperature.

</details>

<details>
<summary>Click to view Zero-Dead-End Upgrade Details</summary>

### Expansion to Base Station Rack

When upgrading to the 1.5 kW station ([OUR-Apex](OUR_APEX.md)):
- The Stockton SWR coupler, 6-band LPF bank, and RP2040 Safety Controller transfer directly into the 19-inch 3U rack chassis.
- Your `OUR-Pro` go-box remains available as a self-contained emergency field deployable unit.

</details>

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
