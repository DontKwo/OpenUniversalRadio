# Hardware Setup, Capability Scope, and Drivers

This guide explains what functions immediately out of the box inside `our-daemon`, how external radio bridges and decoders connect to physical hardware, and how to configure USB drivers on Windows, macOS, and Linux.

---

## Honest Capability Scope

Open Universal Radio clearly distinguishes built-in simulation, local SDR bridges, and external peripheral drivers:

| Layer | What Works Out of the Box Today | What Requires External Drivers or Bridges |
| :--- | :--- | :--- |
| **Desktop App (`our-daemon`)** | Built-in `OUR-Sim` RF engine (6 worlds), FFT waterfall, 30s IQ rewind, Hard Floor safety guard, engineering calculators, Self-Test | None for simulation; double-clicking executable launches application directly |
| **Hardware Bridges (`our-hal`)** | SigMF IQ replay (`FileHal`), network stream client (`NetworkHal`), Hamlib CAT client (`RigHamlibHal`) | Live RF hardware requires running the vendor bridge (`rtl_tcp`, `rigctld`, or `SoapySDR`) |
| **External Decoders (`Look Up`)** | Synthetic ADS-B, AIS, NOAA weather sat, APRS, FT8, and sensor telemetry inside `OUR-Sim` | Live off-air decoding connects to optional external decoders (`SatDump`, `readsb`, `rtl_433`, `direwolf`, `wsjtx`) |
| **Microcontrollers (`firmware/`)** | C++20 `OurAppFramework`, OTA A/B rollback simulator (`test_firmware.cpp`), `#![no_std]` safety core | Physical ESP32-S3 or RP2040 hardware requires flashing via [PlatformIO](../firmware/lite-mcu/platformio.ini) or Cargo |

---

## OS Driver Installation Quick-Start

Select your operating system below for step-by-step driver binding:

- **Windows**: Use Zadig to bind the `WinUSB` driver onto Bulk-In Interface 0 for RTL-SDR, or install Analog Devices PlutoSDR Windows drivers.
- **macOS**: Install SDR libraries cleanly in one command using Homebrew (`brew install librtlsdr soapysdr hamlib`).
- **Linux**: Install package drivers (`sudo apt install -y rtl-sdr libsoapysdr-dev libhamlib-utils`) and install `99-our-radios.rules`.

---

## Detailed Platform Driver Procedures

<details>
<summary>Click to view Windows Driver Setup (Zadig WinUSB, Pluto RNDIS, COM Ports)</summary>

### Windows Driver Instructions

1. **RTL-SDR Blog V4 / Nooelec NESDR (RTL2832U)**:
   - Plug the dongle into a USB 2.0 or 3.0 port.
   - Run **Zadig** (`zadig.akeo.ie`), open **Options -> List All Devices**, select **Bulk-In, Interface (Interface 0)** (`VID 0BDA / PID 2838`), and replace the driver with **WinUSB**.
   - Do not replace Interface 1 unless using IR remote control.
   - Install Osmocom `rtl_tcp` to stream IQ samples over local TCP (`127.0.0.1:1234`) into `our-daemon`.
2. **ADALM-Pluto / HackRF One**:
   - **ADALM-Pluto**: Install the official **PlutoSDR Windows USB Drivers** from Analog Devices so `PlutoSDR IIO / RNDIS` mounts cleanly on its virtual network interface.
   - **HackRF One**: Bind with Zadig **WinUSB** if Windows does not auto-install via WCID. Install `SoapySDR` + `SoapyHackRF` tools.
3. **RP2040 Safety Controller & ESP32-S3 Handheld**:
   - **RP2040 BOOTSEL**: Mounts as standard USB mass storage (`RPI-RP2`) with zero extra drivers needed for `.uf2` drag-and-drop flashing.
   - **ESP32-S3**: Uses native USB-JTAG/Serial (`VID 303A / PID 1001`) or Silicon Labs **CP210x** VCP drivers. Check Windows **Device Manager -> Ports (COM & LPT)** for the assigned COM port.

</details>

<details>
<summary>Click to view macOS Homebrew Installation & Commands</summary>

### macOS Instructions

1. Install open-source SDR and rig bridges via Homebrew:

   ```bash
   brew install librtlsdr soapysdr soapyrtlsdr soapyhackrf hamlib
   ```

2. Verify RTL-SDR hardware detection in Terminal:

   ```bash
   rtl_test -t
   ```

3. For **ADALM-Pluto**, install `libiio` (`brew install libiio`) and verify device discovery with `iio_info -S`.
4. For **RP2040**, Finder mounts the drive automatically as `/Volumes/RPI-RP2/`. Copy firmware using `cp our_safety_controller.uf2 /Volumes/RPI-RP2/`.

</details>

<details>
<summary>Click to view Linux Package Installation & udev Rules</summary>

### Linux Instructions (Debian / Ubuntu / Raspberry Pi OS)

1. Install SDR drivers, Hamlib, and toolchains:

   ```bash
   sudo apt update
   sudo apt install -y rtl-sdr soapysdr-tools libsoapysdr-dev libhamlib-utils librtlsdr0
   ```

2. Install non-root USB permission rules:

   ```bash
   sudo tee /etc/udev/rules.d/99-our-radios.rules << 'EOF'
   # RTL-SDR Blog V4
   SUBSYSTEM=="usb", ATTRS{idVendor}=="0bda", ATTRS{idProduct}=="2838", MODE="0666", GROUP="plugdev"
   # ADALM-Pluto
   SUBSYSTEM=="usb", ATTRS{idVendor}=="0456", ATTRS{idProduct}=="b673", MODE="0666", GROUP="plugdev"
   # HackRF One
   SUBSYSTEM=="usb", ATTRS{idVendor}=="1d50", ATTRS{idProduct}=="6089", MODE="0666", GROUP="plugdev"
   # Raspberry Pi RP2040 BOOTSEL
   SUBSYSTEM=="usb", ATTRS{idVendor}=="2e8a", ATTRS{idProduct}=="0003", MODE="0666", GROUP="plugdev"
   EOF
   sudo udevadm control --reload-rules && sudo udevadm trigger
   ```

3. Add your user account to the `plugdev` group:

   ```bash
   sudo usermod -a -G plugdev $USER
   ```

</details>

<details>
<summary>Click to view Transceiver Control via Hamlib rigctld</summary>

### Hamlib CAT Control Bridge

To control an existing commercial transceiver (Yaesu, Icom, Kenwood, Elecraft):
1. Connect the transceiver CAT interface cable to your computer.
2. Identify the serial port (`COM3` on Windows, `/dev/ttyUSB0` on Linux).
3. Start the Hamlib network daemon:

   ```bash
   rigctld -m 1035 -r /dev/ttyUSB0 -s 38400 -T 127.0.0.1 -t 4532
   ```

   *(Replace `1035` with your specific radio model ID from `rigctl -l`)*.
4. Open **Settings -> Radio Hardware Source** in Open Universal Radio, select **rig_hamlib**, set endpoint to `127.0.0.1:4532`, and click **Connect**.

</details>

<details>
<summary>Click to view repurposed Android, iPad, iPhone, and gamepad controller setup</summary>

### Repurposed Android tablets, iPhones, iPads, and controllers

| Target Device | Connection Method | Required Steps | Notes |
| :--- | :--- | :--- | :--- |
| Android Tablet / Phone (Wi-Fi / USB Tethering) | Host `our-daemon` on PC or Pi | Run `our-daemon --host 0.0.0.0 --no-browser`; open printed LAN URL in Chrome | Tap Chrome menu -> **Add to Home Screen** and toggle **Keep Screen Awake** in **Controls** |
| Android Standalone USB-OTG | Powered USB-OTG Y-cable + `rtl_tcp` | Launch Android `rtl_tcp` driver or Termux binary on `127.0.0.1:1234` | External 5 V USB power avoids brownouts on older phones/tablets |
| iPhone / iPad (iOS 14+ / Safari) | Wi-Fi or Lightning/USB-C Ethernet | Open host LAN URL in Safari -> **Share -> Add to Home Screen** | Tap **Audio: ON** once to unlock Safari WebAudio playback |
| Xbox / PlayStation / 8BitDo / Steam Deck | USB or Bluetooth HID | Pair gamepad to browser device and press any button inside the UI | D-pad navigates controls, `A` activates, `LB`/`RB` switch tabs, sticks tune VFO |

</details>

<details>
<summary>Click to view External Decoder Setup (ADS-B, AIS, NOAA, APRS)</summary>

### External Decoder Pipelines

Planned, not implemented: reading JSON and UDP event streams from these open-source decoders. This version shows simulated events only:
- **Aircraft ADS-B (1090 MHz)**: Connects to `readsb` or `dump1090` over port 30003/30005.
- **Maritime AIS (161.975 / 162.025 MHz)**: Connects to `AIS-catcher` over UDP port 10110.
- **Weather Satellites (137 MHz)**: Ingests decoded APT/LRPT telemetry from `SatDump`.
- **Packet Radio APRS (144.390 MHz)**: Connects to `direwolf` AGWPE or KISS TCP port 8001.

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [User Guide](USER_GUIDE.md)
- [Security Policy](../SECURITY.md)
