# Custom Radio Builds Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Design, assemble, and expand your own tailored radio hardware using the open-architecture Open Universal Radio platform.

![Accessories Catalog](../../assets/cad/cad_08_accessories_catalog.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **Flexible** (Uses SDRs, compute boards, or antennas you already own) |
| **Assembly Time & Skill** | 15 minutes to several hours depending on your chosen enclosure |
| **Form Factor Options** | Handheld companion, 7-inch field station, solar node, or 19-inch rack |
| **Hardware Compatibility** | RTL-SDR, ADALM-Pluto, HackRF One, LimeSDR, Airspy, SDRplay, Hamlib transceivers |
| **Safety Integration** | 100% interoperable with OUR Hardware Safety Controller, LPF banks, and SWR bridges |

---

## Modular 4-Layer Architecture

Every custom radio build connects four standard layers:

```text
+-------------------------------------------------------------+
| 1. Compute & Interface                                      |
|    Laptop, Raspberry Pi 4/5, Intel N100, or Phone / Tablet  |
+-------------------------------------------------------------+
                              | USB 3.0 / Ethernet / OTG
+-------------------------------------------------------------+
| 2. Software-Defined Radio (SDR) Engine                      |
|    RTL-SDR, ADALM-Pluto, HackRF, LimeSDR, Airspy, or Hamlib |
+-------------------------------------------------------------+
                              | RF SMA / N-Type (50 Ohm)
+-------------------------------------------------------------+
| 3. RF Front-End & Safety Conditioning                       |
|    7-Pole LPF, Preselector, Attenuators, or SWR Coupler     |
+-------------------------------------------------------------+
                              | DE-9 Safety Bus & Powerpole DC
+-------------------------------------------------------------+
| 4. Hardware Safety Controller (Mandatory for TX > 50 mW)    |
|    RP2040 Controller, Interlock Loop, Thermal & SWR Cutoff  |
+-------------------------------------------------------------+
```

---

## Quick Custom Build Roadmap

1. **Select Compute & SDR**: Pick an existing PC, Raspberry Pi, or N100 board paired with your chosen SDR receiver or transceiver.
2. **Mount Enclosure Brackets**: 3D print standard mounting brackets from `our_common.scad` (M3 grid bosses and 1/4-20 tripod inserts).
3. **Wire Hardware Safety Boundary**: If transmitting above 50 mW, wire the RP2040 Safety Controller and per-band 7-pole LPF.
4. **Create Hardware Profile**: Drop a validated YAML profile into `data/hardware/` and launch `our-daemon`.

---

## Detailed Hardware Options & Recipes

<details>
<summary>Click to view Supported Compute Platforms</summary>

### Compute Platform Comparison

| Compute Choice | Typical Cost | Power Draw | Best For | How to Connect |
| :--- | :--- | :--- | :--- | :--- |
| **Existing PC or Laptop** | $0 (Repurposed) | Host powered | Bench testing, base station | USB-A / USB-C direct |
| **Intel N100 Mini-PC** | $120 - $185 | 12 - 18 W | Touchscreen portable, field station | 12 V DC via buck regulator |
| **Raspberry Pi 4B or 5** | $55 - $80 | 5 - 12 W | Solar stations, low-power nodes | 5 V 3 A USB-C |
| **Android Tablet / Phone** | $0 - $100 | Host powered | Ultra-compact single-handed field | USB-C OTG cable |

</details>

<details>
<summary>Click to view Supported SDR Hardware Matrix</summary>

### Supported SDR Hardware

| SDR Hardware | Frequency Range | TX Capable? | Interface | Driver Setup |
| :--- | :--- | :--- | :--- | :--- |
| **RTL-SDR Blog V4** | 500 kHz - 1.76 GHz | No (RX Only) | USB 2.0 | WinUSB (Zadig) or udev rules |
| **ADALM-Pluto / Pluto+** | 70 MHz - 6 GHz | Yes (+10 dBm) | USB / RNDIS | IIO driver or SoapyPlutoSDR |
| **HackRF One** | 1 MHz - 6 GHz | Yes (+10 dBm) | USB 2.0 | SoapyHackRF or hackrf tools |
| **LimeSDR USB / Mini** | 100 kHz - 3.8 GHz | Yes (+10 dBm) | USB 3.0 | SoapyLMS7 |
| **Airspy R2 / Mini / HF+** | 500 kHz - 1.8 GHz | No (RX Only) | USB 2.0 | SoapyAirspy / SoapyAirspyHF |
| **Hamlib Transceivers** | Per radio model | Yes (Rig PA) | Serial / USB | `rigctld -m [model] -r [port]` |

</details>

<details>
<summary>Click to view 3D Printing & Parametric OpenSCAD Standards</summary>

### Parametric Standards (`our_common.scad`)

All custom brackets and adapters should use our standardized OpenSCAD parameters:
- `screw_boss(d=4.0, h=8.0)`: Heat-set insert bosses sized for standard M3 x 5.0 mm threaded brass inserts.
- `tripod_mount()`: Recessed hexagonal pocket for standard 1/4-20 brass camera nuts.
- `dovetail_rail()`: Standard 0.25 mm sliding rail profile for battery sleds and accessory mounts.

</details>

<details>
<summary>Click to view Example Custom Build Recipes</summary>

### Example Custom Build Recipes

1. **Solar-Powered Remote Receiver Node**:
   - Compute: Raspberry Pi 4B running Raspberry Pi OS Lite.
   - SDR: RTL-SDR Blog V4 with 137 MHz V-Dipole or collinear antenna.
   - Power: 50 W solar panel + MPPT charge controller + 12 V LiFePO4 battery.
   - Enclosure: Weatherproof NEMA electrical junction box with 3D-printed internal chassis sled.

2. **Radio Astronomy Cart**:
   - Compute: Laptop or mini-PC running `our-daemon`.
   - SDR: Airspy R2 or RTL-SDR Blog V4.
   - RF Front-End: 1420 MHz low-noise amplifier (LNA) + cavity bandpass filter.
   - Antenna: 1.5-meter parabolic satellite dish with cylindrical waveguide feedhorn.

3. **Mobile Vehicle Transceiver**:
   - Compute: Intel N100 mini-PC with 7-inch dash-mounted touchscreen.
   - SDR / Transceiver: Hamlib-bridged 100 W mobile radio or ADALM-Pluto with PA.
   - Safety: RP2040 Safety Controller with ignition interlock and roof-mount SWR coupler.

</details>

<details>
<summary>Click to view repurposed Android tablet, iPad, iPhone, and handheld console setup</summary>

### Repurposed phone, tablet, and console setup

1. Wireless or USB-C tethered companion display (Android 6+, iPad, iPhone, Fire Tablet, Chromebook)
   - Run `our-daemon --host 0.0.0.0 --no-browser` on any Pi 4/5, N100 mini-PC, or laptop holding the SDR hardware.
   - Open **Controls** (`?`) on the host to copy its LAN URL (for example `http://<host-lan-ip>:8080`), or turn on your phone Wi-Fi/USB-C hotspot with zero external router needed.
   - On Android Chrome or iOS Safari, open that URL and tap **Add to Home Screen**. The PWA manifest launches fullscreen with safe-area padding and **Keep Screen Awake** wake-lock support.
2. Standalone Android USB-OTG SDR receiver (no host computer needed)
   - Plug an RTL-SDR V4 or HackRF into an Android tablet/phone through a powered USB-OTG Y-splitter (to avoid draining the phone battery below USB 500 mA).
   - Start a local `rtl_tcp` driver app (or Termux userland daemon) on `127.0.0.1:1234`, run `our-daemon` or connect over localhost loopback, and select `rtl_tcp` under **Settings -> Hardware Radio Source**.
3. Handheld PCs and gaming consoles (Steam Deck and Linux handhelds)
   - Built-in Gamepad, D-pad, touchscreen drag panning, and `Portable Bezel (800x480)` or `Desktop` skins work directly with zero extra configuration.

</details>

<details>
<summary>Click to view input and controller mapping (touch, keyboard D-pad, gamepad, encoder)</summary>

### Multi-input control map

Every workspace works identically across touchscreens, mice, mini Bluetooth keyboards, D-pad remotes, hardware rotary encoders, and standard HID gamepads.

| Input Method | Navigation &amp; Select | Tuning &amp; Audio | Quick Tools &amp; Safety |
| :--- | :--- | :--- | :--- |
| Touch / Tablet | 44 px+ targets, Mobile bottom tabs, Bezel VFO dial drag | Tap or horizontal swipe on Waterfall, Touch VFO Keypad (`K`) | **Keep Screen Awake** lock, 2-step destructive confirms |
| Keyboard / Mini-KB / Air Mouse | Arrow keys move spatial focus (`Up/Down/Left/Right`), `Enter` clicks | `[` / `]` step VFO (`1x`), `Shift+[/]` (`10x`), `M` audio | `Ctrl+K` or `/` Quick Tune, `?` Controls Hub, `Esc` Safe RX unkey |
| Gamepad / Steam Deck / RP2040 D-Pad | D-Pad moves focus, `A` selects, `B` back, `LB`/`RB` switch tabs | Left stick tunes VFO (`1x`), Right stick (`10x`), `X` audio, `Y` Keypad | `Start` Quick Tune, `Back` cycle skin, `B` Safe RX unkey if TX live |

</details>

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [OUR-Pro Build Guide](OUR_PRO.md)
- [Accessories Guide](../ACCESSORIES_GUIDE.md)
- [Hardware Engineering Guide](../HARDWARE_ENGINEERING.md)
- [Security Policy](../../SECURITY.md)
