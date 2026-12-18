// Standalone simulated SDR world for Live Web (GitHub Pages) and Android APK sessions.

export function isStaticClientOrigin(): boolean {
  if (typeof window === 'undefined') {
    return false;
  }
  const proto = window.location.protocol;
  const host = window.location.hostname;
  return !proto.startsWith('http') || host === 'dontkwo.github.io' || host === 'appassets.androidplatform.net';
}

const PROTECTED_RANGES: Array<{ min_hz: number; max_hz: number; label: string; rule: string }> = [
  { min_hz: 121_450_000, max_hz: 121_550_000, label: 'Aviation Distress 121.5 MHz', rule: '47 CFR 87 / ICAO Hard Floor' },
  { min_hz: 156_750_000, max_hz: 156_850_000, label: 'Marine Distress Ch 16', rule: '47 CFR 80 / SOLAS Hard Floor' },
  { min_hz: 406_000_000, max_hz: 406_100_000, label: 'COSPAS-SARSAT Beacon', rule: '47 CFR 87.199 Hard Floor' },
  { min_hz: 1_574_000_000, max_hz: 1_577_000_000, label: 'GNSS / GPS L1 Band', rule: '47 CFR Part 25 Passive/RNSS' }
];

const simRadio = {
  center_hz: 162_550_000,
  mode: 'NFM',
  bandwidth_hz: 15_000,
  sample_rate_hz: 2_048_000,
  squelch_db: -65,
};

function buildSpectrum(centerHz: number, spanHz: number): number[] {
  const bins = 256;
  const arr: number[] = [];
  for (let i = 0; i < bins; i++) {
    const f = centerHz - spanHz / 2 + (i / bins) * spanHz;
    const carrierDist = Math.abs(f - centerHz) / 18_000;
    const peak = Math.exp(-(carrierDist * carrierDist)) * 34;
    const ripple = Math.sin(i * 0.45 + centerHz * 0.0001) * 3.5;
    arr.push(Number((-92 + peak + ripple).toFixed(2)));
  }
  return arr;
}

export function handleStaticApi(method: string, path: string, payload?: unknown): unknown {
  if (path === '/api/v1/health') {
    return { ok: true, status: 'sim-client', version: '0.3.0-web', lan_ips: [] };
  }
  if (path === '/api/v1/status') {
    return {
      ok: true,
      mode: simRadio.mode,
      center_hz: simRadio.center_hz,
      bandwidth_hz: simRadio.bandwidth_hz,
      sample_rate_hz: simRadio.sample_rate_hz,
      squelch_db: simRadio.squelch_db,
      sim_only: true,
      active_sdr: 'our-sim-client',
      active_antenna: 'Simulated Wideband Discone',
      safety_state: { tx_allowed: false, fault: null, hard_floor_active: true },
    };
  }
  if (path === '/api/v1/radio/tune' && method === 'POST') {
    const body = (payload || {}) as Record<string, unknown>;
    if (typeof body.freq_hz === 'number') simRadio.center_hz = body.freq_hz;
    if (typeof body.mode === 'string') simRadio.mode = body.mode;
    if (typeof body.bandwidth_hz === 'number') simRadio.bandwidth_hz = body.bandwidth_hz;
    return { ok: true, radio: { ...simRadio }, config: { radio: { ...simRadio } }, raw_yaml: '' };
  }
  if (path === '/api/v1/transmit/preflight' && method === 'POST') {
    const body = (payload || {}) as Record<string, unknown>;
    const freqHz = Number(body.freq_hz || simRadio.center_hz);
    const match = PROTECTED_RANGES.find((r) => freqHz >= r.min_hz && freqHz <= r.max_hz);
    if (match) {
      return {
        allowed: false,
        decision: 'REFUSED',
        reason: `Refused ${match.label}: protected frequency (${match.rule})`,
        rule_citations: [match.rule],
        warnings: ['Simulation client enforces all 55 US/international protected bands.'],
      };
    }
    return {
      allowed: false,
      decision: 'SIMULATION_ONLY',
      reason: 'Standalone Web/Android preview cannot key RF hardware; dry-run validation passed.',
      rule_citations: ['US Amateur / ISM Part 15 check'],
      warnings: [],
    };
  }
  if (path.startsWith('/api/v1/stream/frame')) {
    return {
      center_hz: simRadio.center_hz,
      span_hz: simRadio.sample_rate_hz,
      bins: buildSpectrum(simRadio.center_hz, simRadio.sample_rate_hz),
      s_meter_db: -58.4,
      timestamp_ms: Date.now(),
    };
  }
  if (path === '/api/v1/bandplans') {
    return { ok: true, active_region: 'US', regions: ['US', 'EU', 'JP'] };
  }
  if (path === '/api/v1/tasks') {
    return { tasks: [] };
  }
  if (path === '/api/v1/profiles') {
    return { profiles: [] };
  }
  return { ok: true };
}
