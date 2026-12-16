# Regulatory Compliance and Safety Guide

> **Status.** This version transmits only inside the simulator. No transmit hardware in this repository has been built or measured. Nothing here is legal advice. Check the rules of your own country and licence before you transmit with any equipment.

Radio spectrum is shared across aviation, maritime distress, emergency services, weather satellites, astronomy, and amateur allocations. Open Universal Radio builds technical safeguards into software and hardware, while the operator remains legally responsible for every signal emitted from an antenna.

---

## Safety and Compliance at a Glance

| Pillar | Policy | Enforcement Seam | Builder Action |
| :--- | :--- | :--- | :--- |
| **Licensing** | Receive and simulator free; live TX requires license | Software policy presets | Verify callsign and sub-band rules before keying |
| **Hard Floor** | 55 ITU RR 2024 safety bands locked unconditionally | `our-hardfloor` library | Antenna transmissions blocked across distress and GNSS |
| **RF Exposure** | Bystander separation computed via FCC OET-65 | Live Safety Strip meter | Maintain minimum safe distance displayed on top bar |
| **Interlocks** | Hardware cutoff under 1 ms on SWR or sensor trip | Safety Controller FSM | Wire series loop through thermal switch and E-STOP |

<details>
<summary>Click to view licensing activity matrix</summary>

### License Requirements by Activity

| Activity | License Required? | Open Universal Radio Safeguard | Notes |
| :--- | :--- | :--- | :--- |
| **OUR-Sim Simulation & Learning Labs** | No | Simulator mode (`simulation_banner: true`, zero RF leaves computer) | Free to explore all frequencies globally, including fault injection and TX preflight practice |
| **Receive-Only SDR (`OUR-Nano` / `OUR-Pocket` RX)** | No (verify local scanner laws for cellular/encrypted traffic) | `receive-only` compile variant & RX policy presets | Receiving FM, AM, shortwave, ADS-B, AIS, NOAA/Meteor satellites, and ISM telemetry is passive listening |
| **Verified 50 Ohm Dummy Load Testing** | No (short shielded bench test with negligible leakage) | Dummy load path verified by relay sense above `P0` | Runs drive-ladder overdrive, harmonic LPF, SWR, and thermal safety checks |
| **Low-Power ISM / LoRa (`OUR-Pocket` / `OUR-Bench`)** | Licence-free use applies to certified devices used as certified. A home-built SDR and amplifier chain is not certified. Check your national rules first | Band-specific 7-pole LPF check & power ceiling in hardware profile | Verify regional ISM frequency (915 MHz Americas/AU, 868 MHz EU, 433 MHz ITU Region 1) before transmitting |
| **Amateur Radio HF / VHF / UHF (`OUR-Field`, `OUR-Pro`, `OUR-Apex`)** | Yes (valid Technician/General/Extra or equivalent national amateur license) | Regional bandplan rules ([us.yaml](../data/bandplans/us.yaml)), Strict mode lock, station ID timer, TX Audit Log | Never exceed license class power, mode, or sub-band privileges |
| **Safety-of-Life & Navigation Bands (121.5 MHz, 243 MHz, 406 MHz, GPS, Radio Altimeters)** | Strictly prohibited | ITU RR 2024 Hard Floor ([hardfloor.yaml](../data/hardfloor.yaml)) | `our-hardfloor` blocks center freq, emission bandwidth, exciter LO leakage, and image spurs unconditionally on antennas |

</details>

<details>
<summary>Click to view ITU RR 2024 Hard Floor frequency intervals</summary>

### ITU RR 2024 Hard Floor Specifications

The Hard Floor encodes 55 globally restricted frequency intervals from ITU Radio Regulations (2024 Edition):

- Aeronautical and maritime distress: 121.5 MHz, 243 MHz, 406.0-406.1 MHz COSPAS-SARSAT beacons, 156.8 MHz VHF Ch 16, HF distress and DSC/NBDP (2182, 2187.5, 4207.5, 6312, 8414.5, 12577, 16804.5 kHz) with channel guard margins.
- Radionavigation and GNSS: GPS L1 (1559-1610 MHz), L2 (1215.6-1239.6 MHz), L5 (1164-1215 MHz), GLONASS, Galileo, BeiDou, and aircraft radar altimeters (4200-4400 MHz).
- Passive Earth exploration and radio astronomy (RR 5.340): All emissions prohibited across passive protected bands including the 1400-1427 MHz hydrogen line.
- Confirmed open exclusions: 1240-1300 MHz (23 cm amateur secondary above L2 boundary) and 4990-5000 MHz remain unblocked unless explicitly restricted by local band plans.

In simulator mode or into a verified dummy load, `our-transmit` allows testing while flagging `SIM/DUMMY: WOULD BLOCK ON ANTENNA` with exact ITU citations so operators learn compliance rules safely.

</details>

<details>
<summary>Click to view RF exposure math, thermal limits, and high-voltage DC rules</summary>

### Exposure Calculations and Electrical Safety

1. FCC OET Bulletin 65 controlled and uncontrolled distance: Open Universal Radio computes minimum safe distance automatically for every transmit preflight using frequency-dependent MPE limits, ground-reflection factor (2.56), antenna gain (dBi), and mode duty cycle (100% for FT8/FM, 20-50% for SSB/CW). Keep bystanders outside the calculated safe distance shown in the top Safety Strip and Transmit views.
2. RF burns and arcing (`OUR-Pro` 100 W / `OUR-Apex` 1.5 kW): Peak RF voltage across a 50 Ohm feeder at 1500 W reaches 387 V_rms (548 V_peak), rising far higher at mismatched high-SWR points. Never touch uninsulated antenna wires, feedpoints, or coupler internals while armed or keyed.
3. High-current DC and mains isolation:
   - 12.8 V LiFePO4 batteries deliver hundreds of amps into a dead short cleanly; fit the primary fuse within 15 cm of the battery positive terminal.
   - `OUR-Apex` 50 V / 50 A (2.4-3.0 kW) power supplies require a dedicated 208-240 VAC / 16-20 A mains circuit, closed conductive chassis interlocked to the Safety Controller loop, and a single-point 6 AWG copper earth bond.

</details>

<details>
<summary>Click to view pre-transmit operator checklist</summary>

### Pre-Transmit Verification Protocol

Before switching any antenna onto live airwaves:

1. Verify your callsign and license class permit the chosen frequency, mode, bandwidth, and PEP output in your country.
2. Confirm matching per-band 7-pole Low-Pass Filter is switched inline (`OUR-Pocket`, `OUR-Bench`, `OUR-Pro`, `OUR-Apex`).
3. Measure antenna SWR under 2.0:1 with NanoVNA-H4 or low-power dummy-to-antenna test before increasing PA drive.
4. Inspect the Safety Controller hardware interlock (Arm switch, enclosure door switch, PA thermal switch, E-STOP, DE-9 cable ferrites).
5. Check the top Safety Strip safe distance readout and ensure clear separation around all transmitting antennas.

</details>

## Listening Rules Differ By Country

Receiving is not free everywhere. Some countries restrict listening to transmissions that are not meant for you, or acting on what you hear. Check local law before you monitor aircraft, marine, emergency or private services.

## Band Plans

This version ships a United States band plan only. Outside the United States the frequency checks do not reflect your national rules.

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
