import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { computeNonOverlappingLabels, type LabelCandidate } from '../lib/geometry';
import { useObservable } from '../lib/observable';
import { activeTheme, decodedEvents, tuneRadio } from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import { getCanvasThemeColors, UI_LAYOUT } from '../lib/theme';
import { ourStyles } from '../styles';

export function MapsView(): React.ReactElement {
  const events = useObservable(decodedEvents);
  const theme = useObservable(activeTheme);
  const colors = getCanvasThemeColors(theme);

  const [rangeKm, setRangeKm] = useState<number>(200);
  const [stationLat, setStationLat] = useState<number>(37.7749);
  const [stationLon, setStationLon] = useState<number>(-122.4194);
  const [showAdsb, setShowAdsb] = useState<boolean>(true);
  const [showAis, setShowAis] = useState<boolean>(true);
  const [showAprs, setShowAprs] = useState<boolean>(true);

  const mapSize = 520;
  const mapCenter = mapSize / 2;
  const maxRadiusPx = 220;

  const targets = events
    .filter((evt) => {
      if (typeof evt.lat !== 'number' || typeof evt.lon !== 'number') {
        return false;
      }
      if (evt.kind === 'adsb' && !showAdsb) {
        return false;
      }
      if (evt.kind === 'ais' && !showAis) {
        return false;
      }
      if (evt.kind === 'aprs' && !showAprs) {
        return false;
      }
      return true;
    })
    .map((evt) => {
      const degLatKm = 111.32;
      const degLonKm = 111.32 * Math.cos((stationLat * Math.PI) / 180);
      const dNorth = ((evt.lat as number) - stationLat) * degLatKm;
      const dEast = ((evt.lon as number) - stationLon) * degLonKm;
      const scale = maxRadiusPx / Math.max(10, rangeKm);
      return {
        id: evt.id,
        label: evt.callsign_or_id,
        freqHz: evt.freq_hz,
        posX: Math.max(18, Math.min(mapSize - 18, mapCenter + dEast * scale)),
        posY: Math.max(18, Math.min(mapSize - 18, mapCenter - dNorth * scale)),
        distanceKm: Math.hypot(dNorth, dEast),
      };
    });

  const labelCandidates: LabelCandidate[] = targets.map((t) => ({
    id: t.id,
    text: t.label,
    anchorX: t.posX,
    anchorY: t.posY,
    boxWidth: Math.max(54, t.label.length * 8),
    boxHeight: 16,
  }));
  const placedLabels = computeNonOverlappingLabels(labelCandidates, mapSize, mapSize, 4);

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Offline Range Radar Maps">
      <div {...stylex.props(ourStyles.panel, ourStyles.rowWrap)}>
        <select
          value={String(rangeKm)}
          data-testid="maps.range_select"
          aria-label="Radar range radius in kilometers"
          title={TOOLTIPS.mapsRange}
          onChange={(ev) => setRangeKm(Number(ev.target.value))}
        >
          <option value="50">50 km Range</option>
          <option value="150">150 km Range</option>
          <option value="200">200 km Range</option>
          <option value="500">500 km Range</option>
        </select>

        <input type="number" step="any" value={stationLat} data-testid="maps.lat_input" aria-label="Station latitude" title={TOOLTIPS.mapsLat} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setStationLat(Number(ev.target.value))} />
        <input type="number" step="any" value={stationLon} data-testid="maps.lon_input" aria-label="Station longitude" title={TOOLTIPS.mapsLon} onWheel={(ev) => ev.currentTarget.blur()} onChange={(ev) => setStationLon(Number(ev.target.value))} />

        <label {...stylex.props(ourStyles.rowWrap)}>
          <input type="checkbox" checked={showAdsb} data-testid="maps.layer_adsb" onChange={(ev) => setShowAdsb(ev.target.checked)} />
          <span>ADS-B</span>
        </label>
        <label {...stylex.props(ourStyles.rowWrap)}>
          <input type="checkbox" checked={showAis} data-testid="maps.layer_ais" onChange={(ev) => setShowAis(ev.target.checked)} />
          <span>AIS</span>
        </label>
        <label {...stylex.props(ourStyles.rowWrap)}>
          <input type="checkbox" checked={showAprs} data-testid="maps.layer_aprs" onChange={(ev) => setShowAprs(ev.target.checked)} />
          <span>APRS</span>
        </label>
      </div>

      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <svg
            viewBox={`0 0 ${mapSize} ${mapSize}`}
            style={{ width: '100%', maxWidth: UI_LAYOUT.radarMaxW, backgroundColor: colors.bgPrimary, borderRadius: UI_LAYOUT.radiusSmall }}
            data-testid="maps.radar_svg"
            role="img"
            aria-label="Offline azimuthal radar plot"
          >
            {[0.33, 0.66, 1].map((frac) => (
              <circle key={frac} cx={mapCenter} cy={mapCenter} r={maxRadiusPx * frac} fill="none" stroke={colors.borderSubtle} strokeDasharray="4 4" />
            ))}
            <line x1={mapCenter} y1={16} x2={mapCenter} y2={mapSize - 16} stroke={colors.borderSubtle} />
            <line x1={16} y1={mapCenter} x2={mapSize - 16} y2={mapCenter} stroke={colors.borderSubtle} />
            {targets.map((target) => (
              <circle key={target.id} cx={target.posX} cy={target.posY} r={4} fill={colors.accentPrimary} />
            ))}
            {placedLabels.map((lbl) => (
              <text key={lbl.id} x={lbl.x} y={lbl.y} fill={colors.textPrimary} fontSize="12" textAnchor="middle">
                {lbl.text}
              </text>
            ))}
          </svg>
        </div>

        <div {...stylex.props(ourStyles.panel)} data-testid="maps.target_list">
          <strong>Plotted Targets ({targets.length})</strong>
          {targets.map((target) => (
            <div key={target.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
              <span>{target.label} ({target.distanceKm.toFixed(1)} km)</span>
              <button
                type="button"
                {...stylex.props(ourStyles.button)}
                data-testid="maps.tune_target"
                aria-label={`Tune ${target.label}`}
                title={TOOLTIPS.mapsTuneTarget}
                onClick={() => void tuneRadio(target.freqHz)}
              >
                {formatFrequencyHz(target.freqHz)}
              </button>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
