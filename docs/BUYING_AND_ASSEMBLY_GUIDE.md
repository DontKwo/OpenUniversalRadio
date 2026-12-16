# Buying and Assembly Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Build an Open Universal Radio (OUR) at any budget, from a $0 simulator on your laptop to a 100 W portable go-box or 1.5 kW base rack.

![Hardware Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

---

## Why Build Your Own Radio & How Easy It Is

Commercial radios are closed appliances with locked firmware and fixed hardware. Open Universal Radio provides an accessible open alternative:

1. Start for free: download the standalone application and run [OUR-Sim](builds/OUR_SIM.md) on your computer today for $0.
2. Zero soldering options: assemble [OUR-Nano](builds/OUR_NANO.md) ($65-$90, 15 minutes) or the 7-inch touchscreen [OUR-Field](builds/OUR_FIELD.md) ($678-$1,045, 45 minutes) with zero soldering. Everything connects with standard M3 screws and pre-crimped cables.
3. Zero dead ends: every purchased component remains reusable. Your entry receive dongle becomes the secondary monitor receiver in your portable field station. Your field station becomes the digital exciter for your 100 W amplifier.

---

## At a Glance Build Chooser

| Build Tier | Target Budget | Build Time & Skill | Best For | Dedicated Guide |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | **$0.00** | 1 min (None) | Free software trial, learning RF physics, testing waterfalls | [OUR-Sim Guide](builds/OUR_SIM.md) |
| **OUR-Nano** | **$55 - $95**<br/>($65 - $90 BOM) | 15 min (Zero soldering) | Lowest cost real reception (0.5 - 1760 MHz), aircraft, weather | [OUR-Nano Guide](builds/OUR_NANO.md) |
| **OUR-Pocket** | **$78 - $135**<br/>($79 - $133 BOM) | 30 min (Light / jumpers) | Handheld with physical VFO knob, screen, and battery | [OUR-Pocket Guide](builds/OUR_POCKET.md) |
| **OUR-Bench** | **$115 - $475**<br/>($119 - $469 BOM) | 20 min (Zero soldering) | Safe lab TX/RX loopback and harmonic audits into dummy load | [OUR-Bench Guide](builds/OUR_BENCH.md) |
| **OUR-Field** | **$640 - $1,050**<br/>($678 - $1,045 BOM) | 45 min (Zero soldering) | Standalone 7-inch touchscreen portable transceiver | [OUR-Field Guide](builds/OUR_FIELD.md) |
| **OUR-Pro** | **$1,380 - $2,450**<br/>($1,420 - $2,431 BOM) | 2 - 3 hours (Light harness) | High-power 100 W HF/VHF emergency net go-box | [OUR-Pro Guide](builds/OUR_PRO.md) |
| **OUR-Apex** | **$4,900 - $10,500**<br/>($5,070 - $10,290 BOM) | 4 - 6 hours (Moderate wiring) | 1.5 kW legal limit PA + 5-channel direction-finding rack | [OUR-Apex Guide](builds/OUR_APEX.md) |
| **Custom** | **Flexible** | Custom (15 min to hours) | Reusing SDRs (HackRF, Pluto, LimeSDR) and custom compute | [Custom Builds Guide](builds/CUSTOM_BUILDS.md) |

For complete comparison metrics, see the [Radio Tiers Guide](RADIO_TIERS.md).

---

## The 3-Step Assembly Flow

### Step 1: Select Your Dedicated Build Guide
Click your chosen configuration above for dedicated parts lists, wiring schematics, CAD assembly views, and commissioning tests:
- [OUR-Sim (Virtual Simulator, $0)](builds/OUR_SIM.md)
- [OUR-Nano (Entry Receive, $55-$95, Zero Soldering)](builds/OUR_NANO.md)
- [OUR-Pocket (Handheld MCU Companion, $78-$135)](builds/OUR_POCKET.md)
- [OUR-Bench (Bench TX/RX & Harmonic Verification, $115-$475)](builds/OUR_BENCH.md)
- [OUR-Field (Standalone 7" Touchscreen Portable, $640-$1,050)](builds/OUR_FIELD.md)
- [OUR-Pro (100 W HF/VHF Go-Box, $1,380-$2,450)](builds/OUR_PRO.md)
- [OUR-Apex (1.5 kW 3U Rack Base Station, $4,900-$10,500)](builds/OUR_APEX.md)
- [Custom: Design Your Own Custom Radio Build](builds/CUSTOM_BUILDS.md)

### Step 2: Source Parts & 3D Print Enclosures
- Compare exact vendor prices across all configurations in [Bills of Materials & Budgets](BOM_AND_BUDGETS.md).
- Export watertight `.stl` models and verify slicing settings in [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).

### Step 3: Commission Safely
Follow the [4-Stage Commissioning Checklist](WIRING_AND_COMMISSIONING_GUIDE.md#4-stage-zero-smoke-commissioning-checklist) (Continuity -> Self-Test -> Receiver Check -> Dummy-Load Verification) before connecting outdoor antennas.

---

## Assembly Tools & Troubleshooting Reference

<details>
<summary>Click to view Required Tools Checklist</summary>

### Tools Needed
- Phillips #1 and Hex 2.5 mm screwdrivers (for M3 socket-head screws).
- Soldering iron with heat-set insert tip (for pressing M3 brass inserts into 4.0 mm bosses; also Anderson Powerpole crimper on `OUR-Pro` / `OUR-Apex`).
- SMA 8 mm wrench (snug finger-tight plus 1/8 turn; avoid over-torquing SMA ports).
- Digital multimeter (verify continuity on Safety Controller interlock loop before powering `OUR-Pro` or `OUR-Apex`).

</details>

<details>
<summary>Click to view 3D Printing Parameters & Tolerances</summary>

### 3D Printing Parameters
- Printable split parts fit a standard 220 x 220 mm bed.
- Recommended materials: PETG or ASA (0.20 mm layers, 4 perimeters, 25% gyroid infill, 4 top/bottom layers).
- Press M3 heat-set inserts into 4.0 mm bosses (8.4 mm outer diameter); rear battery dovetail uses a verified 0.25 mm sliding fit.

</details>

<details>
<summary>Click to view Commissioning & Hardware Troubleshooting</summary>

### Troubleshooting

| Symptom | Likely Cause | Fix |
| :--- | :--- | :--- |
| High noise floor / spurs on HF/VHF | Missing USB ferrites or unshielded DC buck supply | Add Mix-31 clamp ferrites on USB and coax leads near SDR |
| RTL-SDR not detected on Windows or Linux | Default TV driver bound instead of WinUSB / missing udev rule | Follow [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md) |
| Safety Controller latches `FAULT_SWR` immediately | Open coax, wrong antenna port, or uncalibrated coupler | Unkey, inspect N-type/SMA connectors, test into dummy load, press `SW2` / Fault Reset |
| Safety Controller stays `INTERLOCK_OPEN` | E-STOP pressed, enclosure lid ajar, or DE-9 pin 5-6 open | Check door microswitch and E-STOP twist-release; verify continuity |
| Compute board resets when keying P2 PA | PA drawing current through computer supply or thin wire | Isolate PA onto dedicated 10 AWG Anderson Powerpole battery bus |

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Bills of Materials & Budgets](BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Accessories Guide](ACCESSORIES_GUIDE.md)
- [Security Policy](../SECURITY.md)
