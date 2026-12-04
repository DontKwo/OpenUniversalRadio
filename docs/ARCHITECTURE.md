# System Architecture

Open Universal Radio (OUR) uses a contract-driven modular architecture so laptop setups, portable field radios, and multi-kW base racks operate from one software stack and configuration schema.

## Process Topology

```
+-------------------------------------------------------------------+
| Any Browser / 800x480 Device Screen / Phone (Svelte 4 + TS SPA)   |
| - Live Canvas Waterfall  - Un-hideable Safety Strip               |
| - Device Skin + VFO Dial - TX Console & Engineering Calculators   |
+------------------------------+------------------------------------+
                               | HTTP REST (/api/v1/*) + WS (/ws/stream)
                               v
+-------------------------------------------------------------------+
| our-daemon (Static Rust Binary, Axum + Tokio)                     |
| - Planner & Task Engine    - Signal Chain & Antenna Scorer        |
| - DSP Core (our-dsp)       - Rewindable IQ + SigMF Library        |
| - TransmitService          - Hard Floor (our-hardfloor) + Audit   |
| - HAL (Sim, File, Net, Rig, LoRa, AmpLink, SoapyBridge)           |
+--------------+------------------------------+---------------------+
               |                              |
               v                              v
+------------------------------+   +--------------------------------+
| OUR-Sim RF World (our-sim)   |   | Hardware Safety Controller     |
| - L1 Baseband Emitters       |   | (RP2040/STM32 running our-safety|
| - L2 SDR Impairments         |   |  + TPS3823 + LM393 + Interlock)|
| - Virtual TX Ether & Faults  |   | - Keys P1..P4 PA via DE-9      |
+------------------------------+   +--------------------------------+
```

## Hardware Abstraction Layer (HAL)

Every radio backend implements the unified `RadioHal` trait defined in `software/rust/crates/our-hal/src/lib.rs`:

| Backend | Purpose |
|:---|:---|
| Sim (`SimHal`) | Deterministic seeded IQ generator inside OUR-Sim supporting L1 modulation, L2 hardware impairments, and live TX ether feedback. |
| File (`FileHal`) | Replays SigMF, WAV, and raw interleaved IQ recordings with loop and timestamp metadata. |
| Network (`NetworkHal`) | Connects to remote `rtl_tcp`, KiwiSDR, SpyServer, and OpenWebRX endpoints. |
| Rig (`RigHamlibHal`) | Translates tuning, mode, and PTT commands to Hamlib `rigctld` over TCP. |
| Serial/LoRa (`SerialLoRaHal`) | Drives SX1262, CC1101, and Si4463 sub-GHz packet modules. |
| Amplifier Link (`AmplifierLinkHal`) | Streams telemetry (forward/reflected power, PA temperature, supply V/I, interlock status) over the universal DE-9 / RS-485 bus. |
| SoapyBridge (`SoapyBridgeHal`) | Wraps local SoapySDR devices with calibrated frequency and gain curves from YAML hardware profiles. |

## Transmit Boundary & Hard Floor Flow

No UI panel, plugin, or remote endpoint keys a transmitter directly. All transmit requests enter `TransmitService::evaluate_and_key` (`our-transmit`) in the following sequence:

1. **Variant & Policy Gate**: Reject immediately if compiled with `receive-only`, or in `Classroom` mode outside OUR-Sim, or in `Strict` mode outside allowed regional band allocations.
2. **Hard Floor Gate (`our-hardfloor`)**: Test `[center - occupied_bw/2, center + occupied_bw/2]`, device LO leakage frequency, and image frequency against every ITU RR 2024 entry in [hardfloor.yaml](../data/hardfloor.yaml). Dummy-load mode (verified by relay sense above P0) and simulator mode are exempt while still reporting `"would_block"` diagnostics.
3. **Equipment & Drive Ladder Gate**: Compute exact attenuator settings across SDR -> Driver -> PA so no stage exceeds its profile `max_input_dbm` or `efficiency` ceiling, and require explicit confirmation if no matching band LPF is engaged.
4. **Human Safety & Band Advisory Gate**: Compute FCC OET-65 safe distance, require typed confirmation for safety-of-life bands (such as 118-137 MHz aviation voice), enforce dead-man and time-out timers (TOT), and append an immutable audit record.
5. **Safety Controller Keying (`our-safety`)**: Hardware Safety Controller keys PA and T/R relay only when heartbeat, Arm switch, physical series interlock loop, relay sense, analog SWR comparator (< 1 ms trip), thermal limit, supply range, and TOT all hold.

## Firmware Variants & A/B Safe Boot

- **Desktop / Pi / N100 Variants**: Built from one Cargo workspace using `--features`: `full`, `ham`, `strict`, `receive-only`, `classroom`, `kiosk`, `tethered`, `simulator`.
- **Raspberry Pi A/B Rollback**: Boot slot A and slot B partitions use `tryboot.txt` watchdog commit. Failure to report healthy daemon startup triggers automatic fallback to the last known good slot.
- **Class 3 Lite-MCU Firmware**: Targets ESP32-S3 (dual `ota_0`/`ota_1` partitions with `mark_boot_valid()`) and RP2040 Pico (UF2 drag-and-drop) built around the single-macro `OurAppFramework` SDK.

## Related Documentation

- [Project Overview](../README.md)
- [Design Document](DESIGN_DOCUMENT.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
- [API Specification](../contracts/openapi.yaml)
- [Developer Guide](DEVELOPMENT.md)
