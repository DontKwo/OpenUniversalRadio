# Build Guide: OUR-Pocket (Tier 3 Handheld MCU)

> **Status: design study.** Nothing in this document has been built or measured by the project. Prices and build times are estimates. Do not build or operate the transmit tiers from this document.

Assemble a standalone handheld radio with color screen, rotary VFO, and 4.5-hour battery for $79 to $135.

![OUR-Pocket 4-View CAD](../../assets/cad/cad_03_our_pocket_views.png)

---

## At a Glance Snapshot

| Parameter | Specification |
| :--- | :--- |
| **Target Budget** | **$78.00 - $135.00** (Verified BOM: **$79.00 - $133.25**) |
| **Assembly Time & Skill** | 30 minutes (Light assembly; pre-crimped jumper wires supported) |
| **Form Factor & Battery** | Handheld (148 x 76 x 36 mm, 237 g total mass, 3.7 V 2600 mAh LiPo, 4.5h runtime) |
| **Core Capabilities** | LW/MW/SW/FM reception, CW beacon, LoRa mesh messaging, APRS, C++20 app engine |
| **Upgrade Path** | Operates as field sensor node, CW keyer, or off-grid APRS telemetry gateway for [OUR-Field](OUR_FIELD.md) |

---

## Quick Assembly Roadmap

1. **Mount Display & Encoder**: Secure the 2.8-inch ILI9341 display and EC11 rotary encoder into `our_pocket_front_shell.stl`.
2. **Connect Carrier Header**: Wire the ESP32-S3 or RP2040 Pico to Si4732 tuner, Si5351 exciter, and SX1262 LoRa module.
3. **Install Battery & Charger**: Mount the 18650 LiPo cell and TP4056 USB-C charging module in `our_pocket_rear_shell.stl`.
4. **Flash & Close Enclosure**: Flash starter firmware via USB, verify display boot, and fasten four perimeter M3 x 12 mm screws.

---

## Detailed Technical Specifications & Wiring

<details>
<summary>Click to view Complete Bill of Materials & Multi-Vendor Pricing</summary>

### Bill of Materials

| Slot | Component Description | Primary Part | Alternate Part | Cost Range (USD) |
| :--- | :--- | :--- | :--- | :--- |
| `mcu_board` | Microcontroller compute board | ESP32-S3-DevKitC-1 (N16R8) | Raspberry Pi RP2040 Pico | $7.50 - $14.50 |
| `rx_frontend` | Multiband broadcast DSP tuner | Si4732-A10 with breakout | Si4735-D60 carrier board | $9.50 - $18.00 |
| `tx_exciter` | Frequency synthesizer + 7-pole LPF | Si5351A + QRP Labs LPF kit | Adafruit Si5351A breakout | $7.00 - $12.50 |
| `packet_modem` | Sub-GHz LoRa transceiver (+22 dBm) | Waveshare Core1262 (SX1262) | Ebyte E22-900M22S | $8.50 - $14.50 |
| `display_panel` | 2.8-inch 320x240 SPI color TFT | ILI9341 2.8-inch SPI panel | ST7789 2.4-inch SPI panel | $11.00 - $16.50 |
| `user_controls` | EC11 encoder, PTT switch, Kill switch | EC11 rotary + tactile PTT + SPDT | Alps Alpine encoder + Omron switch | $4.50 - $7.50 |
| `audio_subsys` | 8-ohm speaker + class-D amp | PAM8302A mono amp + 1W speaker | MAX98357A I2S amplifier | $4.50 - $7.50 |
| `power_pack` | 3.7 V 2600 mAh LiPo + USB-C charger | 18650 cell + TP4056 USB-C board | LiPo pouch + BQ24074 charger | $12.00 - $19.00 |
| `enclosure_plastic` | 3D printed front/rear shell + knob | PETG / ASA filament (95 g) | PLA+ filament | $3.00 - $4.00 |
| `hardware_screws` | M3 brass inserts + screws | 4x M3x12mm screws + brass bosses | M3 button heads | $2.00 - $3.00 |
| **Total** | | | | **$79.00 - $133.25** |

BOM schema: [tier3_k3_lite_our_pocket.yaml](../../hardware/bom/tier3_k3_lite_our_pocket.yaml).

</details>

<details>
<summary>Click to view 3D Printing Specifications</summary>

### 3D Printing the Handheld Shell

Print the following parts on any standard 3D printer:
- Front faceplate and display bezel: `our_pocket_front_shell.stl` (118 x 68 x 15 mm).
- Rear battery shell: `our_pocket_rear_shell.stl` (118 x 68 x 21 mm).
- Tuned VFO knob: `our_pocket_vfo_knob.stl` (24 x 24 x 12 mm, knurled top up).
- Recommended settings: PETG or ASA, 0.20 mm layer height, 4 perimeters, 25% gyroid infill.

</details>

<details>
<summary>Click to view Wiring Netlist & Pinout Specification</summary>

### Pinout Table

![OUR-Pocket Wiring Diagram](../../assets/diagrams/06_lite_mcu_pocket_wiring.png)

| Signal Net | Peripheral Module | ESP32-S3 GPIO | RP2040 Pico GPIO | Notes |
| :--- | :--- | :--- | :--- | :--- |
| `I2C_SDA` | `Si4732-A10` + `Si5351A` | `GPIO 8` | `GP4` | 4.7 kohm pull-up to +3.3 V |
| `I2C_SCL` | `Si4732-A10` + `Si5351A` | `GPIO 9` | `GP5` | Shared 400 kHz I2C bus |
| `SPI2_MOSI/SCK/MISO` | `SX1262` +22 dBm LoRa | `GPIO 11 / 10 / 12` | `GP19 / GP18 / GP16` | Dedicated RF SPI bus |
| `SX1262_CS/DIO1/BUSY` | `SX1262` LoRa Control & IRQ | `GPIO 13 / 14 / 46` | `GP17 / GP20 / GP21` | Handshake lines clear of USB |
| `SPI3_TFT` | `2.8-in ILI9341` Display | `GPIO 38 - 42`, `BL GPIO 48` | Secondary SPI0/PIO | Keeps PSRAM lines clear |
| `EC11_A/B/SW` | `EC11` Rotary Encoder | `GPIO 1 / 2 / 3` | `GP9 / GP10 / GP11` | 100 nF RC debounce caps |
| `PTT_IN` | Push-to-Talk Switch | `GPIO 17` | `GP8` | Active low to GND with pull-up |
| `TX_KILL_SNS` | Hardware TX Kill Switch | `GPIO 18` | `GP12` | Cuts RF output / Si5351 LPF gate |
| `3V3_RAIL` | 1.5 A Buck-Boost | `TPS63020` / `AP63203` | `TPS63020` / `AP63203` | Powers LoRa + TFT + Si4732 |

</details>

<details>
<summary>Click to view Firmware Flashing & C++20 App Development</summary>

### Flashing Firmware & Extending Apps

1. **Flashing Starter Image**:
   - ESP32-S3: Connect via USB-C, run `esptool.py --chip esp32s3 write_flash 0x0 our_pocket_firmware.bin`.
   - RP2040: Hold BOOTSEL while plugging USB to mount `RPI-RP2`, then drag and drop `our_pocket_firmware.uf2`.
2. **C++20 App Framework (`REGISTER_OUR_APP`)**:
   Add new custom handheld applications in five lines of code using the built-in macro in [builtin_apps.hpp](../../firmware/lite-mcu/apps/builtin_apps.hpp):

   ```cpp
   class MorseBeaconApp : public OurApp {
   public:
     void on_render(DisplayContext& ctx) override { ctx.draw_text(10, 20, "CW BEACON ON"); }
     void on_encoder(int delta) override { /* tune frequency */ }
   };
   REGISTER_OUR_APP("CW Beacon", MorseBeaconApp);
   ```

</details>

<details>
<summary>Click to view Zero-Dead-End Expansion Details</summary>

### Reusability in Future Tiers

- **Field Gateway**: Connect to [OUR-Field](OUR_FIELD.md) over USB to act as an off-grid telemetry gateway or remote packet monitor.
- **Remote Beacon**: Deploy as an autonomous solar-powered APRS or CW propagation beacon node with zero external computer required.

</details>

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [3D Printing Guide](../PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Flashing and Custom Firmware](../FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Security Policy](../../SECURITY.md)
