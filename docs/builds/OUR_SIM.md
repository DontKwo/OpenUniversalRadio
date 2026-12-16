# Build Guide: OUR-Sim (Tier 0 Virtual Simulator)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Experience software-defined radio on any computer or phone with zero hardware and zero cost.

![Desktop Explore Waterfall](../../assets/screenshots/01_desktop_explore.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$0.00** ([tier0_k0_simulator.yaml](../../hardware/bom/tier0_k0_simulator.yaml)) |
| **Assembly Time & Skill** | 1 minute (Zero soldering, software only) |
| **Form Factor & Power** | Runs on current laptop, tablet, or phone browser (0 W extra power) |
| **Core Capabilities** | 6 synthetic RF worlds, 7 demodulators, 30s SigMF IQ capture, ITU Hard Floor safety engine |
| **Upgrade Path** | Plug in an RTL-SDR dongle via USB to upgrade directly to [OUR-Nano](OUR_NANO.md) |

---

## Quick Launch Roadmap

1. **Download Standalone Binary**: Select the release executable for Windows (`.exe`), macOS (`.tar.gz`), or Linux (`.tar.gz`) from the [Project Overview](../../README.md).
2. **Launch Application**: Run the executable; `our-daemon` extracts starter assets automatically and opens your browser at `http://127.0.0.1:8080`.
3. **Run Diagnostic Self-Test**: Click **Self-Test** in the top navigation bar to confirm all seven subsystem tests report **PASS**.
4. **Tune First Signal**: Navigate to **Listen**, click **Listen to FM Broadcast Radio** (100.1 MHz), and switch to **Explore** to inspect the live waterfall.

---

## Detailed Simulator Capabilities & Upgrades

<details>
<summary>Click to view 6 Synthetic RF Worlds & Signal Features</summary>

### Synthetic RF Environments

1. `fm_city_broadcast`: High-fidelity stereo FM broadcast stations with RDS subcarrier metadata.
2. `adsb_airport_approach`: Live aircraft ADS-B transponder messages at 1090 MHz.
3. `hf_20m_digital_contest`: Weak-signal FT8 digital mode traces across the 14 MHz amateur band.
4. `ism_urban_sensors`: Remote temperature, pressure, and electric meter telemetry packets on 433 MHz and 915 MHz.
5. `vhf_safety_and_aprs`: Position beacons and maritime AIS traffic.
6. `hydrogen_line_zenith`: 1420.405 MHz galactic neutral hydrogen emission peak.

### Simulator Actions
- **Record SigMF IQ Files**: Save 30-second raw IQ snapshots with standard metadata directly into your Library.
- **Practice Transmit Safety**: Learn how the ITU RR 2024 Hard Floor protects safety-of-life frequencies. Attempt keying on 121.5 MHz or 406.0 MHz to observe real-time transmission blocks and regulatory citations before ever keying real hardware.
- **Simulate Hardware Faults**: Use the **God Mode** drawer to inject high SWR, open interlock switches, or thermal faults to observe how the hardware safety engine trips.

</details>

<details>
<summary>Click to view Zero-Dead-End Hardware Upgrade Path</summary>

### Transition to Physical Hardware

When you are ready to listen to real over-the-air signals in your local area:

1. Purchase an RTL-SDR Blog V4 kit ($30-$45) or Nooelec NESDR SMArt v5.
2. Plug the USB dongle into your computer.
3. Follow the [OUR-Nano Build Guide](OUR_NANO.md).
4. Launch the same desktop application. Your software detects the physical receiver and switches from simulated to real RF input with no reconfiguration.

</details>

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Guide](../RADIO_TIERS.md)
- [OUR-Nano Build Guide](OUR_NANO.md)
- [User Guide](../USER_GUIDE.md)
- [Desktop Installation Guide](../INSTALLATION.md)
- [Bills of Materials & Budgets](../BOM_AND_BUDGETS.md)
- [Security Policy](../../SECURITY.md)
