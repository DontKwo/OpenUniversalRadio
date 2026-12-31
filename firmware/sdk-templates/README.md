# Open Universal Radio SDK Templates

Starter templates and scaffolding generator for extending Open Universal Radio across DSP plugins, Class 3 MCU apps, interface packs, and hardware profiles.

## Templates

- [wasm-dsp-plugin/src/lib.rs](wasm-dsp-plugin/src/lib.rs): Zero-dependency `#![no_std]` Rust WASM DSP plugin implementing a complex Goertzel tone detector (`our_plugin_info`, `our_dsp_init`, `our_dsp_process_iq`).
- [custom-mcu-app/my_app.hpp](custom-mcu-app/my_app.hpp): Single-macro `REGISTER_OUR_APP` template for `OurAppFramework`.
- [custom-interface-pack/pack.yaml](custom-interface-pack/pack.yaml): Schema-valid high-contrast UI pack manifest.
- [custom-hardware-profile/profile.yaml](custom-hardware-profile/profile.yaml): Schema-valid hardware profile template.
- [our_fw_new.py](our_fw_new.py): One-command template scaffolder.

## Build WASM Plugin

```bash
cargo build --manifest-path firmware/sdk-templates/wasm-dsp-plugin/Cargo.toml --target wasm32-unknown-unknown --release
cargo test --manifest-path firmware/sdk-templates/wasm-dsp-plugin/Cargo.toml
```

## Related Documentation

- [Project Overview](../../README.md)
- [System Architecture](../../docs/ARCHITECTURE.md)
- [Design Document](../../docs/DESIGN_DOCUMENT.md)
