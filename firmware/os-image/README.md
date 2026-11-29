# Open Universal Radio OS Image & Variant Builders

Tools for compiling feature-flagged `our-daemon` variants (`full`, `ham`, `strict`, `receive-only`, `classroom`, `kiosk`, `tethered`, `lite-mcu`, `simulator`) and creating fail-safe A/B rollback disk images.

## Components

- [build_variant.py](build_variant.py): Maps firmware variants to Cargo feature flags, computes SHA-256 checksums, and outputs `firmware_manifest.schema.json`-compliant manifests.
- [pi_ab_image.sh](pi_ab_image.sh): Raspberry Pi 4 dual-slot `tryboot` SD card image builder with `our-daemon --self-test` rollback commit hook.
- [n100_image.sh](n100_image.sh): x86_64 N100 mini-PC GPT A/B EFI image builder with SDR and Safety Controller `udev` rules.

## Platform Notes

### Windows

Run `build_variant.py` to generate variant manifests and flash RP2040/ESP32-S3 targets via `software/workbench/firmware_flasher.py`. Write Pi or N100 `.img` files using Raspberry Pi Imager.

### macOS

Run `build_variant.py` natively or execute `pi_ab_image.sh --dry-run` and `n100_image.sh --dry-run` to inspect partition tables.

### Linux

Execute `pi_ab_image.sh` or `n100_image.sh` with `sfdisk` and `dosfstools`/`e2fsprogs` installed to emit full bootable A/B disk images.

## Related Documentation

- [Project Overview](../../README.md)
- [System Architecture](../../docs/ARCHITECTURE.md)
- [Design Document](../../docs/DESIGN_DOCUMENT.md)
