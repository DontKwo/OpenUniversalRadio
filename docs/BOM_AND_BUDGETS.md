# Bill of Materials and Tier Budgets

This document summarizes all seven Open Universal Radio (OUR) hardware tiers plus the eight modular printable accessories. Every hardware slot carries at least two independent commercial vendor alternatives, verified November 2026 street pricing, mass, continuous and peak power draw, thermal limits, and connector standards.

All BOM data files are validated programmatically by [rf_engineering.py](../software/workbench/rf_engineering.py) via `validate_bom_consistency` and `calc_full_tier_budget`.

![System Architecture and Hardware Tiers](../assets/diagrams/01_system_architecture_tiers.png)

## Hardware Tier Budget Summary

| Tier Name | Kit IDs | Build Class | Power Class | Target Street Range | Verified BOM Cost | Total Mass (g) | Cont. Power (W) | Peak Power (W) | Min Thermal Limit (C) | BOM Source |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| OUR-Sim | K0 | Class 0 Laptop | P0 Virtual | $0 | $0.00 | 0.0 | 0.0 | 0.0 | N/A | [tier0_k0_simulator.yaml](../hardware/bom/tier0_k0_simulator.yaml) |
| OUR-Nano | K1 | Class 0 Laptop | P0 RX | $55-$95 | $65.40-$90.45 | 292.0 | 1.5 | 1.8 | 65.0 | [tier1_k1_our_nano.yaml](../hardware/bom/tier1_k1_our_nano.yaml) |
| OUR-Pocket | K3-Lite | Class 3 MCU | P0-P1 | $78-$135 | $79.00-$133.25 | 237.0 | 1.32 | 2.85 | 60.0 | [tier3_k3_lite_our_pocket.yaml](../hardware/bom/tier3_k3_lite_our_pocket.yaml) |
| OUR-Bench | K1-K2 | Class 0 Laptop | P0-P1 | $115-$475 | $118.95-$468.95 | 490.0 | 5.2 | 7.1 | 65.0 | [tier2_k2_our_bench.yaml](../hardware/bom/tier2_k2_our_bench.yaml) |
| OUR-Field | K1-K3 | Class 1 Portable | P0-P1 | $640-$1,050 | $678.00-$1,045.00 | 2,288.0 | 20.65 | 40.25 | 55.0 | [tier4_k3_our_field.yaml](../hardware/bom/tier4_k3_our_field.yaml) |
| OUR-Pro | K4-K5 | Class 4 Add-on | P2 (100 W) | $1,380-$2,450 | $1,420.00-$2,431.00 | 10,360.0 | 60.5 | 345.5 | 60.0 | [tier5_k4_k5_our_pro.yaml](../hardware/bom/tier5_k4_k5_our_pro.yaml) |
| OUR-Apex | K6-K7 | Class 4 Rack | P3-P4 (1.5 kW) | $4,900-$10,500 | $5,070.00-$10,290.00 | 38,600.0 | 165.0 | 2,688.0 | 65.0 | [tier6_k6_k7_our_apex.yaml](../hardware/bom/tier6_k6_k7_our_apex.yaml) |
| Accessories | ACC-01..08 | Class 4 Modular | P0-P3 | $160-$340 | $174.00-$320.50 | 1,430.0 | 6.1 | 15.4 | 70.0 | [accessories.yaml](../hardware/bom/accessories.yaml) |

## Sourcing Policy and Multi-Vendor Alternates

Per [Design Document](DESIGN_DOCUMENT.md), no tier depends on a single vendor or single part SKU:

1. **Receive Entry (`OUR-Nano`)**: Pairs an RTL-SDR Blog V4 kit (or Nooelec NESDR SMArt v5) with Fair-Rite Mix 31/43 USB ferrite chokes (DigiKey or Mouser) and an 88-108 MHz FM broadcast notch filter plus 50-ohm terminator.
2. **Bench TX/RX (`OUR-Bench`)**: Entry builds start at $118.95 using a Waveshare SX1262 sub-GHz packet exciter, RTL-SDR V4 monitor receiver, 3/10/20/30 dB attenuator ladder, 10 W dummy load, and QRP Labs LPF. Wideband full-duplex builds step up to ADALM-Pluto or Pluto+ ($468.95 max) with Mini-Circuits calibrated attenuators.
3. **Class 3 Handheld (`OUR-Pocket`)**: Combines an RP2040 Pico or ESP32-S3-DevKitC-1, a `1.5 A` 3.3 V buck-boost regulator (`TPS63020` / `AP63203`), Si4732-A10 broadcast DSP receiver, Si5351A clock generator with mandatory 7-pole LPF, SX1262 +22 dBm LoRa module, 2.8-inch ILI9341 SPI TFT, EC11 encoder, and 3.7 V LiPo power pack.
4. **Portable Station (`OUR-Field`)**: Supports either a Raspberry Pi 4B 8 GB (with A/B `tryboot` recovery) or an Intel N100 mini PC on a `15 V / 20 V` USB-PD trigger + `12 V 10 A` buck converter (avoiding banks that omit a `12 V` PDO), 7-inch touch display, ADALM-Pluto or HackRF Pro, secondary RTL-SDR V4 on a powered hub, u-blox/GlobalSat GNSS puck, 86-93 Wh USB-PD bank, and the RP2040 Hardware Safety Controller.
5. **100 W Go-Box (`OUR-Pro`)**: Adds high-dynamic-range HF/VHF reception (Airspy HF+ Discovery or SDRplay RSPdx-R2), Hermes Lite 2 + N2ADR filter board (+ 100 W PA) or a standalone 100 W Hamlib-bridged Yaesu FT-891 transceiver, tested 100 W PA (RM Italy HLA-150V Plus or Xiegu XPA125B), 13.8 V 30 A PSU + 20 Ah LiFePO4 battery, 100 W SWR coupler, and 100 W dummy load.
6. **1.5 kW 3U Rack (`OUR-Apex`)**: Integrates a 1.5 kW LDMOS PA chassis (RF-Kit/W6PQL or commercial Elecraft KPA1500 / SPE 1.5K-FA), 50 V 50 A regulated supply (Mean Well RSP-2400-48 or Eltek Flatpack2 HE on dedicated `208-240 VAC`), 1.5 kW 6-band LPF + vacuum T/R relay + coupler, KrakenSDR 5-channel coherent array + GPSDO, 3U rack compute with redundant RS-485 safety controllers, 1.5 kW Palstar DL1500 / Ameritron ADL-1500 load, and 10 GHz QO-100 LNB + Az/El rotator interface.

## Power and Thermal Sizing Across Tiers

![Power Distribution Wiring](../assets/diagrams/05_power_distribution_wiring.png)

- **Portable `OUR-Field` (20.65 W continuous, 86.4 Wh USB-PD bank at 85% usable capacity and 90% DC-DC efficiency)**: Delivers `3.20 hours` continuous multi-SDR runtime (`calc_battery_runtime_hours`), rising above 4 hours with screen dimming or single-SDR receive.
- **100 W `OUR-Pro` (20 Ah 12.8 V LiFePO4 pack, 256 Wh nominal, 217.6 Wh usable)**: At 280 W peak PA DC draw key-down (`100%` duty, `22 A` PA alone / `25-27 A` combined station peak protected by `30 A` PA ATO + `40 A` master battery fuse), runtime is `0.70 hours` (42 min); at `15%` SSB speech duty with `25 W` RX idle (`63.25 W` average load), runtime reaches `3.10 hours`. Using 10 AWG Anderson PP45 leads over `1.5 m` at `22 A` limits round-trip DC voltage drop to `0.221 V` (`1.60%`, well below the 5% ceiling).
- **1.5 kW `OUR-Apex` (50 V 40 A key-down)**: Requires a dedicated `208-240 VAC / 16-20 A` mains circuit. Using 6 AWG Anderson PP75/SB50 cable over `2.0 m` limits voltage drop to `0.211 V` (`0.42%` of 50 V).

## Eight Modular Station Accessories

All eight entries in [accessories.yaml](../hardware/bom/accessories.yaml) share common mounting rails, 1/4-20 tripod inserts, M3 brass heat-set bosses, and the universal DE-9 / Powerpole harness:

| Slot ID | Accessory Role | Min Cost (USD) | Max Cost (USD) | Mass (g) | Cont. Power (W) | Connector |
| --- | --- | --- | --- | --- | --- | --- |
| `acc_safety_controller_box` | Standalone RP2040 Safety Controller + Interlock | $26.50 | $44.00 | 145.0 | 0.8 | DE-9-PP45 |
| `acc_6band_lpf_enclosure` | 6-Band Relay-Switched 100 W LPF + BCD Decoder | $34.00 | $68.00 | 210.0 | 1.2 | SO-239-DE9 |
| `acc_swr_coupler_housing` | Stockton Tandem Match SWR Directional Coupler | $18.50 | $36.00 | 160.0 | 0.1 | N-F |
| `acc_137mhz_vdipole_mast` | 137 MHz NOAA/Meteor V-Dipole Mast Hub Hardware | $14.00 | $29.00 | 130.0 | 0.0 | SMA-M |
| `acc_magloop_stepper_bracket` | Magnetic Loop NEMA-17 Stepper + TMC2209 Bracket | $22.00 | $38.00 | 390.0 | 2.5 | JST-XH-4 |
| `acc_phone_tablet_gimbal` | Universal 1/4-20 Phone/Tablet Clamp + OTG Lead | $19.50 | $32.00 | 110.0 | 0.0 | USB-C-OTG |
| `acc_usbpd_battery_sled` | USB-PD Dovetail Sled + 15/20 V Trigger + 12 V Buck + 5 A Fuse | $15.50 | $24.50 | 65.0 | 0.1 | USB-C-PP45 |
| `acc_100w_dummy_load_shroud` | 100 W Dummy Load + 40 mm Fan + 10 k NTC Shroud | $24.00 | $49.00 | 220.0 | 1.4 | N-M |

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Hardware Engineering](HARDWARE_ENGINEERING.md)
- [Design Document](DESIGN_DOCUMENT.md)
- [System Architecture](ARCHITECTURE.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
