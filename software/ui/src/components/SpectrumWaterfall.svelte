<script lang="ts">
  import { onMount } from 'svelte';
  import { computeNonOverlappingLabels, type LabelCandidate } from '../lib/geometry';
  import {
    activePalette,
    activeTheme,
    daemonStatus,
    spectrumDbfs,
    spectrumPeaks,
    tuneRadio,
    waterfallHistory,
  } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
  import { getCanvasThemeColors, samplePaletteRgb } from '../lib/theme';

  export let showControls = true;

  let spectrumCanvas: HTMLCanvasElement | null = null;
  let waterfallCanvas: HTMLCanvasElement | null = null;
  let reducedMotion = false;

  const canvasLogicalWidth = 760;
  const spectrumLogicalHeight = 200;
  const waterfallLogicalHeight = 180;

  function dbToY(dbVal: number, plotHeight: number): number {
    const clamped = Math.max(-130, Math.min(-10, dbVal));
    const norm = (clamped - -130) / 120;
    return plotHeight - 24 - norm * (plotHeight - 40);
  }

  function renderSpectrum(): void {
    if (!spectrumCanvas) {
      return;
    }
    const context2d = spectrumCanvas.getContext('2d');
    if (!context2d) {
      return;
    }
    const themeColors = getCanvasThemeColors($activeTheme);
    const width = spectrumCanvas.width;
    const height = spectrumCanvas.height;

    context2d.fillStyle = themeColors.bgPrimary;
    context2d.fillRect(0, 0, width, height);

    context2d.strokeStyle = themeColors.borderSubtle;
    context2d.lineWidth = 1;
    context2d.font = '12px ui-monospace, monospace';
    context2d.fillStyle = themeColors.textMuted;

    const dbLevels = [-120, -90, -60, -30];
    for (const dbTick of dbLevels) {
      const posY = dbToY(dbTick, height);
      context2d.beginPath();
      context2d.moveTo(0, posY);
      context2d.lineTo(width, posY);
      context2d.stroke();
      context2d.fillText(`${dbTick} dBFS`, 8, Math.max(14, posY - 4));
    }

    const centerX = width / 2;
    context2d.strokeStyle = themeColors.txHighlight;
    context2d.beginPath();
    context2d.moveTo(centerX, 0);
    context2d.lineTo(centerX, height - 20);
    context2d.stroke();

    const bins = $spectrumDbfs;
    if (bins.length > 1) {
      context2d.strokeStyle = themeColors.accentPrimary;
      context2d.lineWidth = 2;
      context2d.beginPath();
      for (let idx = 0; idx < bins.length; idx += 1) {
        const posX = (idx / (bins.length - 1)) * width;
        const posY = dbToY(bins[idx], height);
        if (idx === 0) {
          context2d.moveTo(posX, posY);
        } else {
          context2d.lineTo(posX, posY);
        }
      }
      context2d.stroke();

      const labelCandidates: LabelCandidate[] = $spectrumPeaks.map((peak) => {
        const ratio = peak.index / Math.max(1, bins.length - 1);
        return {
          id: `peak_${peak.index}`,
          text: `${peak.label} (${peak.power_dbfs.toFixed(0)})`,
          anchorX: ratio * width,
          anchorY: dbToY(peak.power_dbfs, height),
          boxWidth: 140,
          boxHeight: 16,
        };
      });
      const placed = computeNonOverlappingLabels(labelCandidates, width, height - 22, 4);
      context2d.fillStyle = themeColors.textPrimary;
      for (const marker of placed) {
        context2d.beginPath();
        context2d.arc(marker.anchorX, marker.anchorY, 3, 0, Math.PI * 2);
        context2d.fill();
        context2d.fillText(marker.text, Math.max(4, marker.x - 65), marker.y);
      }
    } else {
      context2d.fillStyle = themeColors.textMuted;
      context2d.fillText('Awaiting live FFT stream from our-daemon (/ws/stream)...', 16, height / 2);
    }

    const startHz = $daemonStatus.center_hz - $daemonStatus.sample_rate_hz / 2;
    const endHz = $daemonStatus.center_hz + $daemonStatus.sample_rate_hz / 2;
    context2d.fillStyle = themeColors.textPrimary;
    context2d.fillText(formatFrequencyHz(startHz), 8, height - 6);
    context2d.fillText(formatFrequencyHz($daemonStatus.center_hz), width / 2 - 42, height - 6);
    context2d.fillText(formatFrequencyHz(endHz), width - 110, height - 6);
  }

  function renderWaterfall(): void {
    if (!waterfallCanvas) {
      return;
    }
    const context2d = waterfallCanvas.getContext('2d');
    if (!context2d) {
      return;
    }
    const themeColors = getCanvasThemeColors($activeTheme);
    const width = waterfallCanvas.width;
    const height = waterfallCanvas.height;
    context2d.fillStyle = themeColors.bgPrimary;
    context2d.fillRect(0, 0, width, height);

    const rows = $waterfallHistory;
    if (rows.length === 0) {
      context2d.fillStyle = themeColors.textMuted;
      context2d.font = '12px ui-sans-serif, sans-serif';
      context2d.fillText('Waterfall ready: signal history renders here as frames arrive.', 16, height / 2);
      return;
    }
    const rowHeight = Math.max(2, Math.floor(height / Math.max(24, rows.length)));
    const imageData = context2d.createImageData(width, height);
    const pixels = imageData.data;

    for (let rowIdx = 0; rowIdx < rows.length; rowIdx += 1) {
      const spectrumRow = rows[rowIdx];
      const yStart = rowIdx * rowHeight;
      if (yStart >= height || spectrumRow.length === 0) {
        break;
      }
      for (let colX = 0; colX < width; colX += 1) {
        const binIdx = Math.min(
          spectrumRow.length - 1,
          Math.floor((colX / width) * spectrumRow.length),
        );
        const norm = Math.max(0, Math.min(1, (spectrumRow[binIdx] - -120) / 90));
        const [red, green, blue] = samplePaletteRgb($activePalette, norm);
        for (let lineOffset = 0; lineOffset < rowHeight && yStart + lineOffset < height; lineOffset += 1) {
          const pixelBase = ((yStart + lineOffset) * width + colX) * 4;
          pixels[pixelBase] = red;
          pixels[pixelBase + 1] = green;
          pixels[pixelBase + 2] = blue;
          pixels[pixelBase + 3] = 255;
        }
      }
    }
    context2d.putImageData(imageData, 0, 0);
  }

  function handleCanvasTuneClick(event: MouseEvent): void {
    const targetCanvas = event.currentTarget as HTMLCanvasElement;
    const rect = targetCanvas.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const clickRatio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    const startHz = $daemonStatus.center_hz - $daemonStatus.sample_rate_hz / 2;
    const nextFreqHz = startHz + clickRatio * $daemonStatus.sample_rate_hz;
    void tuneRadio(nextFreqHz);
  }

  $: if ($spectrumDbfs || $activeTheme || $daemonStatus.center_hz) {
    renderSpectrum();
  }

  $: if ($waterfallHistory || $activePalette || $activeTheme) {
    if (!reducedMotion || $waterfallHistory.length <= 1 || $waterfallHistory.length % 2 === 0) {
      renderWaterfall();
    }
  }

  onMount(() => {
    if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
      reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    }
    renderSpectrum();
    renderWaterfall();
  });
</script>

<div class="stack" data-testid="explore.scope_container">
  {#if showControls}
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Spectrum Scope &amp; Waterfall (Click to Tune)</strong>
      <span class="muted-text mono">
        Span: {(($daemonStatus.sample_rate_hz) / 1_000_000).toFixed(2)} MHz
      </span>
    </div>
  {/if}

  <canvas
    bind:this={spectrumCanvas}
    width={canvasLogicalWidth}
    height={spectrumLogicalHeight}
    class="spectrum-canvas"
    data-testid="explore.spectrum_canvas"
    aria-label="Live RF spectrum scope canvas; click anywhere to tune"
    title="Click any point on the spectrum to tune"
    on:click={handleCanvasTuneClick}
  ></canvas>

  <canvas
    bind:this={waterfallCanvas}
    width={canvasLogicalWidth}
    height={waterfallLogicalHeight}
    class="spectrum-canvas"
    data-testid="explore.waterfall_canvas"
    aria-label="Scrolling RF waterfall display; click anywhere to tune"
    title="Click waterfall column to center frequency"
    on:click={handleCanvasTuneClick}
  ></canvas>
</div>
