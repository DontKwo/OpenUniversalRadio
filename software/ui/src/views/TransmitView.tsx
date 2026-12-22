import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient, normalizeArrayPayload } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { daemonStatus, refreshAllDaemonData, transmitLog } from '../lib/stores';
import { formatAlertCode, formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import type { TransmitPreflightResult } from '../lib/types';
import { ourStyles } from '../styles';

const TX_PRESETS = [
  { key: '40m', label: '7.030 MHz (40m)', freq: '7.030', mode: 'CW', bw: 0.5, power: 5 },
  { key: '20m', label: '14.074 MHz (20m)', freq: '14.074', mode: 'USB', bw: 3.0, power: 5 },
  { key: '10m', label: '28.400 MHz (10m)', freq: '28.400', mode: 'USB', bw: 3.0, power: 5 },
  { key: '2m', label: '146.520 MHz (2m)', freq: '146.520', mode: 'NFM', bw: 12.5, power: 5 },
  { key: '70cm', label: '446.000 MHz (70cm)', freq: '446.000', mode: 'NFM', bw: 12.5, power: 5 },
  { key: '1215', label: '121.5 MHz (Hard Floor)', freq: '121.500', mode: 'AM', bw: 12.5, power: 5 },
  { key: 'airband', label: '124.850 MHz (Advisory)', freq: '124.850', mode: 'AM', bw: 12.5, power: 5 },
] as const;

export function TransmitView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const logEntries = useObservable(transmitLog);

  const [txFreqMhz, setTxFreqMhz] = useState<string>('146.520');
  const [txMode, setTxMode] = useState<string>('NFM');
  const [txBwKhz, setTxBwKhz] = useState<number>(12.5);
  const [txPowerW, setTxPowerW] = useState<number>(5);
  const [lpfEngaged, setLpfEngaged] = useState<boolean>(true);
  const [confirmText, setConfirmText] = useState<string>('');
  const [stationId, setStationId] = useState<string>('OUR-BENCH');

  const [preflight, setPreflight] = useState<TransmitPreflightResult | null>(null);
  const [checkingPreflight, setCheckingPreflight] = useState<boolean>(false);
  const [busyKey, setBusyKey] = useState<boolean>(false);
  const [busySafety, setBusySafety] = useState<boolean>(false);
  const [confirmLiveAntennaPending, setConfirmLiveAntennaPending] = useState<boolean>(false);
  const [confirmArmPending, setConfirmArmPending] = useState<boolean>(false);
  const [confirmResetPending, setConfirmResetPending] = useState<boolean>(false);

  const safety = status.safety_state;
  const dummyLoad = status.telemetry.dummy_load_engaged;
  const parsedFreqHz = Math.round((Number(txFreqMhz) || 0) * 1_000_000);
  const isSensitiveBand = parsedFreqHz >= 118_000_000 && parsedFreqHz <= 137_000_000;
  const needsConfirm = Boolean(preflight?.requires_typed_confirm || isSensitiveBand);
  const preflightBlocked = Boolean(preflight && !preflight.allowed);

  const runPreflight = async (overrideDummy?: boolean, overrideFreq?: string, overrideMode?: string, overrideBw?: number, overridePower?: number): Promise<void> => {
    const fMhz = overrideFreq ?? txFreqMhz;
    const fHz = Math.round((Number(fMhz) || 0) * 1_000_000);
    if (fHz <= 0) {
      return;
    }
    setCheckingPreflight(true);
    try {
      const next = await apiClient.transmitPreflight({
        freq_hz: fHz,
        mode: overrideMode ?? txMode,
        bandwidth_hz: Math.max(100, Number(overrideBw ?? txBwKhz) || 12.5) * 1000,
        power_w: overridePower ?? txPowerW,
        dummy_load: overrideDummy ?? dummyLoad,
        lpf_engaged: lpfEngaged,
        confirmation_text: confirmText.trim(),
        station_id: stationId.trim(),
      });
      setPreflight(next);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setCheckingPreflight(false);
    }
  };

  useEffect(() => {
    void runPreflight();
  }, []);

  const applyDummyLoad = async (nextDummy: boolean): Promise<void> => {
    if (busySafety) {
      return;
    }
    setBusySafety(true);
    setConfirmLiveAntennaPending(false);
    try {
      await apiClient.setSimAntenna(status.telemetry.active_antenna, nextDummy);
      daemonStatus.update((prev) => ({
        ...prev,
        telemetry: { ...prev.telemetry, dummy_load_engaged: nextDummy },
      }));
      await runPreflight(nextDummy);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusySafety(false);
    }
  };

  const applyArmState = async (armed: boolean): Promise<void> => {
    if (busySafety) {
      return;
    }
    setBusySafety(true);
    setConfirmArmPending(false);
    try {
      const updated = await apiClient.setSafetyArm(armed);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updated }));
      await runPreflight();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusySafety(false);
    }
  };

  const executeKey = async (): Promise<void> => {
    if (busyKey) {
      return;
    }
    setBusyKey(true);
    try {
      const res = await apiClient.transmitKey({
        freq_hz: parsedFreqHz,
        mode: txMode,
        bandwidth_hz: Math.max(100, Number(txBwKhz) || 12.5) * 1000,
        power_w: txPowerW,
        dummy_load: dummyLoad,
        lpf_engaged: lpfEngaged,
        confirmation_text: confirmText.trim(),
        station_id: stationId.trim(),
      });
      setPreflight(res.preflight);
      daemonStatus.update((prev) => ({ ...prev, tx_active: res.tx_active }));
      const nextLog = await apiClient.getTransmitLog();
      transmitLog.set(nextLog);
      await refreshAllDaemonData();
      if (!res.keyed) {
        pushToast('warn', res.message || 'Transmit blocked by compliance guard.');
      }
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyKey(false);
    }
  };

  const executeUnkey = async (): Promise<void> => {
    if (busyKey) {
      return;
    }
    setBusyKey(true);
    try {
      const res = await apiClient.transmitUnkey();
      daemonStatus.update((prev) => ({
        ...prev,
        tx_active: res.tx_active,
      }));
      await refreshAllDaemonData();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyKey(false);
    }
  };

  const resetFault = async (): Promise<void> => {
    if (busySafety) {
      return;
    }
    setBusySafety(true);
    setConfirmResetPending(false);
    try {
      await apiClient.resetSafety();
      await refreshAllDaemonData();
      await runPreflight();
      pushToast('info', 'Reset Safety Controller fault latch.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusySafety(false);
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Transmit Safety Console">
      <div {...stylex.props(ourStyles.panel)}>
        <h2>Transmit Safety Console</h2>
        <span {...stylex.props(ourStyles.muted)}>
          Simulation only: every emission request is verified against TransmitService, ITU RR Hard Floor, and the Safety Controller.
        </span>

        <div {...stylex.props(ourStyles.rowWrap)}>
          {TX_PRESETS.map((preset) => (
            <button
              key={preset.key}
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="tx.preset_btn"
              data-item={preset.key}
              aria-label={`Select preset ${preset.label}`}
              title={`Preset ${preset.label}`}
              onClick={() => {
                setTxFreqMhz(preset.freq);
                setTxMode(preset.mode);
                setTxBwKhz(preset.bw);
                setTxPowerW(preset.power);
                void runPreflight(undefined, preset.freq, preset.mode, preset.bw, preset.power);
              }}
            >
              {preset.label}
            </button>
          ))}
        </div>
      </div>

      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <strong>Emission Parameters &amp; Safeguards</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.freq_input">TX Frequency (MHz)</label>
              <input id="tx.freq_input" type="text" value={txFreqMhz} data-testid="tx.freq_input" aria-label="Transmit frequency in MHz" title={TOOLTIPS.txFreqInput} onChange={(ev) => setTxFreqMhz(ev.target.value)} />
            </div>

            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.mode_select">Mode</label>
              <select id="tx.mode_select" value={txMode} data-testid="tx.mode_select" aria-label="Transmit mode" title={TOOLTIPS.txModeSelect} onChange={(ev) => setTxMode(ev.target.value)}>
                {['NFM', 'FM', 'AM', 'USB', 'LSB', 'CW'].map((m) => (
                  <option key={m} value={m}>{m}</option>
                ))}
              </select>
            </div>

            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.bw_input">Bandwidth (kHz)</label>
              <input id="tx.bw_input" type="number" step="any" min="0.2" value={txBwKhz} data-testid="tx.bw_input" aria-label="Transmit bandwidth in kHz" title={TOOLTIPS.txBwInput} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setTxBwKhz(Number(ev.target.value))} />
            </div>

            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.power_input">Power (W)</label>
              <input id="tx.power_input" type="number" step="any" min="0.01" value={txPowerW} data-testid="tx.power_input" aria-label="Transmit power in watts" title={TOOLTIPS.txPowerInput} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setTxPowerW(Number(ev.target.value))} />
            </div>

            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.station_id">Station ID</label>
              <input id="tx.station_id" type="text" value={stationId} data-testid="tx.station_id" aria-label="Station callsign" title={TOOLTIPS.txStationId} onChange={(ev) => setStationId(ev.target.value)} />
            </div>
          </div>

          <label {...stylex.props(ourStyles.rowWrap)}>
            <input type="checkbox" checked={lpfEngaged} data-testid="tx.lpf_checkbox" aria-label="Confirm matching LPF engaged" title={TOOLTIPS.txLpfCheck} onChange={(ev) => setLpfEngaged(ev.target.checked)} />
            <span>Per-band Low-Pass Filter (LPF) engaged</span>
          </label>

          {!lpfEngaged ? (
            <div {...stylex.props(ourStyles.panelElevated)} role="alert" data-testid="tx.lpf_warning">
              Low-pass filter bypass warning: harmonic suppression cannot be verified without a per-band LPF.
            </div>
          ) : null}

          <div {...stylex.props(ourStyles.rowWrap)}>
            <button
              type="button"
              {...stylex.props(ourStyles.button, dummyLoad ? ourStyles.buttonActive : ourStyles.buttonDanger)}
              data-testid="tx.dummy_load_toggle"
              aria-label="Toggle between 50 ohm dummy load and live antenna"
              title={TOOLTIPS.txDummyLoadToggle}
              onClick={() => (dummyLoad ? setConfirmLiveAntennaPending(true) : void applyDummyLoad(true))}
            >
              {dummyLoad ? 'Route: 50 Ohm Dummy Load' : 'Route: LIVE Antenna'}
            </button>

            {confirmLiveAntennaPending ? (
              <>
                <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="tx.dummy_load_confirm" aria-label="Confirm switch to live antenna route" title={TOOLTIPS.txDummyLoadConfirm} onClick={() => void applyDummyLoad(false)}>Confirm Live Route</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="tx.dummy_load_cancel" aria-label="Cancel live antenna route" title={TOOLTIPS.txDummyLoadCancel} onClick={() => setConfirmLiveAntennaPending(false)}>Cancel</button>
              </>
            ) : null}
          </div>

          {needsConfirm ? (
            <div {...stylex.props(ourStyles.fieldGroup)}>
              <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="tx.confirm_input">
                Sensitive Band Confirmation: type CONFIRM
              </label>
              <input id="tx.confirm_input" type="text" value={confirmText} data-testid="tx.confirm_input" aria-label="Type CONFIRM for sensitive band" title={TOOLTIPS.txConfirmInput} onChange={(ev) => setConfirmText(ev.target.value)} />
            </div>
          ) : null}

          <div {...stylex.props(ourStyles.rowWrap)}>
            <button type="button" {...stylex.props(ourStyles.button)} disabled={checkingPreflight} data-testid="tx.preflight_btn" aria-label="Run compliance preflight" title={TOOLTIPS.txPreflightBtn} onClick={() => void runPreflight()}>
              {checkingPreflight ? 'Checking...' : 'Run Preflight'}
            </button>

            <button type="button" {...stylex.props(ourStyles.button, safety.armed && ourStyles.buttonActive)} disabled={busySafety} data-testid="tx.arm_btn" aria-label="Arm or disarm safety controller" title={TOOLTIPS.txArmBtn} onClick={() => (safety.armed ? void applyArmState(false) : setConfirmArmPending(true))}>
              {safety.armed ? 'ARMED (Click to Disarm)' : 'ARM Controller'}
            </button>

            {confirmArmPending ? (
              <>
                <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} data-testid="tx.arm_confirm" aria-label="Confirm arming safety controller" title={TOOLTIPS.txArmConfirm} onClick={() => void applyArmState(true)}>Confirm ARM</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="tx.arm_cancel" aria-label="Keep safety controller disarmed" title={TOOLTIPS.txArmCancel} onClick={() => setConfirmArmPending(false)}>Cancel</button>
              </>
            ) : null}

            <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={busyKey || preflightBlocked} data-testid="tx.key_btn" aria-label="Key transmitter via TransmitService" title={TOOLTIPS.txKeyBtn} onClick={() => void executeKey()}>
              KEY TX
            </button>

            <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} disabled={busyKey} data-testid="tx.unkey_btn" aria-label="Immediately unkey transmitter" title={TOOLTIPS.txUnkeyBtn} onClick={() => void executeUnkey()}>
              UNKEY
            </button>

            <button type="button" {...stylex.props(ourStyles.button)} disabled={busySafety} data-testid="tx.reset_fault_btn" aria-label="Request safety fault reset" title={TOOLTIPS.txResetFaultBtn} onClick={() => setConfirmResetPending(true)}>
              Reset Fault
            </button>

            {confirmResetPending ? (
              <>
                <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} data-testid="tx.reset_fault_confirm" aria-label="Confirm fault reset" title={TOOLTIPS.txResetFaultConfirm} onClick={() => void resetFault()}>Confirm Reset</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="tx.reset_fault_cancel" aria-label="Keep fault state" title={TOOLTIPS.txResetFaultCancel} onClick={() => setConfirmResetPending(false)}>Cancel</button>
              </>
            ) : null}
          </div>
        </div>

        <div {...stylex.props(ourStyles.panel)} data-testid="tx.compliance_panel">
          <strong>Hard Floor &amp; Safety Controller Compliance</strong>
          {preflight ? (
            <>
              <div {...stylex.props(ourStyles.rowWrap)}>
                <span
                  {...stylex.props(
                    ourStyles.badge,
                    preflight.hardfloor_blocked ? ourStyles.badgeDanger : ourStyles.badgeAccent,
                  )}
                  data-testid="tx.verdict_badge"
                >
                  {preflight.hardfloor_blocked
                    ? 'BLOCKED: HARD FLOOR'
                    : preflight.would_block
                      ? 'SIM/DUMMY: WOULD BLOCK ON ANTENNA'
                      : preflight.allowed
                        ? 'ALLOWED FOR ROUTE'
                        : 'RESTRICTED BY GUARD'}
                </span>
                {preflight.citation ? (
                  <span {...stylex.props(ourStyles.badge, ourStyles.badgeDanger, ourStyles.mono)} data-testid="tx.citation_badge">
                    Citation: {preflight.citation}
                  </span>
                ) : null}
                <span {...stylex.props(ourStyles.badge, ourStyles.mono)} data-testid="tx.tot_timer">
                  TOT {safety.tot_remaining_s}s
                </span>
              </div>

              <span>{preflight.band_advisory}</span>

              <div {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
                <span>OET-65 Safe Distance:</span>
                <strong {...stylex.props(ourStyles.mono)} data-testid="tx.exposure_gauge">
                  {preflight.rf_exposure_safe_m.toFixed(2)} meters
                </strong>
              </div>

              {preflight.reasons.map((reason, idx) => (
                <div key={`reason_${idx}`} {...stylex.props(ourStyles.muted)}>
                  - {formatAlertCode(reason) || reason}
                </div>
              ))}

              {preflight.drive_ladder_notice ? (
                <span {...stylex.props(ourStyles.badge, ourStyles.badgeDanger)} style={{ whiteSpace: 'normal' }} data-testid="tx.drive_outside_range">
                  {preflight.drive_ladder_notice}
                </span>
              ) : null}
            </>
          ) : null}
        </div>
      </div>

      <div {...stylex.props(ourStyles.panel)}>
        <strong>Transmit Compliance Audit Log</strong>
        {logEntries.length === 0 ? (
          <p {...stylex.props(ourStyles.muted)} data-testid="tx.log_empty">
            No transmit attempts logged in this session yet.
          </p>
        ) : (
          <table data-testid="tx.audit_log" style={{ width: '100%', textAlign: 'left', borderCollapse: 'collapse' }}>
            <thead>
              <tr>
                <th>Frequency</th>
                <th>Mode</th>
                <th>Outcome</th>
                <th>Notes</th>
              </tr>
            </thead>
            <tbody>
              {normalizeArrayPayload<{ id: string; freq_hz: number; mode: string; outcome: string; notes: string }>(logEntries, 'entries').map((entry) => (
                <tr key={entry.id}>
                  <td>{formatFrequencyHz(entry.freq_hz)}</td>
                  <td>{entry.mode}</td>
                  <td>{entry.outcome}</td>
                  <td>{entry.notes}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </section>
  );
}
