---
name: RF Safety or Compliance Issue
about: Report any transmit safety, Hard Floor, OET-65, interlock, or LPF bypass concern
labels: safety
---

## Subsystem Affected
- [ ] `our-hardfloor` (ITU RR 2024 protection)
- [ ] `our-transmit` (`TransmitService` policy, drive ladder, or OET-65)
- [ ] `our-safety` / `safety-controller` (`#![no_std]` state machine or analog SWR/interlock latch)
- [ ] `lite-mcu` LPF / TX kill switch guard
- [ ] Hardware schematic / DE-9 harness / power distribution

## Detailed Technical Description
Explain the frequency, mode, hardware configuration, or edge case involved.

## Impact & Reproduction
Provide exact inputs, test vectors, or schematic pin references.
