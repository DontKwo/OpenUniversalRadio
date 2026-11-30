# Hardware Setup, Capability Scope, and Drivers

This guide explains what works immediately out of the box inside `our-daemon`, how external radio bridges and decoders connect to physical hardware, and how to install USB drivers on Windows, macOS, and Linux.

---

## Honest Capability Matrix

Open Universal Radio separates software simulation, local SDR bridges, and bare microcontroller peripheral libraries so every claim matches tested behavior:

| Layer | What Runs Out of the Box Today | What Requires External Software or Hardware Setup |
| :--- | :--- | :--- |
| **Desktop & UI (`our-daemon`)** | Built-in `OUR-Sim` RF engine (6 worlds), FFT waterfall, 30s IQ rewind & SigMF export, Hard Floor blocker, transmit preflight & OET-65 / Link / DC / Thermal calculators, Self-Test, AI Workbench, Firmware Dry-Run | None for simulation; double-click executable opens `http://127.0.0.1:8080` directly |
| **Network, File & Rig Backends (`our-hal`)** | SigMF IQ replay (`FileHal`), `rtl_tcp` / KiwiSDR / SpyServer / OpenWebRX stream client (`NetworkHal`), Hamlib `rigctld` TCP CAT + PTT (`RigHamlibHal`), JSON protocol frames for `AmplifierLinkHal` and `SoapyBridgeHal` | Live RF hardware requires running the vendor/OS bridge (`rtl_tcp`, `rigctld`, or `SoapySDR` server/module) alongside `our-daemon` |
| **External Decoders (`Look Up`)** | Synthetic ADS-B, AIS, NOAA APT/Meteor, APRS, FT8, and sub-GHz sensor streams inside `OUR-Sim` | Live off-air decoding requires installing optional GPL/MIT external decoders (`SatDump`, `readsb`, `rtl_433`, `AIS-catcher`, `direwolf`, `wsjtx`) per [Third-Party Notices](../THIRD_PARTY_NOTICES.md) |
| **Pocket & Safety Firmware (`firmware/`)** | C++20 `OurAppFramework` logic, `Si5351` LPF guard, OTA A/B rollback simulator (`test_firmware.cpp`), `#![no_std]` `our-safety` core FSM (`safety-controller`), UF2 packager | Production PCB builds on physical ESP32-S3 or RP2040 silicon require linking vendor Arduino/HAL drivers (`PU2CLR SI4735`, `Etherkit Si5351`, `RadioLib`, `TFT_eSPI`, `rp2040-hal`) via [PlatformIO config](../firmware/lite-mcu/platformio.ini) or Cargo HAL crates |

---

## USB Hardware & OS Driver Setup

### Windows

1. **RTL-SDR Blog V4 / Nooelec NESDR (RTL2832U)**
   - Plug the dongle directly into a USB 2.0/3.0 port (avoid unpowered hubs during driver binding).
   - Run **Zadig** (`zadig.akeo.ie`), open **Options -> List All Devices**, select **Bulk-In, Interface (Interface 0)** (`VID 0BDA / PID 2838`), and replace the driver with **WinUSB**. Do not replace Interface 1 unless using IR features.
   - Install Osmocom `rtl_tcp` (included in RTL-SDR Windows release packages) to bridge IQ streams over local TCP (`127.0.0.1:1234`) into `our-daemon`.
2. **ADALM-Pluto / HackRF Pro / KrakenSDR**
   - **ADALM-Pluto**: Install the official **PlutoSDR Windows USB Drivers** from Analog Devices so `PlutoSDR IIO` / `RNDIS` mounts cleanly on its USB network adapter.
   - **HackRF Pro**: Bind with Zadig **WinUSB** if Windows does not auto-install via WCID. Install `SoapySDR` + `SoapyHackRF` tools.
3. **RP2040 Safety Controller & ESP32-S3 Handheld (`OUR-Pocket`)**
   - **RP2040 BOOTSEL mode**: Appears automatically as a standard USB mass-storage drive (`RPI-RP2`) with zero extra drivers needed for `.uf2` drag-and-drop.
   - **ESP32-S3**: Uses native USB-JTAG/Serial (`VID 303A / PID 1001`) or Silicon Labs **CP210x** USB-to-UART VCP drivers; check Windows **Device Manager -> Ports (COM & LPT)** for the assigned `COMx` port before running WebSerial or [firmware_flasher.py](../software/workbench/firmware_flasher.py).

### macOS

1. Install open-source SDR and rig bridges cleanly via **Homebrew**:

   ```bash
   brew install librtlsdr soapysdr soapyrtlsdr soapyhackrf hamlib
   ```

2. Verify RTL-SDR hardware detection in Terminal:

   ```bash
   rtl_test -t
   ```

3. For **ADALM-Pluto**, install the `libiio` framework or Homebrew package (`brew install libiio`) and verify device discovery with `iio_info -S`.
4. For **RP2040** (`RPI-RP2`), Finder mounts the drive automatically; use `cp our_safety_controller.uf2 /Volumes/RPI-RP2/` or finder drag-and-drop. **ESP32-S3** appears under `/dev/cu.usbmodem*` or `/dev/cu.SLAB_USBtoUART`.

### Linux

1. Install SDR drivers, Hamlib, and udev permissions (`Debian` / `Ubuntu` / `Raspberry Pi OS` example):

   ```bash
   sudo apt update
   sudo apt install -y rtl-sdr soapysdr-tools libsoapysdr-dev libhamlib-utils librtlsdr0
   ```

2. Blacklist the Linux kernel DVB-TV driver so RTL-SDR dongles stay available to SDR software:

   ```bash
   echo "blacklist dvb_usb_rtl28xxu" | sudo tee /etc/modprobe.d/blacklist-rtlsdr.conf
   ```

3. Save the hardware udev rules below to `/etc/udev/rules.d/99-our-radios.rules` so non-root users can access SDRs, HackRF, Pluto, KrakenSDR, ESP32-S3, and the RP2040 Safety Controller (`our_safety_ctrl` symlink):

   ```udev
   # RTL-SDR Blog V4 / RTL2832U dongles
   SUBSYSTEM=="usb", ATTR{idVendor}=="0bda", ATTR{idProduct}=="2838", MODE="0660", GROUP="plugdev"
   # ADALM-Pluto SDR
   SUBSYSTEM=="usb", ATTR{idVendor}=="0456", ATTR{idProduct}=="b673", MODE="0660", GROUP="plugdev"
   # HackRF One / HackRF Pro
   SUBSYSTEM=="usb", ATTR{idVendor}=="1d50", ATTR{idProduct}=="6089", MODE="0660", GROUP="plugdev"
   # RP2040 Safety Controller USB-CDC
   SUBSYSTEM=="tty", ATTRS{idVendor}=="2e8a", ATTRS{idProduct}=="000a", MODE="0660", GROUP="dialout", SYMLINK+="our_safety_ctrl"
   # ESP32-S3 Native USB Serial / CP210x
   SUBSYSTEM=="tty", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", MODE="0660", GROUP="dialout"
   SUBSYSTEM=="tty", ATTRS{idVendor}=="10c4", ATTRS{idProduct}=="ea60", MODE="0660", GROUP="dialout"
   ```

4. Add your user to `plugdev` and `dialout`, reload udev rules, then replug the USB cable:

   ```bash
   sudo usermod -aG plugdev,dialout "$USER"
   sudo udevadm control --reload-rules && sudo udevadm trigger
   ```

---

## Connecting Live Hardware Bridges to `our-daemon`

1. **RTL-SDR via `rtl_tcp` (`OUR-Nano`, `OUR-Field`)**
   Start `rtl_tcp` in a terminal so IQ frames stream over localhost:

   ```bash
   rtl_tcp -a 127.0.0.1 -p 1234
   ```

   Keep `our-daemon` connected to `127.0.0.1:1234` via `NetworkHal`, or inspect remote public SpyServer / OpenWebRX / KiwiSDR nodes.
2. **Transceivers via Hamlib `rigctld` (`OUR-Pro` / Yaesu FT-891 / Icom / Elecraft)**
   Start `rigctld` matching your transceiver model ID (`rigctl -l` lists all IDs; `1036` is Yaesu FT-891):

   ```bash
   rigctld -m 1036 -r /dev/ttyUSB0 -s 38400 -T 127.0.0.1 -t 4532
   ```

   Wait: all live transmit requests still enter `TransmitService` first for Hard Floor, drive ladder, LPF, and Safety Controller interlock checks before keying hardware PTT.
3. **Optional External Decoders**
   Install only the external decoders you want to run alongside `our-daemon`: `SatDump` (NOAA APT / Meteor LRPT imagery), `readsb` (1090 MHz ADS-B aircraft), `AIS-catcher` (161.975 / 162.025 MHz ships), `rtl_433` (433/915 MHz telemetry sensors), `direwolf` (144.390 MHz APRS packet), and `wsjtx` (HF/VHF FT8 weak-signal digital).

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Desktop Installation Guide](INSTALLATION.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Third-Party Notices](../THIRD_PARTY_NOTICES.md)
- [Security Policy](../SECURITY.md)
