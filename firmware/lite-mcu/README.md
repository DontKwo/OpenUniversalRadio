# Class 3 Lite-MCU Firmware (`OurAppFramework`)

C++20 firmware and single-macro application SDK targeting ESP32-S3 (dual `ota_0`/`ota_1` partitions with automatic rollback) and RP2040 Pico.

## Single-Macro Custom App SDK

Define a subclass of `our_fw::OurApp` and register it with one macro:

```cpp
REGISTER_OUR_APP(MyCustomApp)
```

- [our_fw_sdk.hpp](include/our_fw_sdk.hpp): Core `OurApp`, `OurCanvas`, `RadioBus`, `Si4732Driver`, `Si5351Driver` (enforces `set_lpf_engaged(band_mhz)` before TX output), `Sx1262Driver`, and `OtaManager` (rolls back on 3 consecutive unconfirmed boots).
- [builtin_apps.hpp](apps/builtin_apps.hpp): 5 built-in apps (`BroadcastReceiverApp`, `BeaconTxApp`, `LoraMessengerApp`, `BandScannerApp`, `OtaDiagnosticsApp`).
- [example_custom_app.hpp](apps/example_custom_app.hpp): Minimal `WeatherAlertApp` example.
- [partitions_ab.csv](partitions_ab.csv): ESP32-S3 A/B OTA partition layout.

## Native PC Simulator Verification

Compile and run with strict C++20 warnings:

```bash
g++ -std=c++20 -Wall -Wextra -Werror -Iinclude -Isrc -Iapps sim_host/test_firmware.cpp -o sim_host/test_firmware
./sim_host/test_firmware
```

## Related Documentation

- [Project Overview](../../README.md)
- [System Architecture](../../docs/ARCHITECTURE.md)
- [Design Document](../../docs/DESIGN_DOCUMENT.md)
