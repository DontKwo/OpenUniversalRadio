<script lang="ts">
  import { pushToast } from '../lib/errors';
  import { alertEvents, alertRules, daemonStatus, tuneRadio } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import type { AlertRule } from '../lib/types';

  let newLabel = 'Custom Band Watch';
  let newFreqMhz = '146.520';
  let newToleranceKhz = 15;
  let newThresholdDbfs = -70;
  let ruleSeq = 1;
  let confirmRemoveRuleId = '';
  let confirmClearLogPending = false;

  function addWatchRule(): void {
    const parsedMhz = Number(newFreqMhz);
    if (!Number.isFinite(parsedMhz) || parsedMhz <= 0) {
      pushToast('warn', 'Enter a positive watch frequency in MHz.');
      return;
    }
    const created: AlertRule = {
      id: `rule_user_${Date.now()}_${ruleSeq}`,
      label: newLabel.trim() || `Watch ${parsedMhz.toFixed(3)} MHz`,
      freq_hz: Math.round(parsedMhz * 1_000_000),
      tolerance_hz: Math.max(1000, newToleranceKhz * 1000),
      threshold_dbfs: newThresholdDbfs,
      enabled: true,
    };
    ruleSeq += 1;
    alertRules.update((prev) => [created, ...prev]);
    pushToast('info', `Added occupancy rule: ${created.label}`);
  }

  function toggleRule(ruleId: string): void {
    alertRules.update((prev) =>
      prev.map((rule) => (rule.id === ruleId ? { ...rule, enabled: !rule.enabled } : rule)),
    );
  }

  function removeRule(ruleId: string): void {
    confirmRemoveRuleId = '';
    alertRules.update((prev) => prev.filter((rule) => rule.id !== ruleId));
    pushToast('info', 'Removed watch rule.');
  }

  function clearHistory(): void {
    confirmClearLogPending = false;
    alertEvents.set([]);
    pushToast('info', 'Cleared occupancy alert history.');
  }
</script>

<section class="stack" aria-label="Spectrum Occupancy Watch Rules and Alerts">
  <div class="panel stack">
    <strong>Add Frequency Occupancy Watch Rule</strong>
    <form class="row-wrap" on:submit|preventDefault={addWatchRule}>
      <div class="field-group">
        <label class="field-label" for="alerts.rule_label">Rule Name</label>
        <input
          id="alerts.rule_label"
          type="text"
          data-testid="alerts.rule_label"
          aria-label="Alert watch rule label"
          title={TOOLTIPS.alertsRuleLabel}
          bind:value={newLabel}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts.rule_freq">Frequency (MHz)</label>
        <input
          id="alerts.rule_freq"
          type="number"
          step="any"
          min="0.001"
          data-testid="alerts.rule_freq"
          aria-label="Watch center frequency in MHz"
          title={TOOLTIPS.alertsRuleFreq}
          bind:value={newFreqMhz}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts.rule_tol">Window (+/- kHz)</label>
        <input
          id="alerts.rule_tol"
          type="number"
          min="1"
          max="500"
          data-testid="alerts.rule_tol"
          aria-label="Watch tolerance window in kHz"
          title={TOOLTIPS.alertsRuleTol}
          bind:value={newToleranceKhz}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts.rule_threshold">Threshold (dBFS)</label>
        <input
          id="alerts.rule_threshold"
          type="number"
          min="-120"
          max="0"
          data-testid="alerts.rule_threshold"
          aria-label="Signal trigger threshold in dBFS"
          title={TOOLTIPS.alertsRuleThreshold}
          bind:value={newThresholdDbfs}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <button
        type="submit"
        class="btn-primary ui-pulse-confirm"
        data-testid="alerts.add_rule_btn"
        aria-label="Create frequency occupancy watch rule"
        title={TOOLTIPS.alertsAddRule}
      >
        Add Watch Rule
      </button>
    </form>
  </div>

  <div class="grid-two">
    <div class="panel stack">
      <strong>Active Watch Rules (Monitored Span: {formatFrequencyHz($daemonStatus.center_hz)})</strong>
      {#if $alertRules.length === 0}
        <p class="muted-text" data-testid="alerts.rules_empty">No occupancy rules configured.</p>
      {:else}
        <div class="stack" data-testid="alerts.rules_list">
          {#each $alertRules as rule (rule.id)}
            <div class="panel-elevated row-wrap" style="justify-content: space-between;">
              <div class="stack" style="gap: 0.15rem;">
                <strong>{rule.label}</strong>
                <span class="mono muted-text">
                  {formatFrequencyHz(rule.freq_hz)} (+/- {(rule.tolerance_hz / 1000).toFixed(0)} kHz) &gt;= {rule.threshold_dbfs} dBFS
                </span>
              </div>
              <div class="row-wrap">
                <button
                  type="button"
                  class={rule.enabled ? 'btn-active' : ''}
                  aria-pressed={rule.enabled}
                  data-testid="alerts.toggle_rule"
                  data-item={rule.id}
                  aria-label={`Toggle watch rule ${rule.label}`}
                  title={TOOLTIPS.alertsToggleRule}
                  on:click={() => toggleRule(rule.id)}
                >
                  {rule.enabled ? 'Enabled' : 'Paused'}
                </button>
                <button
                  type="button"
                  data-testid="alerts.tune_rule"
                  data-item={rule.id}
                  aria-label={`Tune spectrum to ${rule.label}`}
                  title={TOOLTIPS.alertsTuneRule}
                  on:click={() => tuneRadio(rule.freq_hz)}
                >
                  Tune
                </button>
                {#if confirmRemoveRuleId === rule.id}
                  <button
                    type="button"
                    class="btn-danger"
                    data-testid="alerts.delete_confirm"
                    data-item={rule.id}
                    aria-label={`Confirm delete rule ${rule.label}`}
                    title={TOOLTIPS.alertsDeleteConfirm}
                    on:click={() => removeRule(rule.id)}
                  >
                    Confirm
                  </button>
                  <button
                    type="button"
                    data-testid="alerts.delete_cancel"
                    data-item={rule.id}
                    aria-label={`Cancel deleting rule ${rule.label}`}
                    title={TOOLTIPS.alertsDeleteCancel}
                    on:click={() => (confirmRemoveRuleId = '')}
                  >
                    Cancel
                  </button>
                {:else}
                  <button
                    type="button"
                    class="btn-danger"
                    data-testid="alerts.delete_rule"
                    data-item={rule.id}
                    aria-label={`Delete watch rule ${rule.label}`}
                    title={TOOLTIPS.alertsDeleteRule}
                    on:click={() => (confirmRemoveRuleId = rule.id)}
                  >
                    Remove
                  </button>
                {/if}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <div class="panel stack">
      <div class="row-wrap" style="justify-content: space-between;">
        <strong>Trigger Event History</strong>
        {#if !confirmClearLogPending}
          <button
            type="button"
            disabled={$alertEvents.length === 0}
            data-testid="alerts.clear_history"
            aria-label="Clear occupancy alert history"
            title={TOOLTIPS.alertsClearHistory}
            on:click={() => (confirmClearLogPending = true)}
          >
            Clear Log
          </button>
        {:else}
          <div class="row-wrap">
            <button
              type="button"
              class="btn-danger"
              data-testid="alerts.clear_confirm"
              aria-label="Confirm clearing occupancy alert history"
              title={TOOLTIPS.alertsClearConfirm}
              on:click={clearHistory}
            >
              Confirm Clear
            </button>
            <button
              type="button"
              data-testid="alerts.clear_cancel"
              aria-label="Cancel clearing alert history"
              title={TOOLTIPS.alertsClearCancel}
              on:click={() => (confirmClearLogPending = false)}
            >
              Cancel
            </button>
          </div>
        {/if}
      </div>

      {#if $alertEvents.length === 0}
        <p class="muted-text" data-testid="alerts.events_empty">
          No threshold crossings captured yet during live FFT monitoring.
        </p>
      {:else}
        <div class="table-scroll">
          <table data-testid="alerts.events_table">
            <thead>
              <tr>
                <th>Time</th>
                <th>Rule</th>
                <th>Frequency</th>
                <th>Peak</th>
              </tr>
            </thead>
            <tbody>
              {#each $alertEvents as evt (evt.id)}
                <tr>
                  <td class="mono">{evt.timestamp}</td>
                  <td>{evt.label}</td>
                  <td class="mono">{formatFrequencyHz(evt.freq_hz)}</td>
                  <td class="mono">{evt.peak_dbfs} dBFS</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </div>
  </div>
</section>
