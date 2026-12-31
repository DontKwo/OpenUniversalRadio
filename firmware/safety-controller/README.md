# Hardware Safety Controller Firmware (RP2040)

Standalone `#![no_std]` Rust crate enforcing physical PA keying interlocks, heartbeat supervision, time-out timer protection, relay route verification, and analog SWR trip latching for P1-P4 external amplifiers.

## Architecture

- [safety_core.rs](src/safety_core.rs): Pure `#![no_std]` finite state machine matching the `our-safety` contract (`PowerUpOff`, `Disarmed`, `ArmedIdle`, `KeyedDummyLoad`, `KeyedAntenna`, `FaultLatched`).
- [pins.rs](src/pins.rs): Canonical RP2040 GPIO assignment map for DE-9 control signals, relay sense lines, analog SWR latch, TPS3823 external watchdog kick, BCD band outputs, and forward/reflected/thermal/supply ADCs.
- [lib.rs](src/lib.rs): Exposes the `SafetyHook` trait for builder-specific pre-key checks and fault telemetry callbacks.
- [our_safety_controller.rs](src/bin/our_safety_controller.rs): `#![no_std]` `#![no_main]` RP2040 HAL binary entry point driving `Rp2040SafetyPins` relays, fault/TX LEDs, and watchdog kick (`--features rp2040-hal`).
- [build_uf2.py](build_uf2.py): Packages compiled firmware (`.bin` or `.elf`) into RP2040 UF2 blocks (`0xE48BFF56`) with a SHA-256 manifest.

## Host Verification and RP2040 Build

Run the native safety state machine tests and build the flashable RP2040 `.uf2` target (untested on physical silicon):

```bash
cargo test --manifest-path firmware/safety-controller/Cargo.toml
rustup target add thumbv6m-none-eabi
cargo build --manifest-path firmware/safety-controller/Cargo.toml --target thumbv6m-none-eabi --features rp2040-hal --release
python firmware/safety-controller/build_uf2.py --input-elf firmware/safety-controller/target/thumbv6m-none-eabi/release/our_safety_controller --output dist/our_safety_controller.uf2
```

## Related Documentation

- [Project Overview](../../README.md)
- [System Architecture](../../docs/ARCHITECTURE.md)
- [Design Document](../../docs/DESIGN_DOCUMENT.md)
