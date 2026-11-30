# Wiring and Commissioning Guide

Follow these verified pinout tables and step-by-step continuity checks when wiring an `OUR-Pocket` handheld, building the mandatory `P1`-`P4` Hardware Safety Controller, terminating the universal `DE-9` amplifier harness, or sizing Anderson Powerpole DC feeds.

Every net below matches the machine-verified schematics in [hardware/schematics/netlists/](../hardware/schematics/netlists/03_safety_controller_schematic.yaml), firmware pins in [hal_drivers.hpp](../firmware/lite-mcu/src/hal_drivers.hpp), and safety pin constants in [pins.rs](../firmware/safety-controller/src/pins.rs).

---

## 1. RF Signal Chain Order (`P0` through `P4`)

![RF Signal Chain P0 to P4](../assets/diagrams/02_rf_signal_chain_p0_to_p4.png)

Always assemble coax modules in strict signal order from [RF Signal Chain Netlist](../hardware/schematics/netlists/02_rf_signal_chain_p0_to_p4.yaml):

1. **TX Path**: SDR Exciter (`P0`, `<= 50 mW`) -> Digital Step Attenuator (`0-31.5 dB` drive ladder) -> P1 Driver (`<= 5 W`) -> External PA (`P2` 100 W / `P3` 1.5 kW) -> Per-Band 7-Pole Low-Pass Filter Bank -> Fail-Safe T/R Relay (normally closed to `50 Ohm` Dummy Load) -> **Stockton Directional SWR Coupler nearest the antenna** -> Antenna Port.
2. **RX Path**: T/R Relay RX tap -> PIN-diode RF Limiter -> Bandpass / FM Broadcast Notch Filter -> Low-Noise Amplifier -> RX SDR Input.
3. **Rule of Thumb**: Never place the SWR coupler *before* the LPF or T/R relay, or it cannot detect an open/shorted antenna feeder or switched-out dummy load.

---

## 2. `OUR-Pocket` (`Class 3` Handheld) Pinout Table

![OUR-Pocket Handheld Schematic](../assets/diagrams/06_lite_mcu_pocket_wiring.png)

Wire the MCU carrier header to peripherals strictly per schematic `OUR-SCH-006` and [hal_drivers.hpp](../firmware/lite-mcu/src/hal_drivers.hpp):

| Signal Net | Peripheral Module | ESP32-S3 GPIO | RP2040 Pico GPIO | Electrical & Filter Notes |
| :--- | :--- | :--- | :--- | :--- |
| `I2C_SDA` | `Si4732-A10` (`0x11`) + `Si5351A` (`0x60`) | `GPIO 8` | `GP4` | Add `4.7 kohm` pull-up resistor to `+3.3 V` |
| `I2C_SCL` | `Si4732-A10` + `Si5351A` | `GPIO 9` | `GP5` | Shared `400 kHz` I2C bus (`4.7 kohm` pull-up) |
| `SPI2_MOSI / SCK / MISO` | `SX1262` `+22 dBm` LoRa | `GPIO 11 / 10 / 12` | `GP19 / GP18 / GP16` | Keep RF LoRa trace away from audio amp (`SPI2` bus) |
| `SX1262_CS / DIO1 / BUSY / RST` | `SX1262` LoRa Control & IRQ | `GPIO 13 / 14 / 46 / 47` | `GP17 / GP20 / GP21 / GP22` | Dedicated handshake lines clear of USB and PSRAM |
| `SPI3_TFT` | `2.8-in ILI9341` TFT Display | `GPIO 38 - 42`, `BL GPIO 48` | Secondary SPI0/PIO | Keeps ESP32-S3 Octal PSRAM `GPIO 35 - 37` untouched; FET backlight |
| `EC11_A / B / SW` | `EC11` Rotary VFO Encoder | `GPIO 1 / 2 / 3` | `GP9 / GP10 / GP11` | Add `100 nF` RC debounce caps on `A` and `B` |
| `PTT_IN` | Push-to-Talk Tactile Switch | `GPIO 17` | `GP8` | Active low to `GND` with `10 kohm` pull-up |
| `TX_KILL_SNS` | Hardware TX Kill Slide Switch | `GPIO 18` | `GP12` | Slide switch also cuts RF output / `Si5351` LPF gate |
| `LPF_SEL_0 / 1` | Band 7-Pole LPF Mux / Relay | `GPIO 6 / 7` | `GP6 / GP7` | Avoids native USB `GPIO 19 / 20`; mandatory 7-pole LPF inline |
| `Si4732_RST` | `Si4732-A10` Hardware Reset | `GPIO 45` | `GP14` | Active-low reset pulse on radio bus init |
| `VBAT_ADC` | Battery Voltage Divider | `GPIO 4` | `GP26` (`ADC0`) | `100 kohm / 100 kohm` divider across `3.7 V` LiPo |
| `DAC_AUDIO` | `PAM8302` Mono Amp -> `8 Ohm` Speaker | `GPIO 21` | `GP13` | Feed through `10 uF` DC-blocking cap |
| `3V3_RAIL` | `1.5 A` Buck-Boost Regulator | `TPS63020` / `AP63203` | `TPS63020` / `AP63203` | Powers LoRa TX + TFT + Si4732; Pico USB host data requires Micro-USB OTG adapter |

---

## 3. Hardware Safety Controller (`OUR-SCH-003`) Wiring

![Hardware Safety Controller Schematic](../assets/diagrams/03_safety_controller_schematic.png)

Build the Safety Controller on stripboard or custom PCB following [03_safety_controller_schematic.yaml](../hardware/schematics/netlists/03_safety_controller_schematic.yaml) and [pins.rs](../firmware/safety-controller/src/pins.rs):

| Subcircuit / IC | Connections & RP2040 Pins | Critical Verification Check |
| :--- | :--- | :--- |
| **`U1` RP2040 (`3.3 V`)** | `GP0/GP1` UART0 USB-CDC (`HB <= 500 ms`); `GP2` `WDI_HB`; `GP3` `FW_TX_EN`; `GP4` `SWR_FLT_IN`; `GP5` `RST_CMD`; `GP6` `RELAY_SNS` (`GP16` `RELAY_ANT_SNS`, `GP14/15` relays); `GP7-10` `BAND_BCD`; `GP11` `ARM`; `GP12` `PC817` opto `+12V` interlock; `GP13` LED; `GP17/18` Fault/TX LEDs; `GP26-28` ADCs; `GP29` internal `VSYS/3` | Boots with `GP3 = LOW` (TX disabled); `RP2040` must never bypass `U5` hardware gate |
| **`U2` TPS3823-33DBVR** | `Pin 5 (WDI)` <- `GP2` (`50 ms` pulse); `Pin 1 (/RESET)` -> `U1 RUN` AND `U5 Pin B1`; `Pin 4` `+3.3 V`, `Pin 2` `GND` | Stalling `WDI` drops `/RESET` within `1.6 s` |
| **`U3` LM393 + `U4` CD4013BE** | `U3 Pin 3` <- `REV_SWR` (`DE-9 Pin 4`, clamped by `1 kohm` + `BAT54S` 3.3 V Schottky clamp); `U3 Pin 2` <- `2.0:1`/`2.5:1` VREF trimpot; `U3 Pin 1/7` active-LOW wired-AND (`10 kohm` pull-up -> inverting buffer) -> `U4 Pin 3 (CLK1)`. `U4 Pin 1` -> `GP4`; `U4 Pin 2 (/Q1)` -> `U5 Pin A2`; `U4 Pin 4 (CLR1)` <- `100k/1uF` POR + `SW2` via `10k + 1N4148` | Reflected SWR trip clocks `CD4013BE` in `< 1 ms` and stays latched LOW at `U5 A2` until manual reset |
| **`U5` 74HC08 + `U6` PC817** | `U5` gate 1 (`Y1 -> B2`) ANDs `FW_TX_EN`, `/WDT_RST`, and `/LATCH_OK` -> `330 ohm` -> `U6 PC817 Pin 1`; `Pin 2` -> `GND`. `U6` transistor `Pin 4/3` feeds `DE-9 Pin 1/2` in series with physical NC switches | No keying current flows unless MCU, WDT, analog latch, AND every physical NC switch agree |

### Calibrating the Analog SWR Trip Trimpot (`U3` LM393)

1. Connect the `50 Ohm` dummy load to the coupler antenna port and disconnect the PA keying lead.
2. Key exciter only (`1-5 W`) into the known `50 Ohm` load and record `FWD_PWR_IN` (`DE-9 Pin 3`) and baseline `REV_SWR_IN` (`DE-9 Pin 4`).
3. Using a bench DC supply, inject the DC voltage corresponding to `SWR = 2.5:1` (`Gamma = 0.429`, so `V_rev_trip = 0.429 * V_fwd_nominal`) into `U3 Pin 3`.
4. Adjust the `U3 Pin 2` trimpot until `U4 CD4013BE Pin 2 (/Q1_OK)` flips from `3.3 V` to `0 V` cleanly. Verify manual reset button `SW2` restores `Pin 2` to `3.3 V` only after test voltage drops below threshold.

---

## 4. Universal `DE-9` Amplifier Control Cable (`OUR-SCH-004`)

![Amplifier DE-9 Harness](../assets/diagrams/04_amplifier_de9_harness.png)

Wire one shielded 9-conductor foil+braid cable per amplifier, place **Fair-Rite Mix 31/43** clamp ferrites at both DE-9 plugs, and route RF drive coax (`RG-316`/`RG-400`) at least `50 mm` away from the control bundle:

| DE-9 Pin | Signal | Gauge & Color | Direction | Protection & Physical Loop |
| :--- | :--- | :--- | :--- | :--- |
| `1` | `KEY_OUT+` | `22 AWG` Red | Controller -> PA | Isolated `PC817` collector (`<= 30 V`, `50 mA` sink) |
| `2` | `KEY_RET-` | `22 AWG` Black | Return | Isolated PTT ground return via interlock loop |
| `3` | `FWD_PWR_IN` | `24 AWG` Purple | Coupler -> Ctrl | `0-3.3 V` forward sense (`1 kohm` + `BAT54S` 3.3 V Schottky clamp) |
| `4` | `REV_SWR_IN` | `24 AWG` Violet | Coupler -> Ctrl | `0-3.3 V` reflected sense -> ADC (`BAT54S` clamp) + `LM393` `< 1 ms` trip |
| `5` | `INTERLOCK_SEND` | `20 AWG` Orange | Controller -> Loop | `+12 V / 10 mA` current-limited loop feed |
| `6` | `INTERLOCK_RTN` | `20 AWG` Amber | Loop -> Controller | Wired physically in series with Arm Key -> Door NC -> PA Thermal NC |
| `7` | `BAND_DATA / RS485+` | `24 AWG` Green | Bidir | Band BCD data or `RS-485 A+` for racks `> 3 m` |
| `8` | `PA_TEMP / RS485-` | `24 AWG` Teal | PA -> Ctrl | `0-3.3 V` heatsink NTC thermistor or `RS-485 B-` |
| `9` | `SHIELD_GND` | Drain Wire | Common | Solder cable foil drain + braid to Pin 9 AND metal backshell |

---

## 5. DC Power Distribution, Fusing, and Grounding (`OUR-SCH-005`)

![Power Distribution & Fusing](../assets/diagrams/05_power_distribution_wiring.png)

Never power any amplifier from a laptop, Pi, or compute PCB rail:

| Tier / Rail | Current Draw | Recommended Wire (`<= 2.0 m`) | Connector Standard | Inline Fuse (Within `15 cm` of Battery) |
| :--- | :--- | :--- | :--- | :--- |
| `OUR-Field` `12 V` USB-PD Compute | `2.5 A` (`4.0 A` peak) | `18 AWG` | `15/20 V USB-C` PD trigger + `12 V 10 A` buck + `DC 5525` | `5 A` Mini Blade |
| `OUR-Pro` Rig + Safety Ctrl (`13.8 V`) | `3.0 A` - `12.0 A` | `14 AWG` | Anderson `PP45` | `15 A` (`3 A` branch for Safety Ctrl) |
| `OUR-Pro` P2 `100 W` PA (`13.8 V`) | `22.0 A` PA (`25-27 A` combined peak) | `10 AWG` (`0.221 V` drop @ `1.5 m`) | Anderson `PP45` | `30 A` ATO (`40 A` Master on battery) |
| `OUR-Apex` P3 `1.5 kW` LDMOS (`50 V`) | `40.0 A` key-down | `6 AWG` (`0.211 V` drop @ `2.0 m`) | Anderson `PP75` / `SB50` | `60 A` ANL / Mega (`208-240 VAC / 16-20 A` mains PSU) |

Bond all metal chassis (`OUR-Pro` / `OUR-Apex`, PA, PSU, coupler) via `6 AWG` green/yellow copper strap to one shared station earth ground bus. Always verify Anderson Powerpole housing polarity (Red right, Black left with tongue facing away and hood down) before plugging in.

---

## 6. 4-Stage Commissioning Checklist (Zero-Smoke Startup)

Complete each stage in order before transmitting on an outdoor antenna:

1. **Stage 1: Unpowered Multimeter Audit**
   - Check zero dead shorts (`> 100 ohm` minimum, normally `> 1 kohm`) between `+3.3 V / +5 V / +13.8 V / +50 V` rails and `GND`.
   - Measure continuity across `DE-9 Pin 5` to `Pin 6`: closing Arm Switch + lid closed must read `< 1 ohm`; opening lid OR hitting E-STOP OR tripping thermal NC switch must read `OL` (infinite resistance).
   - Measure coaxial DC continuity at antenna/dummy port (`center pin` to `shield` matches load `50.0 ohm +/- 1 ohm` on `Dummy Load` with relays unpowered).
2. **Stage 2: Logic-Only Power-On (`No PA Supply Yet`)**
   - Power Raspberry Pi / N100 / Safety Controller (`U1` RP2040). Confirm Safety Controller boots in **Disarmed** state with TX LED off.
   - Launch `our-daemon` web UI and click **Self-Test** -> verify all diagnostic checks show **PASS**.
   - Test opening the enclosure door switch and verify top Safety Strip changes immediately to `FAULT` (`InterlockOpen`) and refuses **Arm**.
3. **Stage 3: 50-Ohm Dummy-Load Key Test**
   - Screw calibrated `50 Ohm` dummy load (wrapped in `acc_dummy_load_shroud` if `P1`/`P2`) onto the coupler output.
   - Apply PA power, enable **Dummy Load Engaged** in Transmit tab, verify matching LPF band is selected, set power to minimum (`1-5 W`), Arm, and tap **Key**.
   - Confirm SWR stays `<= 1.2:1`, heatsink rises gently, and second harmonic on monitor SDR sits `>= 45 dBc` below carrier.
4. **Stage 4: Antenna & OET-65 Sign-Off**
   - Connect your VNA/NanoVNA-measured outdoor antenna (`SWR < 2.0:1`), verify [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md) band legality and FCC OET-65 safe exposure distance in the **Engineering** tab, then begin normal operation.

---

## Related Documentation

- [Project Overview](../README.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Hardware Engineering Guide](HARDWARE_ENGINEERING.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Regulatory and Safety Guide](REGULATORY_AND_SAFETY_GUIDE.md)
