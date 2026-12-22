import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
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
import type { PaletteId } from '../lib/types';
import { UI_LAYOUT, WATERFALL_PALETTE_LIST } from '../lib/theme';
import { ourStyles } from '../styles';
import { SpectrumWaterfall } from '../components/SpectrumWaterfall';

export function ExploreView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const palette = useObservable(activePalette);
  const peakHold = useObservable(peakHoldEnabled);
  const peaks = useObservable(spectrumPeaks);
  const isAudioOn = useObservable(audioEnabled);
  const volume = useObservable(audioVolume);
  const squelch = useObservable(squelchDb);
  const bmList = useObservable(bookmarks);
  const scanning = useObservable(bookmarkScanActive);

  const [freqMhz, setFreqMhz] = useState<string>(() => (status.center_hz / 1_000_000).toFixed(3));
  const [modeSelect, setModeSelect] = useState<string>(status.mode);
  const [bandwidthKhz, setBandwidthKhz] = useState<number>(() =>
    Math.max(0.5, Number((status.bandwidth_hz / 1000).toFixed(1))),
  );
  const [editingFreq, setEditingFreq] = useState<boolean>(false);
  const [editingBw, setEditingBw] = useState<boolean>(false);
  const [bookmarkLabel, setBookmarkLabel] = useState<string>('');
  const [confirmDeleteId, setConfirmDeleteId] = useState<string>('');
  const [savingRewind, setSavingRewind] = useState<boolean>(false);

  useEffect(() => {
    if (!editingFreq) {
      setFreqMhz((status.center_hz / 1_000_000).toFixed(3));
      setModeSelect(status.mode);
    }
  }, [status.center_hz, status.mode, editingFreq]);

  useEffect(() => {
    if (!editingBw) {
      setBandwidthKhz(Math.max(0.5, Number((status.bandwidth_hz / 1000).toFixed(1))));
    }
  }, [status.bandwidth_hz, editingBw]);

  useEffect(() => {
    if (!scanning || bmList.length === 0) {
      return;
    }
    let idx = 0;
    const timer = window.setInterval(() => {
      const target = bmList[idx % bmList.length];
      idx += 1;
      void tuneRadio(target.freq_hz, target.mode, target.bandwidth_hz);
    }, 1500);
    return () => window.clearInterval(timer);
  }, [scanning, bmList]);

  const applyTuning = (): void => {
    const parsedMhz = Number(freqMhz);
    if (!Number.isFinite(parsedMhz) || parsedMhz <= 0) {
      pushToast('warn', 'Enter a positive frequency in MHz.');
      return;
    }
    setEditingFreq(false);
    setEditingBw(false);
    void tuneRadio(parsedMhz * 1_000_000, modeSelect, bandwidthKhz * 1000);
  };

  const snapStrongestPeak = (): void => {
    if (peaks.length === 0) {
      pushToast('info', 'No strong spectral peak detected above noise floor yet.');
      return;
    }
    void tuneRadio(peaks[0].freq_hz);
    pushToast('info', `Snapped to ${formatFrequencyHz(peaks[0].freq_hz)}`);
  };

  const saveLast30s = async (): Promise<void> => {
    setSavingRewind(true);
    try {
      const created = await apiClient.saveRewind(30, 'Explore scope 30s IQ rewind');
      recordingsList.update((prev) => [created, ...prev]);
      pushToast('info', `Saved recording ${created.filename}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setSavingRewind(false);
    }
  };

  const smeterPct = Math.max(4, Math.min(100, Math.round(((status.s_meter_dbm + 125) / 85) * 100)));

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Spectrum Explorer and Waterfall">
      <div {...stylex.props(ourStyles.panel)}>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="explore.freq_input">
              Frequency (MHz)
            </label>
            <input
              id="explore.freq_input"
              type="text"
              value={freqMhz}
              data-testid="explore.freq_input"
              aria-label="Center frequency in megahertz"
              title={TOOLTIPS.exploreFreqInput}
              onFocus={() => setEditingFreq(true)}
              onBlur={() => setEditingFreq(false)}
              onChange={(ev) => setFreqMhz(ev.target.value)}
            />
          </div>

          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="explore.mode_select">
              Mode
            </label>
            <select
              id="explore.mode_select"
              value={modeSelect}
              data-testid="explore.mode_select"
              aria-label="Demodulator mode"
              title={TOOLTIPS.exploreModeSelect}
              onChange={(ev) => {
                const nextMode = ev.target.value;
                setModeSelect(nextMode);
                const parsedMhz = Number(freqMhz);
                const nextHz = Number.isFinite(parsedMhz) && parsedMhz > 0 ? parsedMhz * 1_000_000 : status.center_hz;
                void tuneRadio(nextHz, nextMode, bandwidthKhz * 1000);
              }}
            >
              {['FM', 'NFM', 'AM', 'USB', 'LSB', 'CW', 'FT8', 'APRS'].map((m) => (
                <option key={m} value={m}>{m}</option>
              ))}
            </select>
          </div>

          <div {...stylex.props(ourStyles.fieldGroup)}>
            <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="explore.bw_input">
              Bandwidth (kHz)
            </label>
            <input
              id="explore.bw_input"
              type="number"
              step="any"
              min="0.5"
              value={bandwidthKhz}
              data-testid="explore.bw_input"
              aria-label="Channel bandwidth in kilohertz"
              title={TOOLTIPS.exploreBwInput}
              onWheel={(ev) => ev.currentTarget.blur()}
              onFocus={() => setEditingBw(true)}
              onBlur={() => setEditingBw(false)}
              onChange={(ev) => setBandwidthKhz(Number(ev.target.value))}
            />
          </div>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            data-testid="explore.tune_btn"
            aria-label="Apply radio frequency and mode"
            title={TOOLTIPS.exploreTuneBtn}
            onClick={applyTuning}
          >
            Tune
          </button>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.step_down_large" aria-label="Step down 100 kHz" title={TOOLTIPS.exploreStepDownLarge} onClick={() => void tuneRadio(status.center_hz - 100_000)}>-100k</button>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.step_down_small" aria-label="Step down 1 kHz" title={TOOLTIPS.exploreStepDownSmall} onClick={() => void tuneRadio(status.center_hz - 1_000)}>-1k</button>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.step_up_small" aria-label="Step up 1 kHz" title={TOOLTIPS.exploreStepUpSmall} onClick={() => void tuneRadio(status.center_hz + 1_000)}>+1k</button>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.step_up_large" aria-label="Step up 100 kHz" title={TOOLTIPS.exploreStepUpLarge} onClick={() => void tuneRadio(status.center_hz + 100_000)}>+100k</button>
          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.open_keypad" aria-label="Open touch VFO keypad" title={TOOLTIPS.paletteOpenKeypad} onClick={() => showVfoKeypad.set(true)}>Keypad</button>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <select
            value={palette}
            data-testid="explore.palette_select"
            aria-label="Select color-blind safe waterfall palette"
            title={TOOLTIPS.explorePaletteSelect}
            onChange={(ev) => activePalette.set(ev.target.value as PaletteId)}
          >
            {WATERFALL_PALETTE_LIST.map((p) => (
              <option key={p.id} value={p.id}>{p.label}</option>
            ))}
          </select>

          <button
            type="button"
            {...stylex.props(ourStyles.button, peakHold && ourStyles.buttonActive)}
            data-testid="explore.peak_hold_toggle"
            aria-label="Toggle spectrum peak hold envelope"
            title={TOOLTIPS.explorePeakHold}
            onClick={() => peakHoldEnabled.set(!peakHold)}
          >
            {peakHold ? 'Peak Hold ON' : 'Peak Hold'}
          </button>

          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.snap_peak" aria-label="Snap frequency to strongest peak" title={TOOLTIPS.exploreSnapPeak} onClick={snapStrongestPeak}>Snap Peak</button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, scanning && ourStyles.buttonActive)}
            data-testid="explore.scan_bookmarks"
            aria-label="Scan saved memory bookmarks"
            title={TOOLTIPS.exploreScanChannels}
            onClick={() => bookmarkScanActive.set(!scanning)}
          >
            {scanning ? 'Stop Scan' : 'Scan Channels'}
          </button>

          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            disabled={savingRewind}
            data-testid="explore.rewind_save"
            aria-label="Save last 30 seconds of IQ buffer"
            title={TOOLTIPS.exploreRewindSave}
            onClick={() => void saveLast30s()}
          >
            {savingRewind ? 'Saving IQ...' : 'Save Last 30s IQ'}
          </button>

          <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.open_library" aria-label="Open saved IQ recordings library" title={TOOLTIPS.exploreOpenLibrary} onClick={() => activeView.set('library')}>Library</button>
        </div>
      </div>

      <div {...stylex.props(ourStyles.panel, ourStyles.rowBetween)}>
        <div {...stylex.props(ourStyles.stack)} style={{ flex: UI_LAYOUT.growFlex220 }}>
          <div {...stylex.props(ourStyles.rowBetween)}>
            <strong>S-Meter &amp; Audio Monitor</strong>
            <span {...stylex.props(ourStyles.mono)}>{status.s_meter_dbm.toFixed(1)} dBm</span>
          </div>
          <progress value={smeterPct} max={100} style={{ width: '100%' }} />
        </div>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button, isAudioOn && ourStyles.buttonActive)}
            data-testid="explore.audio_toggle"
            aria-label="Toggle Web Audio receiver monitor"
            title={TOOLTIPS.exploreAudioToggle}
            onClick={() => toggleAudioMonitor(!isAudioOn)}
          >
            {isAudioOn ? 'Audio: ON' : 'Audio: OFF'}
          </button>
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="explore.volume_slider">
            Vol ({Math.round(volume * 100)}%)
          </label>
          <input id="explore.volume_slider" type="range" min="0" max="1" step="0.05" value={volume} data-testid="explore.volume_slider" onChange={(ev) => updateAudioVolume(Number(ev.target.value))} />
          <label {...stylex.props(ourStyles.fieldLabel)} htmlFor="explore.squelch_slider">
            Sq ({squelch} dB)
          </label>
          <input id="explore.squelch_slider" type="range" min="-120" max="-20" step="1" value={squelch} data-testid="explore.squelch_slider" onChange={(ev) => updateSquelch(Number(ev.target.value))} />
        </div>
      </div>

        <div {...stylex.props(ourStyles.panel)}>
          <SpectrumWaterfall />
          {peaks.length > 0 ? (
            <div {...stylex.props(ourStyles.rowWrap)}>
              {peaks.map((pk) => (
                <button
                  key={pk.index}
                  type="button"
                  {...stylex.props(ourStyles.button)}
                  data-testid="explore.peak_btn"
                  data-item={String(pk.index)}
                  aria-label={`Tune peak ${pk.label}`}
                  title={`Tune ${pk.label}`}
                  onClick={() => void tuneRadio(pk.freq_hz)}
                >
                  {pk.label} ({pk.power_dbfs.toFixed(0)} dBFS)
                </button>
              ))}
            </div>
          ) : null}
        </div>

      <div {...stylex.props(ourStyles.panel)}>
        <strong>Quick Band Presets &amp; Memory Channels</strong>
        <div {...stylex.props(ourStyles.rowWrap)}>
          {BAND_PRESETS.map((preset) => (
            <button
              key={preset.id}
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="explore.preset_btn"
              data-item={preset.id}
              aria-label={`Tune preset ${preset.label}`}
              title={`${preset.label} (${formatFrequencyHz(preset.freq_hz)})`}
              onClick={() => void tuneRadio(preset.freq_hz, preset.mode, preset.bandwidth_hz)}
            >
              {preset.label}
            </button>
          ))}
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <input
            type="text"
            value={bookmarkLabel}
            placeholder="Bookmark label..."
            data-testid="explore.bookmark_label"
            aria-label="Custom bookmark label"
            title={TOOLTIPS.exploreBookmarkLabel}
            onChange={(ev) => setBookmarkLabel(ev.target.value)}
          />
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="explore.bookmark_save"
            aria-label="Save frequency bookmark"
            title={TOOLTIPS.exploreBookmarkSave}
            onClick={() => {
              addBookmark(bookmarkLabel, status.center_hz, status.mode, status.bandwidth_hz);
              setBookmarkLabel('');
            }}
          >
            Save Bookmark
          </button>
        </div>

        {bmList.map((bm) => (
          <div key={bm.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
            <button
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="explore.bm_tune"
              data-item={bm.id}
              aria-label={`Tune bookmark ${bm.label}`}
              title={`Tune ${formatFrequencyHz(bm.freq_hz)}`}
              onClick={() => void tuneRadio(bm.freq_hz, bm.mode, bm.bandwidth_hz)}
            >
              {bm.label} ({formatFrequencyHz(bm.freq_hz)})
            </button>
            {confirmDeleteId === bm.id ? (
              <div {...stylex.props(ourStyles.rowWrap)}>
                <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="explore.bm_delete_confirm" aria-label="Confirm delete bookmark" title={TOOLTIPS.exploreBookmarkDeleteConfirm} onClick={() => { removeBookmark(bm.id); setConfirmDeleteId(''); }}>Confirm Delete</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.bm_delete_cancel" aria-label="Keep bookmark" title={TOOLTIPS.exploreBookmarkDeleteCancel} onClick={() => setConfirmDeleteId('')}>Cancel</button>
              </div>
            ) : (
              <button type="button" {...stylex.props(ourStyles.button)} data-testid="explore.bm_delete" aria-label={`Delete bookmark ${bm.label}`} title={TOOLTIPS.exploreBookmarkDelete} onClick={() => setConfirmDeleteId(bm.id)}>Remove</button> // noqa: 67
            )}
          </div>
        ))}
      </div>
    </section>
  );
}
