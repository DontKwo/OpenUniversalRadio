# Desktop Installation Guide

Install and run Open Universal Radio (`our-daemon`) as a standalone executable on your computer with zero Python, Node.js, Rust, or command-line dependencies. Every official release binary bundles the full Web UI and starter `OUR-Sim` YAML data inside one executable and opens your web browser automatically at `http://127.0.0.1:8080`.

> **Hardware Drivers Note**: To simulate signals and explore the full UI, just download and launch the app below. When you are ready to plug in a physical SDR or transceiver, follow [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md) for Windows Zadig WinUSB, macOS Homebrew, or Linux `udev` setup.

---

## Platform Installation Instructions

### Windows

1. Download `OpenUniversalRadio-Windows.exe` from [Latest Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).
2. Place `OpenUniversalRadio-Windows.exe` in any folder (for example `Documents\OpenUniversalRadio\`) and double-click it.
3. On first launch, `our-daemon` automatically unpacks starter radio profiles, band plans, and scenarios to `%LOCALAPPDATA%\OpenUniversalRadio\data`, starts the local server, and opens your default browser.
4. If **Microsoft Defender SmartScreen** displays *"Windows protected your PC"*:
   - Click **More info**.
   - Confirm the file came from `DontKwo/OpenUniversalRadio`, then click **Run anyway** at your own discretion.
5. Alternative unblock method: Right-click `OpenUniversalRadio-Windows.exe` -> **Properties** -> check **Unblock** under Security -> click **Apply** and **OK** -> launch normally.

### macOS

1. Download `OpenUniversalRadio-macOS.tar.gz` from [Latest Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).
2. Double-click `OpenUniversalRadio-macOS.tar.gz` in Finder (or run `tar -xzf OpenUniversalRadio-macOS.tar.gz`) to extract `our-daemon`.
3. Move `our-daemon` into `/Applications` or a dedicated folder (on first run it stores starter YAML profiles under `~/Library/Application Support/OpenUniversalRadio/data`).
4. On macOS Sonoma and Sequoia, approve an independently distributed binary in **System Settings**:
   - Control-click `our-daemon` -> **Open** (or double-click once and click **Done** on the warning).
   - Open **System Settings** -> **Privacy & Security** -> scroll to **Security** and click **Open Anyway** next to `"our-daemon"`.
5. Terminal quarantine clear (alternative): run `xattr -cr /path/to/our-daemon && chmod +x /path/to/our-daemon`, then launch `./our-daemon`.

The download runs on both Intel and Apple silicon Macs.

### Linux

1. Download `OpenUniversalRadio-Linux.tar.gz` (x86_64) or `OpenUniversalRadio-Linux-arm64.tar.gz` (aarch64 / Raspberry Pi) from [Latest Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).
2. Extract the archive in your file manager (or run `tar -xzf OpenUniversalRadio-Linux.tar.gz`).
3. Make the extracted binary executable (right-click -> **Properties** -> **Permissions** -> allow executing as program, or run `chmod +x our-daemon`).
4. Double-click `our-daemon` or run `./our-daemon` in a terminal. Starter YAML profiles unpack automatically to `$XDG_DATA_HOME/open-universal-radio/data` (default `~/.local/share/open-universal-radio/data`), and your browser opens `http://127.0.0.1:8080`.
5. To access real RTL-SDR, Pluto, HackRF, or Safety Controller USB devices without root permissions, install `99-our-radios.rules` via [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md#linux-instructions-debian--ubuntu--raspberry-pi-os).

Both Linux downloads are static musl binaries and need no particular glibc version.

### Android & Live Web

- **Android APK**: Download `OpenUniversalRadio-Android.apk` from [Latest Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest) using [Android APK Installation Guide](APK_INSTALLATION.md).
- **Live Web App**: Launch the simulated SDR workspace directly in your browser at [Open Universal Radio Web App](https://dontkwo.github.io/OpenUniversalRadio/).

### Companion LAN Bridge (connect Android or iPad to desktop `our-daemon`)

1. Run the daemon on any host computer or Raspberry Pi with LAN binding enabled:

   ```bash
   ./our-daemon --host 0.0.0.0 --no-browser
   ```

2. Open any printed `Companion Tablet / Phone / LAN URL` (or open **Controls** inside the host browser) from Chrome on Android or Safari on iPhone/iPad.
3. Choose **Add to Home Screen** for fullscreen standalone operation with touch gestures, direct VFO keypad, and Wake Lock screen-on support.

---

## Optional Command-Line Flags

Most users never need flags, though headless kiosks and advanced builders can pass options:

- `--port 8080`: Change HTTP/WebSocket listening port (default `8080`)
- `--host 127.0.0.1`: Bind interface (`0.0.0.0` prints LAN URLs and enables live WebSocket streaming for phones and tablets)
- `--no-browser`: Start daemon headlessly without opening a browser tab
- `--data-dir <path>` / `--recordings-dir <path>`: Point to a custom YAML workspace or SigMF capture folder
- `--self-test`: Run all internal diagnostic checks and print JSON without opening a socket

---

## Safety & Authenticity Warning

- **Official `main` Releases Only**: Download Open Universal Radio exclusively from [DontKwo/OpenUniversalRadio Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest).
- **Fork Warning**: Never download builds from forked repositories unless you have verified the source code yourself and know they do not contain malware. Only official `main` releases are maintained by the author, and no guarantees are made for third-party forks.
- **Bypassing Security Prompts**: Because independent open-source executables do not carry paid commercial signing certificates, Windows and macOS will warn that the binary is unrecognized or potentially unsafe. Bypassing these warnings is strictly at your own discretion, and the software is provided "AS IS" with zero liability.

---

## Related Documentation

- [Project Overview](../README.md)
- [Android APK Installation Guide](APK_INSTALLATION.md)
- [User Guide](USER_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Security Policy](../SECURITY.md)
- [MIT License](../LICENSE)
