<p align="center">
  <img src="assets/logo.png" alt="Open Universal Radio Logo" width="240" />
</p>

# Open Universal Radio

[![Release](https://img.shields.io/github/v/release/DontKwo/OpenUniversalRadio?style=flat-square)](https://github.com/DontKwo/OpenUniversalRadio/releases/latest) [![CI](https://img.shields.io/github/actions/workflow/status/DontKwo/OpenUniversalRadio/ci.yml?branch=main&style=flat-square)](https://github.com/DontKwo/OpenUniversalRadio/actions/workflows/ci.yml) [![License](https://img.shields.io/github/license/DontKwo/OpenUniversalRadio?style=flat-square)](LICENSE) ![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Android%20%7C%20Web-informational?style=flat-square) [![Downloads](https://img.shields.io/github/downloads/DontKwo/OpenUniversalRadio/total?style=flat-square)](https://github.com/DontKwo/OpenUniversalRadio/releases)

**Practice software-defined radio on your own computer, with no radio hardware.**

Open Universal Radio runs a simulated radio world on your machine. Tune stations on a live spectrum and waterfall, then try the transmit console to see which requests the rules refuse and why. It is one offline app with no account. This version never keys real transmit hardware.

---

## Download

| Platform | Download | How to Install |
| :--- | :--- | :--- |
| **Live Web App** | [Launch Online (No Install)](https://dontkwo.github.io/OpenUniversalRadio/) | Simulated SDR & preflight in browser |
| **Windows** | [OpenUniversalRadio-Windows.exe](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-Windows.exe) | [Windows Install Steps](docs/INSTALLATION.md#windows) |
| **macOS** | [OpenUniversalRadio-macOS.tar.gz](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-macOS.tar.gz) | [macOS Install Steps](docs/INSTALLATION.md#macos) |
| **Linux** | [OpenUniversalRadio-Linux.tar.gz](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-Linux.tar.gz) | [Linux Install Steps](docs/INSTALLATION.md#linux) |
| **Android** | [OpenUniversalRadio-Android.apk](https://github.com/DontKwo/OpenUniversalRadio/releases/latest/download/OpenUniversalRadio-Android.apk) | [Android APK Guide](docs/APK_INSTALLATION.md) |

Browse release notes on [All Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).

---

## Screenshots

<p align="center">
  <img src="assets/screenshots/01_desktop_explore.png" alt="Explore view with live spectrum and waterfall" width="560" />
  <img src="assets/screenshots/04_mobile_360px.png" alt="Phone layout" width="180" />
</p>
<p align="center">
  <img src="assets/screenshots/03_transmit_safety_console.png" alt="Transmit console refusing a protected frequency" width="760" />
</p>

---

## What Works Today

| Area | Status |
| :--- | :--- |
| Simulated signals, spectrum, waterfall, AM / FM / SSB / CW listening | Works, tested on every change |
| Transmit rule checks: 55 protected ranges, US band plan, RF exposure calculator | Works, in simulation only |
| RTL-SDR receive through an `rtl_tcp` server | Experimental, not yet verified on hardware |
| Pluto, HackRF, SDRplay, Airspy, KrakenSDR | Profiles only, no driver yet |
| ADS-B, AIS, NOAA and APRS | Simulated events, no real decoders yet |
| Enclosures, schematics and firmware in this repository | Design studies, not built or measured |

## How to Use

1. **Download** the file for your computer from the table above.
2. **Open it.** The app starts and opens `http://127.0.0.1:8080` in your browser.
3. **Explore.** Pick a task on the Home screen, or open Explore and click a signal on the waterfall to tune it.
4. **Try a transmit check.** Open Transmit, choose 121.5 MHz and press Check Preflight to see a refusal with its rule citation.

Own an RTL-SDR? Receiving through `rtl_tcp` is experimental. See [Hardware Setup and Drivers](docs/HARDWARE_SETUP_AND_DRIVERS.md).

## How It Compares

| | Open Universal Radio | SDR++, GQRX, SDRangel | GNU Radio |
| :--- | :--- | :--- | :--- |
| Use with no hardware | Yes, simulated signals built in | Need a receiver or a recorded file | Yes, with flowgraphs you build |
| Real receivers | RTL-SDR through `rtl_tcp`, experimental | Many | Many |
| Decoders | AM, FM, SSB, CW | Many more | Whatever you build |
| Transmit rule practice | Yes, simulated | No | No |
| Install | One file | Installer or package | Package with dependencies |

For real reception today, use SDR++, GQRX or SDRangel. They support far more hardware.

## Roadmap

- [Verify RTL-SDR receive on real hardware](https://github.com/DontKwo/OpenUniversalRadio/issues/2)
- [Let SDR++ and GQRX tune the simulated world](https://github.com/DontKwo/OpenUniversalRadio/issues/3)
- [Band plans outside the United States](https://github.com/DontKwo/OpenUniversalRadio/issues/4)

## Documentation

### User Documentation
- [User Guide](docs/USER_GUIDE.md)
- [Desktop Installation Guide](docs/INSTALLATION.md)
- [Android APK Guide](docs/APK_INSTALLATION.md)
- [Hardware Setup and Drivers](docs/HARDWARE_SETUP_AND_DRIVERS.md)
- [Customization Guide](docs/CUSTOMIZATION_GUIDE.md)
- [Regulatory and Safety Guide](docs/REGULATORY_AND_SAFETY_GUIDE.md)
- [Frequently Asked Questions](docs/FAQ.md)
- Hardware design studies, not built: [Radio Tiers](docs/RADIO_TIERS.md), [Build Guides Index](docs/builds/README.md), [Custom Radio Builds](docs/builds/CUSTOM_BUILDS.md), [Buying and Assembly](docs/BUYING_AND_ASSEMBLY_GUIDE.md), [Bills of Materials](docs/BOM_AND_BUDGETS.md), [3D Printing and Enclosures](docs/PRINTING_AND_ENCLOSURE_GUIDE.md), [Wiring and Commissioning](docs/WIRING_AND_COMMISSIONING_GUIDE.md), [Accessories](docs/ACCESSORIES_GUIDE.md), [Flashing and Custom Firmware](docs/FLASHING_AND_CUSTOM_FIRMWARE.md)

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

## Acknowledgement

Free and open source. If you use this code in a project, or build on a modified version, a credit to [DontKwo on GitHub](https://github.com/DontKwo) is much appreciated.

## Safety & Disclaimers

- **Official `main` Releases Only**: Only download binaries, installers, or firmware packages from [DontKwo/OpenUniversalRadio](https://github.com/DontKwo/OpenUniversalRadio/releases/latest) (`main` branch). Never run forked builds unless you have verified the source code yourself and confirmed they contain no malware; only the `main` stream is maintained by the author.
- **OS Security Warnings**: Windows SmartScreen and macOS Gatekeeper may flag independently published binaries as unrecognized. Bypassing those prompts is strictly at your own discretion; follow [Desktop Installation Guide](docs/INSTALLATION.md) for exact steps.
- **AS-IS & RF Responsibility Disclaimer**: Provided "AS IS" under the [MIT License](LICENSE) and [CERN-OHL-S-2.0](hardware/LICENSE-HARDWARE) with zero warranty or liability. Review [Regulatory and Safety Guide](docs/REGULATORY_AND_SAFETY_GUIDE.md) before transmitting; operators remain solely responsible for lawful spectrum use, thermal management, mains isolation, and RF exposure safety.
