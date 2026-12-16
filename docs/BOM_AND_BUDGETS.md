# Bills of Materials and Tier Budgets

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Compare verified costs, component sourcing, mass, power consumption, and thermal limits across all Open Universal Radio configurations.

![System Architecture and Hardware Tiers](../assets/diagrams/01_system_architecture_tiers.png)

---

## At a Glance Budget Comparison

| Tier | Budget Target | Verified BOM Cost | Mass | Core Role |
| :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | **$0.00** | $0.00 | 0 g | Virtual RF simulator on laptop or phone |
| **OUR-Nano** | **$55 - $95** | $65.40 - $90.45 | 292 g | Lowest cost real receiver; zero soldering |
| **OUR-Pocket** | **$78 - $135** | $79.00 - $133.25 | 237 g | Standalone handheld with VFO knob & battery |
| **OUR-Bench** | **$115 - $475** | $118.95 - $468.95 | 490 g | Safe lab loopback & harmonic audits into load |
| **OUR-Field** | **$640 - $1,050** | $678.00 - $1,045.00 | 2,288 g | 7-inch standalone touchscreen transceiver |
| **OUR-Pro** | **$1,380 - $2,450**| $1,420.00 - $2,431.00| 10.36 kg | 100 W HF/VHF emergency net field go-box |
| **OUR-Apex** | **$4,900 - $10,500**| $5,070.00 - $10,290.00| 38.6 kg | 1.5 kW PA station + 5-channel DF 3U rack |
| **Accessories** | **$160 - $340** | $174.00 - $320.50 | 1,430 g | 8 modular printable accessories (sled, LPF, gimbal) |

All BOM data files are validated programmatically by [rf_engineering.py](../software/workbench/rf_engineering.py).

---

## Core Sourcing Principles

1. **Multi-Vendor Sourcing**: No component slot relies on a single vendor or proprietary SKU. Every part lists verified commercial alternates.
2. **Zero Throwaway Investment**: Components from early tiers transfer directly into later builds (e.g. RTL-SDR from `OUR-Nano` becomes secondary monitor in `OUR-Field`).
3. **Independent Validation**: Street prices reflect multi-vendor quotes (DigiKey, Mouser, Amazon, official vendor stores).

---

## Detailed Engineering Specifications & Sourcing

<details>
<summary>Click to view Complete Electrical, Thermal & Power Specifications</summary>

### Electrical & Thermal Sizing Table

| Tier Name | Kit IDs | Build Class | Power Class | Target Range | Verified BOM | Mass (g) | Cont. (W) | Peak (W) | Min Temp Limit | BOM Source |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **OUR-Sim** | K0 | Class 0 Laptop | P0 Virtual | $0 | $0.00 | 0.0 | 0.0 | 0.0 | N/A | [tier0_k0_simulator.yaml](../hardware/bom/tier0_k0_simulator.yaml) |
| **OUR-Nano** | K1 | Class 0 Laptop | P0 RX | $55-$95 | $65.40-$90.45 | 292.0 | 1.5 | 1.8 | 65 C | [tier1_k1_our_nano.yaml](../hardware/bom/tier1_k1_our_nano.yaml) |
| **OUR-Pocket** | K3-Lite | Class 3 MCU | P0-P1 | $78-$135 | $79.00-$133.25 | 237.0 | 1.32 | 2.85 | 60 C | [tier3_k3_lite_our_pocket.yaml](../hardware/bom/tier3_k3_lite_our_pocket.yaml) |
| **OUR-Bench** | K1-K2 | Class 0 Laptop | P0-P1 | $115-$475 | $118.95-$468.95 | 490.0 | 5.2 | 7.1 | 65 C | [tier2_k2_our_bench.yaml](../hardware/bom/tier2_k2_our_bench.yaml) |
| **OUR-Field** | K1-K3 | Class 1 Portable | P0-P1 | $640-$1,050 | $678.00-$1,045.00 | 2,288.0 | 20.65 | 40.25 | 55 C | [tier4_k3_our_field.yaml](../hardware/bom/tier4_k3_our_field.yaml) |
| **OUR-Pro** | K4-K5 | Class 4 Add-on | P2 (100 W) | $1,380-$2,450 | $1,420.00-$2,431.00 | 10,360.0 | 60.5 | 345.5 | 60 C | [tier5_k4_k5_our_pro.yaml](../hardware/bom/tier5_k4_k5_our_pro.yaml) |
| **OUR-Apex** | K6-K7 | Class 4 Rack | P3-P4 (1.5 kW) | $4,900-$10,500 | $5,070.00-$10,290.00 | 38,600.0 | 165.0 | 2,688.0 | 65 C | [tier6_k6_k7_our_apex.yaml](../hardware/bom/tier6_k6_k7_our_apex.yaml) |
| **Accessories** | ACC-01..08 | Class 4 Modular | P0-P3 | $160-$340 | $174.00-$320.50 | 1,430.0 | 6.1 | 15.4 | 70 C | [accessories.yaml](../hardware/bom/accessories.yaml) |

</details>

<details>
<summary>Click to view Multi-Vendor Sourcing Policies by Tier</summary>

### Sourcing Details

1. **Receive Entry (`OUR-Nano`)**: Pairs RTL-SDR Blog V4 kit (or Nooelec NESDR SMArt v5) with Fair-Rite Mix 31/43 USB ferrite chokes and an 88-108 MHz broadcast FM notch filter.
2. **Bench TX/RX (`OUR-Bench`)**: Starts at $118.95 using a Waveshare SX1262 packet exciter, RTL-SDR V4 monitor receiver, 50 dB attenuators, and 50-ohm dummy load. Steps up to ADALM-Pluto ($468.95) for wideband full-duplex operation.
3. **Handheld (`OUR-Pocket`)**: ESP32-S3 or RP2040, TPS63020 buck-boost, Si4732 broadcast DSP tuner, Si5351A exciter + 7-pole LPF, SX1262 LoRa module, and 2.8" color TFT.
4. **Portable Station (`OUR-Field`)**: Intel N100 or Raspberry Pi 4B, 7-inch touchscreen, ADALM-Pluto, secondary RTL-SDR V4, GNSS puck, and 86 Wh USB-PD power bank.
5. **100 W Go-Box (`OUR-Pro`)**: Hermes-Lite 2 or Yaesu FT-891, RM Italy HLA-150V or Xiegu XPA125B 100 W PA, 20 Ah LiFePO4 battery, 6-band LPF, and RP2040 Safety Controller.
6. **1.5 kW Station (`OUR-Apex`)**: 1.5 kW LDMOS PA deck, Mean Well RSP-2400-48 supply, Jennings vacuum relay, 1.5 kW LPF, KrakenSDR 5-channel coherent array, and redundant RS-485 controllers.

</details>

<details>
<summary>Click to view Battery Runtime, DC Voltage Drop & Thermal Sizing</summary>

### Power & Thermal Engineering

![Power Distribution Wiring](../assets/diagrams/05_power_distribution_wiring.png)

- **Portable `OUR-Field` (20.65 W continuous, 86.4 Wh USB-PD bank)**: Delivers 3.20 hours continuous multi-SDR runtime, rising above 4 hours with screen dimming.
- **100 W `OUR-Pro` (20 Ah 12.8 V LiFePO4 pack, 256 Wh nominal)**: Delivers 3.10 hours runtime under 15% SSB speech duty. 10 AWG leads at 22 A limit round-trip DC drop to 0.221 V (1.60%).
- **1.5 kW `OUR-Apex` (50 V 40 A key-down)**: Dedicated 208-240 VAC circuit. 6 AWG cable over 2.0 m limits voltage drop to 0.211 V (0.42%).

</details>

<details>
<summary>Click to view Eight Modular Station Accessories BOM</summary>

### Modular Accessories Catalog

| Slot ID | Role | Cost Range (USD) | Mass (g) | Connector |
| :--- | :--- | :--- | :--- | :--- |
| `acc_safety_controller_box` | Standalone RP2040 Safety Controller + Interlock | $26.50 - $44.00 | 145.0 | DE-9-PP45 |
| `acc_6band_lpf_enclosure` | 6-Band Relay 100 W LPF + BCD Decoder | $34.00 - $68.00 | 210.0 | SO-239-DE9 |
| `acc_swr_coupler_housing` | Stockton Tandem Match SWR Coupler | $18.50 - $36.00 | 160.0 | N-F |
| `acc_137mhz_vdipole_mast` | 137 MHz Weather Satellite V-Dipole Mast Hub | $14.00 - $29.00 | 130.0 | SMA-M |
| `acc_magloop_stepper_bracket` | Magnetic Loop Stepper Motor Bracket | $22.00 - $38.00 | 390.0 | JST-XH-4 |
| `acc_phone_tablet_gimbal` | Universal 1/4-20 Phone / Tablet Clamp | $19.50 - $32.00 | 110.0 | USB-C-OTG |
| `acc_usbpd_battery_sled` | USB-PD Dovetail Sled + 12 V Buck Regulator | $15.50 - $24.50 | 65.0 | USB-C-PP45 |
| `acc_100w_dummy_load_shroud` | 100 W Dummy Load + Cooling Fan Shroud | $24.00 - $49.00 | 220.0 | N-M |

Accessory schema: [accessories.yaml](../hardware/bom/accessories.yaml).

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [3D Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Security Policy](../SECURITY.md)
