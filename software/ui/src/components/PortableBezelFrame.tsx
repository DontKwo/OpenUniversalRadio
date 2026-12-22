import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { activeView, daemonStatus, refreshAllDaemonData, tuneRadio, tuningStepHz } from '../lib/stores';
import { formatAlertCode, formatFrequencyHz, formatHardwareName, TOOLTIPS } from '../lib/strings';
import { ourLayout } from '../lib/tokens.stylex';
import type { ViewId } from '../lib/types';
import { ourStyles } from '../styles';
import { SpectrumWaterfall } from './SpectrumWaterfall';

const BEZEL_TILES: Array<{ id: ViewId; label: string; summary: string }> = [
  { id: 'explore', label: 'Explore Scope', summary: 'Live FFT + Waterfall' },
  { id: 'listen', label: 'Listen', summary: 'Tasks & Audio Monitor' },
  { id: 'transmit', label: 'Transmit', summary: 'Safety Console & PTT' },
  { id: 'lookup', label: 'Look Up', summary: 'ADS-B / AIS / APRS' },
  { id: 'library', label: 'Library', summary: 'SigMF IQ Captures' },
  { id: 'maps', label: 'Maps', summary: 'Range Plotter' },
  { id: 'alerts', label: 'Alerts', summary: 'Watch Rules' },
  { id: 'settings', label: 'Settings', summary: 'HAL & Config' },
];

const bezelStyles = stylex.create({
  knobRing: {
    width: ourLayout.knobSize,
    height: ourLayout.knobSize,
    borderRadius: '50%',
    borderWidth: ourLayout.borderWidth2,
    borderStyle: 'solid',
    borderColor: 'var(--ui-accent)',
    backgroundColor: 'var(--ui-surface-2)',
    display: 'grid',
    placeItems: 'center',
    cursor: 'grab',
    marginInline: 'auto',
    position: 'relative',
  },
  knobIndicator: {
    width: ourLayout.knobDotSize,
    height: ourLayout.knobDotSize,
    borderRadius: '50%',
    backgroundColor: 'var(--ui-accent)',
  },
  tileGrid: {
    display: 'grid',
    gridTemplateColumns: ourLayout.bezelTileCols,
    gap: ourLayout.gridGapPx,
  },
});

export function PortableBezelFrame(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const stepHz = useObservable(tuningStepHz);
  const view = useObservable(activeView);
  const [dialAngleDeg, setDialAngleDeg] = useState<number>(0);
  const [dragging, setDragging] = useState<boolean>(false);
  const [lastPointerX, setLastPointerX] = useState<number>(0);
  const [busyPtt, setBusyPtt] = useState<boolean>(false);
  const [busyArm, setBusyArm] = useState<boolean>(false);

  const safety = status.safety_state;
  const telemetry = status.telemetry;
  const isFault = safety.state === 'FAULT' || !safety.interlock_closed;

  const stepFrequency = (steps: number): void => {
    const delta = steps * stepHz;
    setDialAngleDeg((prev) => (prev + steps * 24) % 360);
    void tuneRadio(status.center_hz + delta);
  };

  const toggleHardwareArm = async (): Promise<void> => {
    if (busyArm) {
      return;
    }
    setBusyArm(true);
    try {
      const updated = await apiClient.setSafetyArm(!safety.armed);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updated }));
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyArm(false);
    }
  };

  const toggleHardwarePtt = async (): Promise<void> => {
    if (busyPtt) {
      return;
    }
    setBusyPtt(true);
    try {
      if (status.tx_active) {
        const res = await apiClient.transmitUnkey();
        daemonStatus.update((prev) => ({ ...prev, tx_active: res.tx_active }));
      } else {
        const res = await apiClient.transmitKey({
          freq_hz: status.center_hz,
          mode: status.mode,
          bandwidth_hz: status.bandwidth_hz,
          power_w: 5,
          dummy_load: telemetry.dummy_load_engaged,
          lpf_engaged: true,
          confirmation_text: 'CONFIRM',
          station_id: 'OUR-PORTABLE',
        });
        daemonStatus.update((prev) => ({ ...prev, tx_active: res.tx_active }));
        if (!res.keyed) {
          pushToast('warn', formatAlertCode(res.message) || 'Transmit guard blocked PTT trigger.');
        }
      }
      await refreshAllDaemonData();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyPtt(false);
    }
  };

  return (
    <div {...stylex.props(ourStyles.bezelOuter)} data-testid="bezel.chassis">
      <div {...stylex.props(ourStyles.bezelScreen)} data-testid="bezel.screen">
        {/* Compact field bezel telemetry strip */}
        <div {...stylex.props(ourStyles.rowBetween)} data-testid="bezel.tx_led">
          <div {...stylex.props(ourStyles.rowWrap)}>
            <span
              {...stylex.props(
                ourStyles.badge,
                status.tx_active || isFault ? ourStyles.badgeDanger : ourStyles.badgeOk,
              )}
            >
              {status.tx_active ? 'TX ON AIR' : isFault ? 'FAULT' : safety.armed ? 'ARMED' : 'RX READY'}
            </span>
            <strong {...stylex.props(ourStyles.mono)}>{formatFrequencyHz(status.center_hz)}</strong>
            <span {...stylex.props(ourStyles.badge)}>{status.mode}</span>
          </div>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <span {...stylex.props(ourStyles.badge)}>SWR {telemetry.swr.toFixed(2)}:1</span>
            <span {...stylex.props(ourStyles.badge)}>
              {telemetry.dummy_load_engaged ? 'Dummy Load' : formatHardwareName(telemetry.active_antenna)}
            </span>
          </div>
        </div>

        <div {...stylex.props(ourStyles.bezelMainRow)}>
          <div {...stylex.props(ourStyles.stack)}>
            {view === 'home' ? (
              <div {...stylex.props(bezelStyles.tileGrid)} data-testid="bezel.tile_grid">
                {BEZEL_TILES.map((tile) => (
                  <button
                    key={tile.id}
                    type="button"
                    {...stylex.props(ourStyles.panelElevated, ourStyles.stack)}
                    style={{ textAlign: 'left', cursor: 'pointer' }}
                    data-testid="bezel.tile_btn"
                    data-item={tile.id}
                    aria-label={`Open ${tile.label}`}
                    title={tile.summary}
                    onClick={() => activeView.set(tile.id)}
                  >
                    <strong>{tile.label}</strong>
                    <span {...stylex.props(ourStyles.muted)}>{tile.summary}</span>
                  </button>
                ))}
              </div>
            ) : (
              <SpectrumWaterfall showControls={false} compact={true} />
            )}
          </div>

          <aside {...stylex.props(ourStyles.panelElevated)} data-testid="bezel.sma_ports">
            <div
              role="slider"
              tabIndex={0}
              aria-label="Portable Bezel VFO Tuning Dial"
              aria-valuemin={500_000}
              aria-valuemax={6_000_000_000}
              aria-valuenow={Math.round(status.center_hz)}
              title={TOOLTIPS.bezelKnob}
              data-testid="bezel.vfo_knob"
              {...stylex.props(bezelStyles.knobRing)}
              style={{ transform: `rotate(${dialAngleDeg}deg)` }}
              onWheel={(ev) => {
                ev.preventDefault();
                stepFrequency(ev.deltaY < 0 ? 1 : -1);
              }}
              onKeyDown={(ev) => {
                if (ev.key === 'ArrowRight' || ev.key === 'ArrowUp') {
                  ev.preventDefault();
                  stepFrequency(1);
                } else if (ev.key === 'ArrowLeft' || ev.key === 'ArrowDown') {
                  ev.preventDefault();
                  stepFrequency(-1);
                }
              }}
              onPointerDown={(ev) => {
                setDragging(true);
                setLastPointerX(ev.clientX);
              }}
              onPointerMove={(ev) => {
                if (!dragging) {
                  return;
                }
                const diff = ev.clientX - lastPointerX;
                if (Math.abs(diff) >= 12) {
                  setLastPointerX(ev.clientX);
                  stepFrequency(diff > 0 ? 1 : -1);
                }
              }}
              onPointerUp={() => setDragging(false)}
              onPointerCancel={() => setDragging(false)}
            >
              <span {...stylex.props(bezelStyles.knobIndicator)} />
            </div>

            <div {...stylex.props(ourStyles.rowBetween)}>
              <button
                type="button"
                {...stylex.props(ourStyles.button)}
                data-testid="bezel.vfo_down"
                aria-label="Tune VFO down one step"
                title={TOOLTIPS.bezelVfoDown}
                onClick={() => stepFrequency(-1)}
              >
                -Step
              </button>
              <button
                type="button"
                {...stylex.props(ourStyles.button)}
                data-testid="bezel.vfo_up"
                aria-label="Tune VFO up one step"
                title={TOOLTIPS.bezelVfoUp}
                onClick={() => stepFrequency(1)}
              >
                +Step
              </button>
            </div>

            <select
              value={String(stepHz)}
              data-testid="bezel.step_select"
              aria-label="Portable bezel step size"
              title={TOOLTIPS.bezelStepSelect}
              onChange={(ev) => tuningStepHz.set(Number(ev.target.value))}
            >
              <option value="1000">1 kHz step</option>
              <option value="12500">12.5 kHz step</option>
              <option value="25000">25 kHz step</option>
              <option value="100000">100 kHz step</option>
            </select>

            <button
              type="button"
              {...stylex.props(ourStyles.button, safety.armed && ourStyles.buttonActive)}
              disabled={busyArm}
              data-testid="bezel.arm_toggle"
              aria-label="Toggle guarded Safety Controller ARM state"
              title={TOOLTIPS.bezelArmToggle}
              onClick={() => void toggleHardwareArm()}
            >
              {safety.armed ? 'DISARM' : 'ARM TX'}
            </button>

            <button
              type="button"
              {...stylex.props(ourStyles.button, status.tx_active ? ourStyles.buttonDanger : ourStyles.buttonPrimary)}
              disabled={busyPtt}
              data-testid="bezel.ptt_trigger"
              aria-label="Trigger guarded simulation PTT"
              title={TOOLTIPS.bezelPttTrigger}
              onClick={() => void toggleHardwarePtt()}
            >
              {status.tx_active ? 'UNKEY TX' : 'SIM PTT'}
            </button>

            {safety.fault_reason ? (
              <span {...stylex.props(ourStyles.badge, ourStyles.badgeDanger)}>
                {formatAlertCode(safety.fault_reason)}
              </span>
            ) : null}
          </aside>
        </div>
      </div>
    </div>
  );
}
