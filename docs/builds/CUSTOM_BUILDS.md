# Custom Radio Builds

Design, mix, match, and expand your own custom radio hardware using the open-architecture Open Universal Radio platform.

![Accessories Catalog](../../assets/cad/cad_08_accessories_catalog.png)

---

## Purpose and Flexibility

Open Universal Radio accommodates tailored hardware assemblies. You can assemble custom stations to:
- Reuse existing hardware such as a HackRF One, LimeSDR, BladeRF, Airspy, SDRplay, or spare PC.
- Construct dedicated mission hardware such as an automated aircraft tracker, portable radio astronomy cart, or off-grid LoRa digipeater.
- Upgrade individual components over time without discarding previous modules.

---

## Modular System Layers

Every custom radio build connects four standard layers:

```text
+-------------------------------------------------------------+
| 1. Compute & Interface                                      |
|    Laptop, Raspberry Pi 4/5, Intel N100, or Android Tablet  |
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

## Compute Platforms

| Compute Choice | Typical Cost | Power Draw | Best For | How to Connect |
| :--- | :--- | :--- | :--- | :--- |
| **Existing PC or Laptop** | $0 (Repurposed) | Host powered | Bench testing, base station | USB-A / USB-C direct |
| **Intel N100 Mini-PC** | $120 - $185 | 12 - 18 W | Touchscreen portable, field station | 12 V DC via buck regulator |
| **Raspberry Pi 4B or 5** | $55 - $80 | 5 - 12 W | Solar stations, low-power nodes | 5 V 3 A USB-C |
| **Android Tablet / Phone** | $0 - $100 | Host powered | Ultra-compact single-handed field | USB-C OTG cable |

---

## Supported SDR Hardware

Open Universal Radio connects to third-party SDRs using standard driver bridges:

### RTL-SDR Blog V3 and V4
Covers 500 kHz to 1.76 GHz receive-only, supported through `librtlsdr` and `rtl_tcp`. It provides an entry receiver or dedicated background spectrum monitor.

### ADALM-Pluto and Pluto+
Provides full-duplex transmit and receive from 70 MHz to 6 GHz over USB via `libiio` or TCP network interface. It handles portable transceiver, digital mode exciter, or satellite link duties.

### HackRF One
Half-duplex transmit and receive from 1 MHz to 6 GHz, supported natively via `libhackrf`. It provides wideband spectrum sweeping and frequency agility experiments.

### Airspy and SDRplay
High dynamic range from 0.5 kHz to 260 MHz and 1 kHz to 2 GHz, supported via `airspyhf` or `sdrplay_api`. It provides weak-signal HF DX contesting and radio astronomy reception.

### Amateur Transceivers via Hamlib
Connects commercial amateur transceivers (Yaesu FT-891/991A, Icom IC-7300/705, Kenwood, Elecraft) over USB CAT control. The daemon controls frequency, mode, and PTT while streaming audio and telemetry through standard interfaces.

---

## Modular Accessories

Our CAD library includes eight pre-designed modular accessories that fit any custom build:

| Accessory Model | Role | Sourcing / BOM | STL / CAD Asset |
| :--- | :--- | :--- | :--- |
| `acc_safety_controller_box` | Standalone RP2040 Safety Controller enclosure | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_safety_controller_box.scad` |
| `acc_6band_lpf_enclosure` | 6-band relay-switched 100 W harmonic filter housing | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_lpf_filter_bank.scad` |
| `acc_swr_coupler_housing` | Stockton directional SWR coupler shield box | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_swr_coupler_bridge.scad` |
| `acc_137mhz_vdipole_mast` | 137 MHz NOAA weather satellite mast mount | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_vdipole_mast_hub.scad` |
| `acc_magloop_stepper_bracket`| NEMA-17 stepper motor bracket for magnetic loop tuning | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_magloop_drive_bracket.scad` |
| `acc_phone_tablet_gimbal` | 1/4-20 universal phone and tablet mounting clamp | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_phone_tablet_gimbal.scad` |
| `acc_usb_pd_battery_sled` | Universal dovetail sliding battery sled (86-93 Wh) | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_usb_pd_battery_sled.scad` |
| `acc_100w_dummy_load_shroud` | Forced-air 40 mm fan shroud for 100 W dummy load | [accessories.yaml](../../hardware/bom/accessories.yaml) | `acc_dummy_load_shroud.scad` |

---

## Parametric CAD Standards

All mechanical enclosures in Open Universal Radio are designed parametrically using OpenSCAD in [hardware/cad/scad/our_common.scad](../../hardware/cad/scad/our_common.scad). You can import this file into your own OpenSCAD models to match our physical standards:

```openscad
include <our_common.scad>;

// Use standard M3 mounting boss with heat-set insert cavity
mounting_boss(height=8.0, outer_d=8.4, hole_d=4.0);

// Use standard sliding dovetail rail (0.25 mm clearance)
dovetail_rail(length=120.0);

// Cut out standard SMA bulkhead exit port
sma_bulkhead_cutout();
```

### Mechanical Rules
- Keep individual split parts `<= 215 mm` in X and Y to fit standard 220 x 220 mm 3D printers.
- Standardize on M3 socket head cap screws and 4.0 mm OD brass heat-set inserts.
- Maintain at least 3.0 mm outer wall thickness for structural rigidity.
- Use 0.25 mm tolerance for sliding dovetail parts and snap-fit lids.

---

## Custom Software Profiles

You can register your custom SDR, filter, or amplifier with the software engine so that engineering calculations and safety checks recognize your exact hardware:

1. Copy the SDK template from `firmware/sdk-templates/custom-hardware-profile/profile.yaml`.
2. Define your hardware parameters:

```yaml
id: "custom.cavity_filter_2m"
kind: "filter"
name: "Custom 144-148 MHz Bandpass Cavity"
min_hz: 144000000
max_hz: 148000000
gain_db: -0.65
connector: "N-F"
datasheet_source: "Calibrated on Rigol VNA"
```

3. Validate your profile using the automated validator:

```bash
uv run --no-project python software/workbench/profile_validator.py hardware_profile path/to/profile.yaml
```

---

## Safety Rules

If your custom build includes transmit capability above 50 mW (+17 dBm):

1. Route all transmit paths above 50 mW through the external [RP2040 Safety Controller](../../firmware/safety-controller/README.md) and verify against the [Hard Floor](../../data/hardfloor.yaml).
2. Never transmit into an antenna without a verified band-matched low-pass filter providing at least 43 dB of second and third harmonic attenuation.
3. Run the **FCC OET-65 Calculator** in the Engineering tab to calculate and maintain the required physical clearance between your antenna and people.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [Accessories Guide](../ACCESSORIES_GUIDE.md)
- [Hardware Setup and Drivers](../HARDWARE_SETUP_AND_DRIVERS.md)
- [Customization Guide](../CUSTOMIZATION_GUIDE.md)
- [3D Printing Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Security Policy](../../SECURITY.md)
