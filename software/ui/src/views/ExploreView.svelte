<script lang="ts">
  import SpectrumWaterfall from '../components/SpectrumWaterfall.svelte';
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activePalette,
    activeView,
    addBookmark,
    audioEnabled,
    audioVolume,
    BAND_PRESETS,
    bookmarks,
    daemonStatus,
    recordingsList,
    removeBookmark,
    spectrumPeaks,
    squelchDb,
    toggleAudioMonitor,
    tuneRadio,
    updateAudioVolume,
    updateSquelch,
  } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
  import { WATERFALL_PALETTE_LIST } from '../lib/theme';
  import type { PaletteId } from '../lib/types';

  let freqMhzInput = '100.100';
  let modeSelect = 'FM';
  let bandwidthKhz = 200;
  let editingFreq = false;
  let editingBw = false;
  let dirtyFreq = false;
  let dirtyBw = false;
  let lastSyncedCenterHz = -1;
  let lastSyncedMode = '';
  let lastSyncedBwHz = -1;
  let bookmarkLabel = '';
  let savingRewind = false;

  $: if (!editingFreq && !dirtyFreq && ($daemonStatus.center_hz !== lastSyncedCenterHz || $daemonStatus.mode !== lastSyncedMode)) {
    lastSyncedCenterHz = $daemonStatus.center_hz;
    lastSyncedMode = $daemonStatus.mode;
    freqMhzInput = ($daemonStatus.center_hz / 1_000_000).toFixed(3);
    modeSelect = $daemonStatus.mode;
  }
  $: if (!editingBw && !dirtyBw && $daemonStatus.bandwidth_hz !== lastSyncedBwHz) {
    lastSyncedBwHz = $daemonStatus.bandwidth_hz;
    bandwidthKhz = Math.max(0.5, Number(($daemonStatus.bandwidth_hz / 1000).toFixed(1)));
  }
  $: smeterPercent = Math.max(4, Math.min(100, Math.round((($daemonStatus.s_meter_dbm + 125) / 85) * 100)));

  function applyTuningForm(): void {
    const parsedMhz = Number(freqMhzInput);
    if (!Number.isFinite(parsedMhz) || parsedMhz <= 0) {
      pushToast('warn', 'Enter a positive frequency in MHz.');
      return;
    }
    editingFreq = false;
    editingBw = false;
    dirtyFreq = false;
    dirtyBw = false;
    void tuneRadio(parsedMhz * 1_000_000, modeSelect, bandwidthKhz * 1000);
  }

  function handleModeSelectChange(): void {
    const parsedMhz = Number(freqMhzInput);
    const nextHz = Number.isFinite(parsedMhz) && parsedMhz > 0 ? parsedMhz * 1_000_000 : $daemonStatus.center_hz;
    dirtyFreq = false;
    dirtyBw = false;
    void tuneRadio(nextHz, modeSelect, bandwidthKhz * 1000);
  }

  function handlePaletteChange(event: Event): void {
    const selectEl = event.currentTarget as HTMLSelectElement;
    activePalette.set(selectEl.value as PaletteId);
  }

  function handleVolumeInput(event: Event): void {
    const inputEl = event.currentTarget as HTMLInputElement;
    updateAudioVolume(Number(inputEl.value));
  }

  function handleSquelchInput(event: Event): void {
    const inputEl = event.currentTarget as HTMLInputElement;
    updateSquelch(Number(inputEl.value));
  }

  function saveCurrentBookmark(): void {
    addBookmark(bookmarkLabel, $daemonStatus.center_hz, $daemonStatus.mode, $daemonStatus.bandwidth_hz);
    bookmarkLabel = '';
  }

  async function saveLast30sRewind(): Promise<void> {
    if (savingRewind) {
      return;
    }
    savingRewind = true;
    try {
      const saved = await apiClient.saveRewind(
        30,
        `Rewind capture around ${formatFrequencyHz($daemonStatus.center_hz)}`,
      );
      recordingsList.update((prev) => [saved, ...prev]);
      pushToast('info', `Saved 30s IQ rewind buffer: ${saved.filename}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      savingRewind = false;
    }
  }
  function stepFrequency(deltaKhz: number): void {
    const currentMhz = Number(freqMhzInput) || ($daemonStatus.center_hz / 1_000_000);
    const nextHz = Math.max(1_000, Math.round((currentMhz * 1_000_000) + (deltaKhz * 1_000)));
    freqMhzInput = (nextHz / 1_000_000).toFixed(3);
    editingFreq = false;
    dirtyFreq = false;
    void tuneRadio(nextHz, modeSelect, bandwidthKhz * 1000);
  }
</script>

<section class="stack" aria-label="Explore Spectrum and Waterfall">
  <div class="card row-wrap" style="justify-content: space-between;">
    <form class="row-wrap" on:submit|preventDefault={applyTuningForm}>
      <div class="field-group">
        <label class="field-label" for="explore-freq-mhz">Frequency (MHz)</label>
        <input
          id="explore-freq-mhz"
          type="number"
          step="0.001"
          min="0.001"
          data-testid="explore.freq_input"
          aria-label="Center frequency in megahertz"
          title="Center Frequency in MHz"
          bind:value={freqMhzInput}
          on:focus={() => (editingFreq = true)}
          on:input={() => (dirtyFreq = true)}
          on:blur={() => (editingFreq = false)}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="explore-mode">Mode</label>
        <select
          id="explore-mode"
          data-testid="explore.mode_select"
          aria-label="Demodulator mode"
          title="Select Modulation Mode"
          bind:value={modeSelect}
          on:change={handleModeSelectChange}
        >
          <option value="FM">FM</option>
          <option value="NFM">NFM</option>
          <option value="AM">AM</option>
          <option value="USB">USB</option>
          <option value="LSB">LSB</option>
          <option value="CW">CW</option>
          <option value="FT8">FT8</option>
          <option value="APRS">APRS</option>
        </select>
      </div>

      <div class="field-group">
        <label class="field-label" for="explore-bw">Bandwidth (kHz)</label>
        <input
          id="explore-bw"
          type="number"
          min="0.5"
          max="20000"
          step="0.5"
          data-testid="explore.bw_input"
          aria-label="Filter bandwidth in kilohertz"
          title="Channel Bandwidth in kHz"
          bind:value={bandwidthKhz}
          on:focus={() => (editingBw = true)}
          on:input={() => (dirtyBw = true)}
          on:blur={() => (editingBw = false)}
        />
      </div>

      <button
        type="submit"
        class="btn-primary"
        data-testid="explore.tune_btn"
        aria-label="Tune radio to entered frequency"
        title="Apply Frequency and Mode"
      >
        Tune
      </button>

      <div class="row-wrap" style="gap: 0.25rem;">
        <button
          type="button"
          data-testid="explore.step_down_large"
          aria-label="Step down frequency by 100 kilohertz"
          title="Step Down 100 kHz"
          on:click={() => stepFrequency(-100)}
        >
          -100k
        </button>
        <button
          type="button"
          data-testid="explore.step_down_small"
          aria-label="Step down frequency by 1 kilohertz"
          title="Step Down 1 kHz"
          on:click={() => stepFrequency(-1)}
        >
          -1k
        </button>
        <button
          type="button"
          data-testid="explore.step_up_small"
          aria-label="Step up frequency by 1 kilohertz"
          title="Step Up 1 kHz"
          on:click={() => stepFrequency(1)}
        >
          +1k
        </button>
        <button
          type="button"
          data-testid="explore.step_up_large"
          aria-label="Step up frequency by 100 kilohertz"
          title="Step Up 100 kHz"
          on:click={() => stepFrequency(100)}
        >
          +100k
        </button>
      </div>
    </form>

    <div class="row-wrap">
      <div class="field-group">
        <label class="field-label" for="explore-palette">Waterfall Palette</label>
        <select
          id="explore-palette"
          data-testid="explore.palette_select"
          aria-label="Select color-blind-safe waterfall palette"
          title="Select Waterfall Color Palette"
          value={$activePalette}
          on:change={handlePaletteChange}
        >
          {#each WATERFALL_PALETTE_LIST as palette (palette.id)}
            <option value={palette.id}>{palette.label}</option>
          {/each}
        </select>
      </div>

      <button
        type="button"
        class="btn-tx"
        disabled={savingRewind}
        data-testid="explore.rewind_save"
        aria-label="Save last 30 seconds of IQ buffer to SigMF library"
        title="Save Last 30s IQ Rewind Buffer"
        on:click={saveLast30sRewind}
      >
        {savingRewind ? 'Saving IQ...' : 'Save Last 30s IQ'}
      </button>
    </div>
  </div>

  <div class="card row-wrap" style="justify-content: space-between;">
    <div class="stack" style="gap: 0.25rem; min-width: 210px; flex: 1;">
      <div class="row-wrap" style="justify-content: space-between;">
        <strong>S-Meter &amp; Demodulated Audio</strong>
        <span class="mono">{$daemonStatus.s_meter_dbm.toFixed(1)} dBm</span>
      </div>
      <div
        class="smeter-track"
        role="meter"
        aria-label="Receiver S-Meter signal strength"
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
        data-testid="explore.audio_toggle"
        aria-label="Toggle live demodulated Web Audio monitor"
        title="Toggle Receiver Audio"
        on:click={() => toggleAudioMonitor(!$audioEnabled)}
      >
        {$audioEnabled ? 'Audio: ON' : 'Audio: OFF'}
      </button>

      <div class="field-group">
        <label class="field-label" for="explore-volume">Vol ({Math.round($audioVolume * 100)}%)</label>
        <input
          id="explore-volume"
          type="range"
          min="0"
          max="1"
          step="0.05"
          data-testid="explore.volume_slider"
          aria-label="Receiver audio monitor volume"
          title="Adjust Audio Volume"
          value={$audioVolume}
          on:input={handleVolumeInput}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="explore-squelch">Squelch ({$squelchDb} dB)</label>
        <input
          id="explore-squelch"
          type="range"
          min="-125"
          max="-40"
          step="1"
          data-testid="explore.squelch_slider"
          aria-label="Receiver audio squelch threshold in dB"
          title="Adjust Squelch Threshold"
          value={$squelchDb}
          on:input={handleSquelchInput}
        />
      </div>
    </div>
  </div>

  <div class="card">
    <SpectrumWaterfall />
  </div>

  <div class="card stack">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Quick Band Presets &amp; Memory Channels</strong>
      <div class="row-wrap">
        <input
          type="text"
          data-testid="explore.bookmark_label"
          aria-label="Custom bookmark label"
          title="Bookmark Label"
          placeholder="Channel name (optional)"
          bind:value={bookmarkLabel}
        />
        <button
          type="button"
          class="btn-primary"
          data-testid="explore.bookmark_save"
          aria-label="Bookmark current tuned frequency"
          title="Save Current Frequency Bookmark"
          on:click={saveCurrentBookmark}
        >
          Save Bookmark
        </button>
      </div>
    </div>

    <div class="row-wrap" data-testid="explore.band_presets">
      {#each BAND_PRESETS as preset (preset.id)}
        <button
          type="button"
          class={Math.abs($daemonStatus.center_hz - preset.freq_hz) < 1500 ? 'btn-active' : ''}
          data-testid={`explore.${preset.id}`}
          aria-label={`Tune preset ${preset.label}`}
          title={`${preset.label} (${formatFrequencyHz(preset.freq_hz)} ${preset.mode})`}
          on:click={() => tuneRadio(preset.freq_hz, preset.mode, preset.bandwidth_hz)}
        >
          {preset.label}
        </button>
      {/each}
    </div>

    {#if $bookmarks.length > 0}
      <div class="row-wrap" data-testid="explore.bookmarks_list">
        {#each $bookmarks as bm (bm.id)}
          <div class="row-wrap card-elevated" style="padding: 0.35rem 0.55rem;">
            <button
              type="button"
              data-testid={`explore.bm_${bm.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
              aria-label={`Tune bookmark ${bm.label}`}
              title={`${bm.label} (${formatFrequencyHz(bm.freq_hz)})`}
              on:click={() => tuneRadio(bm.freq_hz, bm.mode, bm.bandwidth_hz)}
            >
              {bm.label} ({formatFrequencyHz(bm.freq_hz)})
            </button>
            <button
              type="button"
              class="btn-danger"
              data-testid={`explore.bm_del_${bm.id.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
              aria-label={`Remove bookmark ${bm.label}`}
              title="Delete Bookmark"
              on:click={() => removeBookmark(bm.id)}
            >
              X
            </button>
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="card stack">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Detected Signal Peaks</strong>
      <button
        type="button"
        data-testid="explore.open_library"
        aria-label="Open IQ Recordings Library"
        title="View Saved Recordings"
        on:click={() => activeView.set('library')}
      >
        View Library
      </button>
    </div>

    {#if $spectrumPeaks.length === 0}
      <p class="muted-text" data-testid="explore.peaks_empty">
        No peaks detected above floor yet. Tune across an active band or switch simulator scenario.
      </p>
    {:else}
      <div class="row-wrap" data-testid="explore.peaks_list">
        {#each $spectrumPeaks as peak (peak.index)}
          <button
            type="button"
            data-testid={`explore.peak_${peak.index}`}
            aria-label={`Tune to signal peak at ${peak.label}`}
            title={`Click to center on ${peak.label}`}
            on:click={() => tuneRadio(peak.freq_hz)}
          >
            {peak.label} ({peak.power_dbfs.toFixed(1)} dBFS)
          </button>
        {/each}
      </div>
    {/if}
  </div>
</section>
