import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { NumericField } from '@dontkwo/astryx-ui';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { computeNonOverlappingLabels } from '../lib/geometry';
import { useObservable } from '../lib/observable';
import { activeTheme, daemonStatus, profileList } from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import { getCanvasThemeColors, UI_LAYOUT } from '../lib/theme';
import type { LinkBudgetResult, PlanResult, PowerBudgetResult, RfExposureResult } from '../lib/types';
import { ourStyles } from '../styles';

export function EngineeringView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const profiles = useObservable(profileList);
  const theme = useObservable(activeTheme);
  const colors = getCanvasThemeColors(theme);

  const [expPowerW, setExpPowerW] = useState<number>(50);
  const [expGainDbi, setExpGainDbi] = useState<number>(3);
  const [expFreqMhz, setExpFreqMhz] = useState<number>(146.52);
  const [expDistanceM, setExpDistanceM] = useState<number>(3.0);
  const [expDuty, setExpDuty] = useState<number>(0.5);
  const [expResult, setExpResult] = useState<RfExposureResult | null>(null);

  const [linkTxDbm, setLinkTxDbm] = useState<number>(37);
  const [linkFreqMhz, setLinkFreqMhz] = useState<number>(146.52);
  const [linkDistKm, setLinkDistKm] = useState<number>(25);
  const [linkResult, setLinkResult] = useState<LinkBudgetResult | null>(null);

  const [pwrTxW, setPwrTxW] = useState<number>(100);
  const [pwrSupplyV, setPwrSupplyV] = useState<number>(13.8);
  const [pwrAwg, setPwrAwg] = useState<number>(10);
  const [pwrBatteryWh, setPwrBatteryWh] = useState<number>(600);
  const [pwrAmbientC, setPwrAmbientC] = useState<number>(25);
  const [pwrResult, setPwrResult] = useState<PowerBudgetResult | null>(null);

  const [twinFreqMhz, setTwinFreqMhz] = useState<number>(146.52);
  const [twinAntId, setTwinAntId] = useState<string>(status.telemetry.active_antenna || 'ant_telescopic_whip');
  const [twinResult, setTwinResult] = useState<PlanResult | null>(null);
  const [busyTool, setBusyTool] = useState<boolean>(false);

  const antennas = profiles.filter((p) => p.kind === 'antenna');
  const swrPoints = [1.0, 1.15, 1.3, 1.55, 2.0, 2.75].map((val, idx) => ({
    idx,
    freqLabel: `${(twinFreqMhz - 5 + idx * 2).toFixed(1)}`,
    swr: idx === 2 ? Math.max(1.05, twinResult?.expected_swr ?? 1.2) : val,
  }));
  const placedLabels = computeNonOverlappingLabels(
    swrPoints.map((pt) => ({
      id: `swr_${pt.idx}`,
      text: pt.freqLabel,
      anchorX: 49 + pt.idx * 52,
      anchorY: 138,
      boxWidth: 42,
      boxHeight: 14,
    })),
    360,
    150,
    2,
  );

  const runExposure = async (): Promise<void> => {
    setBusyTool(true);
    try {
      setExpResult(
        await apiClient.calcRfExposure({
          power_w: expPowerW,
          antenna_gain_dbi: expGainDbi,
          freq_mhz: expFreqMhz,
          distance_m: expDistanceM,
          duty_cycle: expDuty,
        }),
      );
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyTool(false);
    }
  };

  const runLink = async (): Promise<void> => {
    setBusyTool(true);
    try {
      setLinkResult(
        await apiClient.calcLinkBudget({
          tx_power_dbm: linkTxDbm,
          tx_gain_dbi: 3,
          rx_gain_dbi: 3,
          freq_mhz: linkFreqMhz,
          distance_km: linkDistKm,
          bandwidth_hz: 12_500,
          noise_figure_db: 4,
          required_snr_db: 10,
        }),
      );
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyTool(false);
    }
  };

  const runPower = async (): Promise<void> => {
    setBusyTool(true);
    try {
      setPwrResult(
        await apiClient.calcPowerBudget({
          tx_power_w: pwrTxW,
          efficiency: 0.5,
          supply_v: pwrSupplyV,
          cable_length_m: 2.0,
          awg: pwrAwg,
          battery_wh: pwrBatteryWh,
          duty_cycle: 0.25,
          ambient_c: pwrAmbientC,
        }),
      );
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyTool(false);
    }
  };

  const runTwin = async (): Promise<void> => {
    setBusyTool(true);
    try {
      setTwinResult(
        await apiClient.runPlan({
          freq_hz: Math.round(twinFreqMhz * 1_000_000),
          mode: 'FM',
          active_antenna: twinAntId,
        }),
      );
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyTool(false);
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="RF Engineering Calculators and Digital Twin">
      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <strong>FCC OET-65 RF Exposure</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <input type="number" step="any" value={expPowerW} data-testid="eng.exp_power" aria-label="RF exposure power W" title={TOOLTIPS.engExpPower} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setExpPowerW(Number(ev.target.value))} />
            <input type="number" step="any" value={expGainDbi} data-testid="eng.exp_gain" aria-label="Antenna gain dBi" title={TOOLTIPS.engExpGain} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setExpGainDbi(Number(ev.target.value))} />
            <input type="number" step="any" value={expFreqMhz} data-testid="eng.exp_freq" aria-label="Frequency MHz" title={TOOLTIPS.engExpFreq} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setExpFreqMhz(Number(ev.target.value))} />
            <input type="number" step="any" value={expDistanceM} data-testid="eng.exp_dist" aria-label="Evaluation distance m" title={TOOLTIPS.engExpDist} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setExpDistanceM(Number(ev.target.value))} />
            <input type="number" step="any" value={expDuty} data-testid="eng.exp_duty" aria-label="Duty cycle" onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setExpDuty(Number(ev.target.value))} />
          </div>
          <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={busyTool} data-testid="eng.exp_calc" aria-label="Calculate RF exposure" title={TOOLTIPS.engExpCalc} onClick={() => void runExposure()}>
            Calculate OET-65 Margin
          </button>
          {expResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="eng.exp_result">
              Uncontrolled safe: {expResult.safe_distance_uncontrolled_m.toFixed(2)} m | Controlled safe: {expResult.safe_distance_controlled_m.toFixed(2)} m
            </div>
          ) : null}
        </div>

        <div {...stylex.props(ourStyles.panel)}>
          <strong>Free-Space Link Budget</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <input type="number" step="any" value={linkTxDbm} data-testid="eng.link_tx_dbm" aria-label="Link TX power dBm" title={TOOLTIPS.engLinkTxDbm} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setLinkTxDbm(Number(ev.target.value))} />
            <input type="number" step="any" value={linkFreqMhz} data-testid="eng.link_freq" aria-label="Link frequency MHz" title={TOOLTIPS.engLinkFreq} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setLinkFreqMhz(Number(ev.target.value))} />
            <input type="number" step="any" value={linkDistKm} data-testid="eng.link_dist" aria-label="Link distance km" title={TOOLTIPS.engLinkDist} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setLinkDistKm(Number(ev.target.value))} />
          </div>
          <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={busyTool} data-testid="eng.link_calc" aria-label="Calculate link budget" title={TOOLTIPS.engLinkCalc} onClick={() => void runLink()}>
            Calculate Link Margin
          </button>
          {linkResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="eng.link_result">
              FSPL: {linkResult.fspl_db.toFixed(1)} dB | Margin: {linkResult.link_margin_db.toFixed(1)} dB
            </div>
          ) : null}
        </div>
      </div>

      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <strong>DC Power, AWG Drop &amp; Runtime</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <input type="number" step="any" value={pwrTxW} data-testid="eng.pwr_tx_w" aria-label="Power budget TX W" title={TOOLTIPS.engPwrTxW} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setPwrTxW(Number(ev.target.value))} />
            <input type="number" step="any" value={pwrSupplyV} data-testid="eng.pwr_supply_v" aria-label="Supply V" title={TOOLTIPS.engPwrSupplyV} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setPwrSupplyV(Number(ev.target.value))} />
            <input type="number" step="1" value={pwrAwg} data-testid="eng.pwr_awg" aria-label="Wire gauge AWG" title={TOOLTIPS.engPwrAwg} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setPwrAwg(Number(ev.target.value))} />
            <input type="number" step="any" value={pwrBatteryWh} data-testid="eng.pwr_battery_wh" aria-label="Battery Wh" title={TOOLTIPS.engPwrBatteryWh} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setPwrBatteryWh(Number(ev.target.value))} />
            <NumericField id="eng.pwr_ambient_c" value={pwrAmbientC} min={-40} max={70} step="1" ariaLabel="Ambient temperature C" onChange={setPwrAmbientC} />
          </div>
          <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={busyTool} data-testid="eng.pwr_calc" aria-label="Calculate DC power budget" title={TOOLTIPS.engPwrCalc} onClick={() => void runPower()}>
            Calculate DC Budget
          </button>
          {pwrResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="eng.pwr_result">
              {pwrResult.dc_current_a.toFixed(1)} A | Drop: {pwrResult.voltage_drop_v.toFixed(2)} V | Runtime: {pwrResult.battery_runtime_hours.toFixed(1)} h
            </div>
          ) : null}
        </div>

        <div {...stylex.props(ourStyles.panel)}>
          <strong>Signal Chain Digital Twin &amp; SWR Curve</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <input type="number" step="any" value={twinFreqMhz} data-testid="eng.twin_freq" aria-label="Digital twin frequency MHz" title={TOOLTIPS.engTwinFreq} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setTwinFreqMhz(Number(ev.target.value))} />
            <select value={twinAntId} data-testid="eng.twin_antenna" aria-label="Digital twin antenna" title={TOOLTIPS.engTwinAntenna} onChange={(ev) => setTwinAntId(ev.target.value)}>
              {antennas.map((a) => (
                <option key={a.id} value={a.id}>{a.name}</option>
              ))}
            </select>
            <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={busyTool} data-testid="eng.twin_run" aria-label="Evaluate station digital twin" title={TOOLTIPS.engTwinRun} onClick={() => void runTwin()}>
              Plan Chain
            </button>
          </div>
          {twinResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="eng.twin_result">
              {twinResult.antenna_score.toUpperCase()} ({formatFrequencyHz(twinResult.true_center_hz)}) - {twinResult.antenna_reason}
            </div>
          ) : null}
          <svg viewBox="0 0 360 150" style={{ width: '100%', backgroundColor: colors.bgPrimary, borderRadius: UI_LAYOUT.radiusSmall }} aria-label="Antenna SWR curve preview">
            <polyline
              fill="none"
              stroke={colors.accentPrimary}
              strokeWidth="2"
              points={swrPoints.map((pt) => `${49 + pt.idx * 52},${Math.max(18, 120 - pt.swr * 25)}`).join(' ')}
            />
            {placedLabels.map((lbl) => (
              <text key={lbl.id} x={lbl.x} y={lbl.y} fill={colors.textMuted} fontSize="12" textAnchor="middle">
                {lbl.text}
              </text>
            ))}
          </svg>
        </div>
      </div>
    </section>
  );
}
