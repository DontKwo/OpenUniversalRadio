# Security Policy

## Supported Versions & Official Releases

| Version / Branch | Supported | Notes |
| :--- | :--- | :--- |
| `main` (Latest `vX.Y.Z` Release) | Yes | Actively maintained official release stream |
| Forks, Mirrors, and Older Tags | No | Unverified and unsupported |

Official binaries, CAD archives, and firmware packages are distributed exclusively from the primary `DontKwo/OpenUniversalRadio` repository on GitHub (`main` branch and official [Releases](https://github.com/DontKwo/OpenUniversalRadio/releases/latest)).

- **Fork Safety Warning**: Do **not** download or run installers, executables, or firmware binaries from forked repositories or third-party mirrors unless you have verified the source code yourself and confirmed they contain no malware. Only `DontKwo/OpenUniversalRadio` `main` builds are maintained by the author.
- **OS & Mobile Security Prompts**: Because Open Universal Radio is published independently without paid commercial code-signing certificates, Windows SmartScreen, macOS Gatekeeper, and browser WebSerial prompts may warn that the download or device access is unrecognized. Review [Desktop Installation Guide](docs/INSTALLATION.md) and bypass security prompts strictly at your own discretion.
- **RF & Electrical Safety**: Operating transmitters or external power amplifiers requires adherence to [Hardware Engineering Guide](docs/HARDWARE_ENGINEERING.md) and [Buying and Assembly Guide](docs/BUYING_AND_ASSEMBLY_GUIDE.md). Hardware interlocks and dummy-load checks protect both people and equipment.

## Warranty & Liability Disclaimer

Open Universal Radio is provided "AS IS" under the [MIT License](LICENSE) for software and [CERN-OHL-S-2.0](hardware/LICENSE-HARDWARE) for hardware, without warranty of any kind, express or implied. The author makes no guarantees regarding availability, accuracy, or fitness for a particular purpose, and assumes zero responsibility or liability for RF interference, equipment damage, personal injury, regulatory noncompliance, data loss, or damages arising from building, flashing, or operating this project. You build and operate this software and hardware entirely at your own risk and discretion.

## Network Exposure

The app listens on `127.0.0.1` by default and has no login. Starting it with `--host 0.0.0.0` lets any device on the same network control it. Use that only on a network you trust and never forward the port to the internet. The server rejects requests whose `Host` header is not a loopback, private-network or `.local` name.

## Reporting a Vulnerability

If you discover a security or transmit-safety issue in `DontKwo/OpenUniversalRadio`:

1. **Do not** disclose exploit details, Hard Floor bypass vectors, or credentials in a public GitHub Issue.
2. Open a [Private Vulnerability Report](https://github.com/DontKwo/OpenUniversalRadio/security/advisories/new) on GitHub (or contact `@DontKwo` via GitHub profile if private advisories are unavailable).
3. Include reproduction steps, affected crate/firmware variant/operating system, and any suggested fix.

## Related Documentation

- [Project Overview](README.md)
- [User Guide](docs/USER_GUIDE.md)
- [Desktop Installation Guide](docs/INSTALLATION.md)
- [Developer Guide](docs/DEVELOPMENT.md)
- [License](LICENSE)
