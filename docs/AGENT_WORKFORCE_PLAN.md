# Agent Workforce Plan

This document defines the specialist engineering roles, strict workspace ownership boundaries, data contracts, verification gates, and Chief Engineer review criteria for Open Universal Radio (OUR).

## Engineering Organizational Structure

```
Chief & Sole Systems Engineer (Architecture, Contracts, Integration, Final Audit)
  |-- 1. Electrical & RF Engineer         -> hardware/bom/, hardware/schematics/, assets/diagrams/
  |-- 2. Mechanical & CAD Engineer        -> hardware/cad/, assets/cad/, tests/test_cad_mechanical.py
  |-- 3. Core Rust, DSP & Sim Engineer    -> software/rust/, data/
  |-- 4. Embedded Firmware & SDK Engineer -> firmware/, software/workbench/, tests/test_workbench.py
  |-- 5. Frontend GUI & UX Engineer       -> software/ui/
  +-- 6. Verification & QA Engineer       -> tests/test_gui_e2e.py, docs/VALIDATION.md, .github/workflows/ci.yml
```

## Workstream Specifications & File Ownership

### 1. Electrical & RF Engineer
- **Owned Paths**: `hardware/bom/`, `hardware/schematics/`, `assets/diagrams/`, [BOM and Budgets](BOM_AND_BUDGETS.md), [Hardware Engineering](HARDWARE_ENGINEERING.md), `software/workbench/rf_engineering.py`, `tests/test_hardware_engineering.py`.
- **Deliverables**:
  - 7 tiered YAML BOMs (`tier0` through `tier6`) plus `accessories.yaml` with at least two independent sourced alternatives per slot, pricing, power draw, mass, and thermal limits.
  - Machine-readable netlists (`hardware/schematics/netlists/*.yaml`) and 6 publication-grade wiring diagrams in both SVG and PNG (`assets/diagrams/01_*` to `06_*`).
  - Typed RF physics library validating Friis cascade noise figure/IIP3, drive-ladder attenuation, FCC OET-65 RF exposure safe distances, AWG DC voltage drop, LiFePO4 battery runtime, and PA heatsink junction temperature.
- **Acceptance Gate**: `pytest tests/test_hardware_engineering.py` passes with zero warnings and zero BOM inconsistencies.

### 2. Mechanical & CAD Engineer
- **Owned Paths**: `hardware/cad/`, `assets/cad/`, `tests/test_cad_mechanical.py`.
- **Deliverables**:
  - Pure-Python parametric solid mesh kernel (`mesh_kernel.py`) enforcing strictly watertight 2-manifold closed shells (zero open edges, positive signed volume, outward unit normals).
  - Parametric OpenSCAD `.scad` source files plus binary `.stl` assemblies and split printable sub-parts (<= 220 x 220 x 220 mm print volume, >= 2.4 mm wall thickness, M3 brass heat-set insert bosses, 0.25 mm sliding clearance) for 5 radio configurations (`OUR-Nano`, `OUR-Pocket`, `OUR-Field`, `OUR-Pro`, `OUR-Apex`) and 8 modular accessories.
  - 9 high-DPI multi-view shaded engineering CAD sheets (`assets/cad/cad_01_*` to `cad_09_*`), including exploded assembly and thermal duct views.
- **Acceptance Gate**: `pytest tests/test_cad_mechanical.py` verifies 100% STL manifold integrity, bed envelope, mating clearance, and component non-interference.

### 3. Core Rust, DSP & Sim Engineer
- **Owned Paths**: `software/rust/`, `data/`.
- **Deliverables**:
  - Single-source YAML data sets: `data/hardfloor.yaml` (full ITU RR 2024 entries), `data/bandplans/us.yaml`, 18 hardware profiles, 12 starter tasks, 6 OUR-Sim scenarios, 6 interface pack manifests, and `data/config/default_config.yaml`.
  - Rust workspace crates (`our-contracts`, `our-safety` as `#![no_std]`, `our-hardfloor`, `our-transmit`, `our-dsp`, `our-hal`, `our-sim`, `our-planner`, `our-daemon`) supporting compile-time variant feature flags.
  - Real `axum` REST + WebSocket daemon with `--self-test` diagnostic mode and graceful shutdown.
- **Acceptance Gate**: `cargo test --workspace` and `our-daemon --self-test` pass 100%.

### 4. Embedded Firmware & SDK Engineer
- **Owned Paths**: `firmware/`, `software/workbench/` (excluding `rf_engineering.py`), `tests/test_workbench.py`.
- **Deliverables**:
  - RP2040 Safety Controller `no_std` Rust crate reusing `our-safety` plus customizable `SafetyHook` trait and `.uf2` packager.
  - Class 3 Lite-MCU C++20 firmware (`OurAppFramework`) for ESP32-S3 (A/B OTA partitions) and RP2040, featuring 1-macro app registration (`REGISTER_OUR_APP`), Si4732/Si5351/SX1262 drivers with hardware LPF guard, 5 built-in apps, example custom app, and native C++20 PC simulator.
  - Working Rust WASM DSP plugin (`wasm32-unknown-unknown`), OS A/B image builders (`tryboot` for Pi 4 and x86 N100 installer), one-command SDK scaffolder (`our_fw_new.py`), and Python AI Workbench + Firmware Flasher suite.
- **Acceptance Gate**: Native C++20 firmware tests pass under `-Wall -Wextra -Werror`, `wasm32-unknown-unknown` plugin compiles cleanly, and `pytest tests/test_workbench.py` passes 100%.

### 5. Frontend GUI & UX Engineer
- **Owned Paths**: `software/ui/`.
- **Deliverables**:
  - Responsive TypeScript + React 19 + `@dontkwo/astryx-ui` StyleX + Vite SPA styled exclusively through central tokens (`theme.ts` and `packages/astryx-ui`) across 6 themes (Modern Dark, Modern Light, High-Contrast WCAG AA, Retro Dial, Dark Tactical, Large-Print).
  - Unhideable Safety Strip, Desktop / 800x480 Portable Bezel / 360px Mobile skin switcher, live WebSocket spectrum/waterfall, all 10 home tiles, Config/YAML editor, Firmware Reflasher, AI Workbench permissions diff UI, God-Mode Simulator drawer, Self-Test modal, and "Why?" glossary.
- **Acceptance Gate**: Production build succeeds cleanly with zero TypeScript errors and zero hardcoded style literals outside theme files.

### 6. Verification & QA Engineer
- **Owned Paths**: `tests/test_gui_e2e.py`, `assets/screenshots/`, [Validation Report](VALIDATION.md), `.github/workflows/ci.yml`.
- **Deliverables**:
  - Automated Playwright E2E harness exercising live `our-daemon` + built UI across Desktop, Portable Bezel, and Mobile viewports, all 6 themes, TX Hard Floor / Safety Controller fault injection, Self-Test, Configurator, Firmware dry-run, and AI Workbench.
  - Real verified application screenshots synced into `assets/screenshots/`.
  - Single unified GitHub Actions workflow `.github/workflows/ci.yml`.
- **Acceptance Gate**: Full Playwright suite passes with zero console/page errors, zero layout overlaps, strict linter reports `"None. Lint clean."`, and link checker reports zero broken links.

## Chief Engineer Review Protocol

1. Verify every interface conforms to JSON Schemas under `contracts/schemas/` and OpenAPI endpoints in [openapi.yaml](../contracts/openapi.yaml).
2. Inspect every generated CAD render, wiring diagram, and GUI screenshot visually before publishing.
3. Audit `our-hardfloor`, `our-safety`, and `our-transmit` to confirm zero bypass vectors and unconditional hardware interlock priority.
4. Confirm every non-ASCII character, AI filler phrase, debug print, and broken cross-link is eliminated across the repository.

## Related Documentation

- [Project Overview](../README.md)
- [Design Document](DESIGN_DOCUMENT.md)
- [System Architecture](ARCHITECTURE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Validation Report](VALIDATION.md)
