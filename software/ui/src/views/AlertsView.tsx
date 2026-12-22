import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { useConfirmPulse } from '@dontkwo/astryx-ui';
import { pushToast } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { alertEvents, alertRules, tuneRadio } from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import type { AlertRule } from '../lib/types';
import { ourStyles } from '../styles';

export function AlertsView(): React.ReactElement {
  const rules = useObservable(alertRules);
  const events = useObservable(alertEvents);

  const [newLabel, setNewLabel] = useState<string>('Custom Band Watch');
  const [newFreqMhz, setNewFreqMhz] = useState<string>('146.520');
  const [newTolKhz, setNewTolKhz] = useState<number>(15);
  const [newThreshDbfs, setNewThreshDbfs] = useState<number>(-70);
  const [confirmRemoveId, setConfirmRemoveId] = useState<string>('');
  const [confirmClearLog, setConfirmClearLog] = useState<boolean>(false);
  const { pulseProps, triggerPulse } = useConfirmPulse();

  const addWatchRule = (ev: React.FormEvent<HTMLFormElement>): void => {
    ev.preventDefault();
    const parsedMhz = Number(newFreqMhz);
    if (!Number.isFinite(parsedMhz) || parsedMhz <= 0) {
      pushToast('warn', 'Enter a positive watch frequency in MHz.');
      return;
    }
    const created: AlertRule = {
      id: `rule_user_${Date.now()}`,
      label: newLabel.trim() || `Watch ${parsedMhz.toFixed(3)} MHz`,
      freq_hz: Math.round(parsedMhz * 1_000_000),
      tolerance_hz: Math.max(1000, newTolKhz * 1000),
      threshold_dbfs: newThreshDbfs,
      enabled: true,
    };
    alertRules.update((prev) => [created, ...prev]);
    triggerPulse();
    pushToast('info', `Added occupancy rule: ${created.label}`);
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Spectrum Occupancy Watch Rules and Alerts">
      <div {...stylex.props(ourStyles.panel)}>
        <strong>Add Frequency Occupancy Watch Rule</strong>
        <form {...stylex.props(ourStyles.rowWrap)} onSubmit={addWatchRule}>
          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="alerts.rule_label">Rule Name</label>
            <input id="alerts.rule_label" type="text" value={newLabel} data-testid="alerts.rule_label" aria-label="Alert watch rule label" title={TOOLTIPS.alertsRuleLabel} onChange={(ev) => setNewLabel(ev.target.value)} />
          </div>
          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="alerts.rule_freq">Frequency (MHz)</label>
            <input id="alerts.rule_freq" type="number" step="any" min="0.001" value={newFreqMhz} data-testid="alerts.rule_freq" aria-label="Watch frequency in MHz" title={TOOLTIPS.alertsRuleFreq} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setNewFreqMhz(ev.target.value)} />
          </div>
          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="alerts.rule_tol">Tolerance (kHz)</label>
            <input id="alerts.rule_tol" type="number" step="any" min="1" value={newTolKhz} data-testid="alerts.rule_tol" aria-label="Watch tolerance in kHz" title={TOOLTIPS.alertsRuleTol} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setNewTolKhz(Number(ev.target.value))} />
          </div>
          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="alerts.rule_threshold">Threshold (dBFS)</label>
            <input id="alerts.rule_threshold" type="number" step="1" value={newThreshDbfs} data-testid="alerts.rule_threshold" aria-label="Occupancy threshold dBFS" title={TOOLTIPS.alertsRuleThreshold} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setNewThreshDbfs(Number(ev.target.value))} />
          </div>
          <button type="submit" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} className={`${stylex.props(ourStyles.button, ourStyles.buttonPrimary).className ?? ''} ${pulseProps.className}`.trim()} data-pulse={pulseProps['data-pulse']} data-testid="alerts.add_rule_btn" aria-label="Add occupancy watch rule" title={TOOLTIPS.alertsAddRule}>Add Watch Rule</button>
        </form>
      </div>

      <div {...stylex.props(ourStyles.panel)} data-testid="alerts.rules_list">
        <strong>Configured Rules ({rules.length})</strong>
        {rules.map((rule) => (
          <div key={rule.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
            <div>
              <strong>{rule.label}</strong>
              <div {...stylex.props(ourStyles.muted)}>
                {formatFrequencyHz(rule.freq_hz)} (+/- {(rule.tolerance_hz / 1000).toFixed(0)} kHz) at {rule.threshold_dbfs} dBFS
              </div>
            </div>
            <div {...stylex.props(ourStyles.rowWrap)}>
              <button type="button" {...stylex.props(ourStyles.button, rule.enabled && ourStyles.buttonActive)} data-testid="alerts.toggle_rule" aria-label={`Toggle ${rule.label}`} title={TOOLTIPS.alertsToggleRule} onClick={() => alertRules.update((prev) => prev.map((r) => (r.id === rule.id ? { ...r, enabled: !r.enabled } : r)))}>
                {rule.enabled ? 'Enabled' : 'Paused'}
              </button>
              <button type="button" {...stylex.props(ourStyles.button)} data-testid="alerts.tune_rule" aria-label={`Tune to ${rule.label}`} title={TOOLTIPS.alertsTuneRule} onClick={() => void tuneRadio(rule.freq_hz)}>Tune</button>
              {confirmRemoveId === rule.id ? (
                <>
                  <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="alerts.delete_confirm" aria-label="Confirm remove rule" title={TOOLTIPS.alertsDeleteConfirm} onClick={() => { alertRules.update((prev) => prev.filter((r) => r.id !== rule.id)); setConfirmRemoveId(''); }}>Confirm Delete</button>
                  <button type="button" {...stylex.props(ourStyles.button)} data-testid="alerts.delete_cancel" aria-label="Keep rule" title={TOOLTIPS.alertsDeleteCancel} onClick={() => setConfirmRemoveId('')}>Cancel</button>
                </>
              ) : (
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="alerts.delete_rule" aria-label={`Remove ${rule.label}`} title={TOOLTIPS.alertsDeleteRule} onClick={() => setConfirmRemoveId(rule.id)}>Delete</button> // noqa: 67
              )}
            </div>
          </div>
        ))}
      </div>

      <div {...stylex.props(ourStyles.panel)} data-testid="alerts.history">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <strong>Alert Trigger Log ({events.length})</strong>
          {events.length > 0 ? (
            confirmClearLog ? (
              <div {...stylex.props(ourStyles.rowWrap)}>
                <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="alerts.clear_confirm" aria-label="Confirm clear trigger log" title={TOOLTIPS.alertsClearConfirm} onClick={() => { alertEvents.set([]); setConfirmClearLog(false); }}>Confirm Clear</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="alerts.clear_cancel" aria-label="Keep trigger log" title={TOOLTIPS.alertsClearCancel} onClick={() => setConfirmClearLog(false)}>Cancel</button>
              </div>
            ) : (
              <button type="button" {...stylex.props(ourStyles.button)} data-testid="alerts.clear_history" aria-label="Clear alert trigger log" title={TOOLTIPS.alertsClearHistory} onClick={() => setConfirmClearLog(true)}>Clear Log</button> // noqa: 67
            )
          ) : null}
        </div>
        {events.map((ev) => (
          <div key={ev.id} {...stylex.props(ourStyles.panelElevated)}>
            {ev.label}: {ev.peak_dbfs.toFixed(1)} dBFS at {formatFrequencyHz(ev.freq_hz)}
          </div>
        ))}
      </div>
    </section>
  );
}
