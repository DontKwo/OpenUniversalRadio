<p align="center">
  <img src="assets/logo.png" alt="Open Universal Radio Logo" width="240" />
</p>

# Open Universal Radio

**A modular open-source software-defined radio platform that runs on any laptop, portable touchscreen build, handheld microcontroller, or high-power base station.**

Open Universal Radio runs standalone out of the box in **OUR-Sim** so you can explore waterfalls, decode satellites, aircraft, and ships, calculate RF exposure, and verify safety rules with zero hardware before snapping together off-the-shelf SDRs, 3D-printed enclosures, and external amplifiers.

---

## Download

| Platform | Download | How to Install |
| :--- | :--- | :--- |
| **Windows** | [OpenUniversalRadio-Windows.exe](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-Windows.exe) | [Windows Install Steps](docs/INSTALLATION.md#windows) |
| **macOS** | [OpenUniversalRadio-macOS.tar.gz](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-macOS.tar.gz) | [macOS Install Steps](docs/INSTALLATION.md#macos) |
| **Linux** | [OpenUniversalRadio-Linux.tar.gz](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-Linux.tar.gz) | [Linux Install Steps](docs/INSTALLATION.md#linux) |

Browse release notes on [All Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).

---

## Screenshots

<p align="center">
  <img src="assets/screenshots/01_desktop_explore.png" alt="Open Universal Radio Desktop Explore Waterfall" width="480" />
  <img src="assets/screenshots/02_portable_bezel_800x480.png" alt="Open Universal Radio 800x480 Portable Bezel" width="380" />
</p>

<p align="center">
  <img src="assets/screenshots/05_cad_configurations_preview.png" alt="Open Universal Radio Hardware Configurations CAD Lineup" width="620" />
  <img src="assets/screenshots/04_mobile_360px.png" alt="Open Universal Radio 360px Mobile View" width="220" />
</p>

---

## How to Use

1. **Download and Launch**: Download your OS binary above and double-click it; `our-daemon` unpacks starter data automatically and opens your browser.
2. **Try First 5 Minutes in Simulator**: Follow the [User Guide](docs/USER_GUIDE.md) to tune waterfall peaks, save 30 s SigMF IQ captures, and inspect TX safety checks.
3. **Connect Real SDR Hardware**: Plug in an RTL-SDR, Pluto, HackRF, or transceiver using [Hardware Setup and Drivers](docs/HARDWARE_SETUP_AND_DRIVERS.md).
4. **Pick Your Tier & Build**: Review the [Radio Tiers Guide](docs/RADIO_TIERS.md) and [Build Guides](docs/builds/README.md) (`OUR-Nano` $65-$90 zero soldering up to `OUR-Pro` 100 W), or build your own with [Custom Radio Builds](docs/builds/CUSTOM_BUILDS.md).
5. **Customize Everything**: Switch UI packs in Settings or follow [Customization Guide](docs/CUSTOMIZATION_GUIDE.md) to write YAML tasks, WASM DSP decoders, and C++20 `OUR-Pocket` apps (`REGISTER_OUR_APP`).

---

## Key Features

- **Zero-Dependency Standalone App**: Embedded Web UI and starter `OUR-Sim` YAML bundle launch in one click on any laptop, Pi, or phone browser.
- **Safety-First Transmit Engine**: Enforces ITU RR 2024 Hard Floor checks, FCC OET-65 RF exposure bounds, and sub-1 ms hardware SWR interlocks above 50 mW.
- **Complete Printable Hardware**: Parametric OpenSCAD and verified watertight `.stl` enclosures for five configurations and eight modular accessories.
- **Six-Level Customization Stack**: Live GUI skins, zero-code YAML Interface Packs, AI Workbench, Rust WASM DSP plugins, single-macro C++20 handheld apps, and `no_std` safety hooks.

---

## Documentation

### User Documentation
- [User Guide](docs/USER_GUIDE.md)
- [Desktop Installation Guide](docs/INSTALLATION.md)
- [Radio Tiers Guide](docs/RADIO_TIERS.md)
- [Build Guides Index](docs/builds/README.md)
- [Custom Radio Builds](docs/builds/CUSTOM_BUILDS.md)
- [Buying and Assembly Guide](docs/BUYING_AND_ASSEMBLY_GUIDE.md)
- [Bills of Materials & Budgets](docs/BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](docs/PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](docs/WIRING_AND_COMMISSIONING_GUIDE.md)
- [Accessories Guide](docs/ACCESSORIES_GUIDE.md)
- [Flashing and Custom Firmware](docs/FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Customization Guide](docs/CUSTOMIZATION_GUIDE.md)
- [Regulatory and Safety Guide](docs/REGULATORY_AND_SAFETY_GUIDE.md)
- [Frequently Asked Questions](docs/FAQ.md)

### Developer Documentation
- [Developer Guide](docs/DEVELOPMENT.md)
- [Developer uv Installation](docs/UV_INSTALLATION.md)
- [Hardware Engineering Guide](docs/HARDWARE_ENGINEERING.md)
- [Designer Guide](docs/DESIGNER_GUIDE.md)
- [Maintainer Guide](docs/MAINTAINER_GUIDE.md)

### AI & Technical Documentation
- [AI Agent Rules](AGENTS.md)
- [Agent Workforce Plan](docs/AGENT_WORKFORCE_PLAN.md)
- [System Architecture](docs/ARCHITECTURE.md)
- [Design Document](docs/DESIGN_DOCUMENT.md)
- [Validation Report](docs/VALIDATION.md)

### Legal & Security Policies
- [Security Policy](SECURITY.md)
- [Third-Party Notices](THIRD_PARTY_NOTICES.md)
- [Software MIT License](LICENSE)
- [Hardware CERN-OHL-S-2.0 License](hardware/LICENSE-HARDWARE)

---

## Safety & Disclaimers

- **Official `main` Releases Only**: Only download binaries, installers, or firmware packages from [DontKwo/OpenUniversalRadio](https://github.com/DontKwo/OpenUniversalRadio/releases/latest) (`main` branch). Never run forked builds unless you have verified the source code yourself and confirmed they contain no malware; only the `main` stream is maintained by the author.
- **OS Security Warnings**: Windows SmartScreen and macOS Gatekeeper may flag independently published binaries as unrecognized. Bypassing those prompts is strictly at your own discretion; follow [Desktop Installation Guide](docs/INSTALLATION.md) for exact steps.
- **AS-IS & RF Responsibility Disclaimer**: Provided "AS IS" under the [MIT License](LICENSE) and [CERN-OHL-S-2.0](hardware/LICENSE-HARDWARE) with zero warranty or liability. Review [Regulatory and Safety Guide](docs/REGULATORY_AND_SAFETY_GUIDE.md) before transmitting; operators remain solely responsible for lawful spectrum use, thermal management, mains isolation, and RF exposure safety.
