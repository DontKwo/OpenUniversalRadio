import { formatFrequencyHz } from './strings';
import type { SpectrumPeak } from './types';

export interface LabelCandidate {
  id: string;
  text: string;
  anchorX: number;
  anchorY: number;
  boxWidth: number;
  boxHeight: number;
}

export interface PlacedLabel {
  id: string;
  text: string;
  x: number;
  y: number;
  anchorX: number;
  anchorY: number;
}

interface BoundingBox {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

function boxesOverlap(boxA: BoundingBox, boxB: BoundingBox, padding: number): boolean {
  const horizSeparated = boxA.right + padding < boxB.left || boxA.left - padding > boxB.right;
  const vertSeparated = boxA.bottom + padding < boxB.top || boxA.top - padding > boxB.bottom;
  return !(horizSeparated || vertSeparated);
}

export function computeNonOverlappingLabels(
  candidates: LabelCandidate[],
  boundsWidth: number,
  boundsHeight: number,
  padding: number = 4,
): PlacedLabel[] {
  const placedBoxes: BoundingBox[] = [];
  const placedLabels: PlacedLabel[] = [];
  const offsets: Array<[number, number]> = [
    [0, -10],
    [0, 16],
    [12, -10],
    [-12, -10],
    [0, -24],
    [0, 28],
  ];

  const leftMarginMinX = boundsWidth >= 260 ? 96 : padding;
  for (const candidate of candidates.slice(0, 24)) {
    for (const [offsetX, offsetY] of offsets) {
      const halfBoxW = candidate.boxWidth / 2;
      const minX = leftMarginMinX + halfBoxW;
      const maxX = boundsWidth - padding - halfBoxW;
      const textX = Math.max(minX, Math.min(maxX, candidate.anchorX + offsetX));
      const minY = Math.max(24, padding + candidate.boxHeight);
      const maxY = boundsHeight - padding;
      const textY = Math.max(minY, Math.min(maxY, candidate.anchorY + offsetY));
      const box: BoundingBox = {
        left: textX - halfBoxW,
        top: textY - candidate.boxHeight,
        right: textX + halfBoxW,
        bottom: textY,
      };
      const hasCollision = placedBoxes.some((existing) => boxesOverlap(box, existing, padding));
      if (!hasCollision) {
        placedBoxes.push(box);
        placedLabels.push({
          id: candidate.id,
          text: candidate.text,
          x: textX,
          y: textY,
          anchorX: candidate.anchorX,
          anchorY: candidate.anchorY,
        });
        break;
      }
    }
  }
  return placedLabels;
}

export function detectSpectrumPeaks(
  spectrumDbfs: number[],
  centerHz: number,
  sampleRateHz: number,
  maxPeaks: number = 6,
): SpectrumPeak[] {
  if (spectrumDbfs.length < 5 || sampleRateHz <= 0) {
    return [];
  }
  const sorted = [...spectrumDbfs].sort((leftVal, rightVal) => leftVal - rightVal);
  const medianFloor = sorted[Math.floor(sorted.length / 2)] ?? -110;
  const threshold = medianFloor + 18;
  const startHz = centerHz - sampleRateHz / 2;
  const stepHz = sampleRateHz / Math.max(1, spectrumDbfs.length - 1);
  const peaks: SpectrumPeak[] = [];

  for (let idx = 2; idx < spectrumDbfs.length - 2; idx += 1) {
    const binPowerDbfs = spectrumDbfs[idx];
    const isLocalPeak = binPowerDbfs >= threshold && binPowerDbfs >= spectrumDbfs[idx - 1] && binPowerDbfs > spectrumDbfs[idx + 1];
    const isWidePeak = binPowerDbfs >= spectrumDbfs[idx - 2] && binPowerDbfs >= spectrumDbfs[idx + 2];
    if (isLocalPeak && isWidePeak) {
      const freqHz = startHz + idx * stepHz;
      peaks.push({
        index: idx,
        freq_hz: freqHz,
        power_dbfs: binPowerDbfs,
        label: formatFrequencyHz(freqHz),
      });
    }
  }
  peaks.sort((peakA, peakB) => peakB.power_dbfs - peakA.power_dbfs);
  const spaced: SpectrumPeak[] = [];
  const minBinSpacing = Math.max(4, Math.floor(spectrumDbfs.length / 40));
  for (const peak of peaks) {
    if (spaced.every((kept) => Math.abs(kept.index - peak.index) >= minBinSpacing)) {
      spaced.push(peak);
      if (spaced.length >= maxPeaks) {
        break;
      }
    }
  }
  return spaced;
}
