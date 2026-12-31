# Open Universal Radio: At-a-Glance Radio Tier Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Compare all hardware tiers side by side, select the build that fits your budget and operating goals, and expand your station over time without discarding earlier parts.

![Hardware Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

---

## Why Build Open Universal Radio?

Commercial radios lock firmware, digital modes, and hardware into single appliances. Open Universal Radio provides an accessible open alternative:

1. Try for free: launch [OUR-Sim](builds/OUR_SIM.md) on your laptop or phone today for $0.
2. Fast assembly: entry receive ([OUR-Nano](builds/OUR_NANO.md)) and standalone touchscreen portable ([OUR-Field](builds/OUR_FIELD.md)) require zero soldering and assemble in 15 to 45 minutes with standard screws.
3. Zero dead ends: earlier parts become secondary monitor receivers or exciters when you upgrade. Nobody is locked into discarded hardware.

---

## Radio Tier Comparison

| Tier | Budget (USD) | Build Time & Skill | Best For | Dedicated Guide |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | **$0.00** | 1 min (None) | Free software trial, learning RF physics, testing waterfalls | [OUR-Sim Guide](builds/OUR_SIM.md) |
| **OUR-Nano** | **$55 - $95**<br/>($65 - $90 BOM) | 15 min (Zero soldering) | Lowest cost real reception (0.5 - 1760 MHz), aircraft, weather | [OUR-Nano Guide](builds/OUR_NANO.md) |
| **OUR-Pocket** | **$78 - $135**<br/>($79 - $133 BOM) | 30 min (Light / jumpers) | Handheld with physical VFO knob, screen, and battery | [OUR-Pocket Guide](builds/OUR_POCKET.md) |
| **OUR-Bench** | **$115 - $475**<br/>($119 - $469 BOM) | 20 min (Zero soldering) | Safe lab TX/RX loopback and harmonic audits into dummy load | [OUR-Bench Guide](builds/OUR_BENCH.md) |
| **OUR-Field** | **$640 - $1,050**<br/>($678 - $1,045 BOM) | 45 min (Zero soldering) | Standalone 7-inch touchscreen portable transceiver | [OUR-Field Guide](builds/OUR_FIELD.md) |
| **OUR-Pro** | **$1,380 - $2,450**<br/>($1,420 - $2,431 BOM) | 2 - 3 hours (Light harness) | High-power 100 W HF/VHF emergency net go-box | [OUR-Pro Guide](builds/OUR_PRO.md) |
| **OUR-Apex** | **$4,900 - $10,500**<br/>($5,070 - $10,290 BOM) | 4 - 6 hours (Moderate wiring) | 1.5 kW legal limit PA + 5-channel direction-finding rack | [OUR-Apex Guide](builds/OUR_APEX.md) |
| **Custom** | **Flexible** | Custom (15 min to hours) | Reusing SDRs (HackRF, Pluto, LimeSDR) and custom compute | [Custom Builds Guide](builds/CUSTOM_BUILDS.md) |

---

## The Zero-Dead-End Upgrade Path

Every physical interface and software protocol is standardized so that each tier expands directly into the next:

```text
OUR-Sim ($0, Virtual Simulator on Laptop or Phone)
  |
  +--> Add RTL-SDR Blog V4 kit ----------> OUR-Nano ($65-$90, Entry Receive)
         |
         +--> Add attenuators & load ------> OUR-Bench ($119-$469, Lab Loopback)
         |
         +--> Snap into 7" bezel ----------> OUR-Field ($678-$1,045, Portable Transceiver)
                |
                +--> Connect 100 W PA -----> OUR-Pro ($1,420-$2,431, 100 W Go-Box)
                       |
                       +--> 3U Rack Station -> OUR-Apex ($5,070+, 1.5 kW Station)
```

Your RTL-SDR from `OUR-Nano` becomes the secondary monitor receiver in `OUR-Field`. Your `OUR-Field` unit drives `OUR-Pro` as its digital exciter and front panel. Hardware is never thrown away.

---

## Detailed Specifications & Technical Guides

<details>
<summary>Click to view Full Specifications Matrix (Parts, Capabilities, Coverage)</summary>

### Full Specifications Matrix

| Tier Name | Key Parts Used | Capabilities | Form Factor & Power | Expandability Path |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | Any PC, Mac, Linux laptop, or phone browser; release binary | 6 synthetic RF worlds, 7 demodulators, 30s SigMF IQ recorder, ITU Hard Floor safety checks | Runs on host computer or phone | Connect USB RTL-SDR to transition into OUR-Nano with zero software reconfiguration |
| **OUR-Nano** | RTL-SDR Blog V4 kit, Mix-31 USB ferrites, FM notch filter, 3D cradle | 500 kHz - 1.76 GHz continuous RX; AM, FM, SSB, CW, ADS-B aircraft, NOAA weather sats, AIS | 128x78x34 mm, 292 g; USB host powered, 1.5 W | Reusable as monitor receiver in OUR-Bench or secondary SDR in OUR-Field |
| **OUR-Pocket** | ESP32-S3 / RP2040, Si4732 DSP, Si5351A exciter, SX1262 LoRa, 2.8" TFT, LiPo | LW/MW/SW/FM reception, +22 dBm LoRa packet radio, APRS, CW beacon, C++20 app platform | 148x76x36 mm, 237 g; 3.7 V LiPo, 4.5h battery | Autonomous remote sensor node or CW keyer for OUR-Field or OUR-Pro |
| **OUR-Bench** | SX1262 or ADALM-Pluto, RTL-SDR V4, 50 dB attenuators, 50-ohm dummy load, band LPF | Full-duplex TX/RX loopback, harmonic suppression audits (>= 45 dBc down), packet decoding | Lab bench setup; 490 g; USB powered, 5.2 W | Pluto and RTL-SDR transfer directly into OUR-Field; attenuators test OUR-Pro |
| **OUR-Field** | Intel N100 / Pi 4, 7" 800x480 touch, ADALM-Pluto, RTL-SDR V4, GNSS, 86 Wh USB-PD sled | Standalone portable transceiver, dual-channel receive, offline GPS maps, digital modes, SWR monitor | 238x162x62 mm, 2,288 g; 86 Wh bank, 3.2 - 4.5h | Drives OUR-Pro 100 W go-box via rear DE-9; fits 1/4-20 tripods and dovetails |
| **OUR-Pro** | 2020 extrusion frame, Hermes-Lite 2 / FT-891, 100 W PA, 6-band LPF, Safety Controller, LiFePO4 | 1.8 - 54 MHz 100 W transmit, sub-1 ms hardware SWR cutoff, physical series interlock, BCD LPF | 340x240x180 mm, 10.36 kg; 20 Ah LiFePO4, 3.1h | Driven by OUR-Field or laptop; LPF, coupler, and controller transfer into OUR-Apex |
| **OUR-Apex** | 19" 3U rack, 1.5 kW LDMOS PA, 50 V 50 A PSU, vacuum relay, KrakenSDR 5-Ch, GPSDO, dual MCU | 1500 W legal limit TX, 5-channel phase-coherent direction finding, sub-ppb GPSDO lock, satellite deck | Fixed 3U rack; 483x133x460 mm, 38.6 kg; 240 VAC | Universal base station platform; interfaces with microwave dishes and satellite rotators |
| **Custom** | User-selected SDR, compute platform, 3D printed brackets from `our_common.scad` | Configured to user mission: solar remote node, radio astronomy cart, mobile vehicle rack | Handheld to 19" rack | 100% interoperable with all OUR accessories, safety controllers, and interface packs |

</details>

<details>
<summary>Click to view Concrete Upgrade Math & Retained Value</summary>

### Concrete Upgrade Value

1. Upgrading from OUR-Nano ($75) to OUR-Field ($750):
   - You retain your RTL-SDR Blog V4 receiver, FM notch filter, and dipole kit.
   - The RTL-SDR slides into the internal SDR bay of `our_field_rear_chassis.stl`.
   - Your RTL-SDR functions as the secondary spectrum monitor, leaving the primary ADALM-Pluto free for full-duplex communication.
   - Retained value: $45.00 saved with no redundant receiver purchase.

2. Upgrading from OUR-Field ($750) to OUR-Pro ($1,500):
   - You retain your `OUR-Field` touchscreen radio intact.
   - You build the `OUR-Pro` go-box containing the 100 W amplifier, 6-band LPF, and Safety Controller.
   - Connecting the enclosures requires one SMA coax jumper and one shielded DE-9 control cable.
   - `OUR-Field` functions as the front-panel display, VFO controller, and digital mode generator for your 100 W station.
   - Retained value: over $400.00 saved with no duplicate computer or display purchase.

3. Modular accessories:
   - Snap `acc_usb_pd_battery_sled.stl` onto the rear dovetail for field battery operation.
   - Bolt `acc_137mhz_vdipole_mast.stl` onto any mast for NOAA weather satellite passes.
   - Clip `acc_phone_tablet_gimbal.stl` onto the 1/4-20 mount to attach a smartphone for offline maps.
   - Connect `acc_6band_lpf_enclosure.stl` to ensure clean harmonic filtering on any transmitter.

</details>

<details>
<summary>Click to view Physical & Electrical Interconnect Standards</summary>

### Physical Interconnect Standards

```text
+--------------------------------------------------------------------------------------------------+
| PHYSICAL INTERCONNECT STANDARDS                                                                  |
| - RF Ports: Standard 50-ohm SMA (receivers/exciters) and N-Type / SO-239 (power amplifiers).     |
| - Control Bus: Universal shielded DE-9 carrying PTT, forward/reverse voltages, and BCD bands.   |
| - DC Power Bus: Standard Anderson Powerpole PP15/45 (13.8 V) and SB50/PP75 (50 V).               |
| - Mechanical: Standard M3 grid bosses, 1/4-20 tripod nuts, and 0.25 mm sliding dovetail rails.   |
+--------------------------------------------------------------------------------------------------+
```

</details>

<details>
<summary>Click to view Hardware Decision Flowchart</summary>

### Which Radio Should You Build First?

```text
Are you completely new to SDR and want to try it right now?
  |-- YES ---> Download and launch [OUR-Sim](builds/OUR_SIM.md) ($0, 1 min)
  |-- NO
       |
       Do you want to listen to real signals on a tight budget without soldering?
         |-- YES ---> Build [OUR-Nano](builds/OUR_NANO.md) ($65-$90, 15 min)
         |-- NO
              |
              Do you want an ultra-portable handheld radio with knob, screen, and battery?
                |-- YES ---> Build [OUR-Pocket](builds/OUR_POCKET.md) ($79-$133, 30 min)
                |-- NO
                     |
                     Do you need a lab bench to safely measure harmonics and test digital packets?
                       |-- YES ---> Build [OUR-Bench](builds/OUR_BENCH.md) ($119-$469, 20 min)
                       |-- NO
                            |
                            Do you want the complete standalone touchscreen portable field radio?
                              |-- YES ---> Build [OUR-Field](builds/OUR_FIELD.md) ($678-$1,045, 45 min)
                              |-- NO
                                   |
                                   Do you need 100 W transmit for emergency communications or HF nets?
                                     |-- YES ---> Build [OUR-Pro](builds/OUR_PRO.md) ($1,420-$2,431, 2-3 hours)
                                     |-- NO  ---> Build [OUR-Apex](builds/OUR_APEX.md) (1.5 kW rack) or [Custom Build](builds/CUSTOM_BUILDS.md)
```

</details>

---

## Step-by-Step Build Guides

- [OUR-Sim Build Guide](builds/OUR_SIM.md)
- [OUR-Nano Build Guide](builds/OUR_NANO.md)
- [OUR-Pocket Build Guide](builds/OUR_POCKET.md)
- [OUR-Bench Build Guide](builds/OUR_BENCH.md)
- [OUR-Field Build Guide](builds/OUR_FIELD.md)
- [OUR-Pro Build Guide](builds/OUR_PRO.md)
- [OUR-Apex Build Guide](builds/OUR_APEX.md)
- [Custom Radio Builds Guide](builds/CUSTOM_BUILDS.md)

---

## Related Documentation

- [Project Overview](../README.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Bills of Materials & Budgets](BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [User Guide](USER_GUIDE.md)
- [Security Policy](../SECURITY.md)
