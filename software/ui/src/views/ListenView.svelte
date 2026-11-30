<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    audioEnabled,
    audioVolume,
    daemonStatus,
    refreshAllDaemonData,
    squelchDb,
    taskList,
    toggleAudioMonitor,
    updateAudioVolume,
    updateSquelch,
  } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
  import type { TaskRecipe } from '../lib/types';

  let activatingTaskId = '';
  let categoryFilter = 'all';

  $: categories = ['all', ...Array.from(new Set($taskList.map((task) => task.category)))];
  $: filteredTasks = $taskList.filter((task) => categoryFilter === 'all' || task.category === categoryFilter);
  $: smeterPercent = Math.max(4, Math.min(100, Math.round((($daemonStatus.s_meter_dbm + 125) / 85) * 100)));

  function chipClass(task: TaskRecipe): string {
    if (task.suitability === 'wont_work') {
      return 'badge badge-fault';
    }
    if (task.suitability === 'weak') {
      return 'badge badge-warn';
    }
    return 'badge badge-rx';
  }

  function chipText(task: TaskRecipe): string {
    if (task.status_chip) {
      return task.status_chip;
    }
    if (task.suitability === 'wont_work') {
      return 'Incompatible antenna';
    }
    if (task.suitability === 'weak') {
      return 'Weak antenna';
    }
    return 'Good antenna, strong signal';
  }

  function handleVolumeInput(event: Event): void {
    const inputEl = event.currentTarget as HTMLInputElement;
    updateAudioVolume(Number(inputEl.value));
  }

  function handleSquelchInput(event: Event): void {
    const inputEl = event.currentTarget as HTMLInputElement;
    updateSquelch(Number(inputEl.value));
  }

  async function handleActivate(task: TaskRecipe): Promise<void> {
    if (activatingTaskId) {
      return;
    }
    activatingTaskId = task.id;
    try {
      const response = await apiClient.activateTask(task.id);
      if (response.status) {
        daemonStatus.set(response.status);
      } else {
        await refreshAllDaemonData();
      }
      pushToast('info', `Tuned ${task.title} at ${formatFrequencyHz(task.center_hz)}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      activatingTaskId = '';
    }
  }
</script>

<section class="stack" aria-label="Listen Tasks and Audio Monitor">
  <div class="card row-wrap" style="justify-content: space-between;">
    <div class="stack" style="gap: 0.25rem; flex: 1;">
      <h2 style="margin: 0;">Listen &amp; Live Audio Monitor</h2>
      <span class="muted-text">
        Tuned: <strong class="mono">{formatFrequencyHz($daemonStatus.center_hz)}</strong> ({$daemonStatus.mode}) |
        S-Meter: <strong class="mono">{$daemonStatus.s_meter_dbm.toFixed(1)} dBm</strong>
      </span>
      <div
        class="smeter-track"
        role="meter"
        aria-label="Live S-Meter signal strength indicator"
        aria-valuemin={-125}
        aria-valuemax={-40}
        aria-valuenow={$daemonStatus.s_meter_dbm}
      >
        <div class="smeter-fill" style={`width: ${smeterPercent}%;`}></div>
      </div>
    </div>

    <div class="row-wrap">
      <button
        type="button"
        class={$audioEnabled ? 'btn-primary' : ''}
        aria-pressed={$audioEnabled}
        data-testid="listen.audio_toggle"
        aria-label="Toggle live demodulated Web Audio monitor"
        title="Enable or Mute Web Audio Monitor"
        on:click={() => toggleAudioMonitor(!$audioEnabled)}
      >
        {$audioEnabled ? 'Audio Monitor: ON' : 'Audio Monitor: OFF'}
      </button>

      <div class="field-group">
        <label class="field-label" for="listen-volume">Volume ({Math.round($audioVolume * 100)}%)</label>
        <input
          id="listen-volume"
          type="range"
          min="0"
          max="1"
          step="0.05"
          data-testid="listen.volume_slider"
          aria-label="Receiver audio monitor volume"
          title="Adjust Audio Volume"
          value={$audioVolume}
          on:input={handleVolumeInput}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="listen-squelch">Squelch ({$squelchDb} dB)</label>
        <input
          id="listen-squelch"
          type="range"
          min="-125"
          max="-40"
          step="1"
          data-testid="listen.squelch_slider"
          aria-label="Receiver audio squelch threshold in dB"
          title="Adjust Audio Squelch Gate"
          value={$squelchDb}
          on:input={handleSquelchInput}
        />
      </div>
    </div>
  </div>

  <div class="row-wrap" style="justify-content: space-between;">
    <div class="field-group">
      <label class="field-label" for="listen-category-filter">Category</label>
      <select
        id="listen-category-filter"
        data-testid="listen.category_select"
        aria-label="Filter listening tasks by category"
        title="Filter Tasks by Category"
        bind:value={categoryFilter}
      >
        {#each categories as catName (catName)}
          <option value={catName}>{catName === 'all' ? 'All Categories' : catName}</option>
        {/each}
      </select>
    </div>

    <button
      type="button"
      data-testid="listen.refresh_tasks"
      aria-label="Refresh task recommendations from daemon"
      title="Refresh Task List and Antenna Suitability"
      on:click={() => refreshAllDaemonData()}
    >
      Refresh Recommendations
    </button>
  </div>

  {#if filteredTasks.length === 0}
    <div class="card" data-testid="listen.empty">
      <p>No tasks available yet. Verify our-daemon is connected and click Refresh Recommendations.</p>
    </div>
  {:else}
    <div class="grid-cards" data-testid="listen.task_grid">
      {#each filteredTasks as task (task.id)}
        <article class="card stack" style="justify-content: space-between;">
          <div class="stack" style="gap: 0.45rem;">
            <div class="row-wrap" style="justify-content: space-between;">
              <strong>{task.title}</strong>
              <span class={chipClass(task)}>{chipText(task)}</span>
            </div>
            <div class="mono muted-text">
              {formatFrequencyHz(task.center_hz)} | {task.mode} | {(task.bandwidth_hz / 1000).toFixed(1)} kHz
            </div>
            <span>{task.summary}</span>
            <span class="muted-text">
              Recommended Antenna: {task.recommended_antenna}
              {#if task.decoder}
                | Decoder: {task.decoder}
              {/if}
            </span>
          </div>

          <button
            type="button"
            class="btn-primary"
            disabled={activatingTaskId === task.id}
            data-testid={`listen.activate_${task.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
            aria-label={`Activate listening task ${task.title}`}
            title={`Plan and tune ${task.title}`}
            on:click={() => handleActivate(task)}
          >
            {activatingTaskId === task.id ? 'Activating...' : 'Activate Task'}
          </button>
        </article>
      {/each}
    </div>
  {/if}
</section>
