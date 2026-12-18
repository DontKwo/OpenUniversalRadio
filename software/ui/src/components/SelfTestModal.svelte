<script lang="ts">
  import { apiClient } from '../lib/api';
  import { toFriendlyError } from '../lib/errors';
  import { selfTestReport, showSelfTestModal } from '../lib/stores';
  import { TOOLTIPS } from '../lib/strings';

  let loading = false;
  let errorText = '';
  let prevOpen = false;

  async function executeSelfTest(): Promise<void> {
    if (loading) {
      return;
    }
    loading = true;
    errorText = '';
    try {
      const report = await apiClient.runSelfTest();
      selfTestReport.set(report);
    } catch (err: unknown) {
      errorText = toFriendlyError(err);
    } finally {
      loading = false;
    }
  }

  $: if ($showSelfTestModal && !prevOpen) {
    prevOpen = true;
    void executeSelfTest();
  } else if (!$showSelfTestModal && prevOpen) {
    prevOpen = false;
  }

  function closeModal(): void {
    showSelfTestModal.set(false);
  }

  function handleWindowKey(event: KeyboardEvent): void {
    if (event.key === 'Escape' && $showSelfTestModal) {
      closeModal();
    }
  }
</script>

<svelte:window on:keydown={handleWindowKey} />

{#if $showSelfTestModal}
  <div
    class="modal-backdrop ui-focus-scrim"
    role="presentation"
  >
    <div
      class="modal-panel ui-mask-reveal stack"
      role="dialog"
      aria-modal="true"
      aria-labelledby="selftest.title"
      data-testid="selftest.modal"
    >
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 id="selftest.title">One-Tap System Self-Test</h2>
        <button
          type="button"
          data-testid="selftest.close"
          aria-label="Close self-test modal"
          title={TOOLTIPS.selftestClose}
          on:click={closeModal}
        >
          Close
        </button>
      </div>

      <div class="row-wrap">
        <button
          type="button"
          class="btn-primary"
          disabled={loading}
          data-testid="selftest.rerun"
          aria-label="Run diagnostic self-test again"
          title={TOOLTIPS.selftestRerun}
          on:click={executeSelfTest}
        >
          {loading ? 'Running Diagnostics...' : 'Re-run Self-Test'}
        </button>
        {#if $selfTestReport}
          <span
            class={$selfTestReport.overall_status === 'pass'
              ? 'badge badge-rx'
              : $selfTestReport.overall_status === 'warn'
                ? 'badge badge-warn'
                : 'badge badge-fault'}
            data-testid="selftest.overall"
          >
            Overall: {$selfTestReport.overall_status.toUpperCase()}
          </span>
        {/if}
      </div>

      {#if errorText}
        <div class="panel-elevated" role="alert" data-testid="selftest.error">
          <strong>Diagnostic Error:</strong> {errorText}
        </div>
      {/if}

      {#if loading && !$selfTestReport}
        <p data-testid="selftest.loading">Checking HAL, DSP, Hard Floor, Safety Controller, and Planner...</p>
      {:else if $selfTestReport}
        <div class="stack" data-testid="selftest.results">
          {#each $selfTestReport.checks as checkItem (checkItem.subsystem)}
            <div class="panel-elevated stack">
              <div class="row-wrap" style="justify-content: space-between;">
                <strong>{checkItem.subsystem}</strong>
                <span
                  class={checkItem.status === 'pass'
                    ? 'badge badge-rx'
                    : checkItem.status === 'warn'
                      ? 'badge badge-warn'
                      : 'badge badge-fault'}
                >
                  {checkItem.status.toUpperCase()}
                </span>
              </div>
              <span>{checkItem.detail}</span>
              {#if checkItem.remediation}
                <span class="muted-text">Fix: {checkItem.remediation}</span>
              {/if}
            </div>
          {/each}
        </div>
      {:else if !errorText}
        <p class="muted-text" data-testid="selftest.empty">Run Self-Test to inspect subsystem health.</p>
      {/if}
    </div>
  </div>
{/if}
