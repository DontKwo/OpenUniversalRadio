# Frequently Asked Questions

## Do I need Python, Rust, or developer tools to run Open Universal Radio?
No. Official standalone releases (`OpenUniversalRadio-Windows.exe`, `OpenUniversalRadio-macOS.tar.gz`, `OpenUniversalRadio-Linux.tar.gz`) bundle both the full Web UI and starter `OUR-Sim` YAML data inside one executable. Double-click it and your browser opens automatically at `http://127.0.0.1:8080`. See [Desktop Installation Guide](INSTALLATION.md).

## Do I need to buy radio hardware before trying Open Universal Radio?
No. Open Universal Radio boots directly into **OUR-Sim**, a live baseband simulator with 6 synthetic RF worlds (`FM/NOAA`, `ADS-B`, `20m HF FT8`, `ISM 433/915`, `VHF APRS/AIS`, `1420 MHz Hydrogen Line`) so you can test waterfalls, decoders, transmit rules, and engineering calculators immediately.

## Which hardware kit should I buy first?
Start with **[OUR-Sim](builds/OUR_SIM.md) ($0)** to test on your computer immediately. For physical hardware, start with **[OUR-Nano](builds/OUR_NANO.md) ($55-$95)** for zero-soldering HF/VHF/UHF reception, **[OUR-Bench](builds/OUR_BENCH.md) ($115-$475)** for dummy-load transmit testing, or **[OUR-Pocket](builds/OUR_POCKET.md) ($78-$135)** for a handheld companion. Compare all options side by side in the [Radio Tiers Guide](RADIO_TIERS.md) and [Build Guides Index](builds/README.md).

## Will I have to throw away parts if I upgrade to a bigger radio later?
No. Every tier in Open Universal Radio follows the **Zero-Dead-End Expansion Guarantee**. All hardware uses standard 50-ohm SMA/N connectors, Anderson Powerpole DC distribution, and universal DE-9 control harnesses. When you upgrade from `OUR-Nano` to `OUR-Field`, your RTL-SDR receiver slides into the chassis as the secondary spectrum monitor. When you add a 100 W amplifier (`OUR-Pro`), your portable radio becomes the digital exciter. No part is ever discarded.

## How easy is building an Open Universal Radio if I have never built electronics?
Not known yet: no tier has been built by the project. On paper, **OUR-Nano** ($65-$90) and **OUR-Field** ($678-$1,045) need no soldering. The parts fasten into 3D-printed enclosures with M3 machine screws and pre-terminated USB and coaxial cables. Each build guide has CAD renders and wiring diagrams. Costs and build times are estimates.

## Can I use an SDR or computer I already own?
Yes. Open Universal Radio supports existing RTL-SDRs, HackRF One, ADALM-Pluto, LimeSDR, BladeRF, Airspy, SDRplay, and amateur transceivers via Hamlib CAT control. You can also run the software on any existing laptop, Raspberry Pi, or mini-PC. Follow the [Custom Radio Builds Guide](builds/CUSTOM_BUILDS.md) to integrate your hardware.

## Can I use an old Android tablet, iPad, iPhone, or game controller?
Yes. Run `our-daemon --host 0.0.0.0 --no-browser` on your computer or Raspberry Pi and open the printed LAN URL from Chrome on Android or Safari on iOS/iPadOS (**Add to Home Screen** installs fullscreen standalone mode). The UI works across touchscreens, mice, mini Bluetooth keyboards, D-pad arrows, rotary encoders, and USB/Bluetooth gamepads (`A/B/X/Y`, D-pad focus navigation, sticks tune VFO). See [Custom Radio Builds](builds/CUSTOM_BUILDS.md) and [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md).

## Can I connect my real RTL-SDR, HackRF, Pluto, or amateur transceiver?
Install OS USB drivers (`Zadig` WinUSB on Windows, Homebrew `librtlsdr`/`hamlib` on macOS, or `99-our-radios.rules` udev rules on Linux) and run `rtl_tcp` or `rigctld` alongside `our-daemon` following [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md).

## Can I 3D print all enclosures on a normal hobby printer?
Yes. All 16 split printable enclosure parts (`Nano`, `Pocket`, `Field`, `Pro`, `Apex`) and 8 modular accessories fit inside a standard `220 x 220 x 220 mm` bed (PETG or ASA recommended). See exact bed orientations and fastener counts in [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).

## Do I need a radio license? What is the Hard Floor?
Listening (receive-only), running `OUR-Sim`, and testing into a shielded `50 Ohm` dummy load do not require a transmit license. Transmitting over the air on amateur or licensed bands requires a valid national license; low-power ISM bands must obey regional rules. The **Hard Floor** ([hardfloor.yaml](../data/hardfloor.yaml)) prevents real antenna emissions across 55 globally prohibited ITU RR 2024 distress, safety, passive radio-astronomy, and radionavigation bands (`121.5 MHz`, `243 MHz`, `406 MHz`, GNSS, radar altimeters). See [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md).

## Why is an external Safety Controller mandatory above 50 mW (`P0`)?
External `5 W` to `1.5 kW` amplifiers create RF burn, high-SWR damage, harmonic, and thermal hazards. The external `RP2040` Safety Controller combines a hardware `TPS3823` watchdog, sub-1 ms `LM393/CD4013` analog SWR latch, and a firmware-independent physical series interlock loop that drops amplifier keying even if firmware freezes. See [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md).

## How do I customize the radio, themes, handheld apps, or DSP plugins?
Use the built-in 6-level customization stack described in [Customization Guide](CUSTOMIZATION_GUIDE.md): zero-code themes and YAML packs (`Level 1-2`), Template Workbench prompts (`Level 3`), Rust WASM DSP plugins (`Level 4`), single-macro C++20 `OUR-Pocket` apps (`REGISTER_OUR_APP`, `Level 5`), and parametric `.scad` enclosures or A/B OS variants (`Level 6`).

## Why does my operating system warn about an unrecognized executable?
Open Universal Radio binaries are published directly from `DontKwo/OpenUniversalRadio` without paid commercial code-signing certificates. Only download official `main` releases and review bypass steps in [Desktop Installation Guide](INSTALLATION.md).

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [User Guide](USER_GUIDE.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Customization Guide](CUSTOMIZATION_GUIDE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../SECURITY.md)
