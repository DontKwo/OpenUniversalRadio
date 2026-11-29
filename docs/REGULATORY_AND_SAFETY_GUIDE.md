# Regulatory Compliance and Safety Guide

Radio spectrum is shared across aviation, maritime distress, emergency services, weather satellites, astronomy, and amateur allocations. Open Universal Radio builds technical safeguards into both software and hardware, while you remain legally responsible for every signal emitted from an antenna.

---

## What Requires a License vs What Does Not

| Activity | License Required? | Open Universal Radio Safeguard | Notes |
| :--- | :--- | :--- | :--- |
| **OUR-Sim Simulation & Learning Labs** | **No** | Simulator mode (`simulation_banner: true`, no RF leaves computer) | Free to explore all frequencies globally, including fault injection and TX preflight practice |
| **Receive-Only SDR (`OUR-Nano` / `OUR-Pocket` RX)** | **No** (verify local scanner laws for cellular/encrypted traffic) | `receive-only` compile variant & RX policy presets | Receiving FM, AM, shortwave, ADS-B, AIS, NOAA/Meteor satellites, and ISM telemetry is receive-only passive listening |
| **Verified `50 Ohm` Dummy Load Testing** | **No** (short shielded bench test with negligible leakage) | `Dummy Load Engaged` path verified by relay sense above `P0` | Still runs drive-ladder overdrive, harmonic LPF, SWR, and thermal safety checks |
| **Low-Power ISM / LoRa (`OUR-Pocket` / `OUR-Bench`)** | **Often License-Free Under Part 15 / EU ERC 70-03** (power, duty-cycle, and antenna gain caps apply) | Band-specific `7-pole LPF` check & power ceiling in hardware profile | Verify regional ISM frequency (`915 MHz` Americas/AU, `868 MHz` EU, `433 MHz` ITU Region 1) before transmitting |
| **Amateur Radio HF / VHF / UHF (`OUR-Field`, `OUR-Pro`, `OUR-Apex`)** | **Yes** (valid Technician/General/Extra or equivalent national amateur license) | `US` / regional bandplan rules ([us.yaml](../data/bandplans/us.yaml)), `Strict` mode lock, `station_identifier` ID timer, TX Audit Log | Never exceed license class power, mode, or sub-band privileges |
| **Safety-of-Life & Navigation Bands (`121.5 MHz`, `243 MHz`, `406 MHz`, GPS, Radio Altimeters)** | **Strictly Prohibited** | **ITU RR 2024 Hard Floor** ([hardfloor.yaml](../data/hardfloor.yaml)) | `our-hardfloor` blocks center freq, emission bandwidth, exciter LO leakage, and image spurs unconditionally on antennas |

---

## Understanding the ITU RR 2024 Hard Floor

The Hard Floor encodes **55 globally restricted frequency intervals** from ITU Radio Regulations (2024 Edition), including:

- **Aeronautical & Maritime Distress**: `121.5 MHz`, `243 MHz`, `406.0-406.1 MHz` COSPAS-SARSAT beacons, `156.8 MHz` VHF Ch 16, HF distress & DSC/NBDP (`2182 / 2187.5 / 4207.5 / 6312 / 8414.5 / 12577 / 16804.5 kHz`) with channel guard margins.
- **Radionavigation & GNSS**: GPS L1 (`1559-1610 MHz`), L2 (`1215.6-1239.6 MHz`), L5 (`1164-1215 MHz`), GLONASS, Galileo, BeiDou, and aircraft radar altimeters (`4200-4400 MHz`).
- **Passive Earth Exploration & Radio Astronomy (`RR 5.340`)**: All emissions prohibited across passive protected bands including the `1400-1427 MHz` hydrogen line.
- **Confirmed Open Exclusions**: `1240-1300 MHz` (`23 cm` amateur secondary above `L2` boundary) and `4990-5000 MHz` remain unblocked unless explicitly restricted by local band plans.

In simulator mode or into a verified dummy load, `our-transmit` allows testing while flagging `SIM/DUMMY: WOULD BLOCK ON ANTENNA` with exact ITU citations so operators learn compliance rules safely.

---

## RF Exposure (`FCC OET-65`), Thermal, and High-Voltage Hazards

1. **FCC OET Bulletin 65 Controlled/Uncontrolled Distance**: Open Universal Radio computes minimum safe distance automatically for every transmit preflight using frequency-dependent MPE limits, ground-reflection factor (`2.56`), antenna gain (`dBi`), and mode duty cycle (`100%` for FT8/FM, `20-50%` for SSB/CW). Keep bystanders outside the calculated **Uncontrolled Safe Distance (m)** shown in the top Safety Strip and **Transmit / Engineering** views.
2. **RF Burns & Arcing (`OUR-Pro` 100 W / `OUR-Apex` 1.5 kW)**: Peak RF voltage across a `50 Ohm` feeder at `1500 W` reaches `387 V_rms` (`548 V_peak`), rising far higher at mismatched high-SWR points. Never touch uninsulated antenna wires, feedpoints, or coupler internals while armed or keyed.
3. **High-Current DC & Mains Isolation**:
   - `12.8 V` LiFePO4 batteries deliver hundreds of amps into a dead short cleanly; always fit the primary fuse within `15 cm` of the battery positive terminal.
   - `OUR-Apex` `50 V / 50 A` (`2.4-3.0 kW`) power supplies require a dedicated `230 V / 16 A` or `120 V / 20 A` mains circuit, closed conductive chassis interlocked to the Safety Controller loop, and a single-point `6 AWG` copper earth bond.

---

## Pre-Transmit Operator Checklist

Before switching any antenna onto live airwaves:

1. Verify your callsign/license class permits the chosen frequency, mode, bandwidth, and PEP output in your country.
2. Confirm matching **per-band 7-pole Low-Pass Filter** is switched inline (`OUR-Pocket`, `OUR-Bench`, `OUR-Pro`, `OUR-Apex`).
3. Measure antenna `SWR < 2.0:1` with NanoVNA-H4 or low-power dummy-to-antenna test before increasing PA drive.
4. Inspect the **Safety Controller** hardware interlock (`Arm` switch, enclosure door switch, PA thermal switch, E-STOP, `DE-9` cable ferrites).
5. Check the top Safety Strip **Safe Dist (m)** readout and ensure clear separation around all transmitting antennas.

---

## Related Documentation

- [Project Overview](../README.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Hardware Engineering Guide](HARDWARE_ENGINEERING.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [User Guide](USER_GUIDE.md)
- [Security Policy](../SECURITY.md)
- [Software MIT License](../LICENSE)
- [Hardware CERN-OHL-S-2.0 License](../hardware/LICENSE-HARDWARE)
