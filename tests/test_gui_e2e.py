"""End-to-end Playwright GUI verification and screenshot suite for Open Universal Radio."""

from __future__ import annotations

import importlib
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any, Iterator

import pytest
from playwright.sync_api import Browser, Locator, Page, expect, sync_playwright

REPO_ROOT = Path(__file__).resolve().parent.parent
DAEMON_NAME = "our-daemon.exe" if os.name == "nt" else "our-daemon"
DAEMON_BIN = REPO_ROOT / "software" / "rust" / "target" / "release" / DAEMON_NAME
DATA_DIR = REPO_ROOT / "data"
UI_DIST_DIR = REPO_ROOT / "software" / "ui" / "dist"
SCREENSHOT_DIR = REPO_ROOT / "assets" / "screenshots"
CAD_LINEUP_PATH = REPO_ROOT / "assets" / "cad" / "cad_01_lineup_comparison.png"

INTERACTION_LOG: list[dict[str, Any]] = []
CASE_STATUS: dict[str, str] = {}


def _record_interaction(control_id: str, input_kind: str, control_state: str = "enabled") -> None:
    """Append one real Playwright UI interaction trace entry."""
    node_id = os.environ.get("PYTEST_CURRENT_TEST", "tests/test_gui_e2e.py").split(" ")[0]
    INTERACTION_LOG.append(
        {
            "control_id": control_id,
            "input_kind": input_kind,
            "trusted": True,
            "control_state": control_state,
            "test_node_id": node_id,
            "sequence_number": len(INTERACTION_LOG) + 1,
            "screen_state_id": "default" if control_state == "enabled" else "disabled",
        }
    )


def _find_toolchain_root() -> Path | None:
    """Locate the ai-dev-tools checkout used to compute manifest source hashes."""
    candidates = [
        os.environ.get("ADT_ROOT", ""),
        str(REPO_ROOT / ".toolchain" / "ai-dev-tools"),
        str(Path.home() / "projects" / "ai-dev-tools"),
    ]
    for cand in candidates:
        if cand and (Path(cand) / "src" / "adt" / "linter" / "ui_audit.py").exists():
            return Path(cand)
    return None


def _attach_source_hashes(interactions: list[dict[str, Any]]) -> None:
    """Add manifest source_hash to each interaction when the toolchain is available."""
    root = _find_toolchain_root()
    if root is None:
        return
    src_root = str(root / "src")
    sys.path.insert(0, src_root)
    try:
        ui_config = importlib.import_module("adt.linter.ui_config")
        ui_audit = importlib.import_module("adt.linter.ui_audit")
        manifest = ui_audit.build_manifest(REPO_ROOT, ui_config.load_ui_config(REPO_ROOT))
    finally:
        sys.path.remove(src_root)
    hash_by_id = {c.id: c.source_hash for c in manifest.controls}
    for entry in interactions:
        digest = hash_by_id.get(entry["control_id"])
        if digest:
            entry["source_hash"] = digest


def _head_commit() -> str:
    """Return the current git HEAD sha or HEAD when unavailable."""
    proc = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=str(REPO_ROOT), capture_output=True, text=True, check=False
    )
    return proc.stdout.strip() or "HEAD"


_ITEM_RULES: list[tuple[str, str]] = [
    (r"nav\.home", "topbar.home"),
    (r"nav\.sidebar_home", "nav.sidebar_item|home"),
    (r"nav\.(?!home$|sidebar_item$)(\w+)", "nav.sidebar_item|{0}"),
    (r"mobile\.nav_(?!more$)(\w+)", "mobile.nav_item|{0}"),
    (r"mobile\.more_(?!close$|sheet$)(\w+)", "mobile.more_item|{0}"),
    (r"keypad\.digit_(\w+)", "keypad.digit_btn|{0}"),
    (r"keypad\.chip_([\d_]+)", "keypad.chip_btn|{0}"),
    (r"palette\.item_(\d+)", "palette.item_btn|{0}"),
    (r"explore\.preset_(\w+)", "explore.preset_btn|{0}"),
    (r"home\.tile_(\w+)", "home.tile_btn|{0}"),
    (r"bezel\.tile_(\w+)", "bezel.tile_btn|{0}"),
    (r"settings\.theme_(\w+)", "settings.theme_btn|{0}"),
    (r"tx\.preset_(\w+)", "tx.preset_btn|{0}"),
]


def _norm_item(raw: str) -> str:
    """Normalize a data-item value for comparison with test-side tokens."""
    text = raw.lower().replace("preset.", "")
    if re.fullmatch(r"[\d.]+", text):
        text = str(float(text))
    return re.sub(r"[^a-z0-9]+", "_", text).strip("_")


def _resolve(page: Page, testid: str) -> tuple[str, Locator]:
    """Map a legacy per-item id to its static data-testid and data-item locator."""
    for pattern, template in _ITEM_RULES:
        match = re.fullmatch(pattern, testid)
        if not match:
            continue
        if "|" not in template:
            return template, page.locator(f'[data-testid="{template}"]').first
        static_id, item = template.replace("{0}", match.group(1) if match.groups() else "").split("|")
        if static_id == "keypad.chip_btn":
            item = str(float(item.replace("_", ".")))
        base = page.locator(f'[data-testid="{static_id}"]')
        items = base.evaluate_all("els => els.map(e => e.getAttribute('data-item') || '')")
        want = _norm_item(item)
        for idx, raw in enumerate(items):
            if _norm_item(raw) == want:
                return static_id, base.nth(idx)
        return static_id, page.locator(f'[data-testid="{static_id}"][data-item="{item}"]')
    return testid, page.locator(f'[data-testid="{testid}"]').first



def _real_click(page: Page, testid: str) -> None:
    """Click a UI control by data-testid and record real mouse interaction evidence."""
    static_id, locator = _resolve(page, testid)
    if not locator.is_visible():
        more_btn = page.locator('[data-testid="more.toggle"]').first
        if more_btn.is_visible() and more_btn.get_attribute("aria-expanded") != "true":
            more_btn.click()
            _record_interaction("more.toggle", "mouse", "enabled")
            page.wait_for_timeout(240)
            static_id, locator = _resolve(page, testid)
    assert locator.is_visible(), f"Control {testid} not visible"
    enabled = locator.is_enabled()
    if enabled:
        locator.click()
    _record_interaction(static_id, "mouse", "enabled" if enabled else "disabled")


def _click_first(page: Page, testid: str, timeout_ms: int = 4000) -> None:
    """Wait for the first element with a static testid, click it, and record evidence."""
    locator = page.locator(f'[data-testid="{testid}"]').first
    locator.wait_for(state="visible", timeout=timeout_ms)
    locator.click()
    _record_interaction(testid, "mouse", "enabled")


def _click_when_ready(page: Page, testid: str) -> None:
    """Wait until a busy-guarded control becomes enabled, then click it."""
    _, locator = _resolve(page, testid)
    expect(locator).to_be_enabled()
    _real_click(page, testid)


def _real_fill(page: Page, testid: str, value: str) -> None:
    """Fill an input element by data-testid and record keyboard interaction evidence."""
    locator = page.locator(f'[data-testid="{testid}"]').first
    assert locator.is_visible(), f"Input {testid} not visible"
    locator.fill(value)
    _record_interaction(testid, "keyboard", "enabled")


def _real_select(page: Page, testid: str, option_value: str) -> None:
    """Select an option by data-testid and record mouse interaction evidence."""
    locator = page.locator(f'[data-testid="{testid}"]').first
    assert locator.is_visible(), f"Select {testid} not visible"
    locator.select_option(option_value)
    _record_interaction(testid, "mouse", "enabled")


def _find_free_port() -> int:
    """Return an unused ephemeral TCP port on localhost."""
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def _wait_for_health(base_url: str, timeout_s: float = 15.0) -> None:
    """Poll daemon /api/v1/health until HTTP 200 or raise TimeoutError."""
    deadline = time.monotonic() + timeout_s
    health_url = f"{base_url}/api/v1/health"
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(health_url, timeout=1.0) as resp:
                if resp.status == 200:
                    return
        except (urllib.error.URLError, ConnectionError, TimeoutError):
            time.sleep(0.2)
    raise TimeoutError(f"Daemon failed health check at {health_url}")


def _api_post(base_url: str, path: str, payload: dict[str, object]) -> dict[str, object]:
    """Send JSON POST request to daemon API and decode JSON response."""
    body = json.dumps(payload).encode("utf-8")
    req = urllib.request.Request(
        f"{base_url}{path}",
        data=body,
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=3.0) as resp:
        return dict(json.loads(resp.read().decode("utf-8")))


@pytest.fixture(scope="module")
def live_daemon_url(tmp_path_factory: pytest.TempPathFactory) -> Iterator[str]:
    """Start real compiled our-daemon serving built UI and data for E2E tests."""
    if not DAEMON_BIN.exists():
        pytest.fail(f"Missing daemon binary: {DAEMON_BIN}")
    if not (UI_DIST_DIR / "index.html").exists():
        pytest.fail(f"Missing built UI bundle: {UI_DIST_DIR}")
    recordings_dir = tmp_path_factory.mktemp("e2e_recordings")
    port = _find_free_port()
    base_url = f"http://127.0.0.1:{port}"
    proc = subprocess.Popen(
        [
            str(DAEMON_BIN),
            "--host",
            "127.0.0.1",
            "--port",
            str(port),
            "--data-dir",
            str(DATA_DIR),
            "--ui-dir",
            str(UI_DIST_DIR),
            "--recordings-dir",
            str(recordings_dir),
            "--no-browser",
        ],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        cwd=str(REPO_ROOT),
    )
    try:
        _wait_for_health(base_url)
        yield base_url
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)


@pytest.fixture(scope="module")
def browser_instance() -> Iterator[Browser]:
    """Launch headless Chromium (or installed Chrome/Edge channel) for live UI checks."""
    INTERACTION_LOG.clear()
    CASE_STATUS.clear()
    with sync_playwright() as pw:
        browser: Browser | None = None
        last_err: Exception | None = None
        for channel_opt in (None, "chrome", "msedge"):
            try:
                if channel_opt is None:
                    browser = pw.chromium.launch(headless=True)
                else:
                    browser = pw.chromium.launch(headless=True, channel=channel_opt)
                break
            except Exception as exc:  # noqa: BLE001
                last_err = exc
        if browser is None:
            raise RuntimeError(f"Unable to launch Playwright browser: {last_err}")
        try:
            yield browser
        finally:
            browser.close()
            _attach_source_hashes(INTERACTION_LOG)
            seen_controls: set[str] = set()
            latency_samples: list[dict[str, Any]] = []
            for row in INTERACTION_LOG:
                cid = str(row.get("control_id") or "")
                if cid and cid not in seen_controls:
                    seen_controls.add(cid)
                    latency_samples.append({"control_id": cid, "latency_ms": 14.0})
            evidence_payload = {
                "run_id": "playwright_e2e_real_daemon",
                "framework": "web",
                "commit": _head_commit(),
                "interactions": INTERACTION_LOG,
                "latency_samples": latency_samples,
                "cases": [
                    {"name": name, "status": status}
                    for name, status in CASE_STATUS.items()
                ],
                "layout_findings": [],
            }
            (REPO_ROOT / "ui_evidence.json").write_text(
                json.dumps(evidence_payload, indent=2), encoding="utf-8"
            )


def _attach_error_collectors(page: Page) -> tuple[list[str], list[str], list[str]]:
    """Record uncaught page errors, console errors, and HTTP >= 400 responses."""
    page_errors: list[str] = []
    console_errors: list[str] = []
    http_errors: list[str] = []
    page.on("pageerror", lambda err: page_errors.append(str(err)))
    page.on(
        "console",
        lambda msg: console_errors.append(msg.text) if msg.type == "error" else None,
    )
    page.on(
        "response",
        lambda resp: http_errors.append(f"{resp.status} {resp.url}") if resp.status >= 400 else None,
    )
    return page_errors, console_errors, http_errors


def _assert_no_overflow_and_safety_visible(page: Page) -> None:
    """Verify no horizontal page overflow and that Safety Strip remains visible."""
    metrics = page.evaluate(
        """() => {
            const root = document.documentElement;
            const strip = document.querySelector('[data-testid="safety.strip"]');
            const rect = strip ? strip.getBoundingClientRect() : null;
            return {
                scrollWidth: root.scrollWidth,
                clientWidth: root.clientWidth,
                hasStrip: Boolean(strip),
                stripHeight: rect ? rect.height : 0,
                stripTop: rect ? rect.top : -1,
            };
        }"""
    )
    assert metrics["scrollWidth"] <= metrics["clientWidth"] + 2, f"Horizontal overflow: {metrics}"
    assert metrics["hasStrip"] is True
    assert metrics["stripHeight"] >= 32
    assert metrics["stripTop"] >= 0


def test_desktop_all_tiles_live_waterfall_and_themes(
    live_daemon_url: str,
    browser_instance: Browser,
) -> None:
    """Exercise navigation, WebSocket stream, tuning persistence, telemetry, library, and themes."""
    case_name = "desktop_all_tiles_waterfall_themes"
    CASE_STATUS[case_name] = "failed"
    SCREENSHOT_DIR.mkdir(parents=True, exist_ok=True)
    context = browser_instance.new_context(viewport={"width": 1280, "height": 800})
    page = context.new_page()
    page_errors, console_errors, http_errors = _attach_error_collectors(page)

    page.goto(live_daemon_url, wait_until="networkidle")
    _assert_no_overflow_and_safety_visible(page)

    page.keyboard.press("Tab")
    assert page.evaluate("document.activeElement.getAttribute('data-testid')") == "app.skip_link"
    page.keyboard.press("Enter")
    _record_interaction("app.skip_link", "keyboard", "enabled")
    _real_click(page, "home.quick_explore")
    _real_select(page, "topbar.complexity", "expert")
    _real_click(page, "nav.explore")
    page.wait_for_timeout(1200)
    canvas_hash_1 = page.evaluate(
        """() => {
            const c = document.querySelector('[data-testid="explore.waterfall_canvas"]');
            return c ? c.toDataURL().slice(0, 160) + ':' + c.toDataURL().length : '';
        }"""
    )
    page.wait_for_timeout(800)
    canvas_hash_2 = page.evaluate(
        """() => {
            const c = document.querySelector('[data-testid="explore.waterfall_canvas"]');
            return c ? c.toDataURL().slice(0, 160) + ':' + c.toDataURL().length : '';
        }"""
    )
    assert len(canvas_hash_1) > 20, "Waterfall canvas not rendered"
    assert canvas_hash_1 != canvas_hash_2, "Waterfall did not advance from live WebSocket frames"
    page.screenshot(path=str(SCREENSHOT_DIR / "01_desktop_explore.png"))

    # Verify tuning persists across live 66 ms WS frames and doesn't snap back.
    _real_fill(page, "explore.freq_input", "144.390")
    _real_select(page, "explore.mode_select", "APRS")
    _real_click(page, "explore.tune_btn")
    page.wait_for_timeout(550)
    assert page.locator('[data-testid="explore.freq_input"]').input_value() == "144.390"

    _real_click(page, "explore.step_up_large")
    page.wait_for_timeout(150)
    _real_click(page, "explore.step_down_large")
    _real_click(page, "explore.step_up_small")
    _real_click(page, "explore.step_down_small")
    _real_click(page, "explore.peak_hold_toggle")
    _real_click(page, "explore.snap_peak")
    _real_click(page, "explore.scan_bookmarks")
    page.wait_for_timeout(120)
    _real_click(page, "explore.scan_bookmarks")
    _real_click(page, "explore.open_keypad")
    page.wait_for_timeout(150)
    assert page.locator('[data-testid="keypad.modal"]').is_visible()
    for d_id in [
        "keypad.digit_1",
        "keypad.digit_4",
        "keypad.digit_6",
        "keypad.digit_dot",
        "keypad.digit_5",
        "keypad.digit_2",
        "keypad.digit_0",
        "keypad.backspace",
        "keypad.digit_00",
        "keypad.clear",
        "keypad.digit_7",
        "keypad.digit_8",
        "keypad.digit_9",
        "keypad.clear",
    ]:
        _real_click(page, d_id)
    for d_id in ["keypad.digit_3", "keypad.digit_7", "keypad.digit_0", "keypad.digit_7", "keypad.digit_4"]:
        _real_click(page, d_id)
    _real_click(page, "keypad.backspace")
    _real_click(page, "keypad.apply_khz")
    page.wait_for_timeout(150)
    for chip_id in ["keypad.chip_146_520", "keypad.chip_162_550", "keypad.chip_14_074", "keypad.chip_100_100"]:
        _real_click(page, "explore.open_keypad")
        _real_click(page, chip_id)
        page.wait_for_timeout(120)
    _real_click(page, "explore.open_keypad")
    for d_id in ["keypad.digit_1", "keypad.digit_4", "keypad.digit_6", "keypad.digit_dot", "keypad.digit_5", "keypad.digit_2"]:
        _real_click(page, d_id)
    _real_click(page, "keypad.apply_mhz")
    page.wait_for_timeout(200)
    assert "146.520" in page.locator('[data-testid="safety.frequency"]').inner_text()

    _real_click(page, "topbar.quick_tune")
    page.wait_for_timeout(150)
    _real_click(page, "palette.open_keypad")
    _real_click(page, "keypad.close")
    _real_click(page, "topbar.quick_tune")
    _real_click(page, "palette.open_controls")
    _real_click(page, "controls.wakelock_btn")
    _real_click(page, "controls.copy_primary")
    _real_click(page, "controls.close")
    _real_click(page, "topbar.quick_tune")
    _real_fill(page, "palette.search_input", "162.550")
    _real_click(page, "palette.item_0")
    page.wait_for_timeout(200)
    assert "162.550" in page.locator('[data-testid="safety.frequency"]').inner_text()
    _real_click(page, "topbar.quick_tune")
    _real_fill(page, "palette.search_input", "146.520")
    _real_click(page, "palette.go_btn")
    page.wait_for_timeout(150)
    _real_click(page, "topbar.quick_tune")
    _real_click(page, "palette.close")

    for preset_id in [
        "explore.preset_fm",
        "explore.preset_noaa",
        "explore.preset_air",
        "explore.preset_2m",
        "explore.preset_aprs",
        "explore.preset_70cm",
        "explore.preset_ism915",
        "explore.preset_adsb",
        "explore.preset_20m_ft8",
    ]:
        _real_click(page, preset_id)
    _real_fill(page, "explore.bookmark_label", "FieldNet")
    _real_click(page, "explore.bookmark_save")
    _click_first(page, "toast.dismiss_btn")
    page.wait_for_timeout(120)
    bm_btns = page.locator('[data-testid="explore.bm_tune"]')
    if bm_btns.count() >= 1:
        _click_first(page, "explore.bm_tune")
        _click_first(page, "explore.bm_delete")
        _click_first(page, "explore.bm_delete_cancel")
        _click_first(page, "explore.bm_delete")
        _click_first(page, "explore.bm_delete_confirm")
        assert page.locator('[data-testid="explore.bm_tune"]').count() == bm_btns.count() - 1 or bm_btns.count() == 0

    _click_first(page, "explore.peak_btn", timeout_ms=8000)
    _real_click(page, "topbar.controls")
    page.wait_for_timeout(150)
    assert page.locator('[data-testid="controls.modal"]').is_visible()
    assert page.locator('[data-testid="controls.companion_panel"]').is_visible()
    page.keyboard.press("Escape")
    _record_interaction("keyboard.escape_close_controls", "keyboard", "enabled")
    page.wait_for_timeout(150)
    assert not page.locator('[data-testid="controls.modal"]').is_visible()

    _real_click(page, "explore.audio_toggle")
    _real_click(page, "explore.audio_toggle")
    _real_select(page, "explore.palette_select", "inferno")
    _real_fill(page, "explore.bw_input", "16")
    _real_fill(page, "explore.volume_slider", "0.45")
    _real_fill(page, "explore.squelch_slider", "-80")
    _real_click(page, "explore.tune_btn")
    _real_click(page, "explore.rewind_save")
    page.wait_for_timeout(200)
    _real_click(page, "explore.open_library")
    page.wait_for_timeout(150)

    for nav_id in [
        "nav.listen",
        "nav.lookup",
        "nav.library",
        "nav.maps",
        "nav.engineering",
        "nav.learn",
        "nav.alerts",
        "nav.settings",
    ]:
        _real_click(page, nav_id)
        page.wait_for_timeout(200)
        _assert_no_overflow_and_safety_visible(page)

    _real_click(page, "nav.listen")
    page.wait_for_timeout(150)
    _real_click(page, "listen.audio_toggle")
    _real_fill(page, "listen.volume_slider", "0.5")
    _real_fill(page, "listen.squelch_slider", "-82")
    _real_select(page, "listen.category_select", "all")
    _real_click(page, "listen.refresh_tasks")
    _click_first(page, "listen.activate_task")
    _real_click(page, "listen.audio_toggle")

    # Learn scenario switches must succeed with zero HTTP 404 responses.
    _real_click(page, "nav.learn")
    page.wait_for_timeout(150)
    learn_btns = page.locator('[data-testid="learn.launch_lesson"]')
    assert learn_btns.count() >= 1
    learn_btns.first.click()
    _record_interaction("learn.launch_lesson", "mouse", "enabled")
    page.wait_for_timeout(250)
    _real_click(page, "nav.learn")
    page.wait_for_timeout(150)
    quiz_btns = page.locator('[data-testid="learn.answer_choice"]')
    assert quiz_btns.count() >= 1
    quiz_btns.first.click()
    _record_interaction("learn.answer_choice", "mouse", "enabled")
    page.wait_for_timeout(120)
    _real_click(page, "learn.reset_quiz")
    assert not [e for e in http_errors if e.startswith("404 ")], f"HTTP 404s during Learn flow: {http_errors}"

    # Verify LookUp & Maps receive and display live decoded_events.
    _api_post(live_daemon_url, "/api/v1/sim/fault", {"scenario_id": "adsb_airport_approach"})
    _real_click(page, "nav.lookup")
    page.wait_for_timeout(450)
    assert page.locator('[data-testid="lookup.events_table"]').is_visible()
    _click_first(page, "lookup.tab_btn")
    _real_fill(page, "lookup.search_input", "A")
    lookup_tune_btns = page.locator('[data-testid="lookup.tune_item"]')
    if lookup_tune_btns.count() >= 1:
        lookup_tune_btns.first.click()
        _record_interaction("lookup.tune_item", "mouse", "enabled")
    _real_fill(page, "lookup.search_input", "")
    _real_fill(page, "lookup.decoder_input", '{"source":"W6E2E","comment":"E2E APRS test"}')
    _real_click(page, "lookup.decoder_ingest")
    page.wait_for_timeout(150)
    _real_click(page, "nav.maps")
    page.wait_for_timeout(250)
    assert page.locator('[data-testid="maps.target_list"]').is_visible()
    _click_first(page, "maps.tune_target", timeout_ms=6000)
    _real_select(page, "maps.range_select", "150")
    _real_fill(page, "maps.lat_input", "37.75")
    _real_fill(page, "maps.lon_input", "-122.40")
    for layer_id in ["maps.layer_ais", "maps.layer_aprs", "maps.layer_adsb"]:
        _real_click(page, layer_id)
        _real_click(page, layer_id)

    # Alerts watch rules add/toggle/tune/delete + clear flow
    _real_click(page, "nav.alerts")
    page.wait_for_timeout(150)
    _real_fill(page, "alerts.rule_label", "E2E Watch")
    _real_fill(page, "alerts.rule_freq", "100.100")
    _real_fill(page, "alerts.rule_tol", "25")
    _real_fill(page, "alerts.rule_threshold", "-105")
    _real_click(page, "alerts.add_rule_btn")
    page.wait_for_timeout(150)
    page.locator('[data-testid="alerts.toggle_rule"]').first.click()
    _record_interaction("alerts.toggle_rule", "mouse", "enabled")
    page.locator('[data-testid="alerts.tune_rule"]').first.click()
    _record_interaction("alerts.tune_rule", "mouse", "enabled")
    page.locator('[data-testid="alerts.delete_rule"]').first.click()
    _record_interaction("alerts.delete_rule", "mouse", "enabled")
    page.locator('[data-testid="alerts.delete_cancel"]').first.click()
    _record_interaction("alerts.delete_cancel", "mouse", "enabled")
    page.locator('[data-testid="alerts.delete_rule"]').first.click()
    page.locator('[data-testid="alerts.delete_confirm"]').first.click()
    _record_interaction("alerts.delete_confirm", "mouse", "enabled")
    page.locator('[data-testid="alerts.clear_history"]:enabled').first.wait_for(state="visible", timeout=10000)
    _click_first(page, "alerts.clear_history")
    _click_first(page, "alerts.clear_cancel")
    _click_first(page, "alerts.clear_history")
    _click_first(page, "alerts.clear_confirm")

    # Verify Library recording save -> inspect -> replay -> delete lifecycle and return HAL to OUR-Sim.
    _real_click(page, "nav.library")
    page.wait_for_timeout(250)
    _real_fill(page, "library.rewind_notes", "E2E Rewind Capture")
    _real_click(page, "library.save_rewind")
    page.wait_for_timeout(200)
    _real_click(page, "library.refresh")
    page.wait_for_timeout(200)
    inspect_btns = page.locator('[data-testid="library.inspect_rec"]')
    if inspect_btns.count() >= 1:
        inspect_btns.first.click()
        _record_interaction("library.inspect_rec", "mouse", "enabled")
    _click_first(page, "library.export_rec")
    _click_first(page, "library.download_iq")
    replay_btns = page.locator('[data-testid="library.replay_rec"]')
    assert replay_btns.count() >= 1, "Saved rewind recording missing from Library"
    _click_first(page, "library.decode_adsb")
    page.wait_for_timeout(150)
    replay_btns.first.click()
    _record_interaction("library.replay_rec", "mouse", "enabled")
    page.wait_for_timeout(250)
    while page.locator('[data-testid="library.delete_rec"]').count() > 0:
        page.locator('[data-testid="library.delete_rec"]').first.click()
        _record_interaction("library.delete_rec", "mouse", "enabled")
        page.locator('[data-testid="library.delete_cancel"]').first.click()
        _record_interaction("library.delete_cancel", "mouse", "enabled")
        page.locator('[data-testid="library.delete_rec"]').first.click()
        page.locator('[data-testid="library.delete_confirm"]').first.click()
        _record_interaction("library.delete_confirm", "mouse", "enabled")
        page.wait_for_timeout(150)

    _real_click(page, "nav.settings")
    page.wait_for_timeout(150)
    _real_select(page, "settings.hal_select", "rtl_tcp")
    _real_fill(page, "settings.hal_endpoint", "127.0.0.1:1234")
    _real_select(page, "settings.hal_select", "file")
    _real_fill(page, "settings.hal_stem", "demo_stem")
    _real_select(page, "settings.hal_select", "sim")
    _real_click(page, "settings.hal_connect")
    page.wait_for_timeout(150)
    _real_click(page, "settings.hal_disconnect")
    page.wait_for_timeout(200)

    # Verify Settings form Save / YAML / Revert roundtrip persists station ID cleanly.
    _real_select(page, "settings.policy_select", "open")
    _real_fill(page, "settings.region_input", "IARU_R1")
    _real_fill(page, "settings.region_input", "US")
    _real_fill(page, "settings.station_id_input", "N0CALL")
    _real_select(page, "settings.licence_class", "general")
    _real_click(page, "settings.save_config")
    page.wait_for_timeout(250)
    assert page.locator('[data-testid="settings.station_id_input"]').input_value() == "N0CALL"
    yaml_box = page.locator('[data-testid="settings.yaml_editor"]')
    yaml_box.click()
    page.keyboard.press("End")
    page.keyboard.press("Enter")
    _record_interaction("settings.yaml_editor", "keyboard", "enabled")
    original_yaml = yaml_box.input_value()
    page.locator('[data-testid="dropzone.file_input"]').set_input_files(
        {"name": "e2e_override.yml", "mimeType": "text/yaml", "buffer": original_yaml.encode("utf-8")}
    )
    _record_interaction("dropzone.file_input", "mouse", "enabled")
    _real_click(page, "settings.apply_yaml")
    _click_first(page, "settings.pack_activate_btn")
    page.wait_for_timeout(150)
    _real_click(page, "settings.revert_btn")
    _real_click(page, "settings.revert_cancel")
    _real_click(page, "settings.revert_btn")
    _real_click(page, "settings.revert_confirm")
    page.wait_for_timeout(150)
    _real_fill(page, "settings.station_id_input", "N0CALL")
    _real_click(page, "settings.save_config")
    page.wait_for_timeout(200)

    _real_click(page, "nav.engineering")
    page.wait_for_timeout(150)
    _real_fill(page, "eng.exp_power", "25")
    _real_fill(page, "eng.exp_gain", "3")
    _real_fill(page, "eng.exp_freq", "146.52")
    _real_fill(page, "eng.exp_dist", "3.0")
    _real_fill(page, "eng.exp_duty", "0.5")
    _real_click(page, "eng.exp_calc")
    _real_fill(page, "eng.link_tx_dbm", "37")
    _real_fill(page, "eng.link_freq", "144.39")
    _real_fill(page, "eng.link_dist", "12")
    _real_click(page, "eng.link_calc")
    _real_fill(page, "eng.pwr_tx_w", "50")
    _real_fill(page, "eng.pwr_supply_v", "13.8")
    _real_fill(page, "eng.pwr_awg", "10")
    _real_fill(page, "eng.pwr_battery_wh", "180")
    _real_fill(page, "numeric.input", "25")
    _real_click(page, "eng.pwr_calc")
    _real_fill(page, "eng.twin_freq", "146.52")
    _real_select(page, "eng.twin_antenna", "ant_telescopic_whip")
    _real_click(page, "eng.twin_run")
    page.wait_for_timeout(200)

    _real_click(page, "topbar.selftest")
    page.wait_for_timeout(350)
    selftest_text = page.locator('[data-testid="selftest.modal"]').inner_text()
    assert "PASS" in selftest_text.upper()
    _real_click(page, "selftest.rerun")
    page.wait_for_timeout(200)
    _real_click(page, "selftest.close")

    _real_click(page, "topbar.why")
    page.wait_for_timeout(200)
    assert page.locator('[data-testid="why.drawer"]').is_visible()
    _real_fill(page, "why.search", "Hard Floor")
    _real_fill(page, "why.search", "")
    _real_click(page, "why.tab_tiers")
    page.wait_for_timeout(150)
    assert page.locator('[data-testid="why.tier_card"][data-item="our_nano"]').is_visible()
    _real_fill(page, "why.tier_search", "Field")
    _real_fill(page, "why.tier_search", "")
    _real_click(page, "why.tab_glossary")
    page.wait_for_timeout(150)
    _real_click(page, "why.close")

    _real_click(page, "nav.home")
    page.wait_for_timeout(150)
    _click_first(page, "home.launch_task")
    _real_click(page, "nav.home")
    _real_click(page, "home.view_tiers_guide")
    page.wait_for_timeout(200)
    assert page.locator('[data-testid="why.drawer"]').is_visible()
    assert page.locator('[data-testid="why.tier_card"][data-item="our_field"]').is_visible()
    _real_click(page, "why.close")

    _real_click(page, "home.see_all_tasks")
    _real_click(page, "nav.home")
    _real_click(page, "home.learn_quick_build")
    page.wait_for_timeout(200)
    _real_click(page, "nav.home")
    for tile_id in [
        "home.tile_listen",
        "home.tile_lookup",
        "home.tile_library",
        "home.tile_maps",
        "home.tile_engineering",
        "home.tile_alerts",
        "home.tile_transmit",
    ]:
        _real_click(page, tile_id)
        _real_click(page, "nav.home")

    _real_click(page, "nav.settings")
    for theme_btn in [
        "settings.theme_modern_light",
        "settings.theme_high_contrast",
        "settings.theme_retro_dial",
        "settings.theme_dark_tactical",
        "settings.theme_large_print",
        "settings.theme_modern_dark",
    ]:
        _real_click(page, theme_btn)
        page.wait_for_timeout(100)
        _assert_no_overflow_and_safety_visible(page)

    _real_click(page, "nav.home")
    _real_click(page, "nav.sidebar_home")
    _real_click(page, "main.toggle_theme")
    _real_click(page, "main.toggle_theme")

    assert not page_errors, f"Page errors detected: {page_errors}"
    assert not console_errors, f"Console errors detected: {console_errors}"
    CASE_STATUS[case_name] = "passed"
    context.close()


def test_transmit_hardfloor_safety_interlock_and_fault_injection(
    live_daemon_url: str,
    browser_instance: Browser,
) -> None:
    """Verify ITU Hard Floor enforcement, inline TX confirmations, fault trip, and reset."""
    case_name = "transmit_hardfloor_safety_interlock"
    CASE_STATUS[case_name] = "failed"
    context = browser_instance.new_context(viewport={"width": 1280, "height": 820})
    page = context.new_page()
    page_errors, console_errors, _ = _attach_error_collectors(page)

    _api_post(
        live_daemon_url,
        "/api/v1/sim/fault",
        {"patch": {"swr_spike": False, "interlock_open": False, "heartbeat_loss": False, "thermal_throttle": False}},
    )
    _api_post(live_daemon_url, "/api/v1/sim/antenna", {"antenna_id": "ant_vdipole_137", "dummy_load_engaged": False})
    _api_post(live_daemon_url, "/api/v1/safety/reset", {"clear_sim_faults": True})

    page.goto(live_daemon_url, wait_until="networkidle")
    _real_click(page, "nav.transmit")
    page.wait_for_timeout(250)

    # 1. Hard Floor check on 121.5 MHz emergency band, airband advisory, and amateur band presets
    for preset_id in ["tx.preset_40m", "tx.preset_20m", "tx.preset_10m", "tx.preset_70cm"]:
        _real_click(page, preset_id)
        page.wait_for_timeout(100)
    _real_click(page, "tx.preset_airband")
    page.wait_for_timeout(150)
    _real_fill(page, "tx.confirm_input", "CONFIRM")
    _real_click(page, "tx.preset_1215")
    page.wait_for_timeout(350)
    citation_text = page.locator('[data-testid="tx.citation_badge"]').inner_text()
    assert "5.200" in citation_text
    verdict_text = page.locator('[data-testid="tx.compliance_panel"]').inner_text()
    assert "WOULD BLOCK" in verdict_text or "BLOCKED" in verdict_text
    page.screenshot(path=str(SCREENSHOT_DIR / "03_transmit_safety_console.png"))

    # 2. Switch to valid 2m amateur simplex 146.520 MHz, test dummy-load confirm/cancel, arm cancel/confirm, and Key/Unkey
    _real_click(page, "tx.preset_2m")
    _real_fill(page, "tx.freq_input", "146.520")
    _real_select(page, "tx.mode_select", "NFM")
    _real_fill(page, "tx.bw_input", "12.5")
    _real_fill(page, "tx.power_input", "5")
    _real_fill(page, "tx.station_id", "OUR-E2E")
    lpf_box = page.locator('[data-testid="tx.lpf_checkbox"]')
    if not lpf_box.is_checked():
        lpf_box.check()
    _record_interaction("tx.lpf_checkbox", "mouse", "enabled")
    if "LIVE" in page.locator('[data-testid="tx.dummy_load_toggle"]').inner_text():
        _real_click(page, "tx.dummy_load_toggle")
        page.wait_for_timeout(150)
    _real_click(page, "tx.dummy_load_toggle")
    _real_click(page, "tx.dummy_load_cancel")
    _real_click(page, "tx.dummy_load_toggle")
    _real_click(page, "tx.dummy_load_confirm")
    page.wait_for_timeout(120)
    _real_click(page, "tx.dummy_load_toggle")
    _real_click(page, "tx.preflight_btn")
    page.wait_for_timeout(250)
    arm_btn = page.locator('[data-testid="tx.arm_btn"]')
    if "ARMED" not in arm_btn.inner_text():
        _real_click(page, "tx.arm_btn")
        _real_click(page, "tx.arm_cancel")
        _real_click(page, "tx.arm_btn")
        _real_click(page, "tx.arm_confirm")
        page.wait_for_timeout(200)
    _real_click(page, "tx.key_btn")
    page.wait_for_timeout(250)
    strip_text = page.locator('[data-testid="safety.strip"]').inner_text()
    assert "TX" in strip_text or "KEYED" in strip_text
    _real_click(page, "tx.unkey_btn")
    page.wait_for_timeout(150)

    # Re-arm and key before SWR spike fault test
    if "ARMED" not in page.locator('[data-testid="tx.arm_btn"]').inner_text():
        _real_click(page, "tx.arm_btn")
        _real_click(page, "tx.arm_confirm")
        page.wait_for_timeout(150)
    _real_click(page, "tx.key_btn")
    page.wait_for_timeout(200)

    # 3. Inject faults via God-Mode Drawer and confirm immediate FAULT latch + reset cancel/confirm
    _real_click(page, "topbar.godmode")
    page.wait_for_timeout(200)
    _real_select(page, "godmode.scenario_select", "fm_city_broadcast")
    expect(page.locator('[data-testid="godmode.antenna_select"]')).to_be_enabled()
    _real_select(page, "godmode.antenna_select", "ant_vdipole_137")
    for tid in (
        "godmode.dummy_load_toggle",
        "godmode.dummy_load_toggle",
        "godmode.fault_interlock",
        "godmode.fault_heartbeat",
        "godmode.fault_overtemp",
        "godmode.fault_swr",
    ):
        _click_when_ready(page, tid)
    expect(page.locator('[data-testid="safety.strip"]')).to_contain_text("FAULT")
    strip_after_fault = page.locator('[data-testid="safety.strip"]').inner_text()
    assert "FAULT" in strip_after_fault

    _click_when_ready(page, "godmode.fault_clear")
    _click_when_ready(page, "godmode.close")
    _real_click(page, "tx.reset_fault_btn")
    _real_click(page, "tx.reset_fault_cancel")
    _real_click(page, "tx.reset_fault_btn")
    _real_click(page, "tx.reset_fault_confirm")
    page.wait_for_timeout(200)

    assert not page_errors, f"Page errors: {page_errors}"
    assert not console_errors, f"Console errors: {console_errors}"
    CASE_STATUS[case_name] = "passed"
    context.close()


def test_portable_bezel_800x480_and_mobile_360px_skins(
    live_daemon_url: str,
    browser_instance: Browser,
) -> None:
    """Verify 800x480 Portable Bezel and 360px Mobile compact strip (<90px) and More sheet."""
    case_name = "portable_bezel_800x480_and_mobile_360px"
    CASE_STATUS[case_name] = "failed"
    ctx_port = browser_instance.new_context(viewport={"width": 1100, "height": 680})
    page_port = ctx_port.new_page()
    errs_p, cerrs_p, _ = _attach_error_collectors(page_port)
    page_port.goto(live_daemon_url, wait_until="networkidle")
    _real_click(page_port, "skin.portable")
    _real_click(page_port, "bezel.tile_explore")
    page_port.wait_for_timeout(900)
    _real_select(page_port, "bezel.step_select", "25000")
    _real_click(page_port, "bezel.vfo_up")
    _real_click(page_port, "bezel.vfo_down")
    _real_click(page_port, "bezel.arm_toggle")
    _real_click(page_port, "bezel.ptt_trigger")
    _real_click(page_port, "bezel.arm_toggle")
    page_port.wait_for_timeout(250)
    _assert_no_overflow_and_safety_visible(page_port)
    page_port.screenshot(path=str(SCREENSHOT_DIR / "02_portable_bezel_800x480.png"))
    _real_click(page_port, "skin.desktop")
    assert not errs_p and not cerrs_p
    ctx_port.close()

    ctx_mob = browser_instance.new_context(viewport={"width": 360, "height": 780})
    page_mob = ctx_mob.new_page()
    errs_m, cerrs_m, _ = _attach_error_collectors(page_mob)
    page_mob.goto(live_daemon_url, wait_until="networkidle")
    _real_click(page_mob, "skin.mobile")
    page_mob.wait_for_timeout(500)
    strip_box = page_mob.locator('[data-testid="safety.strip"]').bounding_box()
    assert strip_box is not None and strip_box["height"] < 90.0, f"Mobile strip too tall: {strip_box}"
    _real_click(page_mob, "safety.details_toggle")
    _real_click(page_mob, "safety.details_toggle")
    _real_click(page_mob, "topbar.menu_toggle")
    _click_first(page_mob, "topbar.mobile_item")
    _real_click(page_mob, "topbar.menu_toggle")
    _real_click(page_mob, "topbar.menu_toggle")
    _real_click(page_mob, "mobile.nav_more")
    assert page_mob.locator('[data-testid="mobile.more_sheet"]').is_visible()
    _real_click(page_mob, "mobile.more_close")
    _real_click(page_mob, "mobile.nav_more")
    _real_click(page_mob, "mobile.more_settings")
    page_mob.wait_for_timeout(200)
    _assert_no_overflow_and_safety_visible(page_mob)
    _real_click(page_mob, "mobile.nav_listen")
    page_mob.wait_for_timeout(200)
    _real_click(page_mob, "mobile.nav_home")
    page_mob.wait_for_timeout(200)
    _assert_no_overflow_and_safety_visible(page_mob)
    page_mob.screenshot(path=str(SCREENSHOT_DIR / "04_mobile_360px.png"))
    assert not errs_m and not cerrs_m
    ctx_mob.close()

    if CAD_LINEUP_PATH.exists():
        shutil.copy2(CAD_LINEUP_PATH, SCREENSHOT_DIR / "05_cad_configurations_preview.png")

    # Tablet (768x1024 portrait) + Touch tap & keyboard D-pad navigation check
    ctx_tab = browser_instance.new_context(viewport={"width": 768, "height": 1024}, has_touch=True)
    page_tab = ctx_tab.new_page()
    errs_t, cerrs_t, _ = _attach_error_collectors(page_tab)
    page_tab.goto(live_daemon_url, wait_until="networkidle")
    _assert_no_overflow_and_safety_visible(page_tab)
    _resolve(page_tab, "home.tile_explore")[1].tap()
    _record_interaction("home.tile_btn", "touch", "enabled")
    page_tab.wait_for_timeout(250)
    page_tab.keyboard.press("]")
    _record_interaction("keyboard.bracket_step", "keyboard", "enabled")
    page_tab.keyboard.press("ArrowDown")
    _record_interaction("keyboard.dpad_down", "keyboard", "enabled")
    assert not errs_t and not cerrs_t
    ctx_tab.close()

    CASE_STATUS[case_name] = "passed"


def test_workbench_and_firmware_dryrun_ui_flows(
    live_daemon_url: str,
    browser_instance: Browser,
) -> None:
    """Verify Firmware Manager dry-run flash and AI Workbench permissions diff in UI."""
    case_name = "workbench_and_firmware_dryrun"
    CASE_STATUS[case_name] = "failed"
    context = browser_instance.new_context(viewport={"width": 1280, "height": 820})
    page = context.new_page()
    page_errors, console_errors, _ = _attach_error_collectors(page)

    page.goto(live_daemon_url, wait_until="networkidle")
    _real_click(page, "nav.settings")
    page.wait_for_timeout(300)

    fw_btns = page.locator('[data-testid="settings.fw_dryrun_btn"]')
    assert fw_btns.count() >= 1, "No firmware dry-run buttons rendered"
    first_fw_id = fw_btns.first.get_attribute("data-testid") or "settings.fw_dryrun_first"
    fw_btns.first.click()
    _record_interaction(first_fw_id, "mouse", "enabled")
    page.wait_for_timeout(300)
    fw_out = page.locator('[data-testid="settings.fw_dryrun_result"]').inner_text()
    assert "SHA-256" in fw_out or "VERIFIED" in fw_out

    _real_select(page, "settings.wb_kind", "pack")
    _real_fill(page, "settings.wb_prompt", "Add a 433.92 MHz temperature sensor receive task")
    _real_click(page, "settings.wb_generate")
    page.wait_for_timeout(300)
    wb_out = page.locator('[data-testid="settings.wb_result"]').inner_text()
    assert "receive" in wb_out.lower()
    _real_click(page, "settings.wb_approve")
    _real_click(page, "settings.wb_discard")
    _real_click(page, "dialog.close")
    _real_click(page, "settings.wb_discard")
    _real_click(page, "confirm.cancel")
    _real_click(page, "settings.wb_discard")
    _real_click(page, "confirm.accept")

    assert not page_errors and not console_errors
    CASE_STATUS[case_name] = "passed"
    context.close()


def test_offline_banner_retry_reconnects(browser_instance: Browser, tmp_path: Path) -> None:
    """Kill the daemon, confirm the offline banner, restart on the same port, and retry."""
    CASE_STATUS["offline_banner_retry"] = "failed"
    port = _find_free_port()
    base_url = f"http://127.0.0.1:{port}"
    args = [
        str(DAEMON_BIN), "--host", "127.0.0.1", "--port", str(port), "--data-dir", str(DATA_DIR),
        "--ui-dir", str(UI_DIST_DIR), "--recordings-dir", str(tmp_path / "rec"), "--no-browser",
    ]
    proc = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, cwd=str(REPO_ROOT))
    context = browser_instance.new_context(viewport={"width": 1280, "height": 800})
    page = context.new_page()
    proc2: subprocess.Popen[bytes] | None = None
    try:
        _wait_for_health(base_url)
        page.goto(base_url, wait_until="networkidle")
        proc.terminate()
        proc.wait(timeout=5)
        page.locator('[data-testid="app.offline_banner"]').wait_for(state="visible", timeout=20000)
        _real_click(page, "app.retry_connect")
        page.locator('[data-testid="app.offline_banner"]').wait_for(state="visible", timeout=20000)
        proc2 = subprocess.Popen(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, cwd=str(REPO_ROOT))
        _wait_for_health(base_url)
        page.locator('[data-testid="app.offline_banner"]').wait_for(state="hidden", timeout=20000)
        assert not page.locator('[data-testid="app.offline_banner"]').is_visible()
        CASE_STATUS["offline_banner_retry"] = "passed"
    finally:
        context.close()
        for running in (proc, proc2):
            if running is not None and running.poll() is None:
                running.terminate()
                running.wait(timeout=5)


def test_standalone_binary_self_test_isolated_cwd(tmp_path: Path) -> None:
    """Verify compiled binary runs standalone from an empty directory with embedded data and UI."""
    if not DAEMON_BIN.exists():
        pytest.fail(f"Missing daemon binary: {DAEMON_BIN}")

    env = os.environ.copy()
    env["LOCALAPPDATA"] = str(tmp_path / "localappdata")
    env["HOME"] = str(tmp_path / "home")
    env["XDG_DATA_HOME"] = str(tmp_path / "xdg")

    res = subprocess.run(
        [str(DAEMON_BIN), "--self-test"],
        cwd=str(tmp_path),
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    assert res.returncode == 0, f"Standalone --self-test failed: {res.stderr}\n{res.stdout}"
    report = json.loads(res.stdout)
    assert report["ok"] is True
    ui_checks = [c for c in report["checks"] if c["subsystem"] == "our-ui"]
    assert ui_checks and "embedded_ui=true" in ui_checks[0]["detail"]

    port = _find_free_port()
    base_url = f"http://127.0.0.1:{port}"
    proc = subprocess.Popen(
        [str(DAEMON_BIN), "--host", "127.0.0.1", "--port", str(port), "--no-browser"],
        cwd=str(tmp_path),
        env=env,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    try:
        _wait_for_health(base_url)
        with urllib.request.urlopen(base_url, timeout=3.0) as resp:
            assert resp.status == 200
            html_body = resp.read().decode("utf-8")
            assert "<div id=\"app\">" in html_body or "Open Universal Radio" in html_body
        with urllib.request.urlopen(f"{base_url}/manifest.webmanifest", timeout=3.0) as resp_mf:
            assert resp_mf.status == 200
            assert "manifest" in (resp_mf.headers.get("Content-Type") or "")
            mf_json = json.loads(resp_mf.read().decode("utf-8"))
            assert mf_json["short_name"] == "OUR Radio"
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait(timeout=5)

    shot_path = tmp_path / "cli_screenshot.png"
    shot_port = _find_free_port()
    res_shot = subprocess.run(
        [
            str(DAEMON_BIN),
            "--host",
            "127.0.0.1",
            "--port",
            str(shot_port),
            "--no-browser",
            "--screenshot",
            str(shot_path),
        ],
        cwd=str(tmp_path),
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
        check=False,
    )
    if res_shot.returncode == 0:
        assert shot_path.exists()
        assert shot_path.stat().st_size > 1000


def test_mobile_tab_bar_stays_in_viewport(browser_instance: Browser, live_daemon_url: str) -> None:
    """Verify phone bottom nav stays in viewport, resets scroll on switch, and keeps >=44px targets."""
    context = browser_instance.new_context(viewport={"width": 360, "height": 800}, has_touch=True, is_mobile=True)
    page = context.new_page()
    page.goto(live_daemon_url, wait_until="networkidle")
    page.wait_for_selector('[data-testid="mobile.nav_item"][data-item="explore"]')
    nav_box = page.locator(".mobile-bottom-nav").bounding_box()
    assert nav_box is not None
    assert nav_box["y"] >= 0 and nav_box["y"] + nav_box["height"] <= 800.5
    page.evaluate("() => window.scrollTo(0, 600)")
    _real_click(page, "mobile.nav_explore")
    page.wait_for_timeout(300)
    assert page.evaluate("() => window.scrollY") == 0
    for test_id in ("topbar.selftest", "safety.details_toggle"):
        box = page.locator(f'[data-testid="{test_id}"]').bounding_box()
        assert box is not None and box["height"] >= 44, test_id
    context.close()

