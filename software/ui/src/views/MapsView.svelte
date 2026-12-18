<script lang="ts">
  import { computeNonOverlappingLabels, type LabelCandidate } from '../lib/geometry';
  import { decodedEvents, tuneRadio } from '../lib/stores';
  import { TOOLTIPS } from '../lib/strings';

  let rangeKm = 200;
  let stationLat = 37.7749;
  let stationLon = -122.4194;
  let showAdsb = true;
  let showAis = true;
  let showAprs = true;

  if (typeof window !== 'undefined' && window.localStorage) {
    try {
      const savedLat = Number(window.localStorage.getItem('our.station_lat'));
      const savedLon = Number(window.localStorage.getItem('our.station_lon'));
      if (Number.isFinite(savedLat) && savedLat >= -90 && savedLat <= 90 && window.localStorage.getItem('our.station_lat') !== null) {
        stationLat = savedLat;
      }
      if (Number.isFinite(savedLon) && savedLon >= -180 && savedLon <= 180 && window.localStorage.getItem('our.station_lon') !== null) {
        stationLon = savedLon;
      }
    } catch {
      // Ignore storage access errors
    }
  }

  function persistCoordinates(): void {
    if (typeof window === 'undefined' || !window.localStorage) {
      return;
    }
    try {
      window.localStorage.setItem('our.station_lat', String(stationLat));
      window.localStorage.setItem('our.station_lon', String(stationLon));
    } catch {
      // Ignore storage quota errors
    }
  }

  const mapSize = 520;
  const mapCenter = mapSize / 2;
  const maxRadiusPx = 220;

  interface PlottedTarget {
    id: string;
    kind: string;
    label: string;
    freqHz: number;
    posX: number;
    posY: number;
    distanceKm: number;
  }

  function projectRelative(lat: number, lon: number): { posX: number; posY: number; distanceKm: number } {
    const degToKmLat = 111.32;
    const degToKmLon = 111.32 * Math.cos((stationLat * Math.PI) / 180);
    const deltaNorthKm = (lat - stationLat) * degToKmLat;
    const deltaEastKm = (lon - stationLon) * degToKmLon;
    const distanceKm = Math.hypot(deltaNorthKm, deltaEastKm);
    const scalePxPerKm = maxRadiusPx / Math.max(10, rangeKm);
    const posX = mapCenter + deltaEastKm * scalePxPerKm;
    const posY = mapCenter - deltaNorthKm * scalePxPerKm;
    return { posX, posY, distanceKm };
  }

  $: plottedTargets = $decodedEvents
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
    .map((evt): PlottedTarget => {
      const projected = projectRelative(evt.lat as number, evt.lon as number);
      return {
        id: evt.id,
        kind: evt.kind,
        label: evt.callsign_or_id,
        freqHz: evt.freq_hz,
        posX: Math.max(18, Math.min(mapSize - 18, projected.posX)),
        posY: Math.max(18, Math.min(mapSize - 18, projected.posY)),
        distanceKm: projected.distanceKm,
      };
    });

  $: labelCandidates = plottedTargets.map((target): LabelCandidate => ({
    id: target.id,
    text: target.label,
    anchorX: target.posX,
    anchorY: target.posY,
    boxWidth: Math.max(54, target.label.length * 8),
    boxHeight: 15,
  }));

  $: placedLabels = computeNonOverlappingLabels(labelCandidates, mapSize, mapSize, 4);
</script>

<section class="stack" aria-label="Offline RF Radar and Coverage Map">
  <div class="panel row-wrap" style="justify-content: space-between;">
    <div class="row-wrap">
      <div class="field-group">
        <label class="field-label" for="maps.range_select">Range Radius (km)</label>
        <select
          id="maps.range_select"
          data-testid="maps.range_select"
          aria-label="Select radar map range ring radius in kilometers"
          title={TOOLTIPS.mapsRange}
          bind:value={rangeKm}
        >
          <option value={50}>50 km</option>
          <option value={150}>150 km</option>
          <option value={200}>200 km</option>
          <option value={400}>400 km</option>
        </select>
      </div>

      <div class="field-group">
        <label class="field-label" for="maps.lat_input">Station Lat</label>
        <input
          id="maps.lat_input"
          type="number"
          step="any"
          data-testid="maps.lat_input"
          aria-label="Station center latitude"
          title={TOOLTIPS.mapsLat}
          bind:value={stationLat}
          on:change={persistCoordinates}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>

      <div class="field-group">
        <label class="field-label" for="maps.lon_input">Station Lon</label>
        <input
          id="maps.lon_input"
          type="number"
          step="any"
          data-testid="maps.lon_input"
          aria-label="Station center longitude"
          title={TOOLTIPS.mapsLon}
          bind:value={stationLon}
          on:change={persistCoordinates}
          on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
        />
      </div>
    </div>

    <div class="row-wrap">
      <label class="check-label" for="maps.layer_adsb">
        <input
          id="maps.layer_adsb"
          type="checkbox"
          data-testid="maps.layer_adsb"
          aria-label="Toggle ADS-B aircraft tracks on map"
          title={TOOLTIPS.mapsShowAdsb}
          bind:checked={showAdsb}
        />
        <span>ADS-B</span>
      </label>
      <label class="check-label" for="maps.layer_ais">
        <input
          id="maps.layer_ais"
          type="checkbox"
          data-testid="maps.layer_ais"
          aria-label="Toggle AIS marine vessels on map"
          title={TOOLTIPS.mapsShowAis}
          bind:checked={showAis}
        />
        <span>AIS</span>
      </label>
      <label class="check-label" for="maps.layer_aprs">
        <input
          id="maps.layer_aprs"
          type="checkbox"
          data-testid="maps.layer_aprs"
          aria-label="Toggle APRS packet stations on map"
          title={TOOLTIPS.mapsShowAprs}
          bind:checked={showAprs}
        />
        <span>APRS</span>
      </label>
    </div>
  </div>

  <div class="grid-two">
    <div class="panel" style="display: flex; justify-content: center;">
      <svg
        width="100%"
        viewBox={`0 0 ${mapSize} ${mapSize}`}
        class="map-svg"
        role="img"
        aria-label="Offline azimuthal RF target plot"
        data-testid="maps.radar_svg"
      >
        <circle cx={mapCenter} cy={mapCenter} r={maxRadiusPx} fill="none" stroke="var(--border-subtle)" stroke-width="1" />
        <circle cx={mapCenter} cy={mapCenter} r={maxRadiusPx * 0.66} fill="none" stroke="var(--border-subtle)" stroke-width="1" />
        <circle cx={mapCenter} cy={mapCenter} r={maxRadiusPx * 0.33} fill="none" stroke="var(--border-subtle)" stroke-width="1" />
        <line x1={mapCenter} y1="16" x2={mapCenter} y2={mapSize - 16} stroke="var(--border-subtle)" stroke-width="1" />
        <line x1="16" y1={mapCenter} x2={mapSize - 16} y2={mapCenter} stroke="var(--border-subtle)" stroke-width="1" />

        <text x={mapCenter + 6} y="30" fill="var(--text-muted)" font-size="12">N ({rangeKm} km)</text>
        <text x={mapCenter + 6} y={mapCenter - maxRadiusPx * 0.66 + 14} fill="var(--text-muted)" font-size="12">
          {Math.round(rangeKm * 0.66)} km
        </text>
        <text x={mapCenter + 6} y={mapCenter - maxRadiusPx * 0.33 + 14} fill="var(--text-muted)" font-size="12">
          {Math.round(rangeKm * 0.33)} km
        </text>

        <circle cx={mapCenter} cy={mapCenter} r="6" fill="var(--tx-highlight)" />
        <text x={mapCenter + 10} y={mapCenter - 8} fill="var(--text-primary)" font-size="12">OUR Station</text>

        {#each plottedTargets as target (target.id)}
          <circle
            cx={target.posX}
            cy={target.posY}
            r="5"
            fill={target.kind === 'adsb' ? 'var(--accent-primary)' : 'var(--tx-highlight)'}
          />
        {/each}

        {#each placedLabels as labelItem (labelItem.id)}
          <text
            x={labelItem.x}
            y={labelItem.y}
            text-anchor="middle"
            fill="var(--text-primary)"
            font-size="12"
          >
            {labelItem.text}
          </text>
        {/each}
      </svg>
    </div>

    <div class="panel stack">
      <strong>Plotted Targets ({plottedTargets.length})</strong>
      {#if plottedTargets.length === 0}
        <p class="muted-text" data-testid="maps.empty">
          No geocoded ADS-B, AIS, or APRS targets received yet.
        </p>
      {:else}
        <div class="stack" data-testid="maps.target_list">
          {#each plottedTargets as target (target.id)}
            <div class="panel-elevated row-wrap" style="justify-content: space-between;">
              <div>
                <strong class="mono">{target.label}</strong>
                <span class="muted-text">({target.kind.toUpperCase()}) {target.distanceKm.toFixed(1)} km</span>
              </div>
              <button
                type="button"
                data-testid="maps.tune_target"
                data-item={target.id}
                aria-label={`Tune to ${target.label}`}
                title={TOOLTIPS.mapsTuneTarget}
                on:click={() => tuneRadio(target.freqHz)}
              >
                Tune
              </button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</section>
