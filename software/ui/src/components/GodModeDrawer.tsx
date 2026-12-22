import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import {
  activeScenarioId,
  daemonStatus,
  profileList,
  refreshAllDaemonData,
  showGodModeDrawer,
  simScenarios,
} from '../lib/stores';
import { TOOLTIPS } from '../lib/strings';
import { ourStyles } from '../styles';

export function GodModeDrawer(): React.ReactElement | null {
  const open = useObservable(showGodModeDrawer);
  const status = useObservable(daemonStatus);
  const scenarioId = useObservable(activeScenarioId);
  const scenarios = useObservable(simScenarios);
  const profiles = useObservable(profileList);
  const [busy, setBusy] = useState<boolean>(false);

  useEffect(() => {
    if (!open) {
      return;
    }
    const onKey = (ev: KeyboardEvent): void => {
      if (ev.key === 'Escape') {
        showGodModeDrawer.set(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open]);

  if (!open) {
    return null;
  }

  const antennas = profiles.filter((p) => p.kind === 'antenna');
  const currentAnt = status.telemetry.active_antenna || 'ant_telescopic_whip';
  const currentScen = scenarioId || status.telemetry.active_scenario || scenarios[0]?.id || '';

  const applyScenario = async (nextScenario: string): Promise<void> => {
    setBusy(true);
    try {
      await apiClient.setSimScenario(nextScenario);
      await refreshAllDaemonData();
      pushToast('info', `Simulator scenario switched to ${nextScenario}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  const applyAntenna = async (nextAnt: string, dummyLoad: boolean): Promise<void> => {
    setBusy(true);
    try {
      const updated = await apiClient.setSimAntenna(nextAnt, dummyLoad);
      daemonStatus.update((prev) => ({
        ...prev,
        telemetry: {
          ...prev.telemetry,
          active_antenna: updated.active_antenna,
          dummy_load_engaged: updated.dummy_load_engaged,
        },
      }));
      await refreshAllDaemonData();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  const triggerFault = async (faultKind: string, active: boolean): Promise<void> => {
    setBusy(true);
    try {
      const updatedSafety = await apiClient.injectSimFault(faultKind, active);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updatedSafety }));
      await refreshAllDaemonData();
      pushToast(active ? 'warn' : 'info', active ? `Simulated fault active` : 'Cleared simulator faults');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusy(false);
    }
  };

  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="Simulator Hardware and Fault Drawer" data-testid="godmode.drawer">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2>OUR-Sim Simulator Controls</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            disabled={busy}
            data-testid="godmode.close"
            aria-label="Close simulator drawer"
            title={TOOLTIPS.godmodeClose}
            onClick={() => showGodModeDrawer.set(false)}
          >
            Close
          </button>
        </div>

        <div {...stylex.props(ourStyles.fieldGroup)}>
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="godmode.scenario_select">
            RF World Scenario
          </label>
          <select
            id="godmode.scenario_select"
            value={currentScen}
            disabled={busy}
            data-testid="godmode.scenario_select"
            aria-label="Select OUR-Sim world scenario"
            title={TOOLTIPS.godmodeScenario}
            onChange={(ev) => void applyScenario(ev.target.value)}
          >
            {scenarios.map((scen) => (
              <option key={scen.id} value={scen.id}>
                {scen.title || scen.id}
              </option>
            ))}
          </select>
        </div>

        <div {...stylex.props(ourStyles.fieldGroup)}>
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="godmode.antenna_select">
            Virtual Antenna Profile
          </label>
          <select
            id="godmode.antenna_select"
            value={currentAnt}
            disabled={busy}
            data-testid="godmode.antenna_select"
            aria-label="Select active virtual antenna"
            title={TOOLTIPS.godmodeAntenna}
            onChange={(ev) => void applyAntenna(ev.target.value, status.telemetry.dummy_load_engaged)}
          >
            {antennas.map((ant) => (
              <option key={ant.id} value={ant.id}>
                {ant.name}
              </option>
            ))}
          </select>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button, status.telemetry.dummy_load_engaged && ourStyles.buttonActive)}
            disabled={busy}
            data-testid="godmode.dummy_load_toggle"
            aria-label="Toggle T/R dummy load relay"
            title={TOOLTIPS.godmodeDummyLoad}
            onClick={() => void applyAntenna(currentAnt, !status.telemetry.dummy_load_engaged)}
          >
            {status.telemetry.dummy_load_engaged ? 'Dummy Load Engaged' : 'Antenna Port Live'}
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonDanger)}
            disabled={busy}
            data-testid="godmode.fault_swr"
            aria-label="Inject high SWR comparator trip"
            title={TOOLTIPS.godmodeFaultSwr}
            onClick={() => void triggerFault('swr_spike', true)}
          >
            Trip SWR &gt; 3.0
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonDanger)}
            disabled={busy}
            data-testid="godmode.fault_interlock"
            aria-label="Simulate open DE-9 safety interlock"
            title={TOOLTIPS.godmodeFaultInterlock}
            onClick={() => void triggerFault('interlock_open', true)}
          >
            Open Interlock
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonDanger)}
            disabled={busy}
            data-testid="godmode.fault_heartbeat"
            aria-label="Simulate watchdog heartbeat timeout"
            title={TOOLTIPS.godmodeFaultHeartbeat}
            onClick={() => void triggerFault('heartbeat_loss', true)}
          >
            Drop Heartbeat
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonDanger)}
            disabled={busy}
            data-testid="godmode.fault_overtemp"
            aria-label="Simulate PA thermal limit trip"
            title={TOOLTIPS.godmodeFaultOvertemp}
            onClick={() => void triggerFault('thermal_throttle', true)}
          >
            PA Overtemp
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            disabled={busy}
            data-testid="godmode.fault_clear"
            aria-label="Clear all injected simulator faults"
            title={TOOLTIPS.godmodeFaultClear}
            onClick={() => void triggerFault('clear_all', false)}
          >
            Clear All Faults
          </button>
        </div>
      </div>
    </div>
  );
}
