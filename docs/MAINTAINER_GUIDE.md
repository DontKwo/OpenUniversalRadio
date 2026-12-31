# Maintainer Guide

This document defines release engineering, regulatory review, safety-gate auditing, and continuous integration operations for project maintainers.

---

## Release & CI/CD Policy

A single unified pipeline in [ci.yml](../.github/workflows/ci.yml) runs on every push to `main`, `v*` tag, and pull request:

1. **Strict Linter & Link Audit**: Runs `claudemd_linter.py . --level strict --full` and `link_checker.py .`. Releases fail immediately on any non-ASCII character, missing cross-link, hardcoded hex literal outside theme modules, or `print()`/`println!()` violation.
2. **Multi-Language Test Matrix**: Runs `cargo test --workspace`, `safety-controller` host tests, `wasm32-unknown-unknown` plugin build, `g++ -std=c++20` Lite-MCU simulator tests, and `pytest tests/` (RF physics, CAD STL manifold checks, Workbench, and Playwright E2E UI checks).
3. **Cross-Platform Binary Build & Self-Test**: Builds `our-daemon` for Windows (`x86_64`), macOS (`aarch64`/`x86_64`), and Linux (`x86_64`), executing `--self-test` on every target artifact before upload.
4. **Semantic Versioning Release**: Automatically tags `vX.Y.Z` on `main` and publishes desktop archives with `prerelease: false` and `make_latest: true`.

---

## Mandatory Pre-Release Audits

### 1. ITU Radio Regulations 2024 Hard Floor Audit
- Review [hardfloor.yaml](../data/hardfloor.yaml) against the current ITU Radio Regulations edition before every minor or major release.
- Verify every entry carries a valid footnote or article citation (`RR 5.200`, `RR 5.340`, `RR 5.328B`, etc.), updated `last_checked` date, and exact channel guard margins (`+/-12.5 kHz` VHF aero/marine, `+/-3 kHz` HF distress/DSC/NBDP).
- Confirm open exclusions (`1240-1300 MHz`, `4990-5000 MHz`) remain unblocked unless ITU RR text changes.

### 2. Safety Controller & Transmit Service Dual Review
- Any diff touching `software/rust/crates/our-safety/`, `software/rust/crates/our-hardfloor/`, `software/rust/crates/our-transmit/`, or `firmware/safety-controller/` requires review from both a human maintainer and an independent automated verification pass.
- Verify the `#![no_std]` Safety Controller compiles cleanly, boots in `Disarmed`, trips unconditionally when `interlock_closed == false` even in halted-firmware simulation, and refuses fault reset while any fault condition persists.

### 3. BOM & Sourcing Integrity Audit
- Run `pytest tests/test_hardware_engineering.py` to confirm every slot in `hardware/bom/*.yaml` keeps at least two independent sourced alternatives, non-negative margins, and updated prices.

### 4. OS Image & A/B Rollback Verification
- Before cutting Pi 4 / N100 OS images, test `firmware/os-image/build_variant.py` and verify simulated `tryboot` slot A -> slot B -> rollback behavior on failed daemon startup.

---

## Related Documentation

- [Project Overview](../README.md)
- [Developer Guide](DEVELOPMENT.md)
- [System Architecture](ARCHITECTURE.md)
- [Validation Report](VALIDATION.md)
- [Security Policy](../SECURITY.md)
