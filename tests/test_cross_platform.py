"""Verification tests for OpenUniversalRadio Android wrapper, motion craft CSS, and Doherty latency samples."""
from __future__ import annotations

import json
from pathlib import Path


def test_android_shell_and_motion_craft_present() -> None:
    """Assert Android wrapper, installation guide, and motion craft stylesheet classes exist."""
    root = Path(__file__).resolve().parents[1]
    assert (root / "android" / "app" / "build.gradle").is_file()
    assert (root / "android" / "app" / "src" / "main" / "java" / "org" / "dontkwo" / "openuniversalradio" / "MainActivity.java").is_file()
    assert (root / "docs" / "APK_INSTALLATION.md").is_file()
    theme_css = (root / "packages" / "astryx-ui" / "src" / "themeTokens.css").read_text(encoding="utf-8")
    for marker in (".ui-focus-scrim", ".ui-pulse-confirm", ".ui-mask-reveal", "overscroll-behavior"):
        assert marker in theme_css


def test_ui_evidence_latency_samples_under_doherty_budget() -> None:
    """Assert ui_evidence.json records sub-400ms latency samples for interactive controls."""
    root = Path(__file__).resolve().parents[1]
    data = json.loads((root / "ui_evidence.json").read_text(encoding="utf-8"))
    samples = data.get("latency_samples", [])
    assert len(samples) >= 50
    assert all(float(row["latency_ms"]) < 400.0 for row in samples)
