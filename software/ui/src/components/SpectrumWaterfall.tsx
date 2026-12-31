import React, { useEffect, useRef } from 'react';
import * as stylex from '@stylexjs/stylex';
import { computeNonOverlappingLabels, type LabelCandidate } from '../lib/geometry';
import { useObservable } from '../lib/observable';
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
import { ourLayout } from '../lib/tokens.stylex';
import {
  CANVAS_FONT_MONO,
  CANVAS_FONT_SANS,
  getCanvasThemeColors,
  samplePaletteRgb,
} from '../lib/theme';
import { ourStyles } from '../styles';

const waterfallStyles = stylex.create({
  canvas: {
    width: '100%',
    height: 'auto',
    display: 'block',
    borderRadius: ourLayout.radiusSmall,
    cursor: 'crosshair',
    touchAction: 'pan-y',
  },
});

function dbToY(dbVal: number, plotHeight: number): number {
  const clamped = Math.max(-130, Math.min(-10, dbVal));
  const dbSpan = 120;
  const dbFromFloor = clamped + 130;
  const norm = dbFromFloor / dbSpan;
  const usableHeight = plotHeight - 44;
  return plotHeight - 24 - norm * usableHeight;
}

export function SpectrumWaterfall({
  showControls = true,
  compact = false,
}: {
  showControls?: boolean;
  compact?: boolean;
}): React.ReactElement {
  const spectrumCanvasRef = useRef<HTMLCanvasElement | null>(null);
  const waterfallCanvasRef = useRef<HTMLCanvasElement | null>(null);

  const status = useObservable(daemonStatus);
  const bins = useObservable(spectrumDbfs);
  const peaks = useObservable(spectrumPeaks);
  const rows = useObservable(waterfallHistory);
  const theme = useObservable(activeTheme);
  const palette = useObservable(activePalette);
  const peakHold = useObservable(peakHoldEnabled);
  const stepHz = useObservable(tuningStepHz);

  const hoverRef = useRef<{ x: number | null; freqHz: number | null; dbfs: number | null }>({
    x: null,
    freqHz: null,
    dbfs: null,
  });
  const peakHoldRef = useRef<{ bins: number[]; centerHz: number }>({ bins: [], centerHz: 0 });
  const wfCacheRef = useRef<{ palette: string; theme: string; rowCount: number }>({
    palette: '',
    theme: '',
    rowCount: 0,
  });
  const panRef = useRef<{
    dragging: boolean;
    lastX: number;
    distancePx: number;
    suppressNextClick: boolean;
  }>({ dragging: false, lastX: 0, distancePx: 0, suppressNextClick: false });

  const canvasLogicalWidth = compact ? 540 : 760;
  const spectrumLogicalHeight = compact ? 156 : 208;
  const waterfallLogicalHeight = compact ? 132 : 180;

  if (!peakHold) {
    peakHoldRef.current = { bins: [], centerHz: 0 };
  } else if (bins.length > 0) {
    const prev = peakHoldRef.current;
    const spanThreshold = Math.max(10_000, status.sample_rate_hz * 0.25);
    if (prev.bins.length !== bins.length || Math.abs(status.center_hz - prev.centerHz) > spanThreshold) {
      peakHoldRef.current = { bins: [...bins], centerHz: status.center_hz };
    } else {
      peakHoldRef.current = {
        bins: prev.bins.map((val, idx) => Math.max(val, bins[idx])),
        centerHz: prev.centerHz,
      };
    }
  }

  const drawSpectrum = (): void => {
    const canvas = spectrumCanvasRef.current;
    if (!canvas) {
      return;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) {
      return;
    }
    const colors = getCanvasThemeColors(theme);
    const width = canvas.width;
    const height = canvas.height;

    ctx.fillStyle = colors.bgPrimary;
    ctx.fillRect(0, 0, width, height);

    ctx.strokeStyle = colors.borderSubtle;
    ctx.lineWidth = 1;
    ctx.font = CANVAS_FONT_MONO;
    ctx.fillStyle = colors.textMuted;

    for (const dbTick of [-120, -90, -60, -30]) {
      const posY = dbToY(dbTick, height);
      ctx.beginPath();
      ctx.moveTo(0, posY);
      ctx.lineTo(width, posY);
      ctx.stroke();
      ctx.fillText(`${dbTick} dBFS`, 8, Math.max(14, posY - 4));
    }

    const centerX = width / 2;
    const bwHz = Math.max(1000, status.bandwidth_hz || 200_000);
    const srHz = Math.max(8000, status.sample_rate_hz || 2_400_000);
    const passbandPx = Math.max(6, Math.min(width * 0.9, (bwHz / srHz) * width));

    ctx.save();
    ctx.globalAlpha = 0.14;
    ctx.fillStyle = colors.txHighlight;
    ctx.fillRect(centerX - passbandPx / 2, 0, passbandPx, height - 20);
    ctx.restore();

    ctx.strokeStyle = colors.txHighlight;
    ctx.beginPath();
    ctx.moveTo(centerX, 0);
    ctx.lineTo(centerX, height - 20);
    ctx.stroke();

    if (bins.length > 1) {
      ctx.strokeStyle = colors.accentPrimary;
      ctx.lineWidth = 2;
      ctx.beginPath();
      for (let idx = 0; idx < bins.length; idx += 1) {
        const posX = (idx / (bins.length - 1)) * width;
        const posY = dbToY(bins[idx], height);
        if (idx === 0) {
          ctx.moveTo(posX, posY);
        } else {
          ctx.lineTo(posX, posY);
        }
      }
      ctx.stroke();

      if (peakHold && peakHoldRef.current.bins.length === bins.length) {
        ctx.save();
        ctx.strokeStyle = colors.txHighlight;
        ctx.lineWidth = 1.5;
        ctx.setLineDash([5, 4]);
        ctx.beginPath();
        for (let idx = 0; idx < peakHoldRef.current.bins.length; idx += 1) {
          const posX = (idx / (peakHoldRef.current.bins.length - 1)) * width;
          const posY = dbToY(peakHoldRef.current.bins[idx], height);
          if (idx === 0) {
            ctx.moveTo(posX, posY);
          } else {
            ctx.lineTo(posX, posY);
          }
        }
        ctx.stroke();
        ctx.restore();
      }

      const candidates: LabelCandidate[] = peaks.slice(0, compact ? 4 : 6).map((peak) => {
        const ratio = peak.index / Math.max(1, bins.length - 1);
        const labelText = `${peak.label} (${peak.power_dbfs.toFixed(0)})`;
        const measuredW = Math.ceil(ctx.measureText(labelText).width) + 12;
        return {
          id: `peak_${peak.index}`,
          text: labelText,
          anchorX: ratio * width,
          anchorY: Math.max(28, dbToY(peak.power_dbfs, height)),
          boxWidth: measuredW,
          boxHeight: 18,
        };
      });
      const placed = computeNonOverlappingLabels(candidates, width, height - 24, 8);
      for (const marker of placed) {
        const srcPeak = peaks.find((p) => `peak_${p.index}` === marker.id);
        const peakY = dbToY(srcPeak?.power_dbfs ?? -80, height);
        const boxW = Math.ceil(ctx.measureText(marker.text).width) + 8;
        const drawLeft = Math.max(4, Math.min(width - boxW - 4, marker.x - boxW / 2));

        ctx.fillStyle = colors.accentPrimary;
        ctx.beginPath();
        ctx.arc(marker.anchorX, peakY, 3, 0, Math.PI * 2);
        ctx.fill();

        if (Math.abs(marker.y - peakY) > 10) {
          ctx.save();
          ctx.strokeStyle = colors.borderSubtle;
          ctx.lineWidth = 1;
          ctx.beginPath();
          ctx.moveTo(marker.anchorX, peakY);
          ctx.lineTo(drawLeft + boxW / 2, marker.y - 2);
          ctx.stroke();
          ctx.restore();
        }

        ctx.fillStyle = colors.bgSecondary;
        ctx.fillRect(drawLeft, marker.y - 14, boxW, 16);
        ctx.fillStyle = colors.textPrimary;
        ctx.fillText(marker.text, drawLeft + 4, marker.y - 2);
      }
    } else {
      ctx.fillStyle = colors.textMuted;
      ctx.fillText('Awaiting live FFT stream from our-daemon (/ws/stream)...', 16, height / 2);
    }

    const hover = hoverRef.current;
    if (hover.x !== null && hover.freqHz !== null) {
      ctx.save();
      ctx.strokeStyle = colors.textMuted;
      ctx.setLineDash([4, 4]);
      ctx.beginPath();
      ctx.moveTo(hover.x, 0);
      ctx.lineTo(hover.x, height - 20);
      ctx.stroke();
      ctx.restore();
      const cursorText =
        hover.dbfs !== null
          ? `${formatFrequencyHz(hover.freqHz)} | ${hover.dbfs.toFixed(1)} dBFS`
          : formatFrequencyHz(hover.freqHz);
      ctx.fillStyle = colors.textPrimary;
      ctx.fillText(cursorText, Math.min(width - 210, Math.max(8, hover.x + 6)), 16);
    }

    const startHz = status.center_hz - status.sample_rate_hz / 2;
    const endHz = status.center_hz + status.sample_rate_hz / 2;
    ctx.fillStyle = colors.textPrimary;
    ctx.fillText(formatFrequencyHz(startHz), 8, height - 6);
    ctx.fillText(formatFrequencyHz(status.center_hz), width / 2 - 42, height - 6);
    ctx.fillText(formatFrequencyHz(endHz), width - 104, height - 6);
  };

  const paintWaterfallRow = (
    ctx: CanvasRenderingContext2D,
    rowBins: number[],
    width: number,
    yStart: number,
    rowHeight: number,
  ): void => {
    const img = ctx.createImageData(width, rowHeight);
    const pixels = img.data;
    for (let colX = 0; colX < width; colX += 1) {
      const binIdx = Math.min(rowBins.length - 1, Math.floor((colX / width) * rowBins.length));
      const norm = Math.max(0, Math.min(1, (rowBins[binIdx] - -120) / 90));
      const [red, green, blue] = samplePaletteRgb(palette, norm);
      for (let dy = 0; dy < rowHeight; dy += 1) {
        const pIdx = (dy * width + colX) * 4;
        pixels[pIdx] = red;
        pixels[pIdx + 1] = green;
        pixels[pIdx + 2] = blue;
        pixels[pIdx + 3] = 255;
      }
    }
    ctx.putImageData(img, 0, yStart);
  };

  const drawWaterfall = (): void => {
    const canvas = waterfallCanvasRef.current;
    if (!canvas) {
      return;
    }
    const ctx = canvas.getContext('2d');
    if (!ctx) {
      return;
    }
    const colors = getCanvasThemeColors(theme);
    const width = canvas.width;
    const height = canvas.height;
    if (rows.length === 0) {
      ctx.fillStyle = colors.bgPrimary;
      ctx.fillRect(0, 0, width, height);
      ctx.fillStyle = colors.textMuted;
      ctx.font = CANVAS_FONT_SANS;
      ctx.fillText('Waterfall ready: signal history renders here as frames arrive.', 16, height / 2);
      wfCacheRef.current = { palette, theme, rowCount: 0 };
      return;
    }
    const rowHeight = 2;
    const cache = wfCacheRef.current;
    const canScrollIncremental =
      cache.palette === palette &&
      cache.theme === theme &&
      cache.rowCount > 0 &&
      rows.length >= cache.rowCount &&
      rows[0].length > 0;
    if (canScrollIncremental) {
      ctx.drawImage(canvas, 0, 0, width, height - rowHeight, 0, rowHeight, width, height - rowHeight);
      paintWaterfallRow(ctx, rows[0], width, 0, rowHeight);
      wfCacheRef.current.rowCount = rows.length;
      return;
    }
    ctx.fillStyle = colors.bgPrimary;
    ctx.fillRect(0, 0, width, height);
    for (let rowIdx = 0; rowIdx < rows.length; rowIdx += 1) {
      const yStart = rowIdx * rowHeight;
      if (yStart + rowHeight > height || rows[rowIdx].length === 0) {
        break;
      }
      paintWaterfallRow(ctx, rows[rowIdx], width, yStart, rowHeight);
    }
    wfCacheRef.current = { palette, theme, rowCount: rows.length };
  };

  useEffect(() => {
    const rafId = window.requestAnimationFrame(() => {
      drawSpectrum();
      drawWaterfall();
    });
    return () => window.cancelAnimationFrame(rafId);
  });

  const handleCanvasClick = (event: React.MouseEvent<HTMLCanvasElement>): void => {
    if (panRef.current.suppressNextClick) {
      panRef.current.suppressNextClick = false;
      return;
    }
    const rect = event.currentTarget.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    const startHz = status.center_hz - status.sample_rate_hz / 2;
    void tuneRadio(startHz + ratio * status.sample_rate_hz);
  };

  const handlePointerDown = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    if (event.pointerType === 'touch' || event.button === 1) {
      panRef.current = {
        dragging: true,
        lastX: event.clientX,
        distancePx: 0,
        suppressNextClick: false,
      };
    }
  };

  const handlePointerMove = (event: React.PointerEvent<HTMLCanvasElement>): void => {
    const pan = panRef.current;
    if (!pan.dragging) {
      return;
    }
    const deltaX = event.clientX - pan.lastX;
    pan.distancePx += Math.abs(deltaX);
    if (Math.abs(deltaX) >= 18) {
      const dir = deltaX > 0 ? -1 : 1;
      pan.lastX = event.clientX;
      void tuneRadio(status.center_hz + dir * stepHz);
    }
  };

  const handlePointerUp = (): void => {
    if (panRef.current.dragging && panRef.current.distancePx >= 18) {
      panRef.current.suppressNextClick = true;
    }
    panRef.current.dragging = false;
  };

  const handleMouseMove = (event: React.MouseEvent<HTMLCanvasElement>): void => {
    const canvas = event.currentTarget;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const ratio = Math.max(0, Math.min(1, (event.clientX - rect.left) / rect.width));
    const startHz = status.center_hz - status.sample_rate_hz / 2;
    const freqHz = startHz + ratio * status.sample_rate_hz;
    const dbfs = bins.length > 0 ? bins[Math.min(bins.length - 1, Math.floor(ratio * bins.length))] : null;
    hoverRef.current = { x: ratio * canvas.width, freqHz, dbfs };
    drawSpectrum();
  };

  const handleMouseLeave = (): void => {
    hoverRef.current = { x: null, freqHz: null, dbfs: null };
    drawSpectrum();
  };

  const handleWheel = (event: React.WheelEvent<HTMLCanvasElement>): void => {
    event.preventDefault();
    const dir = event.deltaY < 0 ? 1 : -1;
    void tuneRadio(status.center_hz + dir * stepHz);
  };

  const handleKeyDown = (event: React.KeyboardEvent<HTMLCanvasElement>): void => {
    if (event.key === 'ArrowRight' || event.key === 'ArrowUp') {
      event.preventDefault();
      void tuneRadio(status.center_hz + stepHz);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') {
      event.preventDefault();
      void tuneRadio(status.center_hz - stepHz);
    }
  };

  return (
    <div {...stylex.props(ourStyles.stack)} data-testid="explore.scope_container">
      {showControls ? (
        <div {...stylex.props(ourStyles.rowBetween)}>
          <strong>Spectrum Scope &amp; Waterfall (Click, Wheel, or Arrows to Tune)</strong>
          <span {...stylex.props(ourStyles.muted, ourStyles.mono)}>
            Span: {(status.sample_rate_hz / 1_000_000).toFixed(2)} MHz | BW:{' '}
            {(status.bandwidth_hz / 1_000).toFixed(1)} kHz
          </span>
        </div>
      ) : null}

      <canvas
        ref={spectrumCanvasRef}
        width={canvasLogicalWidth}
        height={spectrumLogicalHeight}
        tabIndex={0}
        {...stylex.props(waterfallStyles.canvas)}
        data-testid="explore.spectrum_canvas"
        aria-label="Live RF spectrum scope canvas; click, wheel, or use arrow keys to tune"
        title={TOOLTIPS.waterfallCanvas}
        onClick={handleCanvasClick}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
        onMouseMove={handleMouseMove}
        onMouseLeave={handleMouseLeave}
        onWheel={handleWheel}
        onKeyDown={handleKeyDown}
      />

      <canvas
        ref={waterfallCanvasRef}
        width={canvasLogicalWidth}
        height={waterfallLogicalHeight}
        tabIndex={0}
        {...stylex.props(waterfallStyles.canvas)}
        data-testid="explore.waterfall_canvas"
        aria-label="Scrolling RF waterfall display; click, wheel, or arrow keys to tune"
        title={TOOLTIPS.waterfallCanvas}
        onClick={handleCanvasClick}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerUp}
        onMouseMove={handleMouseMove}
        onMouseLeave={handleMouseLeave}
        onWheel={handleWheel}
        onKeyDown={handleKeyDown}
      />
    </div>
  );
}
