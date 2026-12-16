# Open Universal Radio Build Guides

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Select your build, follow step-by-step assembly guides, and expand your hardware as your needs grow without discarding earlier parts.

![System Architecture and Hardware Tiers](../../assets/diagrams/01_system_architecture_tiers.png)

---

## Why Build Your Own Radio?

Commercial radios lock you into proprietary firmware, closed protocols, and rigid form factors. Open Universal Radio (OUR) provides an open alternative:

1. Open architecture with zero lock-in: every component uses open standards (USB, SMA, DE-9, Anderson Powerpole, SigMF IQ, standard Axum APIs).
2. Continuous spectrum coverage: decode aircraft ADS-B, maritime AIS, NOAA weather satellites, APRS position packets, FT8, and shortwave broadcasts.
3. Fast assembly with zero soldering: tiers from entry receive to full portable touchscreen assemble in 15 to 45 minutes with standard screws.
4. Try before buying hardware: run the standalone application in OUR-Sim on your computer today for $0 before buying physical parts.
5. Zero dead-end expansion: every part you buy remains useful. Your receive dongle becomes the second receiver or spectrum monitor on your portable field station. Your field station becomes the exciter for your 100 W amplifier.

---

## At a Glance Build Chooser

| Build Tier | Target Budget | Build Time & Skill | Best For | Dedicated Guide |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | **$0.00** | 1 min (None) | Software trial, learning RF physics, waterfall testing, safety rules | [OUR-Sim Guide](OUR_SIM.md) |
| **OUR-Nano** | **$55 - $95**<br/>($65 - $90 BOM) | 15 min (Zero soldering) | Entry receive (0.5 - 1760 MHz), aircraft, weather sats, FM, ham RX | [OUR-Nano Guide](OUR_NANO.md) |
| **OUR-Pocket** | **$78 - $135**<br/>($79 - $133 BOM) | 30 min (Light / jumpers) | Handheld broadcast receiver, LoRa packet radio, field beacon | [OUR-Pocket Guide](OUR_POCKET.md) |
| **OUR-Bench** | **$115 - $475**<br/>($119 - $469 BOM) | 20 min (Zero soldering) | Full-duplex lab TX/RX, harmonic checks, dummy-load experiments | [OUR-Bench Guide](OUR_BENCH.md) |
| **OUR-Field** | **$640 - $1,050**<br/>($678 - $1,045 BOM) | 45 min (Zero soldering) | Standalone 7-inch touchscreen portable transceiver, 4h+ battery | [OUR-Field Guide](OUR_FIELD.md) |
| **OUR-Pro** | **$1,380 - $2,450**<br/>($1,420 - $2,431 BOM) | 2 - 3 hours (Light harness) | 100 W HF/VHF go-box, DX contesting, emergency communications | [OUR-Pro Guide](OUR_PRO.md) |
| **OUR-Apex** | **$4,900 - $10,500**<br/>($5,070 - $10,290 BOM) | 4 - 6 hours (Moderate wiring) | 1.5 kW 3U rack station, 5-channel KrakenSDR direction finding | [OUR-Apex Guide](OUR_APEX.md) |
| **Custom** | **Flexible** | Custom (15 min to hours) | Bring your own SDR (HackRF, Pluto, LimeSDR, Airspy) or compute | [Custom Builds Guide](CUSTOM_BUILDS.md) |

---

## The Zero-Dead-End Expansion Guarantee

Nobody is locked into fixed parts or forced to discard hardware when upgrading.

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

Your RTL-SDR from `OUR-Nano` remains installed in `OUR-Field` as the secondary monitor receiver. Your `OUR-Field` touchscreen transceiver acts as the front panel and digital exciter for `OUR-Pro`. Nothing is discarded.

---

## Physical & Electrical Interconnect Standards

<details>
<summary>Click to view Modular Interconnect Standards</summary>

### Modular Standards
- RF ports: standard 50-ohm SMA (receivers/exciters) and N-type / SO-239 (power amplifiers).
- Control bus: universal shielded DE-9 amplifier and safety controller interface.
- Power bus: standard Anderson Powerpole DC distribution (PP15/45 for 13.8 V, SB50/PP75 for 50 V).
- Mechanical mounting: standard M3 screw grid and sliding dovetail rail for battery sleds and accessories.
- Software APIs: uniform WebSocket, REST, and SigMF data streams.

</details>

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
