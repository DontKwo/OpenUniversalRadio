<script lang="ts">
  import { pushToast } from '../lib/errors';
  import { alertEvents, alertRules, daemonStatus, tuneRadio } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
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
  <div class="card stack">
    <strong>Add Frequency Occupancy Watch Rule</strong>
    <form class="row-wrap" on:submit|preventDefault={addWatchRule}>
      <div class="field-group">
        <label class="field-label" for="alerts-label">Rule Name</label>
        <input
          id="alerts-label"
          type="text"
          data-testid="alerts.rule_label"
          aria-label="Alert watch rule label"
          title="Watch Rule Description"
          bind:value={newLabel}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts-freq">Frequency (MHz)</label>
        <input
          id="alerts-freq"
          type="number"
          step="0.001"
          min="0.001"
          data-testid="alerts.rule_freq"
          aria-label="Watch center frequency in MHz"
          title="Target Watch Frequency (MHz)"
          bind:value={newFreqMhz}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts-tol">Window (+/- kHz)</label>
        <input
          id="alerts-tol"
          type="number"
          min="1"
          max="500"
          data-testid="alerts.rule_tol"
          aria-label="Watch tolerance window in kHz"
          title="Tolerance Bandwidth (kHz)"
          bind:value={newToleranceKhz}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="alerts-thresh">Threshold (dBFS)</label>
        <input
          id="alerts-thresh"
          type="number"
          min="-120"
          max="0"
          data-testid="alerts.rule_threshold"
          aria-label="Signal trigger threshold in dBFS"
          title="Trigger Level (dBFS)"
          bind:value={newThresholdDbfs}
        />
      </div>

      <button
        type="submit"
        class="btn-primary"
        data-testid="alerts.add_rule_btn"
        aria-label="Create frequency occupancy watch rule"
        title="Add Watch Rule"
      >
        Add Watch Rule
      </button>
    </form>
  </div>

  <div class="grid-two">
    <div class="card stack">
      <strong>Active Watch Rules (Monitored Span: {formatFrequencyHz($daemonStatus.center_hz)})</strong>
      {#if $alertRules.length === 0}
        <p class="muted-text" data-testid="alerts.rules_empty">No occupancy rules configured.</p>
      {:else}
        <div class="stack" data-testid="alerts.rules_list">
          {#each $alertRules as rule (rule.id)}
            <div class="card-elevated row-wrap" style="justify-content: space-between;">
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
                  data-testid={`alerts.toggle_${rule.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                  aria-label={`Toggle watch rule ${rule.label}`}
                  title="Enable or Pause Watch Rule"
                  on:click={() => toggleRule(rule.id)}
                >
                  {rule.enabled ? 'Enabled' : 'Paused'}
                </button>
                <button
                  type="button"
                  data-testid={`alerts.tune_${rule.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                  aria-label={`Tune spectrum to ${rule.label}`}
                  title="Tune to Watch Frequency"
                  on:click={() => tuneRadio(rule.freq_hz)}
                >
                  Tune
                </button>
                {#if confirmRemoveRuleId === rule.id}
                  <button
                    type="button"
                    class="btn-danger"
                    data-testid={`alerts.delete_confirm_${rule.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                    aria-label={`Confirm delete rule ${rule.label}`}
                    title="Confirm Remove Rule"
                    on:click={() => removeRule(rule.id)}
                  >
                    Confirm
                  </button>
                  <button
                    type="button"
                    data-testid={`alerts.delete_cancel_${rule.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                    aria-label={`Cancel deleting rule ${rule.label}`}
                    title="Keep Rule"
                    on:click={() => (confirmRemoveRuleId = '')}
                  >
                    Cancel
                  </button>
                {:else}
                  <button
                    type="button"
                    class="btn-danger"
                    data-testid={`alerts.delete_${rule.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                    aria-label={`Delete watch rule ${rule.label}`}
                    title="Delete Rule"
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

    <div class="card stack">
      <div class="row-wrap" style="justify-content: space-between;">
        <strong>Trigger Event History</strong>
        {#if !confirmClearLogPending}
          <button
            type="button"
            disabled={$alertEvents.length === 0}
            data-testid="alerts.clear_history"
            aria-label="Clear occupancy alert history"
            title="Clear Trigger Log"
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
              title="Confirm Clear Log"
              on:click={clearHistory}
            >
              Confirm Clear
            </button>
            <button
              type="button"
              data-testid="alerts.clear_cancel"
              aria-label="Cancel clearing alert history"
              title="Keep History"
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
