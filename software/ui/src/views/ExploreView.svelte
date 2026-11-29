<script lang="ts">
  import SpectrumWaterfall from '../components/SpectrumWaterfall.svelte';
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activePalette,
    activeView,
    daemonStatus,
    recordingsList,
    spectrumPeaks,
    tuneRadio,
  } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
  import { WATERFALL_PALETTE_LIST } from '../lib/theme';
  import type { PaletteId } from '../lib/types';

  let freqMhzInput = '98.500';
  let modeSelect = 'FM';
  let bandwidthKhz = 200;
  let savingRewind = false;

  $: freqMhzInput = ($daemonStatus.center_hz / 1_000_000).toFixed(3);
  $: modeSelect = $daemonStatus.mode;

  function applyTuningForm(): void {
    const parsedMhz = Number(freqMhzInput);
    if (!Number.isFinite(parsedMhz) || parsedMhz <= 0) {
      pushToast('warn', 'Enter a positive frequency in MHz.');
      return;
    }
    void tuneRadio(parsedMhz * 1_000_000, modeSelect, bandwidthKhz * 1000);
  }

  function handlePaletteChange(event: Event): void {
    const selectEl = event.currentTarget as HTMLSelectElement;
    activePalette.set(selectEl.value as PaletteId);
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
          on:change={() => tuneRadio($daemonStatus.center_hz, modeSelect, bandwidthKhz * 1000)}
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
          min="1"
          max="20000"
          data-testid="explore.bw_input"
          aria-label="Filter bandwidth in kilohertz"
          title="Channel Bandwidth in kHz"
          bind:value={bandwidthKhz}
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

  <div class="card">
    <SpectrumWaterfall />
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
