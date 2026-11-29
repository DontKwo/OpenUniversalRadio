# Third-Party Notices

Open Universal Radio (OUR) software is licensed under the [MIT License](LICENSE), and OUR hardware/CAD/schematics are licensed under [CERN-OHL-S-2.0](hardware/LICENSE-HARDWARE).

## Software Dependencies & Reused External Projects

| Component / Crate / Library | License | Role & Boundary |
| :--- | :--- | :--- |
| Rust standard ecosystem (`tokio`, `axum`, `serde`, `serde_yaml`, `serde_json`, `tower-http`, `tracing`, `clap`, `thiserror`) | MIT / Apache-2.0 | Daemon server, WebSocket streaming, YAML/JSON contracts, CLI |
| Svelte 4, Vite 5, TypeScript | MIT | Responsive browser & 800x480 touchscreen interface |
| NumPy, Matplotlib, Pillow, PyYAML, Pydantic, Playwright | BSD / PSF / MIT / Apache-2.0 | Parametric CAD/STL generation, schematics, AI Workbench, E2E verification |
| PlatformIO / ESP32 / RP2040 HAL headers (target builds) | Apache-2.0 / BSD-3-Clause | Optional hardware MCU SDK compilation targets |
| External decoders (`SatDump`, `readsb`, `rtl_433`, `direwolf`, `multimon-ng`, `AIS-catcher`, `wsjtx`, `Hamlib`, `SoapySDR`) | GPL-2.0 / GPL-3.0 / LGPL-2.1 | Invoked strictly as separate external subprocesses or optional OS packages; never statically linked into the MIT binary |
| ITU Radio Regulations (2024 Edition) Band Citations | Public regulatory reference | Citations in [hardfloor.yaml](data/hardfloor.yaml) verified prior to release |

## Related Documentation

- [Project Overview](README.md)
- [MIT License](LICENSE)
- [Hardware License](hardware/LICENSE-HARDWARE)
- [Security Policy](SECURITY.md)
- [System Architecture](docs/ARCHITECTURE.md)
