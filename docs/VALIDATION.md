# Validation Report

This document records verified electrical, mechanical CAD/STL, firmware, software stack, and live UI validation results for Open Universal Radio.

---

## Executive Summary

| Verification Domain | Artifact or Suite | Result | Scope Covered |
| --- | --- | --- | --- |
| Rust Core Workspace | [software/rust/Cargo.toml](../software/rust/Cargo.toml) | 62 passed | All workspace crates + embedded asset extraction under offline build |
| Receive-Only Compile Variant | [our-transmit](../software/rust/crates/our-transmit/src/lib.rs) | 2 passed | No-default-features receive-only build gate |
| `#![no_std]` Safety Core Check | [our-safety](../software/rust/crates/our-safety/src/lib.rs) | Passed (`cargo check`) | Host-independent `no_std` core compile gate |
| Daemon Startup Self-Test | [our-daemon](../software/rust/crates/our-daemon/src/main.rs) | 7/7 checks passed | Contracts, Hard Floor, Safety FSM, FFT, Planner, OUR-Sim, Embedded UI |
| Safety Controller Firmware | [safety-controller](../firmware/safety-controller/Cargo.toml) | 5 passed | RP2040 pin map, hardware interlock, SWR latch, custom hook |
| WASM DSP Plugin SDK | [wasm-dsp-plugin](../firmware/sdk-templates/wasm-dsp-plugin/Cargo.toml) | 2 passed + `.wasm` built | Plugin metadata, tone detection, `wasm32-unknown-unknown` release |
| Lite-MCU C++20 Firmware | [lite-mcu](../firmware/lite-mcu/sim_host/test_firmware.cpp) | Passed (`host_sim`, `esp32s3`, `rp2040`) | `-Wall -Wextra -Werror` across 6 apps and `OUR-SCH-006` pin uniqueness |
| CAD & STL Mechanical Suite | [test_cad_mechanical.py](../tests/test_cad_mechanical.py) | 146 passed | 14 `.scad`, 30 watertight `.stl`, 9 `.png` engineering sheets |
| Hardware, RF & BOM Suite | [test_hardware_engineering.py](../tests/test_hardware_engineering.py) | 20 passed | 8 BOMs, 6 netlists, 12 diagrams, Friis/IIP3/OET-65/thermal |
| Workbench & Flasher Suite | [test_workbench.py](../tests/test_workbench.py) | 13 passed | Schema/physics guards, approval gates, UF2/OTA roundtrip |
| Svelte UI Typecheck & Unit | [software/ui/package.json](../software/ui/package.json) | 0 errors + 8 passed | `svelte-check` (0 warnings) and Vitest UI invariants |
| Live Browser & Binary E2E | [test_gui_e2e.py](../tests/test_gui_e2e.py) | 5 passed | Desktop, Transmit/Safety, 800x480 Bezel, 360px Mobile, isolated standalone `--self-test` |

| Real Radio Hardware | none | Not tested | No receiver, transmitter or firmware target has been run on hardware |

---

## Electrical, RF Physics & Documentation Checks

1. **BOMs & Budgets**: Validated 8 YAML BOM files under [hardware/bom/](../hardware/bom/tier0_k0_simulator.yaml) (`tier0_k0_simulator.yaml` through `tier6_k6_k7_our_apex.yaml` plus `accessories.yaml`) with at least 2 supplier alternatives per slot and exact total arithmetic checks (`test_hardware_engineering.py`).
2. **Netlists & Schematics**: Validated 6 YAML netlists under [hardware/schematics/netlists/](../hardware/schematics/netlists/01_system_architecture_tiers.yaml), verifying full 9-pin DE-9 Safety/Amplifier harness definitions and generating 6 SVG + 6 PNG diagrams under [assets/diagrams/](../assets/diagrams/01_system_architecture_tiers.png) with zero text label overlaps.
3. **RF Physics & Safety Calculators**: Verified Friis cascaded noise figure ordering sensitivity, coherent IIP3 cascade and OIP3 conversion, drive ladder attenuator and overdrive blocks, FCC OET-65 safe-distance calculations across 7 frequency bands (1 MHz to 2400 MHz), battery runtime models, DC wiring voltage drop and ampacity, and PA heatsink junction temperatures (`test_hardware_engineering.py` and [transmit_test.rs](../software/rust/crates/our-transmit/tests/transmit_test.rs)).

---

## Mechanical CAD & STL Validation

1. **Parametric CAD & Watertight STL Export**: Verified all 14 OpenSCAD models under [hardware/cad/scad/](../hardware/cad/scad/our_field.scad) and all 30 binary STL files under [hardware/cad/stl/](../hardware/cad/stl/our_field_assembly.stl).
2. **Manifold & Printability Gates**: Every STL passed strict 2-manifold edge-incidence and single/multi-component checks (`test_every_stl_strictly_watertight_manifold`). All 17 printable split parts (including `acc_safety_controller_lid.stl`) satisfy `components == 1` and fit inside a 220 mm print bed (split base panels <= 215 mm) with verified 0.25 mm sliding dovetail clearance against [cad_specs.py](../hardware/cad/cad_specs.py).
3. **Shaded Engineering Sheets**: Verified all 9 high-DPI shaded PNG orthographic and isometric sheets under [assets/cad/](../assets/cad/cad_01_lineup_comparison.png).

---

## Core Rust Stack, Data Contracts & Safety Boundary

1. **Data Bundle Schema & Physics Integrity**: Validated YAML files under `data/` (21 hardware profiles, 12 task recipes, 6 scenarios, 6 interface packs, `hardfloor.yaml`, `bandplans/us.yaml`, and `config/default_config.yaml`) against JSON Schemas under [contracts/schemas/](../contracts/schemas/config.schema.json) via [profile_validator.py](../software/workbench/profile_validator.py) and `our-contracts`.
2. **ITU RR 2024 Hard Floor**: Verified all 55 ITU RR 2024 restricted entries block transmit on live antennas by both center frequency and emission bandwidth / LO leakage / image overlap, while preserving `1240-1300 MHz` and `4990-5000 MHz` open exclusions (`our-hardfloor` 11 tests). Dummy-load and simulator paths return explicit diagnostic flags (`WOULD BLOCK ON ANTENNA` with ITU citation).
3. **Safety FSM & Interlock**: Verified power-up `Off` invariant, `Off -> SafeIdle -> ArmedDummy/ArmedLive -> Keyed` transitions, sub-millisecond analog SWR comparator latch requiring manual reset, halted-firmware interlock drop, and watchdog/thermal fault matrix across both [our-safety](../software/rust/crates/our-safety/tests/safety_test.rs) (8 tests) and [safety-controller](../firmware/safety-controller/src/lib.rs) (5 tests).
4. **DSP, Planner, HAL, Simulator & HTTP/WS Daemon**: Verified radix-2 FFT accuracy, AM/FM/SSB/CW modulation roundtrips, rewindable IQ SigMF capture, honesty-first antenna scoring, harmonic LPF suppression in `our-sim`, and every OpenAPI endpoint plus binary WebSocket spectrum frames in `our-daemon`.

---

## Reflashable Firmware & SDK Verification

1. **Safety Controller (`RP2040`)**: Verified `#![no_std]` safety crate tests (5 passed), RP2040 GPIO pin uniqueness against schematic `OUR-SCH-003`, custom veto hook integration, UF2 block roundtrip encoding, and corruption detection (`test_workbench.py`).
2. **Lite-MCU C++20 SDK (`OurAppFramework`)**: Compiled `firmware/lite-mcu/sim_host/test_firmware.cpp` with `-std=c++20 -Wall -Wextra -Werror` across `host_sim`, `BOARD_ESP32S3=1`, and `BOARD_RP2040=1` targets, verifying all 6 registered apps plus schematic `OUR-SCH-006` pin uniqueness (`BoardPinMap`). Also verified OTA dual-slot A/B manifest rollback and WebSerial packaging (`test_workbench.py`).
3. **WASM DSP Plugin SDK**: Verified unit tests (2 passed) and built `wasm32-unknown-unknown` release artifact cleanly offline.
4. **Template Workbench Safety Pipeline**: Verified schema/physics rejection of unphysical profiles, Nyquist violations, WCAG contrast failures, auto-installation of valid RX/UI assets, and mandatory human approval gates before saving or activating transmit-capable profiles (`test_workbench.py`).

---

## Web UI, Accessibility & Live Browser E2E Verification

1. **Static Hygiene & Compilation**: `npx svelte-check --tsconfig ./tsconfig.json` reported 0 errors and 0 warnings; `vitest run` passed all 8 unit tests verifying zero hardcoded hex colors outside theme tokens, zero `console.log` calls, pure ASCII sources, and button test IDs.
2. **Real-Daemon Playwright Suite**: Executed 5 end-to-end tests against compiled `our-daemon.exe` across desktop (`1280x800`), Portable Bezel (`800x480`), mobile (`360px`) viewports, and an isolated empty working directory verifying embedded `data/` + embedded Web UI self-test & serving, logging interactive controls in [ui_evidence.json](../ui_evidence.json) and saving 5 screenshots under [assets/screenshots/](../assets/screenshots/01_desktop_explore.png):
   - Live FFT waterfall and click-to-tune navigation across views and theme packs
   - `121.5 MHz` Hard Floor check showing `SIM/DUMMY: WOULD BLOCK ON ANTENNA` and `Citation: ITU RR 5.200; Appendix 15`, plus Safe/Arm/Key interlock and simulated fault injection
   - `800x480` touchscreen bezel VFO stepping/PTT and `360px` single-column mobile navigation
   - Template Workbench YAML validation/dry-run and Firmware catalog/dry-run flows

---

## Related Documentation

- [Project Overview](../README.md)
- [Design Document](DESIGN_DOCUMENT.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
- [BOM & Budgets](BOM_AND_BUDGETS.md)
- [Hardware Engineering](HARDWARE_ENGINEERING.md)
- [Developer Guide](DEVELOPMENT.md)
- [Maintainer Guide](MAINTAINER_GUIDE.md)
