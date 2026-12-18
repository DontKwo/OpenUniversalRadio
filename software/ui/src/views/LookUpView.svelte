<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { connectionState, decodedEvents, tuneRadio } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import type { DecodedEvent } from '../lib/types';

  type LookupCategory = 'all' | 'adsb' | 'ais' | 'weather_sat' | 'aprs';

  let activeCategory: LookupCategory = 'all';
  let searchText = '';
  let extDecoderPayload = '';
  let ingestBusy = false;

  async function ingestExternalPayload(): Promise<void> {
    if (ingestBusy || extDecoderPayload.trim().length === 0) {
      return;
    }
    ingestBusy = true;
    try {
      const res = await apiClient.ingestDecoderEvents(extDecoderPayload);
      pushToast('info', `Ingested ${res.added} external decoder event(s).`);
      extDecoderPayload = '';
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      ingestBusy = false;
    }
  }

  const CATEGORY_TABS: Array<{ id: LookupCategory; label: string; testId: string }> = [
    { id: 'all', label: 'All Events', testId: 'lookup.tab_all' },
    { id: 'adsb', label: 'ADS-B Aircraft', testId: 'lookup.tab_adsb' },
    { id: 'ais', label: 'AIS Vessels', testId: 'lookup.tab_ais' },
    { id: 'weather_sat', label: 'Weather Sats', testId: 'lookup.tab_weather_sat' },
    { id: 'aprs', label: 'APRS Packets', testId: 'lookup.tab_aprs' },
  ];

  $: query = searchText.trim().toLowerCase();
  $: filteredEvents = $decodedEvents.filter((item) => {
    const matchesCategory = activeCategory === 'all' || item.kind === activeCategory;
    if (!matchesCategory) {
      return false;
    }
    if (!query) {
      return true;
    }
    return (
      item.callsign_or_id.toLowerCase().includes(query) ||
      item.summary.toLowerCase().includes(query) ||
      item.kind.toLowerCase().includes(query)
    );
  });

  function formatCoords(item: DecodedEvent): string {
    if (typeof item.lat === 'number' && typeof item.lon === 'number') {
      return `${item.lat.toFixed(3)}, ${item.lon.toFixed(3)}`;
    }
    if (typeof item.elevation_deg === 'number') {
      return `El ${item.elevation_deg.toFixed(1)} deg | Doppler ${Math.round(item.doppler_hz ?? 0)} Hz`;
    }
    return 'N/A';
  }
</script>

<section class="stack" aria-label="Look Up Decoded Telemetry">
  <div class="panel row-wrap" style="justify-content: space-between;">
    <div class="row-wrap" role="tablist" aria-label="Telemetry Category Tabs">
      {#each CATEGORY_TABS as tab (tab.id)}
        <button
          type="button"
          role="tab"
          aria-selected={activeCategory === tab.id}
          class={activeCategory === tab.id ? 'btn-active' : ''}
          data-testid="lookup.tab_btn"
          data-item={tab.id}
          aria-label={`Filter decoded events by ${tab.label}`}
          title={`Show ${tab.label}`}
          on:click={() => (activeCategory = tab.id)}
        >
          {tab.label}
        </button>
      {/each}
    </div>

    <div class="field-group">
      <label class="field-label" for="lookup.search_input">Filter ID or Summary</label>
      <input
        id="lookup.search_input"
        type="search"
        data-testid="lookup.search_input"
        aria-label="Search decoded callsigns, aircraft, vessels, or satellites"
        title={TOOLTIPS.lookupSearch}
        placeholder="Search flight, MMSI, NOAA, APRS..."
        bind:value={searchText}
      />
    </div>
  </div>

  <div class="panel row-wrap">
    <div class="field-group" style="flex: 1;">
      <label class="field-label" for="lookup.decoder_input">External Decoder Stream (readsb JSON / AIS-catcher JSON / direwolf APRS)</label>
      <input
        id="lookup.decoder_input"
        type="text"
        class="mono"
        data-testid="lookup.decoder_input"
        aria-label="Paste readsb, AIS-catcher, or direwolf decoder event"
        title="Paste JSON or TNC2 frames from readsb, AIS-catcher, or direwolf"
        placeholder="Paste readsb/AIS-catcher JSON or TNC2 APRS packet..."
        bind:value={extDecoderPayload}
      />
    </div>
    <button
      type="button"
      disabled={ingestBusy || extDecoderPayload.trim().length === 0}
      data-testid="lookup.decoder_ingest"
      aria-label="Ingest external decoder events into Look Up"
      title="Parse and display external decoder events in Look Up"
      on:click={ingestExternalPayload}
    >
      {ingestBusy ? 'Ingesting...' : 'Ingest Decoder Event'}
    </button>
  </div>

  <div class="panel">
    {#if $connectionState === 'connecting' && $decodedEvents.length === 0}
      <p data-testid="lookup.loading">Listening for decoded ADS-B, AIS, Weather Sat, and APRS frames...</p>
    {:else if filteredEvents.length === 0}
      <div class="stack" data-testid="lookup.empty">
        <strong>No decoded events in this view yet.</strong>
        <span class="muted-text">
          Switch to a scenario with ADS-B (1090 MHz), AIS (161.975 MHz), Weather Sat (137.1 MHz), or APRS (144.39 MHz) emitters, or clear your search filter.
        </span>
      </div>
    {:else}
      <div class="table-scroll">
        <table data-testid="lookup.events_table">
          <thead>
            <tr>
              <th>Type</th>
              <th>Source</th>
              <th>ID / Callsign</th>
              <th>Frequency</th>
              <th>Position / Pass</th>
              <th>Summary</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {#each filteredEvents as item (item.id)}
              <tr>
                <td><span class="badge badge-neutral">{item.kind.toUpperCase()}</span></td>
                <td>
                  <span class={item.source === 'decoded' || item.source === 'external_decoder' ? 'badge badge-rx' : 'badge badge-sim'}>
                    {item.source === 'decoded' ? 'Decoded' : item.source === 'external_decoder' ? 'External' : 'Simulated'}
                  </span>
                </td>
                <td class="mono"><strong>{item.callsign_or_id}</strong></td>
                <td class="mono">{formatFrequencyHz(item.freq_hz)}</td>
                <td class="mono">{formatCoords(item)}</td>
                <td>{item.summary}</td>
                <td>
                  <button
                    type="button"
                    data-testid="lookup.tune_item"
                    data-item={item.id}
                    aria-label={`Tune radio to ${item.callsign_or_id}`}
                    title={`Tune to ${formatFrequencyHz(item.freq_hz)}`}
                    on:click={() => tuneRadio(item.freq_hz)}
                  >
                    Tune
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>
</section>
