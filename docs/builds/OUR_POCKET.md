# Build Guide: OUR-Pocket (Tier 3 Handheld MCU)

Assemble an ultra-portable standalone handheld radio with color screen, rotary VFO, and 4-hour battery for $79 to $135.

![OUR-Pocket 4-View CAD](../../assets/cad/cad_03_our_pocket_views.png)

![OUR-Pocket Wiring Diagram](../../assets/diagrams/06_lite_mcu_pocket_wiring.png)

---

## At a Glance

| Parameter | Specification |
| :--- | :--- |
| **Tier Name** | OUR-Pocket (Class 3 Lite-MCU, Power Class P0-P1) |
| **Why Pick This One** | A rugged standalone handheld that boots in under 500 ms and requires no laptop or phone. Physical rotary knob, tactile PTT, bright 2.8-inch color screen, and multi-hour battery life. |
| **Target Budget** | $78.00 - $135.00 (Verified BOM: $79.00 - $133.25) |
| **BOM Source** | [tier3_k3_lite_our_pocket.yaml](../../hardware/bom/tier3_k3_lite_our_pocket.yaml) |
| **Parts Used** | ESP32-S3 or RP2040, Si4732 broadcast DSP, Si5351A exciter + 7-pole LPF, SX1262 LoRa module, 2.8-inch ILI9341 TFT, EC11 rotary encoder, 3.7 V LiPo, 3D printed shells |
| **Capabilities** | LW/MW/SW/FM reception, CW beaconing, sub-GHz LoRa mesh messaging, APRS telemetry, extensible C++20 app platform (`REGISTER_OUR_APP`) |
| **Portability** | True handheld (148 x 76 x 36 mm, 237 g). 4.5 hours continuous battery life from standard 18650 LiPo |
| **Assembly Time** | 30 minutes |
| **Soldering Required** | Light (pre-crimped jumper wires supported; pin headers solder in 5 minutes) |
| **Expandability** | 100% reusable. Acts as a standalone radio, an off-grid telemetry gateway for [OUR-Field](OUR_FIELD.md), or a remote CW/APRS beacon. |

---

## Bill of Materials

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

---

## 3D Printing the Handheld Shell

Print the following parts on any 3D printer:
- Front faceplate and display bezel: `our_pocket_front_shell.stl`
- Rear battery shell: `our_pocket_rear_shell.stl`
- Tuned VFO knob: `our_pocket_vfo_knob.stl`
- Recommended settings: PETG or ASA, 0.20 mm layers, 4 perimeters, 25% gyroid infill, smooth top layers on knob.

---

## Step-by-Step Assembly Instructions

### 1. Front Shell Preparation
1. Press four M3 brass heat-set inserts into the rear perimeter bosses of `our_pocket_front_shell.stl`.
2. Secure the 2.8-inch ILI9341 display panel into the front display window using four M2 screws.
3. Mount the EC11 rotary encoder and thread the panel retaining nut finger-tight.
4. Mount the tactile PTT button and hardware TX Kill switch into the left-hand grip recesses.

### 2. Electronics Carrier Assembly
Stack the MCU board, Si4732 receiver, Si5351A exciter, and SX1262 LoRa module on the interior tray. Interconnect pins using pre-crimped DuPont headers according to the wiring pinout below:

| Peripheral | Signal Line | ESP32-S3 Pin | RP2040 Pin | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **I2C Bus** | `SDA` | GPIO 8 | GPIO 4 | Shared by Si4732 and Si5351A |
| **I2C Bus** | `SCL` | GPIO 9 | GPIO 5 | 4.7 k pull-up resistors |
| **Rotary VFO**| `ENC_A` | GPIO 1 | GPIO 10 | 100 nF RC filter capacitor |
| **Rotary VFO**| `ENC_B` | GPIO 2 | GPIO 11 | 100 nF RC filter capacitor |
| **Rotary VFO**| `ENC_SW`| GPIO 3 | GPIO 12 | Step multiplier / click |
| **Safety** | `TX_KILL`| GPIO 17 | GPIO 14 | Hardware ground disconnect |
| **Safety** | `PTT_SW` | GPIO 18 | GPIO 15 | Active-low push-to-talk |
| **SPI TFT** | `MOSI` | GPIO 11 | GPIO 19 | Shared display SPI |
| **SPI TFT** | `SCK` | GPIO 12 | GPIO 18 | Shared display clock |
| **LoRa SX1262**| `NSS` | GPIO 10 | GPIO 17 | Dedicated chip select |

### 3. Battery and Safety Wiring
1. Solder the battery leads through a 2 A resettable polyfuse into the battery input of the TP4056/BQ24074 charging board.
2. Ensure the hardware TX Kill switch is wired in series with the transmit exciter power line. When toggled OFF, power to the RF driver is physically broken regardless of firmware state.
3. Slide the 18650 cell into the rear retention cradle and close the rear shell using four M3 x 12 mm screws.
4. Press `our_pocket_vfo_knob.stl` firmly onto the D-shaft of the rotary encoder.

---

## Flashing Firmware & Adding Apps

1. Connect the USB-C port to your computer.
2. Flash the base firmware via WebSerial from the Settings view in `our-daemon` or copy the `.uf2` image into the mounted bootloader drive (see [Flashing and Custom Firmware](../FLASHING_AND_CUSTOM_FIRMWARE.md)).
3. **Write Your Own App**: Add custom handheld apps in pure C++20 using the single-macro registration API:

```cpp
#include "our_pocket_app.hpp"

class MyBeaconApp : public our_fw::AppBase {
public:
    void on_draw(our_fw::Display& lcd) override {
        lcd.print_str(10, 20, "OUR-Pocket Beacon Active");
    }
    void on_ptt_press() override {
        our_fw::send_lora_packet("OUR-POCKET ALIVE");
    }
};

REGISTER_OUR_APP(MyBeaconApp);
```

---

## The Zero-Dead-End Expansion Guarantee

Your `OUR-Pocket` hardware remains an essential station tool as you grow:
1. Deploy `OUR-Pocket` in the field as an autonomous LoRa sensor beacon or weather station reporting back to [OUR-Field](OUR_FIELD.md).
2. Use `OUR-Pocket` as a dedicated CW keyer or field monitor to check transmit purity and local repeaters while operating high-power stations.
3. Connect an outdoor wire antenna or magnetic loop via the top SMA port to receive worldwide shortwave broadcasts.

---

## Related Documentation

- [Project Overview](../../README.md)
- [Build Guides Index](README.md)
- [Radio Tiers Comparison](../RADIO_TIERS.md)
- [OUR-Field Build Guide](OUR_FIELD.md)
- [Flashing and Custom Firmware](../FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Wiring and Commissioning Guide](../WIRING_AND_COMMISSIONING_GUIDE.md)
- [Security Policy](../../SECURITY.md)
