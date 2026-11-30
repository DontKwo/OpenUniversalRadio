# Customization guide

Open Universal Radio provides six layered ways to customize your radio, starting from zero-code UI settings up to custom Rust DSP modules, handheld C++20 firmware apps, parametric enclosures, and custom OS disk images. Safety checks (`Hard Floor`, `TransmitService`, `our-safety`, and the top Safety Strip) remain locked in across every customization layer.

---

## Customization levels overview

| Level | Skill Required | What You Can Customize | Verification Tool |
| :--- | :--- | :--- | :--- |
| **1. Built-In GUI** | None | Complexity (`Beginner`/`Intermediate`/`Expert`), Policy Mode, 3 Device Skins, 6 Themes, Live YAML Config | In-app Self-Test + 1-click **Revert** |
| **2. Zero-Code YAML** | Plain text editor | Interface Packs (`data/packs/`), Radio Tasks (`data/tasks/`), Virtual Worlds (`data/scenarios/`), Station Profiles | [profile_validator.py](../software/workbench/profile_validator.py) |
| **3. AI Workbench** | Plain English prompt | Prompt-assisted tasks, antennas, themes, and modulators with automatic physics check and human approval gate | In-app **Settings -> AI Workbench** |
| **4. WASM DSP Plugins** | Basic Rust | Sandboxed custom signal decoders, classifiers, or tone detectors running in `wasm32` | `cargo test` & `wasm32-unknown-unknown` build |
| **5. Device Firmware SDKs** | C++20 or Rust `no_std` | Single-macro `OUR-Pocket` handheld apps (`REGISTER_OUR_APP`), or custom RP2040 `SafetyHook` preconditions | Host simulator `test_firmware.cpp` & `cargo test` |
| **6. CAD & OS Variants** | OpenSCAD / Shell | Enclosure sizes/cutouts in `.scad`, compile-time firmware personalities (`ham`, `kiosk`, `receive-only`), Pi/N100 images | `pytest tests/test_cad_mechanical.py` |

---

## Level 1: Built-in UI and configuration

1. **Change Interface Depth**: Pick `Beginner` (hides TX & advanced engineering clutter), `Intermediate`, or `Expert` from the top bar dropdown.
2. **Switch Device Skin**: Click **Desktop**, **Portable Bezel** (`800x480` touchscreen shell with VFO tuning knob), or **Mobile 360px** at any time.
3. **Apply Themes**: Go to **Settings -> Themes / Interface Packs** (`modern_dark`, `modern_light`, `high_contrast_aa`, `retro_dial`, `dark_tactical`, `large_print`).
4. **Edit Master Configuration Safely**: Update station ID, region (`US`, `EU`, etc.), sample rate, or default SDR inside **Settings -> YAML Config**. Every save writes a backup so **Revert to Last Good Config** restores working settings in one tap.

---

## Level 2: YAML themes, tasks, and scenarios

Scaffold ready-to-edit YAML manifests with one command using [our_fw_new.py](../firmware/sdk-templates/our_fw_new.py) (replace `<python_exe>` with your Python 3.12 path):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind interface-pack --name desert_amber --out generated
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind hardware-profile --name coax_bpf_2m --out generated
```

### Custom radio task (`data/tasks/my_local_nets.yaml`)

```yaml
id: "listen_local_skywarn"
title: "Listen to Local SKYWARN Net"
category: "utility"
direction: "rx"
center_hz: 146880000
search_min_hz: 144000000
search_max_hz: 148000000
mode: "NFM"
bandwidth_hz: 16000
decoder: "tone_squelch"
recommended_antenna: "ant_telescopic_whip"
recommended_filter: null
summary: "Monitors regional severe-weather VHF repeater net in NFM."
why_text: "VHF repeaters operate with +/-5 kHz NFM deviation and vertical whip polarization."
```

### Interface pack schema ([interface_pack.schema.json](../contracts/schemas/interface_pack.schema.json))

Drop a validated `*.yaml` pack file into `data/packs/` and restart `our-daemon`. Any pack requesting `transmit_request` triggers explicit permission review, and `bg`/`surface`/`text` colors must pass WCAG `4.5:1` contrast (checked automatically by [profile_validator.py](../software/workbench/profile_validator.py)):

```bash
uv run --no-project --python "<python_exe>" python -m software.workbench.profile_validator --kind task --file data/tasks/my_local_nets.yaml
```

---

## Level 3: AI Workbench safety workflow

Open **Settings -> AI Workbench** (or drive [workbench_pipeline.py](../software/workbench/workbench_pipeline.py) from scripts):

1. Describe what you want in plain English (for example: `"Create a 70 cm APRS receive task"` or `"Create a 10m dipole hardware profile"`).
2. The pipeline validates every output against JSON Schemas (`contracts/schemas/`), physical bounds (efficiency `<= 1.0`, Nyquist sample rate, WCAG contrast), and ITU Hard Floor boundaries.
3. **Human Approval Gate**: Receive-only tasks and UI themes can preview immediately, while ANY artifact touching `transmit_request` displays a red **Human Approval Required** permissions diff and refuses automatic activation until you review and approve it.

---

## Level 4: WebAssembly DSP plugins in Rust

Generate a standalone WebAssembly demodulator or classifier project:

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind wasm-dsp --name ctcss_detector --out my_plugins
cd my_plugins/ctcss_detector
cargo test
cargo build --target wasm32-unknown-unknown --release
```

Edit `src/lib.rs` implementing `our_plugin_info`, `our_dsp_init`, and `our_dsp_process_iq` without `std` dependencies or unsafe OS access.

---

## Level 5: Handheld apps and safety hooks

### Single-file C++20 app (`OurAppFramework`)

Scaffold a ready-to-compile app header and copy it into [firmware/lite-mcu/apps/](../firmware/lite-mcu/apps/example_custom_app.hpp):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind mcu-app --name field_beacon --out firmware/lite-mcu/apps
```

Every app subclasses `our_fw::OurApp` from [our_fw_sdk.hpp](../firmware/lite-mcu/include/our_fw_sdk.hpp) and registers via `REGISTER_OUR_APP(FieldBeaconApp)`. Test it immediately on your PC before touching hardware:

```bash
g++ -std=c++20 -Wall -Wextra -Werror -Ifirmware/lite-mcu/include -Ifirmware/lite-mcu/src -Ifirmware/lite-mcu/apps firmware/lite-mcu/sim_host/test_firmware.cpp -o build_fw_test
./build_fw_test
```

Refer to [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md) to flash onto ESP32-S3 or RP2040 Pico.

### Safety Controller hooks (`SafetyHook`)

Implement `SafetyHook` (`on_boot`, `pre_key_check`, `on_fault`, `on_tick`) inside [firmware/safety-controller/src/lib.rs](../firmware/safety-controller/src/lib.rs) to enforce builder-specific sensors (such as cooling-fan tachometer RPM or antenna-switch lock) while keeping the `#![no_std]` `our-safety` core FSM locked and intact.

---

## Level 6: CAD enclosures and OS variants

1. **Custom Mechanical CAD**: Modify tolerances or add accessory brackets inside [cad_specs.py](../hardware/cad/cad_specs.py) / [hardware/cad/scad/](../hardware/cad/scad/our_field.scad), then regenerate and check manifold geometry (`tests/test_cad_mechanical.py`) using steps in [Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).
2. **Compile-Time Firmware Personalities**: Build `our-daemon` locked to one operating personality (for instance, `receive-only` physically removes TX keying paths at compile time, `ham` adds amateur callsign ID timer, `kiosk` locks full-screen display):

   ```bash
   cargo build --manifest-path software/rust/Cargo.toml --release --no-default-features --features receive-only --bin our-daemon
   ```

3. **Custom A/B SD/NVMe Images**: Generate manifests and dual-partition rollback images using [build_variant.py](../firmware/os-image/build_variant.py), [pi_ab_image.sh](../firmware/os-image/pi_ab_image.sh), and [n100_image.sh](../firmware/os-image/n100_image.sh).

---

## Related Documentation

- [Project Overview](../README.md)
- [Radio Tiers Guide](RADIO_TIERS.md)
- [Build Guides Index](builds/README.md)
- [Custom Radio Builds](builds/CUSTOM_BUILDS.md)
- [User Guide](USER_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md)
- [Developer Guide](DEVELOPMENT.md)
- [Designer Guide](DESIGNER_GUIDE.md)
- [Security Policy](../SECURITY.md)
