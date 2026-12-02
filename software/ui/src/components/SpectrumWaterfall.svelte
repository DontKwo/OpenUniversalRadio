<script lang="ts">
  import { onMount } from 'svelte';
  import { computeNonOverlappingLabels, type LabelCandidate } from '../lib/geometry';
  import {
    activePalette,
    activeTheme,
    daemonStatus,
    peakHoldEnabled,
    spectrumDbfs,
    spectrumPeaks,
    tuneRadio,
    tuningStepHz,
    waterfallHistory,
  } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import { CANVAS_FONT_MONO, CANVAS_FONT_SANS, getCanvasThemeColors, samplePaletteRgb } from '../lib/theme';

  export let showControls = true;

  let spectrumCanvas: HTMLCanvasElement | null = null;
  let waterfallCanvas: HTMLCanvasElement | null = null;
  let reducedMotion = false;
  let hoverFreqHz: number | null = null;
  let hoverDbfs: number | null = null;
  let hoverX: number | null = null;
  let lastPalette = '';
  let lastTheme = '';
  let lastRowCount = 0;
  let peakHoldBins: number[] = [];
  let peakCenterHz = 0;
  let draggingPan = false;
  let panLastX = 0;
  let panDistancePx = 0;
  let suppressNextClick = false;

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
    context2d.font = CANVAS_FONT_MONO;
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
    const bwHz = Math.max(1000, $daemonStatus.bandwidth_hz || 200_000);
    const srHz = Math.max(8000, $daemonStatus.sample_rate_hz || 2_400_000);
    const passbandWidthPx = Math.max(6, Math.min(width * 0.9, (bwHz / srHz) * width));

    context2d.save();
    context2d.globalAlpha = 0.14;
    context2d.fillStyle = themeColors.txHighlight;
    context2d.fillRect(centerX - passbandWidthPx / 2, 0, passbandWidthPx, height - 20);
    context2d.restore();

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

      if ($peakHoldEnabled && peakHoldBins.length === bins.length) {
        context2d.save();
        context2d.strokeStyle = themeColors.txHighlight;
        context2d.lineWidth = 1.5;
        context2d.setLineDash([5, 4]);
        context2d.beginPath();
        for (let idx = 0; idx < peakHoldBins.length; idx += 1) {
          const posX = (idx / (peakHoldBins.length - 1)) * width;
          const posY = dbToY(peakHoldBins[idx], height);
          if (idx === 0) {
            context2d.moveTo(posX, posY);
          } else {
            context2d.lineTo(posX, posY);
          }
        }
        context2d.stroke();
        context2d.restore();
      }

      const labelCandidates: LabelCandidate[] = $spectrumPeaks.map((peak) => {
        const ratio = peak.index / Math.max(1, bins.length - 1);
        return {
          id: `peak_${peak.index}`,
          text: `${peak.label} (${peak.power_dbfs.toFixed(0)})`,
          anchorX: ratio * width,
          anchorY: Math.max(18, dbToY(peak.power_dbfs, height) - 10),
          boxWidth: 150,
          boxHeight: 16,
        };
      });
      const placed = computeNonOverlappingLabels(labelCandidates, width, height - 24, 6);
      context2d.fillStyle = themeColors.textPrimary;
      for (const marker of placed) {
        const drawX = Math.max(4, Math.min(width - 148, marker.x - 70));
        context2d.beginPath();
        context2d.arc(marker.anchorX, dbToY($spectrumPeaks.find((p) => `peak_${p.index}` === marker.id)?.power_dbfs ?? -80, height), 3, 0, Math.PI * 2);
        context2d.fill();
        context2d.fillText(marker.text, drawX, Math.max(14, marker.y));
      }
    } else {
      context2d.fillStyle = themeColors.textMuted;
      context2d.fillText('Awaiting live FFT stream from our-daemon (/ws/stream)...', 16, height / 2);
    }

    if (hoverX !== null && hoverFreqHz !== null) {
      context2d.save();
      context2d.strokeStyle = themeColors.textMuted;
      context2d.setLineDash([4, 4]);
      context2d.beginPath();
      context2d.moveTo(hoverX, 0);
      context2d.lineTo(hoverX, height - 20);
      context2d.stroke();
      context2d.restore();
      const cursorText = hoverDbfs !== null
        ? `${formatFrequencyHz(hoverFreqHz)} | ${hoverDbfs.toFixed(1)} dBFS`
        : formatFrequencyHz(hoverFreqHz);
      context2d.fillStyle = themeColors.textPrimary;
      context2d.fillText(cursorText, Math.min(width - 210, Math.max(8, hoverX + 6)), 16);
    }

    const startHz = $daemonStatus.center_hz - $daemonStatus.sample_rate_hz / 2;
    const endHz = $daemonStatus.center_hz + $daemonStatus.sample_rate_hz / 2;
    context2d.fillStyle = themeColors.textPrimary;
    context2d.fillText(formatFrequencyHz(startHz), 8, height - 6);
    context2d.fillText(formatFrequencyHz($daemonStatus.center_hz), width / 2 - 42, height - 6);
    context2d.fillText(formatFrequencyHz(endHz), width - 110, height - 6);
  }

  function paintWaterfallRow(
    context2d: CanvasRenderingContext2D,
    spectrumRow: number[],
    width: number,
    yStart: number,
    rowHeight: number,
  ): void {
    const img = context2d.createImageData(width, rowHeight);
    const pixels = img.data;
    for (let colX = 0; colX < width; colX += 1) {
      const binIdx = Math.min(
        spectrumRow.length - 1,
        Math.floor((colX / width) * spectrumRow.length),
      );
      const norm = Math.max(0, Math.min(1, (spectrumRow[binIdx] - -120) / 90));
      const [red, green, blue] = samplePaletteRgb($activePalette, norm);
      for (let dy = 0; dy < rowHeight; dy += 1) {
        const pIdx = (dy * width + colX) * 4;
        pixels[pIdx] = red;
        pixels[pIdx + 1] = green;
        pixels[pIdx + 2] = blue;
        pixels[pIdx + 3] = 255;
      }
    }
    context2d.putImageData(img, 0, yStart);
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
    const rows = $waterfallHistory;
    if (rows.length === 0) {
      context2d.fillStyle = themeColors.bgPrimary;
      context2d.fillRect(0, 0, width, height);
      context2d.fillStyle = themeColors.textMuted;
      context2d.font = CANVAS_FONT_SANS;
      context2d.fillText('Waterfall ready: signal history renders here as frames arrive.', 16, height / 2);
      lastRowCount = 0;
      return;
    }

    const rowHeight = 2;
    const canScrollIncremental =
      lastPalette === $activePalette &&
      lastTheme === $activeTheme &&
      lastRowCount > 0 &&
      rows.length >= lastRowCount &&
      rows[0].length > 0;

    if (canScrollIncremental) {
      context2d.drawImage(
        waterfallCanvas,
        0,
        0,
        width,
        height - rowHeight,
        0,
        rowHeight,
        width,
        height - rowHeight,
      );
      paintWaterfallRow(context2d, rows[0], width, 0, rowHeight);
      lastRowCount = rows.length;
      return;
    }

    context2d.fillStyle = themeColors.bgPrimary;
    context2d.fillRect(0, 0, width, height);
    for (let rowIdx = 0; rowIdx < rows.length; rowIdx += 1) {
      const yStart = rowIdx * rowHeight;
      if (yStart + rowHeight > height || rows[rowIdx].length === 0) {
        break;
      }
      paintWaterfallRow(context2d, rows[rowIdx], width, yStart, rowHeight);
    }
    lastPalette = $activePalette;
    lastTheme = $activeTheme;
    lastRowCount = rows.length;
  }

  function handleCanvasTuneClick(event: MouseEvent): void {
    if (suppressNextClick) {
      suppressNextClick = false;
      return;
    }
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

  function handleCanvasPointerDown(event: PointerEvent): void {
    if (event.pointerType === 'touch' || event.button === 1) {
      draggingPan = true;
      panLastX = event.clientX;
      panDistancePx = 0;
    }
  }

  function handleCanvasPointerMove(event: PointerEvent): void {
    if (!draggingPan) {
      return;
    }
    const deltaX = event.clientX - panLastX;
    panDistancePx += Math.abs(deltaX);
    if (Math.abs(deltaX) >= 18) {
      const steps = deltaX > 0 ? -1 : 1;
      panLastX = event.clientX;
      void tuneRadio($daemonStatus.center_hz + steps * $tuningStepHz);
    }
  }

  function handleCanvasPointerUp(): void {
    if (draggingPan && panDistancePx >= 18) {
      suppressNextClick = true;
    }
    draggingPan = false;
  }

  function handleCanvasMove(event: MouseEvent): void {
    const targetCanvas = event.currentTarget as HTMLCanvasElement;
    const rect = targetCanvas.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    hoverX = ratio * targetCanvas.width;
    const startHz = $daemonStatus.center_hz - $daemonStatus.sample_rate_hz / 2;
    hoverFreqHz = startHz + ratio * $daemonStatus.sample_rate_hz;
    const bins = $spectrumDbfs;
    if (bins.length > 0) {
      const binIdx = Math.min(bins.length - 1, Math.floor(ratio * bins.length));
      hoverDbfs = bins[binIdx];
    } else {
      hoverDbfs = null;
    }
    renderSpectrum();
  }

  function handleCanvasLeave(): void {
    hoverX = null;
    hoverFreqHz = null;
    hoverDbfs = null;
    renderSpectrum();
  }

  function handleCanvasWheel(event: WheelEvent): void {
    event.preventDefault();
    const dir = event.deltaY < 0 ? 1 : -1;
    void tuneRadio($daemonStatus.center_hz + dir * $tuningStepHz);
  }

  function handleCanvasKeyDown(event: KeyboardEvent): void {
    if (event.key === 'ArrowRight' || event.key === 'ArrowUp') {
      event.preventDefault();
      void tuneRadio($daemonStatus.center_hz + $tuningStepHz);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') {
      event.preventDefault();
      void tuneRadio($daemonStatus.center_hz - $tuningStepHz);
    }
  }

  $: {
    if (!$peakHoldEnabled) {
      peakHoldBins = [];
      peakCenterHz = 0;
    } else if ($spectrumDbfs.length > 0) {
      if (
        peakHoldBins.length !== $spectrumDbfs.length ||
        Math.abs($daemonStatus.center_hz - peakCenterHz) > Math.max(10_000, $daemonStatus.sample_rate_hz * 0.25)
      ) {
        peakHoldBins = [...$spectrumDbfs];
        peakCenterHz = $daemonStatus.center_hz;
      } else {
        peakHoldBins = peakHoldBins.map((prev, idx) => Math.max(prev, $spectrumDbfs[idx]));
      }
    }
  }

  $: if ($spectrumDbfs || $activeTheme || $daemonStatus.center_hz || $daemonStatus.bandwidth_hz || $peakHoldEnabled) {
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
      <strong>Spectrum Scope &amp; Waterfall (Click, Wheel, or Arrows to Tune)</strong>
      <span class="muted-text mono">
        Span: {(($daemonStatus.sample_rate_hz) / 1_000_000).toFixed(2)} MHz | BW: {(($daemonStatus.bandwidth_hz) / 1_000).toFixed(1)} kHz
      </span>
    </div>
  {/if}

  <canvas
    bind:this={spectrumCanvas}
    width={canvasLogicalWidth}
    height={spectrumLogicalHeight}
    tabindex="0"
    class="spectrum-canvas"
    data-testid="explore.spectrum_canvas"
    aria-label="Live RF spectrum scope canvas; click, wheel, or use arrow keys to tune"
    title={TOOLTIPS.waterfallCanvas}
    on:click={handleCanvasTuneClick}
    on:pointerdown={handleCanvasPointerDown}
    on:pointermove={handleCanvasPointerMove}
    on:pointerup={handleCanvasPointerUp}
    on:pointercancel={handleCanvasPointerUp}
    on:mousemove={handleCanvasMove}
    on:mouseleave={handleCanvasLeave}
    on:wheel={handleCanvasWheel}
    on:keydown={handleCanvasKeyDown}
  ></canvas>

  <canvas
    bind:this={waterfallCanvas}
    width={canvasLogicalWidth}
    height={waterfallLogicalHeight}
    tabindex="0"
    class="spectrum-canvas"
    data-testid="explore.waterfall_canvas"
    aria-label="Scrolling RF waterfall display; click, wheel, or arrow keys to tune"
    title={TOOLTIPS.waterfallCanvas}
    on:click={handleCanvasTuneClick}
    on:pointerdown={handleCanvasPointerDown}
    on:pointermove={handleCanvasPointerMove}
    on:pointerup={handleCanvasPointerUp}
    on:pointercancel={handleCanvasPointerUp}
    on:mousemove={handleCanvasMove}
    on:mouseleave={handleCanvasLeave}
    on:wheel={handleCanvasWheel}
    on:keydown={handleCanvasKeyDown}
  ></canvas>
</div>
