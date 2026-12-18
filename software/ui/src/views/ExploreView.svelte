<script lang="ts">
  import { onDestroy } from 'svelte';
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
    bookmarkScanActive,
    bookmarks,
    daemonStatus,
    peakHoldEnabled,
    recordingsList,
    removeBookmark,
    showVfoKeypad,
    spectrumPeaks,
    squelchDb,
    toggleAudioMonitor,
    tuneRadio,
    updateAudioVolume,
    updateSquelch,
  } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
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
  let confirmDeleteBookmarkId = '';
  let savingRewind = false;
  let scanTimer: ReturnType<typeof setInterval> | null = null;
  let scanIndex = 0;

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

  function snapToStrongestPeak(): void {
    const topPeak = $spectrumPeaks[0];
    if (!topPeak) {
      pushToast('warn', 'No active signal peak detected in span yet.');
      return;
    }
    void tuneRadio(topPeak.freq_hz);
    pushToast('info', `Centered on peak ${topPeak.label}`);
  }

  function stopBookmarkScan(): void {
    if (scanTimer !== null) {
      clearInterval(scanTimer);
      scanTimer = null;
    }
    bookmarkScanActive.set(false);
  }

  function toggleBookmarkScan(): void {
    if ($bookmarkScanActive) {
      stopBookmarkScan();
      return;
    }
    const list = $bookmarks.length > 0 ? $bookmarks : BAND_PRESETS;
    if (list.length === 0) {
      return;
    }
    bookmarkScanActive.set(true);
    scanIndex = 0;
    const stepChannel = (): void => {
      const channels = $bookmarks.length > 0 ? $bookmarks : BAND_PRESETS;
      if (channels.length === 0) {
        stopBookmarkScan();
        return;
      }
      if ($daemonStatus.s_meter_dbm >= $squelchDb && scanIndex > 0) {
        return;
      }
      const target = channels[scanIndex % channels.length];
      scanIndex += 1;
      void tuneRadio(target.freq_hz, target.mode, target.bandwidth_hz);
    };
    stepChannel();
    scanTimer = setInterval(stepChannel, 1800);
  }

  onDestroy(() => {
    stopBookmarkScan();
  });
</script>

<section class="stack" aria-label="Explore Spectrum and Waterfall">
  <div class="panel row-wrap" style="justify-content: space-between;">
    <form class="row-wrap" on:submit|preventDefault={applyTuningForm}>
      <div class="field-group">
        <label class="field-label" for="explore.freq_input">Frequency (MHz)</label>
        <input
          id="explore.freq_input"
          type="number"
          step="any"
          min="0.001"
          data-testid="explore.freq_input"
          aria-label="Center frequency in megahertz"
          title={TOOLTIPS.exploreFreqInput}
          bind:value={freqMhzInput}
          on:focus={() => (editingFreq = true)}
          on:input={() => (dirtyFreq = true)}
          on:blur={() => (editingFreq = false)}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="explore.mode_select">Mode</label>
        <select
          id="explore.mode_select"
          data-testid="explore.mode_select"
          aria-label="Demodulator mode"
          title={TOOLTIPS.exploreModeSelect}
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
        <label class="field-label" for="explore.bw_input">Bandwidth (kHz)</label>
        <input
          id="explore.bw_input"
          type="number"
          min="0.5"
          max="20000"
          step="any"
          data-testid="explore.bw_input"
          aria-label="Filter bandwidth in kilohertz"
          title={TOOLTIPS.exploreBwInput}
          bind:value={bandwidthKhz}
          on:focus={() => (editingBw = true)}
          on:input={() => (dirtyBw = true)}
          on:blur={() => (editingBw = false)}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <button
        type="submit"
        class="btn-primary ui-pulse-confirm"
        data-testid="explore.tune_btn"
        aria-label="Tune radio to entered frequency"
        title={TOOLTIPS.exploreTuneBtn}
      >
        Tune
      </button>

      <div class="row-wrap" style="gap: 0.25rem;">
        <button
          type="button"
          data-testid="explore.step_down_large"
          aria-label="Step down frequency by 100 kilohertz"
          title={TOOLTIPS.exploreStepDownLarge}
          on:click={() => stepFrequency(-100)}
        >
          -100k
        </button>
        <button
          type="button"
          data-testid="explore.step_down_small"
          aria-label="Step down frequency by 1 kilohertz"
          title={TOOLTIPS.exploreStepDownSmall}
          on:click={() => stepFrequency(-1)}
        >
          -1k
        </button>
        <button
          type="button"
          data-testid="explore.step_up_small"
          aria-label="Step up frequency by 1 kilohertz"
          title={TOOLTIPS.exploreStepUpSmall}
          on:click={() => stepFrequency(1)}
        >
          +1k
        </button>
        <button
          type="button"
          data-testid="explore.step_up_large"
          aria-label="Step up frequency by 100 kilohertz"
          title={TOOLTIPS.exploreStepUpLarge}
          on:click={() => stepFrequency(100)}
        >
          +100k
        </button>
        <button
          type="button"
          data-testid="explore.open_keypad"
          aria-label="Open large touch VFO numeric keypad"
          title={TOOLTIPS.paletteOpenKeypad}
          on:click={() => showVfoKeypad.set(true)}
        >
          Keypad
        </button>
      </div>
    </form>

    <div class="row-wrap">
      <div class="field-group">
        <label class="field-label" for="explore.palette_select">Waterfall Palette</label>
        <select
          id="explore.palette_select"
          data-testid="explore.palette_select"
          aria-label="Select color-blind-safe waterfall palette"
          title={TOOLTIPS.explorePaletteSelect}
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
        class={$peakHoldEnabled ? 'btn-active' : ''}
        aria-pressed={$peakHoldEnabled}
        data-testid="explore.peak_hold_toggle"
        aria-label="Toggle spectrum max peak hold trace"
        title={TOOLTIPS.explorePeakHold}
        on:click={() => peakHoldEnabled.update((val) => !val)}
      >
        {$peakHoldEnabled ? 'Peak Hold: ON' : 'Peak Hold'}
      </button>

      <button
        type="button"
        data-testid="explore.snap_peak"
        aria-label="Tune directly to strongest detected signal peak"
        title={TOOLTIPS.exploreSnapPeak}
        on:click={snapToStrongestPeak}
      >
        Snap Peak
      </button>

      <button
        type="button"
        class={$bookmarkScanActive ? 'btn-active' : ''}
        aria-pressed={$bookmarkScanActive}
        data-testid="explore.scan_bookmarks"
        aria-label="Scan saved bookmarks and band presets"
        title={TOOLTIPS.exploreScanChannels}
        on:click={toggleBookmarkScan}
      >
        {$bookmarkScanActive ? 'Scanning...' : 'Scan Channels'}
      </button>

      <button
        type="button"
        class="btn-tx"
        disabled={savingRewind}
        data-testid="explore.rewind_save"
        aria-label="Save last 30 seconds of IQ buffer to SigMF library"
        title={TOOLTIPS.exploreRewindSave}
        on:click={saveLast30sRewind}
      >
        {savingRewind ? 'Saving IQ...' : 'Save Last 30s IQ'}
      </button>
    </div>
  </div>

  <div class="panel row-wrap" style="justify-content: space-between;">
    <div class="stack smeter-panel">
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
        title={TOOLTIPS.exploreAudioToggle}
        on:click={() => toggleAudioMonitor(!$audioEnabled)}
      >
        {$audioEnabled ? 'Audio: ON' : 'Audio: OFF'}
      </button>

      <div class="field-group">
        <label class="field-label" for="explore.volume_slider">Vol ({Math.round($audioVolume * 100)}%)</label>
        <input
          id="explore.volume_slider"
          type="range"
          min="0"
          max="1"
          step="0.05"
          data-testid="explore.volume_slider"
          aria-label="Receiver audio monitor volume"
          title={TOOLTIPS.exploreVolume}
          value={$audioVolume}
          on:input={handleVolumeInput}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="explore.squelch_slider">Squelch ({$squelchDb} dB)</label>
        <input
          id="explore.squelch_slider"
          type="range"
          min="-125"
          max="-40"
          step="1"
          data-testid="explore.squelch_slider"
          aria-label="Receiver audio squelch threshold in dB"
          title={TOOLTIPS.exploreSquelch}
          value={$squelchDb}
          on:input={handleSquelchInput}
        />
      </div>
    </div>
  </div>

  <div class="panel">
    <SpectrumWaterfall />
  </div>

  <div class="panel stack">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Quick Band Presets &amp; Memory Channels</strong>
      <div class="row-wrap">
        <input
          type="text"
          data-testid="explore.bookmark_label"
          aria-label="Custom bookmark label"
          title={TOOLTIPS.exploreBookmarkLabel}
          placeholder="Channel name (optional)"
          bind:value={bookmarkLabel}
        />
        <button
          type="button"
          class="btn-primary"
          data-testid="explore.bookmark_save"
          aria-label="Bookmark current tuned frequency"
          title={TOOLTIPS.exploreBookmarkSave}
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
          data-testid="explore.preset_btn"
          data-item={preset.id}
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
          <div class="row-wrap panel-elevated" style="padding: 0.35rem 0.55rem;">
            <button
              type="button"
              data-testid="explore.bm_tune"
              data-item={bm.id}
              aria-label={`Tune bookmark ${bm.label}`}
              title={`${bm.label} (${formatFrequencyHz(bm.freq_hz)})`}
              on:click={() => tuneRadio(bm.freq_hz, bm.mode, bm.bandwidth_hz)}
            >
              {bm.label} ({formatFrequencyHz(bm.freq_hz)})
            </button>
            {#if confirmDeleteBookmarkId === bm.id}
              <button
                type="button"
                class="btn-danger"
                data-testid="explore.bm_delete_confirm"
                data-item={bm.id}
                aria-label={`Confirm delete bookmark ${bm.label}`}
                title={TOOLTIPS.exploreBookmarkDeleteConfirm}
                on:click={() => {
                  confirmDeleteBookmarkId = '';
                  removeBookmark(bm.id);
                }}
              >
                Confirm
              </button>
              <button
                type="button"
                data-testid="explore.bm_delete_cancel"
                data-item={bm.id}
                aria-label={`Cancel deleting bookmark ${bm.label}`}
                title={TOOLTIPS.exploreBookmarkDeleteCancel}
                on:click={() => (confirmDeleteBookmarkId = '')}
              >
                Cancel
              </button>
            {:else}
              <button
                type="button"
                class="btn-danger"
                data-testid="explore.bm_delete"
                data-item={bm.id}
                aria-label={`Remove bookmark ${bm.label}`}
                title={TOOLTIPS.exploreBookmarkDelete}
                on:click={() => (confirmDeleteBookmarkId = bm.id)}
              >
                X
              </button>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>

  <div class="panel stack">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Detected Signal Peaks</strong>
      <button
        type="button"
        data-testid="explore.open_library"
        aria-label="Open IQ Recordings Library"
        title={TOOLTIPS.exploreOpenLibrary}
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
            data-testid="explore.peak_btn"
            data-item={peak.index}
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
