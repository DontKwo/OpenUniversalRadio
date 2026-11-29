"""Master generator for OUR parametric SCAD, watertight STLs, and CAD sheets."""

import logging
from pathlib import Path
import sys

_REPO_ROOT = Path(__file__).resolve().parents[2]
if str(_REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(_REPO_ROOT))

from hardware.cad import cad_accessories as accessories
from hardware.cad import cad_radios as radios
from hardware.cad import cad_renderer as renderer
from hardware.cad import scad_writer
from hardware.cad.mesh_kernel import ManifoldReport, verify_stl_manifold, write_binary_stl

LOGGER = logging.getLogger(__name__)


def generate_all(repo_root: Path | None = None) -> dict[str, list[ManifoldReport] | list[Path]]:
    """Build and verify all SCAD sources, 29 binary STLs, and 9 CAD PNGs."""
    root_dir = _REPO_ROOT if repo_root is None else Path(repo_root)
    scad_dir = root_dir / "hardware" / "cad" / "scad"
    stl_dir = root_dir / "hardware" / "cad" / "stl"
    assets_dir = root_dir / "assets" / "cad"

    scad_files = scad_writer.generate_all_scad_files(scad_dir)
    LOGGER.info("Generated %d parametric OpenSCAD files in %s", len(scad_files), scad_dir)

    radio_sets = radios.build_all_radios()
    acc_meshes = accessories.build_all_accessories()

    stl_reports: list[ManifoldReport] = []
    for radio_name, radio_set in radio_sets.items():
        asm_path = write_binary_stl(radio_set.assembly, stl_dir / f"{radio_name}_assembly.stl")
        asm_report = verify_stl_manifold(asm_path)
        if not asm_report.is_valid:
            raise RuntimeError(f"Manifold check failed for {asm_path}: {asm_report.errors}")
        stl_reports.append(asm_report)

        for part_name, part_mesh in radio_set.printable_parts.items():
            part_path = write_binary_stl(part_mesh, stl_dir / f"{part_name}.stl")
            part_report = verify_stl_manifold(part_path)
            if not part_report.is_valid:
                raise RuntimeError(f"Manifold check failed for {part_path}: {part_report.errors}")
            stl_reports.append(part_report)

    for acc_name, acc_mesh in acc_meshes.items():
        acc_path = write_binary_stl(acc_mesh, stl_dir / f"{acc_name}.stl")
        acc_report = verify_stl_manifold(acc_path)
        if not acc_report.is_valid:
            raise RuntimeError(f"Manifold check failed for {acc_path}: {acc_report.errors}")
        stl_reports.append(acc_report)

    LOGGER.info("Verified %d watertight 2-manifold binary STLs in %s", len(stl_reports), stl_dir)

    png_files = renderer.generate_all_cad_sheets(assets_dir, radio_sets, acc_meshes)
    LOGGER.info("Rendered %d high-DPI engineering PNG sheets in %s", len(png_files), assets_dir)

    return {
        "scad_files": scad_files,
        "stl_reports": stl_reports,
        "png_files": png_files,
    }


def main() -> int:
    """CLI entrypoint for generating all Open Universal Radio CAD artifacts."""
    logging.basicConfig(
        level=logging.INFO,
        format="%(asctime)s %(levelname)s %(name)s: %(message)s",
    )
    summary = generate_all(_REPO_ROOT)
    stl_reports = summary["stl_reports"]
    for report in stl_reports:
        assert isinstance(report, ManifoldReport)
        dims = report.dimensions_mm
        LOGGER.info(
            "STL %-30s | tris=%5d | comps=%2d | dims=(%6.2f x %6.2f x %6.2f) mm | vol=%10.1f mm3",
            Path(report.path).name,
            report.triangle_count,
            report.component_count,
            dims[0],
            dims[1],
            dims[2],
            report.signed_volume_mm3,
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
