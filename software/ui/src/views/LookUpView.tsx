import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { decodedEvents, tuneRadio } from '../lib/stores';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import { UI_LAYOUT } from '../lib/theme';
import { ourStyles } from '../styles';

type LookupCategory = 'all' | 'adsb' | 'ais' | 'weather_sat' | 'aprs';

const CATEGORY_TABS: Array<{ id: LookupCategory; label: string }> = [
  { id: 'all', label: 'All Events' },
  { id: 'adsb', label: 'ADS-B Aircraft' },
  { id: 'ais', label: 'AIS Vessels' },
  { id: 'weather_sat', label: 'Weather Sats' },
  { id: 'aprs', label: 'APRS Packets' },
];

export function LookUpView(): React.ReactElement {
  const events = useObservable(decodedEvents);
  const [activeCategory, setActiveCategory] = useState<LookupCategory>('all');
  const [searchText, setSearchText] = useState<string>('');
  const [extPayload, setExtPayload] = useState<string>('');
  const [ingestBusy, setIngestBusy] = useState<boolean>(false);

  const query = searchText.trim().toLowerCase();
  const filteredEvents = events.filter((item) => {
    if (activeCategory !== 'all' && item.kind !== activeCategory) {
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

  const handleIngest = async (): Promise<void> => {
    if (ingestBusy || !extPayload.trim()) {
      return;
    }
    setIngestBusy(true);
    try {
      const res = await apiClient.ingestDecoderEvents(extPayload);
      pushToast('info', `Ingested ${res.added} external decoder event(s).`);
      setExtPayload('');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setIngestBusy(false);
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Look Up Decoded Telemetry">
      <div {...stylex.props(ourStyles.panel, ourStyles.rowBetween)}>
        <div {...stylex.props(ourStyles.rowWrap)} role="tablist" aria-label="Telemetry Category Tabs">
          {CATEGORY_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={activeCategory === tab.id}
              {...stylex.props(ourStyles.button, activeCategory === tab.id && ourStyles.buttonActive)}
              data-testid="lookup.tab_btn"
              data-item={tab.id}
              aria-label={`Filter decoded events by ${tab.label}`}
              title={`Show ${tab.label}`}
              onClick={() => setActiveCategory(tab.id)}
            >
              {tab.label}
            </button>
          ))}
        </div>
        <input
          type="search"
          value={searchText}
          placeholder="Search callsign, ICAO, vessel, summary..."
          data-testid="lookup.search_input"
          aria-label="Search decoded telemetry"
          title={TOOLTIPS.lookupSearch}
          onChange={(ev) => setSearchText(ev.target.value)}
        />
      </div>

      <div {...stylex.props(ourStyles.panel)}>
        {filteredEvents.length === 0 ? (
          <p {...stylex.props(ourStyles.muted)} data-testid="lookup.empty">
            No decoded events match the active filter yet.
          </p>
        ) : (
          <div {...stylex.props(ourStyles.stack)} data-testid="lookup.events_table">
            {filteredEvents.map((ev) => (
              <div key={ev.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
                <div>
                  <strong>{ev.callsign_or_id}</strong>{' '}
                  <span {...stylex.props(ourStyles.badge)}>{ev.kind.toUpperCase()}</span>
                  <div {...stylex.props(ourStyles.muted)}>{ev.summary}</div>
                </div>
                <button
                  type="button"
                  {...stylex.props(ourStyles.button)}
                  data-testid="lookup.tune_item"
                  data-item={ev.id}
                  aria-label={`Tune to ${ev.callsign_or_id}`}
                  title={`Tune ${formatFrequencyHz(ev.freq_hz)}`}
                  onClick={() => void tuneRadio(ev.freq_hz)}
                >
                  {formatFrequencyHz(ev.freq_hz)}
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      <div {...stylex.props(ourStyles.panel)}>
        <strong>Ingest External Decoder Packet (JSON / SBS-1 / APRS)</strong>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <input
            type="text"
            value={extPayload}
            placeholder="Paste SBS-1 MSG, APRS TNC line, or JSON..."
            data-testid="lookup.decoder_input"
            style={{ flex: UI_LAYOUT.growFlex260 }}
            onChange={(ev) => setExtPayload(ev.target.value)}
          />
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            disabled={ingestBusy}
            data-testid="lookup.decoder_ingest"
            aria-label="Ingest external decoder frame"
            title="Parse and append external decoder telemetry"
            onClick={() => void handleIngest()}
          >
            {ingestBusy ? 'Ingesting...' : 'Ingest Frame'}
          </button>
        </div>
      </div>
    </section>
  );
}
