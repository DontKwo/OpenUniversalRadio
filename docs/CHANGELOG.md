# Changelog

## [0.3.0] - 2026-12-16

### Security
- Enforce a maximum recursion depth on flow YAML arrays and objects to prevent remote stack overflow crashes.
- Reject HTTP requests whose Host header is not loopback, a private network IP, or a `.local` hostname.

### Added
- Randomized property tests for `our-hardfloor`, hostile-input tests for `our-contracts`, state-machine model tests for `our-safety`, and a CI guard verifying only the simulator HAL is ever keyed.
- Contributor documentation, Dependabot configuration, and release SHA-256 checksums with SPDX SBOM.

### Changed
- Simulated events, Template Workbench generators, and simulation-only transmit controls are explicitly labelled as simulated.
- Unbuilt hardware build guides and firmware flashing docs are marked as unverified design studies or host-tested only.
- macOS downloads are universal (`x86_64` + `arm64`) binaries and Linux downloads are statically linked `x86_64` musl binaries.

### Fixed
- Sticky bottom phone navigation bar resets scroll position on view changes and meets 44 px touch targets.
- Pin the `ai-dev-tools` CI linter commit SHA and print the lint report when CI fails.

## [0.2.5] - 2026-12-16

UI evidence lint and one-command local verification updates.

## Related Documentation

- [Project Overview](../README.md)
