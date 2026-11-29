# Frequently Asked Questions

## Do I need Python, Rust, or developer tools to run Open Universal Radio?
No. Official standalone releases (`OpenUniversalRadio-Windows.exe`, `OpenUniversalRadio-macOS.tar.gz`, `OpenUniversalRadio-Linux.tar.gz`) bundle both the full Web UI and starter `OUR-Sim` YAML data inside one executable. Double-click it and your browser opens automatically at `http://127.0.0.1:8080`. See [Desktop Installation Guide](INSTALLATION.md).

## Do I need to buy radio hardware before trying Open Universal Radio?
No. Open Universal Radio boots directly into **OUR-Sim**, a live baseband simulator with 6 synthetic RF worlds (`FM/NOAA`, `ADS-B`, `20m HF FT8`, `ISM 433/915`, `VHF APRS/AIS`, `1420 MHz Hydrogen Line`) so you can test waterfalls, decoders, transmit rules, and engineering calculators immediately.

## Which hardware kit should I buy first?
Start with **Tier 1 (`OUR-Nano`, $55-$95)** using an RTL-SDR Blog V4 dipole kit for real HF/VHF/UHF reception, **Tier 2 (`OUR-Bench`, $115-$475)** for dummy-load bench TX/RX verification, or **Tier 3 (`OUR-Pocket`, $78-$135)** if you want a handheld ESP32-S3 / RP2040 companion. Compare all 7 tiers in [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md) and [BOM and Budgets](BOM_AND_BUDGETS.md).

## How do I connect my real RTL-SDR, HackRF, Pluto, or amateur transceiver?
Install OS USB drivers (`Zadig` WinUSB on Windows, Homebrew `librtlsdr`/`hamlib` on macOS, or `99-our-radios.rules` udev rules on Linux) and run `rtl_tcp` or `rigctld` alongside `our-daemon` following [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md).

## Can I 3D print all enclosures on a normal hobby printer?
Yes. All 16 split printable enclosure parts (`Nano`, `Pocket`, `Field`, `Pro`, `Apex`) and 8 modular accessories fit inside a standard `220 x 220 x 220 mm` bed (PETG or ASA recommended). See exact bed orientations and fastener counts in [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).

## Do I need a radio license? What is the Hard Floor?
Listening (receive-only), running `OUR-Sim`, and testing into a shielded `50 Ohm` dummy load do not require a transmit license. Transmitting over the air on amateur or licensed bands requires a valid national license; low-power ISM bands must obey regional rules. The **Hard Floor** ([hardfloor.yaml](../data/hardfloor.yaml)) prevents real antenna emissions across 55 globally prohibited ITU RR 2024 distress, safety, passive radio-astronomy, and radionavigation bands (`121.5 MHz`, `243 MHz`, `406 MHz`, GNSS, radar altimeters). See [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md).

## Why is an external Safety Controller mandatory above 50 mW (`P0`)?
External `5 W` to `1.5 kW` amplifiers create RF burn, high-SWR damage, harmonic, and thermal hazards. The external `RP2040` Safety Controller combines a hardware `TPS3823` watchdog, sub-1 ms `LM393/CD4013` analog SWR latch, and a firmware-independent physical series interlock loop that drops amplifier keying even if firmware freezes. See [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md).

## How do I customize the radio, themes, handheld apps, or DSP plugins?
Use the built-in 6-level customization stack described in [Customization Guide](CUSTOMIZATION_GUIDE.md): zero-code themes and YAML packs (`Level 1-2`), AI Workbench prompts (`Level 3`), Rust WASM DSP plugins (`Level 4`), single-macro C++20 `OUR-Pocket` apps (`REGISTER_OUR_APP`, `Level 5`), and parametric `.scad` enclosures or A/B OS variants (`Level 6`).

## Why does my operating system warn about an unrecognized executable?
Open Universal Radio binaries are published directly from `DontKwo/OpenUniversalRadio` without paid commercial code-signing certificates. Only download official `main` releases and review bypass steps in [Desktop Installation Guide](INSTALLATION.md).

## Related Documentation

- [Project Overview](../README.md)
- [User Guide](USER_GUIDE.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Customization Guide](CUSTOMIZATION_GUIDE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../SECURITY.md)
