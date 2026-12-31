## Summary
Describe the changes made across software, firmware, CAD, schematics, or documentation.

## Verification Checklist
- [ ] UI checks pass (`npx svelte-check --tsconfig ./tsconfig.json`, `npm test`, `npm run build`)
- [ ] Rust workspace, `our-safety` (`--no-default-features`), and `receive-only` build/test pass
- [ ] Firmware (`safety-controller`, `wasm-dsp-plugin`, C++20 `lite-mcu`) builds and passes tests
- [ ] Python hardware, CAD, workbench, and Playwright E2E tests pass (`pytest tests/ -v`)
- [ ] Strict linter (`--level strict --full --no-cache`) and link checker pass with zero warnings

## Safety Impact
Confirm whether transmit gating, Hard Floor rules, or hardware safety interlocks were modified.
