# Wiring and Commissioning Guide

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Follow these verified pinouts, safety interlock netlists, and commissioning checklists when wiring radio peripherals, assembling the Hardware Safety Controller, or building high-power DC feeds.

---

## 4-Stage Zero-Smoke Commissioning Checklist

Execute every stage sequentially before connecting any outdoor antenna to your station:

```text
[Stage 1: Multimeter Continuity Audit]
  | Confirm zero power-rail shorts to ground
  | Verify every interlock switch breaks continuity across DE-9 Pins 5 & 6
  v
[Stage 2: In-App Logic Self-Test]
  | Launch our-daemon and click Self-Test in top bar
  | Confirm all 7 subsystem checks report PASS
  v
[Stage 3: Receiver Sensitivity Check]
  | Attach antenna to receiver port (RX Only)
  | Tune local FM broadcast (88-108 MHz) or NOAA weather (162.4-162.55 MHz)
  v
[Stage 4: 50-Ohm Dummy-Load Transmit Test (K2+)]
  | Connect band LPF and 50-ohm dummy load
  | Key at 1-5 W minimum drive; verify SWR <= 1.2:1
  | Verify FCC OET-65 safe exposure boundary before antenna switchover
```

---

## Detailed Electrical Netlists & Schematics

<details>
<summary>Click to view RF Signal Chain Plumbing Order (P0 through P4)</summary>

### RF Signal Chain Order

![RF Signal Chain P0 to P4](../assets/diagrams/02_rf_signal_chain_p0_to_p4.png)

Always assemble coax modules in strict sequence:
1. **TX Path**: SDR Exciter (P0, <= 50 mW) -> Digital Step Attenuator (0-31.5 dB drive ladder) -> P1 Driver (<= 5 W) -> External PA (P2 100 W / P3 1.5 kW) -> 7-Pole Low-Pass Filter Bank -> Fail-Safe T/R Relay (normally closed to 50 Ohm Dummy Load) -> **Stockton Directional Coupler nearest the antenna** -> Antenna Port.
2. **RX Path**: T/R Relay RX tap -> PIN-diode RF Limiter -> Bandpass / FM Broadcast Notch Filter -> Low-Noise Amplifier -> RX SDR Input.
3. **Core Rule**: Never place the directional SWR coupler *before* the LPF or T/R relay, or it cannot detect an open/shorted antenna feeder or switched-out dummy load.

</details>

<details>
<summary>Click to view OUR-Pocket Handheld MCU Carrier Pinout</summary>

### OUR-Pocket Handheld Pinout Table

![OUR-Pocket Handheld Schematic](../assets/diagrams/06_lite_mcu_pocket_wiring.png)

| Signal Net | Peripheral Module | ESP32-S3 GPIO | RP2040 Pico GPIO | Electrical Notes |
| :--- | :--- | :--- | :--- | :--- |
| `I2C_SDA` | `Si4732` + `Si5351A` | `GPIO 8` | `GP4` | 4.7 kohm pull-up to +3.3 V |
| `I2C_SCL` | `Si4732` + `Si5351A` | `GPIO 9` | `GP5` | Shared 400 kHz I2C bus |
| `SPI2_MOSI/SCK/MISO` | `SX1262` LoRa | `GPIO 11/10/12` | `GP19/GP18/GP16` | Dedicated RF SPI bus |
| `SX1262_CS/DIO1/BUSY`| `SX1262` Control & IRQ | `GPIO 13/14/46` | `GP17/GP20/GP21` | Handshake lines clear of USB |
| `SPI3_TFT` | `2.8-in ILI9341` Display | `GPIO 38-42`, `BL 48` | Secondary SPI0/PIO | Keeps Octal PSRAM untouched |
| `EC11_A/B/SW` | `EC11` Rotary Encoder | `GPIO 1/2/3` | `GP9/GP10/GP11` | 100 nF RC debounce caps |
| `PTT_IN` | Push-to-Talk Switch | `GPIO 17` | `GP8` | Active low to GND with pull-up |
| `TX_KILL_SNS` | Hardware Kill Switch | `GPIO 18` | `GP12` | Cuts RF output / Si5351 gate |
| `3V3_RAIL` | 1.5 A Buck-Boost | `TPS63020` | `TPS63020` | Powers LoRa + TFT + Si4732 |

</details>

<details>
<summary>Click to view Hardware Safety Controller Circuit & Calibration</summary>

### Hardware Safety Controller Wiring (`OUR-SCH-003`)

![Hardware Safety Controller Schematic](../assets/diagrams/03_safety_controller_schematic.png)

| Subcircuit / IC | Connections & Pins | Critical Verification Check |
| :--- | :--- | :--- |
| **`U1` RP2040 (3.3 V)** | `GP0/1` UART; `GP2` WDI; `GP3` FW_TX_EN; `GP4` SWR_FLT; `GP11` ARM; `GP12` interlock opto | Boots with `GP3 = LOW` (TX disabled); RP2040 cannot bypass U5 hardware AND gate |
| **`U2` TPS3823-33** | `Pin 5 (WDI)` <- `GP2` (50 ms pulse); `Pin 1 (/RESET)` -> U1 RUN & U5 Pin B1 | Stalling WDI drops /RESET within 1.6 s |
| **`U3` LM393 + `U4` CD4013**| `U3 Pin 3` <- REV_SWR; `U3 Pin 2` <- VREF trimpot; output clocks CD4013 latch | Reflected SWR trip clocks CD4013 latch in < 1 ms; stays latched until manual reset |
| **`U5` 74HC08 + `U6` PC817** | `U5` ANDs FW_TX_EN, /WDT_RST, and /LATCH_OK -> optocoupler feeding DE-9 Pin 1/2 | No keying current flows unless MCU, WDT, analog latch, AND every series NC switch agree |

#### Calibrating the Analog SWR Trip Trimpot
1. Connect 50-ohm dummy load to the coupler antenna port and disconnect PA keying lead.
2. Inject 5 W RF carrier and verify reverse SWR detector voltage is < 0.1 V.
3. Disconnect dummy load (open circuit = infinite SWR); inject low-power pulse (100 mW).
4. Adjust trimpot until the LM393 comparator fires and latches the FAULT LED in under 1 ms.

</details>

<details>
<summary>Click to view Universal DE-9 Amplifier Harness Specification</summary>

### DE-9 Pinout Specification

![Amplifier DE-9 Harness](../assets/diagrams/04_amplifier_de9_harness.png)

| Pin | Designation | Direction | Electrical Standard | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `PTT_CMD` | Output | Open-collector to GND (50 V / 500 mA) | Active keying line to amplifier |
| 2 | `INTLK_RET` | Return | Chassis / signal ground | Safety interlock return |
| 3 | `FWD_PWR` | Input | 0 to 3.3 V DC analog | Forward power voltage from directional coupler |
| 4 | `REV_SWR` | Input | 0 to 3.3 V DC analog | Reflected power voltage to LM393 SWR trip |
| 5 | `INTLK_IN` | Input | Current-loop sense (+12 V / 20 mA) | Series interlock loop input |
| 6 | `INTLK_OUT` | Output | Series loop contact | Passes to lid microswitch, thermal switch, E-STOP |
| 7 | `BAND_DATA` | Output | 4-bit BCD (0 to 5 V logic) | Automated band low-pass filter selection |
| 8 | `ALC_VOLT` | Input | 0 to -4 V DC analog | Automatic Level Control feedback to exciter |
| 9 | `AUX_TEMP` | Input | 10k NTC thermistor | Power amplifier heatsink temperature |

</details>

<details>
<summary>Click to view Anderson Powerpole DC Bus Sizing & Fusing Standards</summary>

### DC Distribution Standards

![Power Distribution Wiring](../assets/diagrams/05_power_distribution_wiring.png)

1. **Wire Gauge by Current**:
   - Up to 15 A (`OUR-Field` / receivers): 14 AWG silicone wire, PP15/45 contacts.
   - 15 to 30 A (`OUR-Pro` 100 W PA): 10 AWG silicone wire, PP45 contacts. Round-trip drop over 1.5 m is 0.221 V (1.60%).
   - Above 30 A (`OUR-Apex` 1.5 kW PA): 6 AWG welding lead, SB50 / PP75 contacts. Round-trip drop over 2.0 m is 0.211 V (0.42%).
2. **Primary Battery Fuse**: Always place master fuse within 15 cm of the battery positive terminal (40 A for 20 Ah LiFePO4 pack).
3. **Branch Protection**: Each subsystem (exciter, PA, compute, cooling fans) requires an independent fuse on the DC distribution block.

</details>

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
- [Security Policy](../SECURITY.md)
