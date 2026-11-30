# Buying and Assembly Guide

Build an Open Universal Radio (OUR) at any budget, from a $0 simulator on your laptop to a 100 W portable go-box or 1.5 kW base rack.

![Hardware Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

---

## Why Build Your Own Radio & How Easy It Is

Commercial radios are closed appliances with locked firmware, proprietary modes, and fixed hardware. If you want a new band, a bigger screen, or a new digital mode, you must buy another expensive radio.

Open Universal Radio provides an accessible open alternative:

1. Start for free: download the standalone app and run [OUR-Sim](builds/OUR_SIM.md) on your laptop or phone today for $0.
2. Zero soldering options: build real over-the-air reception with [OUR-Nano](builds/OUR_NANO.md) ($65-$90, 15 minutes) or a standalone 7-inch touchscreen transceiver with [OUR-Field](builds/OUR_FIELD.md) ($678-$1,045, 45 minutes) with zero soldering. Everything fastens with standard M3 screws and pre-crimped cables.
3. Zero dead ends: every single part you buy is 100% reusable and expandable. Your entry receive dongle becomes the secondary monitor receiver in your portable field station. Your portable field station becomes the exciter for your 100 W amplifier. Nobody is locked in, and nobody throws parts away.

---

## At a Glance Radio Tier Matrix

| Configuration | Why Pick This One | Cost Range (USD) | Key Parts Used | Capabilities | Portable or Not | Assembly Time | Dedicated Guide |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | Free software trial; learn RF physics and waterfalls before spending money. | **$0.00** | Any PC, Mac, Linux laptop, or phone browser | 6 synthetic RF worlds, 7 demodulators, 30s SigMF IQ recorder, safety checks | **Yes** (Runs on your current laptop/phone) | **1 minute** (No assembly) | [OUR-Sim Guide](builds/OUR_SIM.md) |
| **OUR-Nano** | Lowest cost for real over-the-air radio reception; zero soldering; pocket size. | **$55 - $95** ($65-$90 BOM) | RTL-SDR Blog V4, Mix-31 ferrites, FM notch filter, 3D cradle | 500 kHz - 1.76 GHz continuous RX; aircraft ADS-B, weather sats, FM, ham RX | **Yes** (128x78x34 mm, 292 g; USB host powered, 1.5 W) | **15 minutes** (Zero soldering) | [OUR-Nano Guide](builds/OUR_NANO.md) |
| **OUR-Pocket** | Standalone handheld companion; instant boot (< 500 ms); physical knob and PTT. | **$78 - $135** ($79-$133 BOM) | ESP32-S3 / RP2040, Si4732 DSP, Si5351A exciter, LoRa, 2.8" TFT, LiPo | LW/MW/SW/FM reception, +22 dBm LoRa packet radio, APRS, CW beacon, C++20 apps | **Yes** (148x76x36 mm, 237 g; 3.7 V LiPo, 4.5h battery) | **30 minutes** (Light / jumper wires) | [OUR-Pocket Guide](builds/OUR_POCKET.md) |
| **OUR-Bench** | Safe full-duplex laboratory TX/RX testing and harmonic checks into dummy load. | **$115 - $475** ($119-$469 BOM) | SX1262 or ADALM-Pluto, RTL-SDR V4, 50 dB attenuators, 50-ohm load, LPF | Full-duplex TX/RX loopback, harmonic audits (>= 45 dBc down), packet decoding | **No** (Lab bench setup; 490 g; USB powered, 5.2 W) | **20 minutes** (Zero soldering) | [OUR-Bench Guide](builds/OUR_BENCH.md) |
| **OUR-Field** | Flagship standalone portable radio; 7" touchscreen, dual SDRs, GPS, quick-swap battery. | **$640 - $1,050** ($678-$1,045 BOM) | Intel N100 / Pi 4, 7" 800x480 touch, ADALM-Pluto, RTL-SDR V4, GNSS, 86 Wh sled | Standalone portable transceiver, dual-channel receive, offline GPS maps, SWR monitor | **Yes** (238x162x62 mm, 2,288 g; 86 Wh bank, 3.2 - 4.5h) | **45 minutes** (Zero soldering) | [OUR-Field Guide](builds/OUR_FIELD.md) |
| **OUR-Pro** | High-dynamic-range 100 W field go-box for emergency nets and amateur HF contesting. | **$1,380 - $2,450** ($1,420-$2,431 BOM) | 2020 extrusion frame, Hermes-Lite 2 / FT-891, 100 W PA, 6-band LPF, Safety MCU, LiFePO4 | 1.8 - 54 MHz 100 W transmit, sub-1 ms hardware SWR cutoff, series interlock, BCD LPF | **Semi-Portable** (340x240x180 mm, 10.36 kg; 20 Ah LiFePO4, 3.1h) | **2 - 3 hours** (Light / harness) | [OUR-Pro Guide](builds/OUR_PRO.md) |
| **OUR-Apex** | Ultimate base station & EOC hub; legal limit 1.5 kW PA + 5-channel coherent DF array. | **$4,900 - $10,500** ($5,070-$10,290 BOM)| 19" 3U rack, 1.5 kW LDMOS PA, 50 V 50 A PSU, vacuum relay, KrakenSDR, GPSDO, dual MCU | 1500 W legal limit TX, 5-channel phase-coherent direction finding, satellite deck | **No** (Fixed 3U rack; 483x133x460 mm, 38.6 kg; 240 VAC mains) | **4 - 6 hours** (Moderate / 6 AWG) | [OUR-Apex Guide](builds/OUR_APEX.md) |
| **Custom** | Combine hardware you already own (HackRF, LimeSDR, BladeRF, Airspy, old PC/tablet). | **Flexible** (User defined) | User-selected SDR, compute platform, 3D printed brackets from `our_common.scad` | Configured to user mission: solar remote node, radio astronomy cart, vehicle rack | **Custom** (Handheld to rack) | **Custom** (15 min to hours) | [Custom Builds Guide](builds/CUSTOM_BUILDS.md) |

For deeper technical trade-offs, see the full [Radio Tiers Guide](RADIO_TIERS.md).

---

## Step 1: Gather Tools & 3D Print Parts

### Tools Needed
- Phillips #1 and Hex 2.5 mm screwdrivers (for M3 socket-head screws)
- Soldering iron with heat-set insert tip (for pressing M3 brass inserts into 3D-printed 4.0 mm bosses; also for Anderson Powerpole crimper on `OUR-Pro` / `OUR-Apex`)
- SMA 8 mm wrench (snug finger-tight plus 1/8 turn; never over-torque SMA ports)
- Digital multimeter (verify continuity on Safety Controller interlock loop before powering `OUR-Pro` or `OUR-Apex`)

### 3D Printing Summary (Full Manifest in [Printing Guide](PRINTING_AND_ENCLOSURE_GUIDE.md))
- Printable split parts fit a standard 220 x 220 mm bed.
- Recommended materials: PETG or ASA (0.20 mm layers, 4 perimeters, 25% gyroid infill, 4 top/bottom layers).
- Press M3 heat-set inserts into 4.0 mm bosses (8.4 mm OD); rear battery dovetail uses a verified 0.25 mm sliding fit.

---

## Step 2: Choose Your Dedicated Assembly Guide

Click your chosen tier below for dedicated step-by-step instructions, high-resolution CAD views, wiring schematics, and verification procedures:

- [Tier 0: OUR-Sim (Virtual Simulator, $0)](builds/OUR_SIM.md)
- [Tier 1: OUR-Nano (Entry Receive, $55-$95, Zero Soldering)](builds/OUR_NANO.md)
- [Tier 3: OUR-Pocket (Handheld MCU Companion, $78-$135)](builds/OUR_POCKET.md)
- [Tier 2: OUR-Bench (Bench TX/RX & Harmonic Verification, $115-$475)](builds/OUR_BENCH.md)
- [Tier 4: OUR-Field (Standalone 7" Touchscreen Portable, $640-$1,050)](builds/OUR_FIELD.md)
- [Tier 5: OUR-Pro (100 W HF/VHF Go-Box, $1,380-$2,450)](builds/OUR_PRO.md)
- [Tier 6/7: OUR-Apex (1.5 kW 3U Rack Base Station, $4,900-$10,500)](builds/OUR_APEX.md)
- [Custom: Design Your Own Custom Radio Build](builds/CUSTOM_BUILDS.md)

---

## Step 3: Mandatory 4-Stage Power-On & Verification

Follow the complete [4-Stage Commissioning Checklist](WIRING_AND_COMMISSIONING_GUIDE.md#6-4-stage-commissioning-checklist-zero-smoke-startup) before connecting any outdoor antenna:

1. Multimeter continuity audit: confirm zero power-rail shorts and verify every interlock switch opens DE-9 Pins 5 and 6.
2. Logic self-test: launch `our-daemon`, click **Self-Test**, and verify all 7 subsystem checks show **PASS**.
3. Receiver check: tune local FM broadcast or NOAA weather (162.400 - 162.550 MHz) with `OUR-Nano` or monitor SDR.
4. 50-ohm dummy-load transmit test (K2+): engage matching band LPF + dummy load, start at minimum drive (1-5 W), verify `SWR <= 1.2:1`, and confirm [FCC OET-65 RF Exposure](REGULATORY_AND_SAFETY_GUIDE.md) safe exposure bounds prior to antenna changeover.

---

## Troubleshooting

| Symptom | Likely Cause | Fix |
| :--- | :--- | :--- |
| High noise floor / spurs on HF/VHF | Missing USB ferrites or unshielded DC buck supply | Add Mix-31 clamp ferrites on USB and coax leads near SDR |
| RTL-SDR not detected on Windows or Linux | Default TV driver bound instead of WinUSB / missing udev rule | Follow [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md) |
| Safety Controller latches `FAULT_SWR` immediately | Open coax, wrong antenna port, or uncalibrated coupler | Unkey, inspect N-type/SMA connectors, test into dummy load, press `SW2` / Fault Reset |
| Safety Controller stays `INTERLOCK_OPEN` | E-STOP pressed, enclosure lid ajar, or DE-9 pin 5-6 open | Check door microswitch and E-STOP twist-release; verify continuity |
| Compute board resets when keying P2 PA | PA drawing current through computer supply or thin wire | Isolate PA onto dedicated 10 AWG Anderson Powerpole battery bus |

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
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../SECURITY.md)
