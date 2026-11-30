# Build Guide: OUR-Sim (Tier 0 Virtual Simulator)

Experience software-defined radio on any laptop, desktop, or mobile device with zero hardware and zero cost.

![Desktop Explore Waterfall](../../assets/screenshots/01_desktop_explore.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Sim (Kit Class K0, Power Class P0-Virtual) |
| **Why Pick This One** | Learn RF physics, decode synthetic signals, and practice transmit safety rules with zero risk and zero dollars spent before buying physical parts. |
| **Target Budget** | $0.00 |
| **BOM Source** | [tier0_k0_simulator.yaml](../../hardware/bom/tier0_k0_simulator.yaml) |
| **Parts Used** | Any computer (Windows, macOS, Linux) or smartphone browser; official release binary |
| **Capabilities** | Live FFT spectrum and scrolling waterfall, 6 realistic synthetic RF worlds, 7 demodulators, 30s SigMF IQ recording, full ITU RR 2024 Hard Floor safety validation, engineering calculators |
| **Portability** | Runs on whatever laptop, tablet, or phone you already carry |
| **Assembly Time** | 1 minute (download and run) |
| **Soldering Required** | None |
| **Expandability** | 100% forward compatible. Connect an RTL-SDR dongle via USB at any time to transition directly into [OUR-Nano](OUR_NANO.md) with no software reinstallation. |

---

## What You Can Do in OUR-Sim

1. **Explore Live Waterfalls**: Tune through six distinct synthetic radio frequency worlds:
   - `fm_city_broadcast`: High-fidelity stereo FM stations and RDS metadata.
   - `adsb_airport_approach`: Live aircraft ADS-B transponder messages at 1090 MHz.
   - `hf_20m_digital_contest`: Weak-signal FT8 digital mode traces across the 14 MHz amateur band.
   - `ism_urban_sensors`: Remote temperature, pressure, and electric meter packets on 433 MHz and 915 MHz.
   - `vhf_safety_and_aprs`: Position beacons and maritime AIS traffic.
   - `hydrogen_line_zenith`: 1420.405 MHz galactic neutral hydrogen emission peak.
2. **Record SigMF IQ Files**: Save 30-second raw IQ snapshots with standard metadata directly into your Library.
3. **Practice Transmit Safety**: Learn how the ITU RR 2024 Hard Floor protects safety-of-life frequencies. Attempt keying on 121.5 MHz or 406.0 MHz to observe real-time transmission blocks and regulatory citations before ever keying real hardware.
4. **Simulate Hardware Faults**: Use the **God Mode** drawer to inject high SWR, open interlock switches, or thermal faults to see how the hardware safety engine trips.

---

## Step-by-Step Launch Instructions

### 1. Download the Standalone Binary
Choose your platform download from the [Project Overview](../../README.md): Windows (`.exe`), macOS (`.tar.gz`), or Linux (`.tar.gz`).

### 2. Launch the Application
- On Windows: Double-click `OpenUniversalRadio-Windows.exe`.
- On Linux or macOS: Extract the archive and execute `./our-daemon`.
- The application automatically extracts embedded UI assets, launches the local daemon, and opens your default browser at `http://127.0.0.1:8080`.

### 3. Run Self-Test
Click the **Self-Test** button in the top bar. Verify that all seven subsystem checks display **PASS**.

### 4. Tune Your First Signal
- Navigate to **Listen** in the left rail.
- Click **Listen to FM Broadcast Radio** (100.1 MHz).
- Switch to **Explore** to watch the FFT spectrum display and live waterfall update in real time.

---

## Upgrade Path: Moving to Real Hardware

When you are ready to listen to real over-the-air signals in your local area:

1. Purchase an RTL-SDR Blog V4 kit ($30-$45) or Nooelec NESDR SMArt v5.
2. Plug the USB dongle into your computer.
3. Follow the [OUR-Nano Build Guide](OUR_NANO.md).
4. Launch the same desktop application. Your software automatically detects the physical receiver and switches from simulated to real RF input.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [OUR-Nano Build Guide](OUR_NANO.md)
- [User Guide](../USER_GUIDE.md)
- [Desktop Installation Guide](../INSTALLATION.md)
- [BOM and Budgets](../BOM_AND_BUDGETS.md)
- [Security Policy](../../SECURITY.md)
