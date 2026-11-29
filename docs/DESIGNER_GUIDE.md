# Designer Guide

This guide explains how mechanical, electrical, and UI designers customize Open Universal Radio enclosures, antennas, wiring harnesses, and Interface Packs.

---

## Mechanical & Parametric CAD Customization

All enclosures and accessories are defined in parametric OpenSCAD scripts under `hardware/cad/scad/` and generated deterministically by [generate_cad.py](../hardware/cad/generate_cad.py) using [mesh_kernel.py](../hardware/cad/mesh_kernel.py).

### Mechanical Design Rules
- **Print Volume Envelope**: Keep every single-piece printable `.stl` part inside `220 x 220 x 220 mm` so builders with standard desktop FDM printers (Prusa MK4, Bambu A1/P1, Ender-3) can print every panel without cutting. Large systems (`OUR-Pro`, `OUR-Apex`) split into bolted modular panels.
- **Wall Thickness & Fasteners**: Minimum structural wall thickness is `2.4 mm` (`>= 4` perimeters at `0.4 mm` nozzle). Use standard `M3 x 5.7 mm` OD (`4.2 mm` printed hole, `8.0 mm` boss OD) brass heat-set inserts.
- **Mating Clearance**: Apply `0.25 mm` per side sliding clearance (`[0.20, 0.35] mm` verified window) on dovetail rails, battery sleds, and snap-in bezels.
- **Manifold Verification**: Every generated `.stl` must pass `verify_stl_manifold()` (`open_edges == 0`, strictly 2 faces per edge, positive signed volume, zero NaN vertices) in [test_cad_mechanical.py](../tests/test_cad_mechanical.py).

### CAD Color Tokens
Render color assignments live exclusively in [cad_theme.py](../hardware/cad/cad_theme.py). Do not place hex literals inside geometry generators or test scripts.

---

## Electrical & Wiring Diagram Standards

- Define hardware interconnections first as YAML netlists in `hardware/schematics/netlists/`.
- Maintain universal pinouts on the P1-P4 amplifier **DE-9 control connector** (Pin 1 `TX_KEY_OUT` through Pin 9 `TEMP_FAULT_SENSE`) so any amplifier class works with any exciter.
- Color tokens for wire gauges, RF coax, logic buses, and safety interlock loops reside exclusively in [diagram_theme.py](../hardware/schematics/diagram_theme.py).
- Always re-run [generate_diagrams.py](../hardware/schematics/generate_diagrams.py) after netlist edits to keep both `.svg` and `.png` schematic sheets synchronized.

---

## UI Themes & Interface Packs

Open Universal Radio separates visual styling, layout recipes, and custom HTML frontends:

1. **Theme Tokens (`software/ui/src/lib/theme.css` & `theme.ts`)**: All UI colors live in CSS custom properties and `theme.ts`. Maintain a minimum **4.5:1 WCAG AA contrast ratio** for all text (`7:1` in `high-contrast`), minimum `12px` typography, and `44x44 px` minimum interactive touch targets.
2. **Interface Pack Manifests (`data/packs/*.yaml`)**: Declare `id`, `name`, `version`, `author`, `license`, `screen_sizes`, `permissions`, and `tokens` matching [interface_pack.schema.json](../contracts/schemas/interface_pack.schema.json).
3. **Permanent Safety Overlay**: Themes and custom layouts can customize tiles, palettes, and typography, but cannot hide, shrink, or obscure `data-testid="safety.strip"` or the live `TRANSMITTING` indicator.

---

## Related Documentation

- [Project Overview](../README.md)
- [Hardware Engineering Guide](HARDWARE_ENGINEERING.md)
- [BOM and Budgets](BOM_AND_BUDGETS.md)
- [Buying and Assembly Guide](BUYING_AND_ASSEMBLY_GUIDE.md)
- [Flashing and Custom Firmware](FLASHING_AND_CUSTOM_FIRMWARE.md)
- [Developer Guide](DEVELOPMENT.md)
