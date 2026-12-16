# Contributing to Open Universal Radio

Thanks for taking the time. Bug reports, fixes, docs and translations are all welcome.

## Ground rules

- Open an issue before a large change so we can agree on the approach.
- One logical change per pull request.
- Add or update tests for behavior you change. Do not delete or weaken existing tests.
- Keep the style of the surrounding code. Functions carry type annotations.
- Hardware claims need evidence. A build guide, a price or a performance number is accepted only with a photo or a measurement.
- Code that keys real transmit hardware is not accepted until the [licence and callsign gate issue](https://github.com/DontKwo/OpenUniversalRadio/issues/5) is closed.

## Set up, test and run

Prerequisites: Rust stable 1.90 or newer, Node 18.12 or newer, Python 3.12 with `numpy`, `matplotlib`, `pillow`, `pyyaml`, `pytest` and `playwright`, and `g++` with C++20 for firmware host tests.

- Full verification suite: `npm run verify`
- Run from source: `npm start`

The [Developer Guide](../docs/DEVELOPMENT.md) has the exact commands for setting up, running individual suites and building release binaries.

## Pull requests

1. Fork, then branch from `main` (`fix/short-name` or `feat/short-name`).
2. Make the change and run the tests and linter described in the Developer Guide.
3. Open a PR and fill in the template. CI must pass.

## Reporting security issues

Do not open a public issue. See the [Security Policy](../SECURITY.md).

## Code of conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Related Documentation

- [Project Overview](../README.md)
- [Developer Guide](../docs/DEVELOPMENT.md)
