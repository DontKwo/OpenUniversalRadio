# Developer Guide

This guide covers building, running, testing, and extending Open Universal Radio from source across Rust, TypeScript/Svelte, C++20, and Python toolchains.

---

## Toolchain Requirements

- **Rust**: 1.90+ (`cargo`, `rustc`) with `wasm32-unknown-unknown` target installed (`rustup target add wasm32-unknown-unknown`)
- **Node.js**: 18.12+ and `npm` 8+ (UI dependencies pinned to Vite 5.4 / Svelte 4.2 for Node 18 compatibility)
- **C++ Compiler**: `g++` (GCC 13+ / MinGW64 / Clang 16+) supporting `-std=c++20` for native firmware simulator tests
- **Python**: 3.12+ with `numpy`, `matplotlib`, `pillow`, `pyyaml`, `pydantic`, `pytest`, `playwright` invoked via [Astral `uv`](UV_INSTALLATION.md)

---

## Building and Running Locally

From the repository root, run the unified 1-command launcher:

```bash
npm start      # Build UI + daemon if missing and launch http://127.0.0.1:8080
npm run lan    # Serve on 0.0.0.0:8080 for companion phones and tablets
npm run dev    # Run our-daemon (:8080) + Vite hot-reload (:5173)
npm run verify       # Full local CI: UI, Rust, C++, Python + Playwright E2E, linter, links
npm run verify:fast  # Same without the Playwright E2E
```

`verify` reads `OUR_PYTHON` (Python 3.12 with the test packages) and `ADT_ROOT` (ai-dev-tools checkout) when they are not auto-detected.

### 1. Build the Web Interface (`software/ui`)

```bash
cd software/ui
npm install
npx svelte-check
npm run build
```

### 2. Build and Run `our-daemon` (`software/rust`)

```bash
cd software/rust
cargo build --release --bin our-daemon
./target/release/our-daemon --data-dir ../../data --ui-dir ../ui/dist --port 8080
```

Open `http://127.0.0.1:8080` in any browser. To verify daemon health headlessly without opening a server port:

```bash
./target/release/our-daemon --self-test --data-dir ../../data --ui-dir ../ui/dist
```

Compile-time firmware variants use Cargo feature flags (`--no-default-features --features receive-only`, `strict`, `classroom`, `ham`, `kiosk`, `tethered`, `simulator`).

---

## Automated Verification Suites

### Rust Workspace & Embedded Safety Core

```bash
cd software/rust
cargo test --workspace
cargo test --manifest-path ../../firmware/safety-controller/Cargo.toml
cargo build --manifest-path ../../firmware/sdk-templates/wasm-dsp-plugin/Cargo.toml --target wasm32-unknown-unknown --release
```

### C++20 Class 3 Lite-MCU Firmware Native Simulator

```bash
g++ -std=c++20 -Wall -Wextra -Werror -Ifirmware/lite-mcu/include -Ifirmware/lite-mcu/src -Ifirmware/lite-mcu/apps firmware/lite-mcu/sim_host/test_firmware.cpp -o build_fw_test
./build_fw_test
```

### Python Engineering, CAD/STL, Workbench & Playwright GUI E2E Tests

Run Python suites through `uv --no-project` with the configured Python interpreter (replace `<python_exe>` with your local Python 3.12 interpreter path):

```bash
uv run --no-project --python "<python_exe>" python hardware/schematics/generate_diagrams.py
uv run --no-project --python "<python_exe>" python hardware/cad/generate_cad.py
uv run --no-project --python "<python_exe>" python -m pytest tests/ -v
```

---

## Repository Layout

- `contracts/` - OpenAPI 3.1 spec and JSON Schemas for configs, hardware profiles, tasks, scenarios, Hard Floor, interface packs, and firmware manifests.
- `data/` - Canonical YAML hardware profiles, ITU RR 2024 Hard Floor rules, US band plan, starter tasks, OUR-Sim scenarios, and interface packs.
- `hardware/` - Multi-tier YAML BOMs (`bom/`), netlists and schematic generators (`schematics/`), parametric `.scad` sources and watertight `.stl` meshes (`cad/`).
- `firmware/` - RP2040 Safety Controller Rust crate, ESP32-S3/RP2040 C++20 `OurAppFramework`, Raspberry Pi/N100 A/B OS image scripts, and custom firmware SDK templates.
- `software/rust/` - Multi-crate Rust daemon, DSP, HAL, OUR-Sim, Hard Floor, Safety FSM, Planner, and Transmit Service.
- `software/ui/` - Responsive Svelte 4 + TypeScript SPA with theme tokens and canvas spectrum/waterfall.
- `software/workbench/` - RF physics engine, schema validator, AI Workbench pipeline, and firmware UF2/OTA packager.
- `tests/` - Hardware engineering, CAD manifold, Workbench, and live Playwright GUI E2E test suites.

---

## Related Documentation

- [Project Overview](../README.md)
- [System Architecture](ARCHITECTURE.md)
- [Agent Workforce Plan](AGENT_WORKFORCE_PLAN.md)
- [Developer uv Installation](UV_INSTALLATION.md)
- [Maintainer Guide](MAINTAINER_GUIDE.md)
- [Designer Guide](DESIGNER_GUIDE.md)
- [Validation Report](VALIDATION.md)
