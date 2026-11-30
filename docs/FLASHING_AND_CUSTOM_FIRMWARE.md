# Flashing and Custom Firmware Guide

Open Universal Radio makes re-flashing built-in variants and writing your own custom firmware accessible across laptops, Raspberry Pi / mini PCs, the RP2040 Safety Controller, and `OUR-Pocket` handhelds.

---

## Part 1: Flashing Official Firmware Variants

### Available Variants

| Variant | Target Hardware | Purpose |
| :--- | :--- | :--- |
| `full` | Desktop, N100, Pi 4 | Default RX + TX, Open policy mode |
| `ham` | Desktop, N100, Pi 4 | Amateur radio layout, station ID timer, ADIF logbook |
| `strict` | Desktop, N100, Pi 4 | PIN-locked band-plan enforcement for clubs and schools |
| `receive-only` | Desktop, N100, Pi 4 | Transmit logic compiled out completely |
| `classroom` | Desktop, N100, Pi 4 | Simulator-only transmit, simplified beginner tiles |
| `kiosk` | Pi 4 / 800x480 Screen | Boots straight into one locked task full-screen |
| `tethered` | Headless Box | Web API and headless UI server only |
| `lite-mcu` | ESP32-S3 / RP2040 | Class 3 handheld firmware (`OurAppFramework`) |
| `safety-controller` | RP2040 Pico | Hardware P1-P4 amplifier interlock & analog SWR controller |

### Method A: Web UI Reflasher & Dry-Run Check
1. Open **Settings -> Firmware Manager** in the Open Universal Radio UI.
2. Select your target device (`Pi 4`, `N100`, `ESP32-S3`, `RP2040 Safety Controller`) and firmware variant.
3. Click **Verify & Flash** (Chrome/Edge WebSerial manifest preview or SHA-256 dry-run rollback verification). Both ESP32-S3 dual OTA slots (`ota_0`/`ota_1`) and Raspberry Pi `tryboot` partitions automatically roll back if a new image fails its boot self-check.

### Method B: RP2040 Drag-and-Drop (`.uf2`)
1. Hold the white **BOOTSEL** button on the RP2040 Pico while plugging USB into your computer.
2. Release when the `RPI-RP2` USB drive mounts (works cleanly on Windows, macOS, and Linux with zero drivers).
3. Package `our_safety_controller.uf2` from a compiled binary using [build_uf2.py](../firmware/safety-controller/build_uf2.py) (`--input-bin <compiled.bin>`; `--sim-test-stub` is test-only) or release assets, then drag the `.uf2` file onto `RPI-RP2`. The board reboots automatically.

### Method C: Raspberry Pi 4 A/B `tryboot` & N100 Updates
Use [pi_ab_image.sh](../firmware/os-image/pi_ab_image.sh) (`--dry-run` inspects partition table safely) or [n100_image.sh](../firmware/os-image/n100_image.sh) to build A/B rollback disk images. On Raspberry Pi, slot B becomes permanent only after `our-daemon --self-test` exits cleanly; otherwise power-cycling restores slot A.

### Method D: Flashing `OUR-Pocket` (`ESP32-S3` / `RP2040`) via PlatformIO
The C++20 `OurAppFramework` compiles natively on your PC (`sim_host`) out of the box. [platformio.ini](../firmware/lite-mcu/platformio.ini) configures `qio_opi` memory for ESP32-S3-N16R8; add your board peripheral driver libraries (`PU2CLR SI4735`, `Etherkit Si5351`, `RadioLib`, `TFT_eSPI`), plug in USB-C, and run `pio run -e esp32s3_ab_ota -t upload`.

---

## Part 2: Build Your Own Custom Firmware in 5 Minutes

### 1. Custom Handheld App (1-File C++20 SDK)

Every `OUR-Pocket` app implements `our_fw::OurApp` from [our_fw_sdk.hpp](../firmware/lite-mcu/include/our_fw_sdk.hpp) and registers itself with a single macro:

```cpp
#include "our_fw_sdk.hpp"

class MyBeaconApp final : public our_fw::OurApp {
public:
  const char* id() const override { return "custom.my_beacon"; }
  const char* title() const override { return "My Beacon"; }
  void on_enter(our_fw::RadioBus& bus) override {
    bus.si4732.tune_khz(98500, our_fw::BroadcastMode::Fm);
  }
  void on_event(our_fw::RadioBus& bus, const our_fw::RadioEvent& event) override {
    if (event.type == our_fw::EventType::KnobTurn && event.delta != 0) {
      bus.si4732.tune_khz(bus.si4732.freq_khz() + static_cast<uint32_t>(event.delta * 100), our_fw::BroadcastMode::Fm);
    }
  }
  void on_render(const our_fw::RadioBus& bus, our_fw::OurCanvas& canvas) override {
    canvas.clear();
    canvas.draw_text(0, title());
    (void)bus;
  }
};

REGISTER_OUR_APP(MyBeaconApp)
```

Scaffold a new app instantly using [our_fw_new.py](../firmware/sdk-templates/our_fw_new.py):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind mcu-app --name my_scanner --out firmware/lite-mcu/apps
```

Hardware drivers enforce physical safety automatically: calling `bus.si5351.enable_tx_output(freq_hz)` is refused unless `bus.si5351.set_lpf_engaged(band_mhz)` has been verified for that band. Test your custom app locally in the native C++20 PC simulator (`firmware/lite-mcu/sim_host/test_firmware.cpp`) before flashing to hardware.

### 2. Custom Safety Controller Hook (Rust `no_std`)

To customize auxiliary checks or fault relays on the P1-P4 Safety Controller without touching the immutable safety watchdog core, implement `SafetyHook` in [firmware/safety-controller/src/lib.rs](../firmware/safety-controller/src/lib.rs):
- `on_boot()`: configure custom GPIO defaults on startup.
- `pre_key_check(inputs, state)`: enforce additional user preconditions before keying permits RF.
- `on_fault(reason)`: trigger auxiliary buzzer or remote dry contact on latch.
- `on_tick(state, outputs)`: inspect or mirror final safety state per tick.

The underlying `our-safety` finite state machine remains unmodified and continues enforcing the physical interlock loop and `< 1 ms` SWR cutoff.

### 3. Custom WASM DSP Plugin (Rust)

Create a zero-dependency WebAssembly signal decoder or spectrum plugin using [our_fw_new.py](../firmware/sdk-templates/our_fw_new.py):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind wasm-dsp --name my_decoder --out generated
```

1. Edit `generated/my_decoder/src/lib.rs` implementing `our_dsp_init(sample_rate_hz)` and `our_dsp_process_iq(...)`.
2. Build with `cargo build --target wasm32-unknown-unknown --release`.
3. Preview and verify your plugin workflow inside **Settings -> AI Workbench** or read the full recipe in [Customization Guide](CUSTOMIZATION_GUIDE.md).

### 4. Custom UI Interface Pack (Zero Code)

Customize colors, fonts, screen layouts, and home tiles using `--kind interface-pack`:
1. Edit the generated YAML manifest matching [interface_pack.schema.json](../contracts/schemas/interface_pack.schema.json).
2. Drop it into `data/packs/` and validate with `python -m software.workbench.profile_validator --all data` ([profile_validator.py](../software/workbench/profile_validator.py)). Declared permissions (`receive`, `audio`, `transmit_request`) are audited before activation, and the top Safety Strip remains locked and visible in all packs.

---

## Related Documentation

- [Project Overview](../README.md)
- [Customization Guide](CUSTOMIZATION_GUIDE.md)
- [Hardware Setup and Drivers](HARDWARE_SETUP_AND_DRIVERS.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Wiring and Commissioning Guide](WIRING_AND_COMMISSIONING_GUIDE.md)
- [Accessories Guide](ACCESSORIES_GUIDE.md)
- [System Architecture](ARCHITECTURE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Designer Guide](DESIGNER_GUIDE.md)
