# Open Universal Radio Build Guides

Select your build, follow step-by-step assembly guides, and expand your hardware as your needs grow without discarding earlier parts.

![System Architecture and Hardware Tiers](../../assets/diagrams/01_system_architecture_tiers.png)

---

## Why Build Your Own Radio?

Commercial radios lock you into proprietary firmware, closed protocols, and rigid hardware form factors. When a manufacturer discontinues support or when a new digital mode arrives, your radio becomes obsolete.

Open Universal Radio (OUR) provides an open alternative:

1. Open architecture with zero lock-in: every component uses open standards (USB, SMA, DE-9, Anderson Powerpole, SigMF IQ, standard Linux/Rust/Axum APIs).
2. Continuous spectrum coverage: decode aircraft ADS-B transponders, ship AIS telemetry, NOAA weather satellite imagery, APRS position packets, FT8 digital contacts, and shortwave international broadcasts.
3. Fast assembly with zero soldering: tiers from entry receive to full portable touchscreen builds assemble with simple screws and standard cables in 15 to 45 minutes.
4. Try before buying hardware: run the full standalone application in OUR-Sim on your computer today for $0 before buying physical parts.
5. Zero dead-end expansion: every part you buy remains useful. Your entry receive dongle becomes the second receiver or spectrum monitor on your portable field station. Your field station becomes the exciter for your 100 W amplifier.

---

## At a Glance Build Chooser

| Build Tier | Target Budget | Build Time | Soldering | Primary Use Case | Dedicated Guide |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | $0 | 1 minute | None | Software trial, learning RF physics, waterfall testing, safety rules | [OUR-Sim Guide](OUR_SIM.md) |
| **OUR-Nano** | $55 - $95 | 15 minutes | None | Entry receive (0.5 - 1760 MHz), aircraft, weather sats, FM, ham RX | [OUR-Nano Guide](OUR_NANO.md) |
| **OUR-Pocket** | $78 - $135 | 30 minutes | Light | Handheld broadcast receiver, LoRa packet radio, field beacon | [OUR-Pocket Guide](OUR_POCKET.md) |
| **OUR-Bench** | $115 - $475 | 20 minutes | None | Full-duplex lab TX/RX, harmonic checks, dummy-load experiments | [OUR-Bench Guide](OUR_BENCH.md) |
| **OUR-Field** | $640 - $1,050 | 45 minutes | None | Standalone 7-inch touchscreen portable transceiver, 4h+ battery | [OUR-Field Guide](OUR_FIELD.md) |
| **OUR-Pro** | $1,380 - $2,450 | 2 - 3 hours | Light / Harness | 100 W HF/VHF go-box, DX contesting, emergency communications | [OUR-Pro Guide](OUR_PRO.md) |
| **OUR-Apex** | $4,900 - $10,500 | 4 - 6 hours | Moderate | 1.5 kW 3U rack station, 5-channel KrakenSDR direction finding | [OUR-Apex Guide](OUR_APEX.md) |
| **Custom** | Flexible | Custom | Custom | Bring your own SDR (HackRF, Pluto, LimeSDR, Airspy) or compute | [Custom Builds Guide](CUSTOM_BUILDS.md) |

---

## The Zero-Dead-End Expansion Guarantee

Nobody is locked into fixed parts or forced to discard hardware when upgrading. Open Universal Radio uses a standardized modular interconnect architecture:
- RF ports: standard 50-ohm SMA and N-type connectors.
- Control bus: universal shielded DE-9 amplifier and safety controller interface.
- Power bus: standard Anderson Powerpole DC distribution.
- Mechanical mounting: standard M3 screw grid and sliding dovetail rail for battery sleds and accessories.
- Software APIs: uniform WebSocket, REST, and SigMF data streams.

### Upgrade Path Flowchart

```text
[OUR-Sim] ($0, Laptop / Phone)
    |
    v (Add $30 RTL-SDR Blog V4 + Dipole Kit)
[OUR-Nano] ($55 - $95, Entry Receive)
    |
    +---> Add Waveshare SX1262 + Attenuators + Dummy Load ---> [OUR-Bench] ($115 - $475)
    |
    +---> Snap into 7-inch Bezel + N100/Pi4 + Battery Sled ----> [OUR-Field] ($640 - $1,050)
              |
              +---> Connect 100 W PA + Safety Controller ------> [OUR-Pro] ($1,380 - $2,450)
                        |
                        +---> Migrate to 3U Rack + 1.5 kW PA --> [OUR-Apex] ($4,900+)
```

Notice that your RTL-SDR from `OUR-Nano` remains installed in `OUR-Field` as the secondary monitor receiver. Your `OUR-Field` touchscreen transceiver acts as the front panel and digital exciter for `OUR-Pro`. Nothing is discarded.

---

## How to Get Started

1. Download the standalone executable for your operating system from the [Project Overview](../../README.md).
2. Follow the [OUR-Sim Guide](OUR_SIM.md) to explore waterfalls and decoders on your computer.
3. Review the [At a Glance Radio Tier Matrix](../RADIO_TIERS.md) to pick the hardware tier that fits your budget and operating goals.
4. Or learn how to combine hardware you already own in the [Custom Builds Guide](CUSTOM_BUILDS.md).

---

## Related Documentation

- [Project Overview](../../README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [Buying and Assembly Guide](../BUYING_AND_ASSEMBLY_GUIDE.md)
- [Bills of Materials & Budgets](../BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Hardware Setup and Drivers](../HARDWARE_SETUP_AND_DRIVERS.md)
- [User Guide](../USER_GUIDE.md)
- [Security Policy](../../SECURITY.md)
