# Open Universal Radio: At-a-Glance Radio Tier Guide

Compare all hardware tiers side by side, find the right build for your budget and operating goals, and discover how our modular architecture guarantees that every radio remains expandable without discarding earlier parts.

![Hardware Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

---

## Why Build an Open Universal Radio?

Commercial radios treat software and hardware as locked appliances:
- Proprietary digital modes prevent interoperability.
- Upgrading to a new frequency band or display requires buying an entire new radio.
- Closed firmware hides what the radio is doing and prevents community improvements.

Open Universal Radio (OUR) takes the opposite approach:
1. Try for free: start in [OUR-Sim](builds/OUR_SIM.md) on your laptop with zero hardware and zero cost.
2. Fast assembly: entry receive ([OUR-Nano](builds/OUR_NANO.md)) and full touchscreen portable ([OUR-Field](builds/OUR_FIELD.md)) require zero soldering and assemble with basic screws in 15 to 45 minutes.
3. Zero dead ends: every part you purchase remains useful. When you upgrade from receive-only to a full transceiver, your receive dongle becomes your secondary spectrum monitor. When you add a 100 W amplifier, your portable radio acts as the digital exciter. Nobody is locked in.

---

## At-a-Glance Radio Tier Matrix

| Tier Name | Why Pick This One | Cost (Verified Range) | Key Parts Used | Capabilities | Portable or Not | Assembly Time & Skill | Expandability & Upgrade Path |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | Free software trial; learn RF physics and test waterfalls before spending money. | **$0.00** | Any PC, Mac, Linux laptop, or phone browser; release binary | 6 synthetic RF worlds, 7 demodulators, 30s SigMF IQ recorder, ITU Hard Floor safety checks | **Yes** (Runs on your current laptop or phone) | **1 minute**<br/>(No assembly) | Plug in an RTL-SDR dongle via USB to upgrade to [OUR-Nano](builds/OUR_NANO.md) with zero software reconfiguration. |
| **OUR-Nano** | Lowest cost for real over-the-air radio reception; zero soldering; pocket size. | **$55 - $95**<br/>($65.40 - $90.45 BOM) | RTL-SDR Blog V4 kit, Mix-31 USB ferrites, FM notch filter, 3D cradle | 500 kHz - 1.76 GHz continuous RX; AM, FM, SSB, CW, ADS-B aircraft, NOAA weather sats, AIS | **Yes** (128x78x34 mm, 292 g; USB host powered, 1.5 W) | **15 minutes**<br/>(Zero soldering) | Reusable as monitor receiver in [OUR-Bench](builds/OUR_BENCH.md) or secondary SDR in [OUR-Field](builds/OUR_FIELD.md). |
| **OUR-Pocket** | Standalone handheld companion; instant boot (< 500 ms); physical VFO knob & PTT. | **$78 - $135**<br/>($79.00 - $133.25 BOM) | ESP32-S3 / RP2040, Si4732 DSP, Si5351A exciter, SX1262 LoRa, 2.8" TFT, LiPo | LW/MW/SW/FM reception, +22 dBm LoRa packet radio, APRS, CW beacon, C++20 app platform | **Yes** (148x76x36 mm, 237 g; 3.7 V LiPo, 4.5h battery) | **30 minutes**<br/>(Light / jumper wires) | Deployable as autonomous remote field sensor node or CW keyer for [OUR-Field](builds/OUR_FIELD.md) or [OUR-Pro](builds/OUR_PRO.md). |
| **OUR-Bench** | Safe full-duplex laboratory TX/RX testing and harmonic verification into dummy load. | **$115 - $475**<br/>($118.95 - $468.95 BOM)| SX1262 or ADALM-Pluto, RTL-SDR V4, 50 dB attenuators, 50-ohm dummy load, band LPF | Full-duplex TX/RX loopback, harmonic suppression audits (>= 45 dBc down), packet decoding | **No** (Lab bench setup; 490 g; USB powered, 5.2 W) | **20 minutes**<br/>(Zero soldering) | Pluto and RTL-SDR transfer directly into [OUR-Field](builds/OUR_FIELD.md); attenuator rig tests [OUR-Pro](builds/OUR_PRO.md). |
| **OUR-Field** | Flagship standalone portable radio; 7" touchscreen, dual SDRs, GPS, quick-swap battery. | **$640 - $1,050**<br/>($678.00 - $1,045 BOM)| Intel N100 / Pi 4, 7" 800x480 touch, ADALM-Pluto, RTL-SDR V4, GNSS, 86 Wh USB-PD sled | Standalone portable transceiver, dual-channel receive, offline GPS maps, digital modes, SWR monitor | **Yes** (238x162x62 mm, 2,288 g; 86 Wh bank, 3.2 - 4.5h) | **45 minutes**<br/>(Zero soldering) | Drives [OUR-Pro](builds/OUR_PRO.md) 100 W go-box via rear DE-9; fits 1/4-20 tripods and dovetail accessories. |
| **OUR-Pro** | High-dynamic-range 100 W field go-box for emergency nets and amateur HF contesting. | **$1,380 - $2,450**<br/>($1,420 - $2,431 BOM)| 2020 extrusion frame, Hermes-Lite 2 / FT-891, 100 W PA, 6-band LPF, Safety Controller, LiFePO4 | 1.8 - 54 MHz 100 W transmit, sub-1 ms hardware SWR cutoff, physical series interlock, BCD LPF | **Semi-Portable** (340x240x180 mm, 10.36 kg; 20 Ah LiFePO4, 3.1h) | **2 - 3 hours**<br/>(Light / harness) | Driven by [OUR-Field](builds/OUR_FIELD.md) or laptop; LPF, coupler, and controller transfer into [OUR-Apex](builds/OUR_APEX.md). |
| **OUR-Apex** | Ultimate base station & EOC hub; legal limit 1.5 kW PA + 5-channel coherent DF array. | **$4,900 - $10,500**<br/>($5,070 - $10,290 BOM)| 19" 3U rack, 1.5 kW LDMOS PA, 50 V 50 A PSU, vacuum relay, KrakenSDR 5-Ch, GPSDO, dual MCU | 1500 W legal limit TX, 5-channel phase-coherent direction finding, sub-ppb GPSDO lock, satellite deck| **No** (Fixed 3U rack; 483x133x460 mm, 38.6 kg; 240 VAC mains) | **4 - 6 hours**<br/>(Moderate / 6 AWG) | Universal base station platform; interfaces with microwave dishes (10 GHz QO-100) and satellite rotators. |
| **Custom** | Combine hardware you already own (HackRF, LimeSDR, BladeRF, Airspy, old PC/tablet). | **Flexible**<br/>(User defined) | User-selected SDR, compute platform, 3D printed brackets from `our_common.scad` | Configured to user mission: solar remote node, radio astronomy cart, mobile vehicle rack | **Custom**<br/>(Handheld to rack) | **Custom**<br/>(15 min to hours) | 100% interoperable with all OUR accessories, safety controllers, and interface packs. |

---

## Detailed Expandability & Upgrade Architecture

The central engineering principle of Open Universal Radio is **zero throwaway investment**. Every physical interface and software protocol is standardized so that each tier expands naturally into the next:

```text
+--------------------------------------------------------------------------------------------------+
| PHYSICAL INTERCONNECT STANDARDS                                                                  |
| - RF Ports: Standard 50-ohm SMA (receivers/exciters) and N-Type / SO-239 (power amplifiers).     |
| - Control Bus: Universal shielded DE-9 carrying PTT, forward/reverse voltages, and BCD bands.   |
| - DC Power Bus: Standard Anderson Powerpole PP15/45 (13.8 V) and SB50/PP75 (50 V).               |
| - Mechanical: Standard M3 grid bosses, 1/4-20 tripod nuts, and 0.25 mm sliding dovetail rails.   |
+--------------------------------------------------------------------------------------------------+
```

### Concrete Upgrade Examples

1. Upgrading from OUR-Nano ($75) to OUR-Field ($750):
   - You retain your RTL-SDR Blog V4 receiver, FM notch filter, and dipole kit.
   - You slide the RTL-SDR directly into the internal SDR bay of `our_field_rear_chassis.stl`.
   - Your RTL-SDR functions as the secondary spectrum monitor, leaving the primary ADALM-Pluto free for full-duplex communication.
   - Retained value: $45.00 saved with no redundant receiver purchase.

2. Upgrading from OUR-Field ($750) to OUR-Pro ($1,500):
   - You retain your `OUR-Field` touchscreen radio intact.
   - You build the `OUR-Pro` go-box containing the 100 W amplifier, 6-band LPF, and Safety Controller.
   - You connect the two enclosures using one SMA coax jumper and one shielded DE-9 control cable.
   - `OUR-Field` functions as the front-panel display, VFO controller, and digital mode generator for your 100 W station.
   - Retained value: over $400.00 saved with no need for a duplicate computer or display.

3. Adding modular accessories over time:
   - Every radio accepts our eight modular accessories at any time:
     - Snap `acc_usb_pd_battery_sled.stl` onto the rear dovetail for field battery operation.
     - Bolt `acc_137mhz_vdipole_mast.stl` onto any mast for NOAA weather satellite passes.
     - Clip `acc_phone_tablet_gimbal.stl` onto the 1/4-20 mount to attach a smartphone for offline maps.
     - Connect `acc_6band_lpf_enclosure.stl` to ensure clean harmonic filtering on any transmitter.

---

## Decision Guide: Which Radio Should You Build First?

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

---

## Step-by-Step Build Guides

Click any build below for complete parts lists, 3D printing parameters, step-by-step wiring diagrams, and first-transmission verification checklists:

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
