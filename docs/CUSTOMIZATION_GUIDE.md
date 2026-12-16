# Customization guide

Open Universal Radio provides six layered ways to customize your radio, starting from zero-code UI settings up to custom Rust DSP modules, handheld C++20 firmware apps, parametric enclosures, and custom OS disk images. Safety checks (`Hard Floor`, `TransmitService`, `our-safety`, and the top Safety Strip) remain locked in across every customization layer.

---

## Customization levels overview

| Level | Skill Required | What You Can Customize | Verification Tool |
| :--- | :--- | :--- | :--- |
| **1. Built-In GUI** | None | Complexity (`Beginner`/`Intermediate`/`Expert`), Policy Mode, 3 Device Skins, 6 Themes, Live YAML Config | In-app Self-Test + 1-click **Revert** |
| **2. Zero-Code YAML** | Plain text editor | Interface Packs (`data/packs/`), Radio Tasks (`data/tasks/`), Virtual Worlds (`data/scenarios/`), Station Profiles | [profile_validator.py](../software/workbench/profile_validator.py) |
| **3. Template Workbench** | Plain English prompt | Prompt-assisted tasks, antennas, themes, and modulators with automatic physics check and human approval gate | In-app **Settings -> Template Workbench** |
| **4. WASM DSP Plugins** | Basic Rust | Sandboxed custom signal decoders, classifiers, or tone detectors running in `wasm32` | `cargo test` & `wasm32-unknown-unknown` build |
| **5. Device Firmware SDKs** | C++20 or Rust `no_std` | Single-macro `OUR-Pocket` handheld apps (`REGISTER_OUR_APP`), or custom RP2040 `SafetyHook` preconditions | Host simulator `test_firmware.cpp` & `cargo test` |
| **6. CAD & OS Variants** | OpenSCAD / Shell | Enclosure sizes/cutouts in `.scad`, compile-time firmware personalities (`ham`, `kiosk`, `receive-only`), Pi/N100 images | `pytest tests/test_cad_mechanical.py` |

---

## Level 1: Built-in UI and configuration

Adjust the live workspace without writing files: switch complexity depth (`Beginner`, `Intermediate`, `Expert`), toggle device skins (`Desktop`, `Portable Bezel 800x480`, `Mobile 360px`), apply any of 6 contrast-verified themes, or edit master YAML under **Settings** with automatic last-good rollback.

<details>
<summary>Click to view Level 1 Settings Map & Rollback Behavior</summary>

1. Open top bar **Mode** to switch between `Beginner` (hides TX & advanced calculators), `Intermediate`, and `Expert`.
2. Click **Desktop**, **Portable Bezel** (`800x480` touchscreen shell), or **Mobile 360px** in the top bar for live multi-device testing.
3. Select any built-in WCAG AA/AAA theme (`modern_dark`, `modern_light`, `high_contrast_aa`, `retro_dial`, `dark_tactical`, `large_print`) in **Settings**.
4. Edit station ID, region (`US`, `EU`), sample rate, or default SDR in **Settings -> YAML Config**; every save stores a backup for one-tap **Revert to Last Good Config**.

</details>

---

## Level 2: YAML themes, tasks, and scenarios

Add custom radio tasks (`data/tasks/`), color packs (`data/packs/`), and synthetic worlds (`data/scenarios/`) using plain YAML files verified against [contracts/schemas/](../contracts/schemas/interface_pack.schema.json).

<details>
<summary>Click to view Scaffolding Commands, Sample YAML Task, and Schema Validator</summary>

Scaffold ready-to-edit manifests using [our_fw_new.py](../firmware/sdk-templates/our_fw_new.py) (replace `<python_exe>` with your Python 3.12 path):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind interface-pack --name desert_amber --out generated
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind hardware-profile --name coax_bpf_2m --out generated
```

Sample task (`data/tasks/my_local_nets.yaml`):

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

Drop validated YAML packs into `data/packs/` and restart `our-daemon`. Any pack requesting `transmit_request` requires explicit permission approval, and palette contrast (`>= 4.5:1`) is enforced automatically by [profile_validator.py](../software/workbench/profile_validator.py):

```bash
uv run --no-project --python "<python_exe>" python -m software.workbench.profile_validator --kind task --file data/tasks/my_local_nets.yaml
```

</details>

---

## Level 3: Template Workbench safety workflow

Describe desired tasks, antennas, or themes in plain English under **Settings -> Template Workbench** (or [workbench_pipeline.py](../software/workbench/workbench_pipeline.py)); generated outputs undergo schema validation, Nyquist/physics bounds checking, and a mandatory **Human Approval Required** review before any TX-capable change can activate.

---

## Level 4: WebAssembly DSP plugins in Rust

Write sandboxed signal decoders, classifiers, or tone detectors in `no_std` Rust compiled to `wasm32-unknown-unknown`.

<details>
<summary>Click to view WASM DSP Plugin Scaffold & Build Commands</summary>

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind wasm-dsp --name ctcss_detector --out my_plugins
cd my_plugins/ctcss_detector
cargo test
cargo build --target wasm32-unknown-unknown --release
```

Implement `our_plugin_info`, `our_dsp_init`, and `our_dsp_process_iq` in `src/lib.rs` with zero unsafe OS calls.

</details>

---

## Level 5: Handheld apps and safety hooks

Build single-file C++20 apps (`OurAppFramework`) for `OUR-Pocket` (`ESP32-S3`/`RP2040`) or customize amplifier hardware interlock checks (`SafetyHook`) without unlocking the `#![no_std]` safety watchdog core.

<details>
<summary>Click to view C++20 Handheld Simulator Commands & SafetyHook Reference</summary>

Scaffold a new app header and copy it into [firmware/lite-mcu/apps/](../firmware/lite-mcu/apps/example_custom_app.hpp):

```bash
uv run --no-project --python "<python_exe>" python firmware/sdk-templates/our_fw_new.py --kind mcu-app --name field_beacon --out firmware/lite-mcu/apps
```

Subclass `our_fw::OurApp` from [our_fw_sdk.hpp](../firmware/lite-mcu/include/our_fw_sdk.hpp), register via `REGISTER_OUR_APP(FieldBeaconApp)`, and run the host simulator before flashing:

```bash
g++ -std=c++20 -Wall -Wextra -Werror -Ifirmware/lite-mcu/include -Ifirmware/lite-mcu/src -Ifirmware/lite-mcu/apps firmware/lite-mcu/sim_host/test_firmware.cpp -o build_fw_test
./build_fw_test
```

For P1-P4 hardware safety customization, implement `SafetyHook` (`on_boot`, `pre_key_check`, `on_fault`, `on_tick`) in [firmware/safety-controller/src/lib.rs](../firmware/safety-controller/src/lib.rs). The underlying `our-safety` finite state machine remains locked and active. See [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md) for hardware upload steps.

</details>

---

## Level 6: CAD enclosures and OS variants

Modify parametric enclosures in `.scad`, compile locked daemon binaries (`receive-only`, `ham`, `kiosk`), or build A/B rollback disk images for Raspberry Pi and Intel N100 targets.

<details>
<summary>Click to view CAD Regeneration, Feature-Locked Cargo Build, and OS Image Scripts</summary>

1. Custom mechanical CAD: edit tolerances or brackets in [cad_specs.py](../hardware/cad/cad_specs.py) and [hardware/cad/scad/](../hardware/cad/scad/our_field.scad), then validate manifold geometry via [Printing and Enclosure Guide](PRINTING_AND_ENCLOSURE_GUIDE.md).
2. Compile-time daemon personalities (for example compiling TX paths out completely):

```bash
cargo build --manifest-path software/rust/Cargo.toml --release --no-default-features --features receive-only --bin our-daemon
```

3. Dual-partition A/B OS image scripts: [build_variant.py](../firmware/os-image/build_variant.py), [pi_ab_image.sh](../firmware/os-image/pi_ab_image.sh), and [n100_image.sh](../firmware/os-image/n100_image.sh).

</details>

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
