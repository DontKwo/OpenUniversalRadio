# Hardware Engineering and RF Physics Reference

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

This reference documents the Open Universal Radio (OUR) RF signal chain, drive ladder math, Hardware Safety Controller, universal DE-9 amplifier harness, DC power distribution, thermal dissipation limits, FCC OET-65 RF exposure bounds, and Class 3 microcontroller handheld wiring.

All quantitative calculations are implemented in [rf_engineering.py](../software/workbench/rf_engineering.py) and verified in [test_hardware_engineering.py](../tests/test_hardware_engineering.py). All six schematic diagrams are generated directly from machine-readable YAML netlists by [generate_diagrams.py](../hardware/schematics/generate_diagrams.py).

## 1. RF Signal Chain and Drive Ladder (P0 to P4)

![RF Signal Chain P0 to P4](../assets/diagrams/02_rf_signal_chain_p0_to_p4.png)

Source netlist: [02_rf_signal_chain_p0_to_p4.yaml](../hardware/schematics/netlists/02_rf_signal_chain_p0_to_p4.yaml).

### Signal Path Rules

- **TX Cascade Order**: SDR Exciter (P0, `10-50 mW`) -> Digital Step Attenuator (`0-31.5 dB`, `0.5 dB` steps) -> P1 Driver (`<= 5 W`) -> P2/P3/P4 Power Amplifier -> Per-Band 7-Pole Low-Pass Filter Bank -> Fail-Safe T/R Relay (NC defaults to 50-ohm Dummy Load) -> Stockton Directional Coupler (nearest antenna) -> Antenna Port.
- **RX Protection Order**: T/R Relay RX port -> PIN diode / gas discharge limiter -> Bandpass / FM notch filter -> Filtered LNA -> RX SDR input (strictly protected below `-5 dBm` on HackRF Pro or `+10 dBm` on Airspy HF+).
- **Planner Overdrive Guard**: Given exciter power in dBm, target antenna power in watts, post-PA insertion loss (`0.7 dB` nominal for LPF + relay + coupler), and per-stage gain, `max_input_dbm`, `max_output_w`, `dc_input_w`, and `efficiency`, `calc_drive_ladder_attenuation_db` rounds attenuation upward to the nearest safe `0.5 dB` DSA step so no PA stage exceeds its input or efficiency ceiling.

### Friis Noise Figure and Coherent IIP3 Cascade

- **Receive Noise Figure (`calc_cascade_noise_figure_db`)**: Computes linear noise factor `F_total = F_1 + sum((F_k - 1) / prod(G_1..k-1))`. Placing a `2.0 dB` loss bandpass filter before a `0.8 dB` NF, `18 dB` gain LNA yields `2.80 dB` front-end NF (plus downstream SDR contribution), whereas placing the `18 dB` LNA before a `2.0 dB` filter yields `0.83 dB` NF at the expense of out-of-band blocking immunity. The planner selects order per band.
- **Third-Order Intercept (`calc_cascade_iip3_dbm`)**: Uses worst-case coherent IM3 voltage addition `1 / IIP3_total_mW = sum(G_1..k-1 / IIP3_k_mW)`, showing directly how excess LNA gain lowers system IIP3 unless paired with downstream high-IP3 mixers/ADCs or switched attenuation.

## 2. Hardware Safety Controller (Mandatory Above P0)

![Safety Controller Schematic](../assets/diagrams/03_safety_controller_schematic.png)

Source netlist: [03_safety_controller_schematic.yaml](../hardware/schematics/netlists/03_safety_controller_schematic.yaml).

### Independent Protection Layers

1. **Firmware State Machine (`U1` RP2040 running `our-safety`)**: Powers up with transmit disabled (`FW_TX_EN = LOW`). Requires continuous host heartbeat frames (`<= 500 ms`), closed arm and interlock sense (`GP11-12`), valid relay route confirmation (`GP6`), valid 4-bit BCD band match (`GP7-10`), in-range supply/thermal telemetry (`GP26-28`), and unexpired time-out timer (TOT).
2. **External Hardware Watchdog (`U2` TPS3823-33DBVR)**: Monitors `50 ms` heartbeat toggles on `WDI` (`Pin 5`, driven by `GP2`). If firmware freezes for `1.6 s`, `Pin 1` (`/RESET`) drops low, resetting the MCU and pulling `U5` (`74HC08`) gate input `B1` low immediately.
3. **Sub-1 ms Analog SWR and Thermal Trip Latch (`U3` LM393 + `U4` CD4013BE)**: Compares reflected power (`REV_SWR` from DE-9 Pin 4, `1 kohm + BAT54S` 3.3 V clamp) and PA NTC temperature on an active-LOW wired-AND bus pulled up via `10 kohm` through an inverting buffer to clock `CD4013BE` `Pin 3`, latching `Q1` high and `/Q1` (`Pin 2`) low without waiting for firmware. Clearing the fault requires pressing the physical manual reset button (`CLR1` / `SW2`, isolated via `10k + 1N4148` with `100k/1uF` POR) after the fault clears.
4. **Firmware-Independent Series Interlock Loop (`U6` PC817 + `J1`/`SW1`)**: `U5` gate 1 (`Y1 -> B2`) drives the `PC817` optocoupler LED through a `330 ohm` resistor only when `FW_EN`, `/WDT_RST`, and `/LATCH_OK` are all logic high. On the isolated output transistor side, keying current passes physically in series through the **Panel Arm Key Switch (`SW1`)**, **Cabinet Door NC Microswitch**, **PA Thermal Klixon NC Switch**, and **PA Fault NC Contact**. Opening any physical contact breaks amplifier keying with zero software involvement.

## 3. Universal P1-P4 Amplifier DE-9 Control Harness

![Amplifier DE-9 Harness](../assets/diagrams/04_amplifier_de9_harness.png)

Source netlist: [04_amplifier_de9_harness.yaml](../hardware/schematics/netlists/04_amplifier_de9_harness.yaml).

All external P1 (5 W), P2 (100 W), P3 (1.5 kW), and P4 (> 1.5 kW) amplifier chains share one identical DE-9 interface:

| DE-9 Pin | Signal Name | Wire Color / Gauge | Direction | Electrical Specification & Protection |
| --- | --- | --- | --- | --- |
| 1 | `KEY_OUT+` | Red / 22 AWG | Controller -> PA | Isolated PC817 optocoupler collector (30 V max, 50 mA sink, active low PTT) |
| 2 | `KEY_RET-` | Black / 22 AWG | Return | Isolated PTT ground return after series interlock contacts |
| 3 | `FWD_PWR_IN` | Purple / 24 AWG | PA Coupler -> Ctrl | 0-3.3 V analog forward power (1 kohm series + BAT54S 3.3 V Schottky clamp) |
| 4 | `REV_SWR_IN` | Violet / 24 AWG | PA Coupler -> Ctrl | 0-3.3 V reflected SWR sense -> ADC + LM393 < 1 ms trip comparator |
| 5 | `INTERLOCK_SEND` | Orange / 20 AWG | Controller -> Loop | +12 V / 10 mA current-limited series interlock source |
| 6 | `INTERLOCK_RTN` | Amber / 20 AWG | Loop -> Controller | Interlock loop return wired physically in series with keying path |
| 7 | `BAND_DATA / RS485+` | Green / 24 AWG | Bidirectional | Serial/BCD band select or RS-485 A+ for rack links > 3 m |
| 8 | `PA_TEMP / RS485-` | Teal / 24 AWG | PA -> Ctrl / Bidir | 0-3.3 V NTC PA heatsink voltage or RS-485 B- differential line |
| 9 | `SHIELD_GND` | Slate / Drain | Common | Signal ground reference + braided foil shield drain bonded to metal backshell |

Install Fair-Rite Mix 31/43 clamp ferrites at both DE-9 plugs and route RF coax (`RG-316`/`RG-400`) at least `50 mm` away from the control loom. Rack sites exceeding `3 m` bridge over isolated RS-485 or Ethernet to a dedicated rack-local Safety Controller.

## 4. Power Distribution, Voltage Drop, and Thermal Design

![Power Distribution Wiring](../assets/diagrams/05_power_distribution_wiring.png)

Source netlist: [05_power_distribution_wiring.yaml](../hardware/schematics/netlists/05_power_distribution_wiring.yaml).

### DC Cable Sizing and Voltage Drop (`calc_dc_voltage_drop_v`)

Round-trip copper resistance at `25 C` (`rho = 1.758e-8 ohm-m`) must keep peak key-down DC voltage drop under `5%` and conductor current within Anderson Powerpole continuous ampacity ratings:

| Power Rail | Load Configuration | Current (A) | One-Way Length (m) | Wire Gauge | Inline Fuse | Drop (V) | Drop (%) | Ampacity (A) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 15/20 V USB-PD | `OUR-Field` N100 + 12 V Buck | 2.5 | 1.0 | 18 AWG | 5 A Mini Blade | 0.107 | 0.89% | 10.0 |
| 13.8 V Station | `OUR-Pro` P2 100 W PA | 22.0 (25-27 A comb.) | 1.5 | 10 AWG | 30 A ATO (40 A Master) | 0.221 | 1.60% | 45.0 |
| 13.8 V Exciter | HL2 / Rig Bridge | 3.0 | 1.5 | 14 AWG | 15 A ATO | 0.076 | 0.55% | 20.0 |
| 50 V High Power | `OUR-Apex` P3 1.5 kW LDMOS | 40.0 | 2.0 | 6 AWG | 60 A ANL / Mega | 0.211 | 0.42% | 75.0 |

Place the master fuse within `15 cm` of every battery positive terminal and bond chassis frames with `6 AWG` green/yellow copper ground strap to a single-point station earth bus.

### Amplifier Thermal Budget (`calc_heatsink_junction_temp_c`)

- **100 W P2 PA (280 W DC input, 100 W RF output, `180 W` peak dissipation)**: Using `R_jc = 0.35 C/W`, `R_cs = 0.15 C/W`, and forced-air heatsink `R_sa = 0.25 C/W` at `25 C` ambient, continuous 100% key-down junction temperature reaches `160 C` (near typical `150-175 C` MOSFET ceiling) unless fan airflow holds `R_sa <= 0.18 C/W` or duty cycle is `< 70%`. At `50%` digital/CW duty, junction temperature drops cleanly to `92.5 C`.
- **1.5 kW P3 LDMOS PA (2,200 W DC input, 1,500 W RF output, `700 W` dissipation)**: Requires high-CFM copper-spreader heatsink (`R_sa <= 0.06 C/W`, `R_jc = 0.08 C/W`, `R_cs = 0.03 C/W`), giving `144 C` key-down junction temperature at `25 C` ambient and automatic thermal foldback above `75 C` heatsink temperature.

## 5. FCC OET-65 RF Exposure Calculations

Using `calc_rf_exposure_safe_distance_m` with FCC OET Bulletin 65 Eq. (10) ground-reflection factor (`2.56` power density multiplier) and Table 1 General Population (Uncontrolled) limits:

| Band / Service | Freq (MHz) | Peak Power (W) | Antenna Gain (dBi) | Duty Cycle | MPE Limit (mW/cm^2) | Safe Distance (m) |
| --- | --- | --- | --- | --- | --- | --- |
| 20 m HF SSB Voice | 14.2 | 100.0 | 2.15 | 0.20 | 0.893 | 0.87 |
| 20 m HF FT8 Key-Down | 14.074 | 100.0 | 2.15 | 1.00 | 0.909 | 1.92 |
| 2 m VHF FM Base | 146.52 | 50.0 | 6.00 | 1.00 | 0.200 | 4.50 |
| 20 m HF 1.5 kW Legal Limit | 14.2 | 1500.0 | 6.00 | 0.50 | 0.893 | 8.25 |
| 2 m VHF 1.5 kW EME Yagi | 144.2 | 1500.0 | 12.00 | 1.00 | 0.200 | 49.21 |

## 6. Class 3 Lite-MCU Handheld (`OUR-Pocket`) Wiring

![Lite MCU Pocket Wiring](../assets/diagrams/06_lite_mcu_pocket_wiring.png)

Source netlist: [06_lite_mcu_pocket_wiring.yaml](../hardware/schematics/netlists/06_lite_mcu_pocket_wiring.yaml).

- **MCU Core (`U1` ESP32-S3 or RP2040)**: Powered via a `3.7 V 3000 mAh` LiPo cell protected by a `2 A` polyfuse, `TP4056`/`BQ24074` USB-C charger, master slide switch, and `3.3 V` low-dropout regulator (`VBAT/2` monitored on `GPIO4`).
- **Broadcast RX + Clock TX (`U2` Si4732 + `U3` Si5351A)**: Share the `400 kHz` I2C bus (`GPIO8`/`GPIO9` with `4.7 kohm` pull-ups). Because the `Si5351A` outputs a harmonic-rich square wave, the output passes through a hardware TX Kill slide switch AND a mandatory 7-pole per-band low-pass filter before reaching the SMA port.
- **LoRa + TFT UI**: `SX1262` (`+22 dBm`) connects on `SPI1` (`GPIO10-16`) with dedicated band LPF, while the `2.8-inch` `ILI9341` TFT uses `SPI2` (`GPIO35-39`). `EC11` rotary encoder (`GPIO1-3`), PTT (`GPIO17`), kill switch sense (`GPIO18`), and audio DAC (`GPIO21`) complete the handheld interface.

## Related Documentation

- [Project Overview](../README.md)
- [BOM and Budgets](BOM_AND_BUDGETS.md)
- [Design Document](DESIGN_DOCUMENT.md)
- [System Architecture](ARCHITECTURE.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
