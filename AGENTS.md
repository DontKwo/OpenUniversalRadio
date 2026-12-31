# AI Agent & Contributor Directives

All AI agents and human engineers contributing to Open Universal Radio follow the architectural rules below and preserve [Design Document](docs/DESIGN_DOCUMENT.md) as the engineering reference.

## Project Standards

| Standard | Requirement |
|:---|:---|
| Pure ASCII & Direct Technical Prose | Avoid em dashes, en dashes, smart quotes, Unicode ellipses, emojis, and promotional filler. Keep comments under 2 lines unless documenting physics or state-machine invariants with `# long-comment-ok`. |
| Single Source Contracts | All JSON schemas live under [contracts/schemas](contracts/schemas/config.schema.json) and API contracts under [openapi.yaml](contracts/openapi.yaml). Data profiles and tasks under `data/` must pass schema validation. |
| Safety Boundary | All RF transmit paths route strictly through `our-transmit` (`TransmitService`) and verify against `our-hardfloor` and `our-safety`. Hardware Safety Controller logic in [our-safety](software/rust/crates/our-safety/src/lib.rs) must remain `#![no_std]` and independently verifiable without firmware running. |
| Python Invocation | Run Python commands via `uv run --no-project --python "<venv_or_host_python>" <cmd>` using the documented interpreter in [Developer Guide](docs/DEVELOPMENT.md). Do not initialize `.venv` environments inside the workspace. |
| Strict Verification | Before marking any change complete, verify `cargo test --workspace`, C++20 firmware tests, Python hardware/CAD/workbench pytest suites, Playwright E2E UI checks, link checking, and strict linter checks. |

## Related Documentation

- [Project Overview](README.md)
- [Design Document](docs/DESIGN_DOCUMENT.md)
- [Agent Workforce Plan](docs/AGENT_WORKFORCE_PLAN.md)
- [System Architecture](docs/ARCHITECTURE.md)
- [Developer Guide](docs/DEVELOPMENT.md)
