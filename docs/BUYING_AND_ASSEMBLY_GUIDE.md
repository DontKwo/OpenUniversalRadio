# Buying and Assembly Guide

Build an Open Universal Radio (OUR) at any budget, from a $0 simulator on your laptop to a 100 W portable go-box or 1.5 kW base rack. `OUR-Nano`, `OUR-Bench`, `OUR-Pocket` (with pre-crimped headers), and `OUR-Field` require zero soldering.

---

## Step 1: Pick Your Radio Configuration

| Configuration | Kit Class | Target Budget (USD) | Soldering | What You Can Do |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | K0 Laptop | $0 | None | Full app, spectrum/waterfall, decoders, simulated TX, remote public receivers |
| **OUR-Nano** | K1 Minimum Viable | $55 - $95 | None | Real HF/VHF/UHF reception (0.5 MHz - 1.76 GHz), ADS-B, NOAA weather, FM |
| **OUR-Pocket** | Class 3 Lite-MCU | $78 - $135 | Light / Pre-soldered | Pocket broadcast receiver (LW/MW/SW/FM), LoRa packet radio, signal beacon |
| **OUR-Bench** | K2 Bench TX/RX | $115 - $475 | None | Full-duplex 70 MHz - 6 GHz bench TX/RX into dummy load or LoRa ISM packets |
| **OUR-Field** | K3 Mid-Range Portable | $640 - $1,050 | None | Standalone 7-inch touchscreen portable SDR transceiver, GNSS, 4h+ battery |
| **OUR-Pro** | K4/K5 100W Go-Box | $1,380 - $2,450 | Light / Harness | High-dynamic-range HF/VHF 100 W field station with hardware Safety Controller |
| **OUR-Apex** | K6/K7 1.5kW Rack | $4,900 - $9,200+ | Moderate | 5-channel KrakenSDR DF array, GPSDO, 19-inch 3U rack, 1.5 kW PA interlock |

Compare lineups at real physical scale below (generated directly from our verified CAD assemblies):

![OUR All Configurations CAD Lineup](../assets/cad/cad_01_lineup_comparison.png)

Full part numbers and at least two supplier alternatives per slot live in [BOM and Budgets](BOM_AND_BUDGETS.md).

---

## Step 2: Gather Tools & 3D Print Parts

### Tools Needed
- Phillips #1 and Hex 2.5 mm screwdrivers (for M3 socket-head screws)
- Soldering iron with heat-set insert tip (only needed to press M3 brass inserts into 3D-printed `4.0 mm` bosses, plus Anderson Powerpole crimper for `OUR-Pro` / `OUR-Apex`)
- SMA 8 mm wrench (snug finger-tight plus 1/8 turn; never over-torque SMA ports)
- Digital multimeter (verify continuity on Safety Controller interlock loop before powering `OUR-Pro` or `OUR-Apex`)

### 3D Printing Summary (Full Plate Manifest in [Printing Guide](PRINTING_AND_ENCLOSURE_GUIDE.md))
- **Bed Size**: Every printable split part fits a standard `220 x 220 mm` bed. Never print `*_assembly.stl` inspection files.
- **Material & Infill**: PETG or ASA (`0.20 mm` layers, `4` perimeters, `25%` gyroid infill, `4` top/bottom layers).
- **Brass Inserts & Dovetails**: Press M3 heat-set inserts into `4.0 mm` bosses (`8.4 mm` OD); rear battery dovetail uses a verified `0.25 mm` sliding fit.

---

## Step 3: Assemble Your Tier

### Option A: `OUR-Nano` (`K1`, Receive Entry, $55-$95, Zero Soldering, 15 Minutes)

![OUR-Nano 4-View CAD](../assets/cad/cad_02_our_nano_views.png)

1. Print `our_nano_base_sled.stl` and `our_nano_top_guard.stl` (`128 x 78 x 34 mm`) per [Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).
2. Slide the RTL-SDR Blog V4 (or Nooelec NESDR SMArt v5) into the base cradle channel and clamp two Mix-31 USB ferrite chokes onto the shielded USB cable right behind the plug.
3. Attach the FM broadcast notch filter (`88-108 MHz`) inline if strong local FM stations overload the front end, then fasten `our_nano_top_guard.stl` with four `M3 x 8 mm` screws to strain-relieve the SMA bulkhead pigtail.
4. Thread your dipole whip kit onto the SMA bulkhead, install drivers (`Zadig` WinUSB on Windows or `udev` rules on Linux) via [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md), launch `our-daemon`, and test live reception.

### Option B: `OUR-Bench` (`K2`, Bench TX/RX & Harmonic Verification, $115-$475, Zero Soldering, 20 Minutes)

1. Select either the **entry sub-GHz kit** (`Waveshare SX1262` `$28` + `RTL-SDR V4` monitor) or the **full-duplex wideband kit** (`ADALM-Pluto` / `Pluto+` `$239+`).
2. Assemble the RF bench chain using SMA barrels and a torque-limited 8 mm wrench (strictly in order):
   - **Direct Bench Loopback (Calibration / Harmonics Check)**:
     `TX Exciter SMA OUT` -> **Band-Matched 7-Pole Low-Pass Filter** -> **Attenuator Ladder** (`30 dB` + `20 dB` = `50 dB` total minimum protection into monitor RX) -> `RTL-SDR V4` monitor SMA IN.
   - **Dummy-Load TX Test**:
     `TX Exciter SMA OUT` -> **Band-Matched 7-Pole LPF** -> **Calibrated `50 Ohm` 10 W-25 W Dummy Load**.
3. **Never connect an exciter directly to a monitor SDR RX port without at least `40-50 dB` attenuation**, or you will damage the receiver LNA. Wrap `OUR-Bench` components onto `our_nano_base_sled.stl` or a non-conductive silicon workbench mat.
4. Connect USB cables with ferrite chokes, enable **Dummy Load Engaged** in `our-daemon`, verify transmit spectral purity (`2nd` and `3rd` harmonics `>= 45 dBc` down), and confirm [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md) rules before attaching any antenna.

### Option C: `OUR-Pocket` (`Class 3`, Handheld, $78-$135, 30 Minutes)

![OUR-Pocket 4-View CAD](../assets/cad/cad_03_our_pocket_views.png)

![OUR-Pocket Wiring Diagram](../assets/diagrams/06_lite_mcu_pocket_wiring.png)

1. Print `our_pocket_front_shell.stl`, `our_pocket_rear_shell.stl`, and `our_pocket_vfo_knob.stl`.
2. Mount the `2.8-inch` ILI9341 SPI TFT, `EC11` rotary encoder (with `100 nF` RC debounce caps), tactile PTT switch, TX Kill slide switch, and `8 Ohm` mono speaker inside the front shell.
3. Stack the ESP32-S3-DevKitC (or RP2040 Pico), `Si4732` carrier, `Si5351A` + **mandatory 7-pole LPF**, and `SX1262` LoRa module onto the internal carrier tray, connecting exact GPIOs (`GPIO 8/9` I2C, `GPIO 1-3` encoder, `GPIO 17/18` PTT/Kill) per [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md).
4. Attach the `3.7 V` LiPo cell and TP4056/BQ24074 charger with `2 A` polyfuse protection, tuck harnesses clear of screw bosses, fasten the rear shell with four `M3 x 12 mm` screws, and press the VFO knob onto the encoder shaft.
5. Flash via WebSerial or `.uf2` using [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md).

### Option D: `OUR-Field` (`K3`, Mid-Range Portable, $640-$1,050, Zero Soldering, 45 Minutes)

![OUR-Field Exploded CAD Assembly](../assets/cad/cad_05_our_field_exploded.png)

1. Print `our_field_front_bezel.stl`, `our_field_rear_chassis.stl`, `our_field_kickstand.stl`, `our_field_vfo_knob.stl`, and `acc_usb_pd_battery_sled.stl`.
2. Seat the `7-inch 800x480` touchscreen inside `our_field_front_bezel.stl` using four `M3 x 6 mm` fasteners.
3. Mount the Intel N100 mini-PC board (or Raspberry Pi 4) onto rear standoffs, clip the RTL-SDR Blog V4, ADALM-Pluto / HackRF Pro, and GNSS puck into the SDR bay with powered USB 3.0 hub, and route short `RG-316` SMA pigtails to the top bulkhead deck.
4. Connect the `12 V 5 A` USB-PD trigger lead, clip the `86 Wh` USB-PD battery bank into `acc_usb_pd_battery_sled.stl`, and slide the sled onto the rear dovetail rail (`0.25 mm` precision clearance).
5. Mate bezel and chassis with six `M3 x 14 mm` screws and attach the kickstand hinge.

### Option E: `OUR-Pro` (`K4/K5`, 100W P2 Go-Box) & `OUR-Apex` (`K6/K7`, 1.5kW P3 Rack)

![OUR-Pro 100W Go-Box CAD](../assets/cad/cad_06_our_pro_gobox_views.png)

![OUR-Apex 3U Rack CAD](../assets/cad/cad_07_our_apex_rack3u_views.png)

Higher-power builds **require** the external hardware Safety Controller, 6-band LPF bank, fail-safe T/R relay, Stockton directional SWR coupler nearest the antenna, and physical series interlock loop shown in [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md).

1. Bolt printed split bezel panels (`<= 215 mm`) onto the 2020 extrusion go-box frame (`OUR-Pro`) or EIA-310 3U rack frame (`OUR-Apex`).
2. Keep the PA on its own fused **Anderson Powerpole** bus (`30 A` fuse / `10 AWG` @ `13.8 V` for `P2`; `60 A` ANL / `6 AWG` @ `50 V` for `P3`), never powered from the compute PCB. Fit the master fuse within `15 cm` of the battery positive post.
3. Build the universal shielded **DE-9 control cable** (`Pin 1 KEY_OUT+` through `Pin 9 SHIELD_GND`) with Fair-Rite Mix 31/43 clamp ferrites at both ends, kept `>= 50 mm` clear of coax lines.
4. Wire the physical series interlock loop through Arm Keyswitch, chassis lid microswitch, PA thermal switch, and E-STOP button. Verify continuity and `< 1 ms` SWR trip trimpot calibration before applying full PA DC power.

---

## Step 4: Mandatory 4-Stage Power-On & Dummy-Load Verification

Follow the complete [4-Stage Commissioning Checklist](WIRING_AND_COMMISSIONING_GUIDE.md#6-4-stage-commissioning-checklist-zero-smoke-startup) before connecting any outdoor antenna:

1. **Multimeter Continuity Audit**: Confirm zero power-rail shorts and verify every interlock switch opens `DE-9 Pin 5-6`.
2. **Logic Self-Test**: Launch `our-daemon`, click **Self-Test**, and verify all 7 subsystem checks show **PASS**.
3. **RX Check**: Tune local FM broadcast or NOAA weather (`162.550 MHz`) with `OUR-Nano` / monitor SDR.
4. **50-Ohm Dummy-Load TX Test (`K2+`)**: Engage matching LPF + dummy load, start at minimum drive (`1-5 W`), verify `SWR <= 1.2:1`, and confirm `FCC OET-65` safe exposure bounds prior to antenna changeover.

---

## Troubleshooting

| Symptom | Likely Cause | Fix |
| :--- | :--- | :--- |
| High noise floor / spurs on HF/VHF | Missing USB ferrites or unshielded DC buck supply | Add Mix-31 clamp ferrites on USB and coax leads near SDR |
| RTL-SDR not detected on Windows or Linux | Default TV driver bound instead of WinUSB / missing udev rule | Follow [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md) |
| Safety Controller latches `FAULT_SWR` immediately | Open coax, wrong antenna port, or uncalibrated coupler | Unkey, inspect N-type/SMA connectors, test into dummy load, press `SW2` / Fault Reset |
| Safety Controller stays `INTERLOCK_OPEN` | E-STOP pressed, enclosure lid ajar, or `DE-9` pin 5-6 open | Check door microswitch and E-STOP twist-release; verify continuity |
| Compute board resets when keying P2 PA | PA drawing current through computer supply or thin wire | Isolate PA onto dedicated `10 AWG` Anderson Powerpole battery bus |

---

## Related Documentation

- [Project Overview](../README.md)
- [BOM and Budgets](BOM_AND_BUDGETS.md)
- [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Accessories Guide](ACCESSORIES_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../SECURITY.md)
