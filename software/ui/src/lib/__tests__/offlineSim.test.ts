import { describe, expect, it } from 'vitest';
import { handleStaticApi } from '../offlineSim';

describe('offlineSim standalone client API', () => {
  it('refuses protected aviation distress 121.5 MHz and tunes NFM frequencies', () => {
    const preflight = handleStaticApi('POST', '/api/v1/transmit/preflight', { freq_hz: 121_500_000 }) as {
      allowed: boolean;
      decision: string;
      rule_citations: string[];
    };
    expect(preflight.allowed).toBe(false);
    expect(preflight.decision).toBe('REFUSED');
    expect(preflight.rule_citations[0]).toContain('47 CFR');

    const tuned = handleStaticApi('POST', '/api/v1/radio/tune', { freq_hz: 146_520_000, mode: 'NFM' }) as {
      ok: boolean;
      radio: { center_hz: number };
    };
    expect(tuned.ok).toBe(true);
    expect(tuned.radio.center_hz).toBe(146_520_000);
  });
});
