import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { describe, expect, it, vi } from 'vitest';
import { buildWebSocketUrl, normalizeArrayPayload, RadioApiClient } from '../api';
import {
  normalizeDecodedEvents,
  normalizeFirmwareCatalog,
  normalizePreflight,
  normalizeRecording,
  normalizeSafetyState,
  normalizeStreamFrame,
  normalizeWorkbench,
} from '../normalizers';
import { ApiClientError, toFriendlyError } from '../errors';
import { computeNonOverlappingLabels, detectSpectrumPeaks } from '../geometry';
import { formatBytes, formatFrequencyHz, formatTemplate, RADIO_TIER_ITEMS } from '../strings';
import { parseQuickFrequencyHz } from '../stores';
import {
  computeContrastRatio,
  getCanvasThemeColors,
  normalizeThemeId,
  samplePaletteRgb,
  THEME_LIST,
  WATERFALL_PALETTE_LIST,
} from '../theme';

function collectSourceFiles(dirPath: string): string[] {
  const results: string[] = [];
  for (const entryName of readdirSync(dirPath)) {
    const fullPath = join(dirPath, entryName);
    const stat = statSync(fullPath);
    if (stat.isDirectory()) {
      results.push(...collectSourceFiles(fullPath));
    } else if (fullPath.endsWith('.ts') || fullPath.endsWith('.svelte')) {
      results.push(fullPath);
    }
  }
  return results;
}

describe('Theme accessibility and palette math', () => {
  it('enforces WCAG AA >= 4.5:1 across all 6 themes and AAA >= 7:1 on high-contrast', () => {
    expect(THEME_LIST).toHaveLength(6);
    for (const pack of THEME_LIST) {
      const minRatio = pack.id === 'high-contrast' ? 7.0 : 4.5;
      expect(computeContrastRatio(pack.textPrimary, pack.bgPrimary)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.textPrimary, pack.bgSecondary)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.textPrimary, pack.bgElevated)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.textSecondary, pack.bgElevated)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.textMuted, pack.bgElevated)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.accentContrast, pack.accentPrimary)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.txContrast, pack.txHighlight)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.dangerContrast, pack.dangerFill)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.successContrast, pack.successFill)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.warnContrast, pack.warnFill)).toBeGreaterThanOrEqual(minRatio);
      expect(computeContrastRatio(pack.borderSubtle, pack.bgSecondary)).toBeGreaterThanOrEqual(3.0);
    }
    expect(normalizeThemeId('modern_dark')).toBe('modern-dark');
    expect(normalizeThemeId('high_contrast')).toBe('high-contrast');
    expect(normalizeThemeId('unknown_pack')).toBe('modern-dark');
  });

  it('samples all 5 waterfall palettes cleanly within 0..255 RGB bounds', () => {
    expect(WATERFALL_PALETTE_LIST).toHaveLength(5);
    for (const palette of WATERFALL_PALETTE_LIST) {
      for (const sampleVal of [-0.5, 0, 0.25, 0.5, 0.75, 1, 1.5]) {
        const [red, green, blue] = samplePaletteRgb(palette.id, sampleVal);
        expect(red).toBeGreaterThanOrEqual(0);
        expect(red).toBeLessThanOrEqual(255);
        expect(green).toBeGreaterThanOrEqual(0);
        expect(green).toBeLessThanOrEqual(255);
        expect(blue).toBeGreaterThanOrEqual(0);
        expect(blue).toBeLessThanOrEqual(255);
      }
    }
    const themeColors = getCanvasThemeColors('retro-dial');
    expect(themeColors.bgPrimary.length).toBeGreaterThan(0);
  });
});

describe('Geometry peak detection and label collision guard', () => {
  it('detects true spectral peaks above median noise floor', () => {
    const bins = Array.from({ length: 64 }, () => -105);
    bins[16] = -52;
    bins[42] = -38;
    const peaks = detectSpectrumPeaks(bins, 100_000_000, 2_000_000, 4);
    expect(peaks.length).toBe(2);
    expect(peaks[0].index).toBe(42);
    expect(peaks[1].index).toBe(16);
  });

  it('prevents overlapping bounding boxes when placing SVG labels', () => {
    const placed = computeNonOverlappingLabels(
      [
        { id: 'target_1', text: 'UAL123', anchorX: 120, anchorY: 120, boxWidth: 60, boxHeight: 16 },
        { id: 'target_2', text: 'AAL456', anchorX: 122, anchorY: 121, boxWidth: 60, boxHeight: 16 },
      ],
      400,
      400,
      4,
    );
    expect(placed).toHaveLength(2);
    expect(placed[0].y).not.toBe(placed[1].y);
  });
});

describe('API client routing and friendly error formatting', () => {
  it('routes REST calls to expected openapi paths and handles error messages cleanly', async () => {
    const calls: Array<{ url: string; method: string }> = [];
    const fetchMock = vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const urlText = String(input);
      calls.push({ url: urlText, method: init?.method ?? 'GET' });
      if (urlText.includes('/api/v1/transmit/preflight')) {
        return new Response(
          JSON.stringify({
            allowed: false,
            hardfloor_blocked: true,
            would_block: true,
            citation: 'RR 5.200',
            band_advisory: 'Aeronautical emergency channel',
            requires_typed_confirm: false,
            requires_lpf_confirm: false,
            drive_ladder: [],
            rf_exposure_safe_m: 0.4,
            reasons: ['Blocked by ITU RR 5.200'],
          }),
          { status: 200, headers: { 'Content-Type': 'application/json' } },
        );
      }
      if (urlText.includes('/api/v1/self-test')) {
        return new Response(JSON.stringify({ message: 'Hardware disconnected' }), {
          status: 503,
          headers: { 'Content-Type': 'application/json' },
        });
      }
      return new Response(JSON.stringify({ ok: true }), {
        status: 200,
        headers: { 'Content-Type': 'application/json' },
      });
    });
    vi.stubGlobal('fetch', fetchMock);

    const client = new RadioApiClient('http://127.0.0.1:8080', 2000);
    await client.health();
    await client.activateTask('noaa/apt');
    const preflight = await client.transmitPreflight({
      freq_hz: 121_500_000,
      mode: 'AM',
      bandwidth_hz: 12_500,
      power_w: 5,
      dummy_load: false,
      lpf_engaged: true,
      confirmation_text: '',
      station_id: 'TEST',
    });
    expect(preflight.hardfloor_blocked).toBe(true);
    expect(preflight.citation).toBe('RR 5.200');
    expect(calls[0]).toEqual({ url: 'http://127.0.0.1:8080/api/v1/health', method: 'GET' });
    expect(calls[1]).toEqual({
      url: 'http://127.0.0.1:8080/api/v1/tasks/noaa%2Fapt/activate',
      method: 'POST',
    });

    await expect(client.runSelfTest()).rejects.toBeInstanceOf(ApiClientError);
    vi.unstubAllGlobals();
  });

  it('normalizes array and nested object responses and formats helpers', () => {
    expect(normalizeArrayPayload<{ id: string }>([{ id: 'one' }], 'tasks')).toHaveLength(1);
    expect(normalizeArrayPayload<{ id: string }>({ tasks: [{ id: 'two' }] }, 'tasks')).toHaveLength(1);
    expect(formatFrequencyHz(146_520_000)).toBe('146.520 MHz');
    expect(formatBytes(2048)).toBe('2.0 KB');
    expect(formatTemplate('Tuned {freq} in {mode}', { freq: '98.5 MHz', mode: 'FM' })).toBe(
      'Tuned 98.5 MHz in FM',
    );
    expect(buildWebSocketUrl('http://127.0.0.1:8080')).toBe('ws://127.0.0.1:8080/ws/stream');
    expect(toFriendlyError(new Error('Raw line\n    at internal.ts:12'))).not.toContain('internal.ts');
    expect(RADIO_TIER_ITEMS).toHaveLength(8);
    expect(RADIO_TIER_ITEMS.map((item) => item.id)).toEqual([
      'our_sim',
      'our_nano',
      'our_pocket',
      'our_bench',
      'our_field',
      'our_pro',
      'our_apex',
      'custom_build',
    ]);
    expect(parseQuickFrequencyHz('146.52')).toBe(146_520_000);
    expect(parseQuickFrequencyHz('7.074 MHz')).toBe(7_074_000);
    expect(parseQuickFrequencyHz('14074k')).toBe(14_074_000);
    expect(parseQuickFrequencyHz('1090')).toBe(1_090_000_000);
    expect(parseQuickFrequencyHz('not-a-freq')).toBeNull();
  });

  it('normalizes Rust our-daemon StreamFrame, SafetyState, FirmwareCatalog, and Workbench payloads', () => {
    const safety = normalizeSafetyState({ state: 'LatchedFault', reason: 'analog_swr_trip' }, false);
    expect(safety.state).toBe('FAULT');
    expect(safety.fault_reason).toBe('analog_swr_trip');

    const streamFrame = normalizeStreamFrame({
      center_hz: 146_520_000,
      sample_rate_hz: 2_000_000,
      bins_dbfs: [-100, -45, -100],
      peak_dbfs: -45,
      noise_floor_dbfs: -100,
      tx_active: false,
      safety_state: { state: 'ArmedIdle' },
      sim_telemetry: {
        battery_v: 13.5,
        pa_temp_c: 32.0,
        measured_swr: 1.2,
        forward_power_w: 0,
        reflected_power_w: 0,
        dummy_load_engaged: true,
        active_antenna_id: 'ant_whip',
      },
    });
    expect(streamFrame).not.toBeNull();
    expect(streamFrame?.spectrum_dbfs).toEqual([-100, -45, -100]);
    expect(streamFrame?.safety_state.armed).toBe(true);
    expect(streamFrame?.telemetry.active_antenna).toBe('ant_whip');

    const fw = normalizeFirmwareCatalog([
      {
        variant: 'full',
        manifest: {
          variant: 'full',
          target_arch: 'x86_64',
          version: '0.1.0',
          sha256: 'a'.repeat(64),
          size_bytes: 2048000,
          rollback_capable: true,
          flash_method: 'native_installer',
        },
      },
    ]);
    expect(fw.catalog).toHaveLength(1);
    expect(fw.catalog[0].target_arch).toBe('x86_64');

    const wb = normalizeWorkbench({
      artifact_kind: 'task_recipe',
      yaml_preview: 'id: test',
      permissions_diff: { added: ['receive', 'transmit_request'], removed: [], requires_human_review: true },
      sim_verification: { passed: true, notes: 'ok' },
    });
    expect(wb.added_permissions).toContain('transmit_request');
    expect(wb.requires_human_review).toBe(true);

    const rec = normalizeRecording({
      ok: true,
      recording: {
        stem: 'rewind_test_1',
        center_hz: 100_100_000,
        sample_rate_hz: 2_400_000,
        sample_count: 240_000,
        datetime: '2026-11-29T00:00:00Z',
        description: 'Rewind test',
      },
    });
    expect(rec.id).toBe('rewind_test_1');
    expect(rec.center_hz).toBe(100_100_000);
    expect(rec.filename).toBe('rewind_test_1.sigmf-data');

    const preflightReadable = normalizePreflight({
      allowed: false,
      blocked_by: 'safety_controller_disarmed',
      reasons: ['safety_controller_disarmed'],
      hardfloor: { allowed: true, would_block: false, citations: [] },
      rf_exposure: { safe_distance_uncontrolled_m: 1.2 },
    });
    expect(preflightReadable.allowed).toBe(false);
    expect(preflightReadable.reasons[0]).toContain('Safety Controller must be ARMED');

    const evts = normalizeDecodedEvents([
      { id: 'e1', kind: 'adsb', freq_hz: 1_090_000_000, callsign_or_id: 'UAL123', summary: 'FL340', lat: 37.6, lon: -122.3 },
      { id: 'e2', protocol: 'HI-21CM', freq_hz: 1_420_405_752, callsign_or_id: 'H1', summary: 'Line drift' },
    ]);
    expect(evts).toHaveLength(2);
    expect(evts[0].callsign_or_id).toBe('UAL123');
    expect(evts[1].kind).toBe('weather_sat');
  });
});

describe('Source hygiene and UI quality invariants', () => {
  it('contains zero hex literals outside theme files, zero console.log, pure ASCII, and valid button testids', () => {
    const srcRoot = resolve(__dirname, '..', '..');
    const files = collectSourceFiles(srcRoot);
    expect(files.length).toBeGreaterThan(15);

    const testIdPattern = /^[a-z0-9_]+\.[a-z0-9_]+$/;
    const hexColorRegex = /#[0-9a-fA-F]{3,8}\b/g;

    for (const filePath of files) {
      const normalizedPath = filePath.replace(/\\/g, '/');
      const content = readFileSync(filePath, 'utf8');
      const isThemeModule = normalizedPath.endsWith('/lib/theme.ts') || normalizedPath.endsWith('/lib/theme.css');
      const isTestFile = normalizedPath.includes('/__tests__/');

      const forbiddenLogCall = `${'console'}.${'log'}(`;
      expect(content.includes(forbiddenLogCall)).toBe(false);
      for (let idx = 0; idx < content.length; idx += 1) {
        const charCode = content.charCodeAt(idx);
        expect(charCode).toBeLessThan(128);
      }

      if (!isThemeModule && !isTestFile) {
        const cleaned = content.replace(/#app\b/g, '');
        const hexMatches = cleaned.match(hexColorRegex) ?? [];
        expect(hexMatches).toEqual([]);
      }

      if (normalizedPath.endsWith('.svelte')) {
        const buttonPattern = new RegExp('<' + 'button\\b[\\s\\S]*?>', 'g');
        const buttonTags = content.match(buttonPattern) ?? [];
        for (const tag of buttonTags) {
          expect(/type="(button|submit)"/.test(tag)).toBe(true);
          expect(/aria-label=/.test(tag)).toBe(true);
          expect(/title=/.test(tag)).toBe(true);
          const staticTestId = tag.match(/data-testid="([^"]+)"/);
          if (staticTestId) {
            expect(testIdPattern.test(staticTestId[1])).toBe(true);
          } else {
            expect(/data-testid=\{/.test(tag)).toBe(true);
          }
        }
      }
    }
  });
});
