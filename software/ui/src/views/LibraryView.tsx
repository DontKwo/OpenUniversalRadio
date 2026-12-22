import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient, normalizeArrayPayload } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { daemonStatus, recordingsList } from '../lib/stores';
import { formatBytes, formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import { UI_LAYOUT } from '../lib/theme';
import type { RecordingItem } from '../lib/types';
import { ourStyles } from '../styles';

export function LibraryView(): React.ReactElement {
  const recordings = useObservable(recordingsList);
  const [selected, setSelected] = useState<RecordingItem | null>(null);
  const [saving, setSaving] = useState<boolean>(false);
  const [loading, setLoading] = useState<boolean>(false);
  const [busyStem, setBusyStem] = useState<string>('');
  const [confirmDeleteStem, setConfirmDeleteStem] = useState<string>('');
  const [rewindNotes, setRewindNotes] = useState<string>('Manual SigMF rewind capture');

  const refreshLibrary = async (): Promise<void> => {
    setLoading(true);
    try {
      const listPayload = await apiClient.getRecordings();
      recordingsList.set(normalizeArrayPayload<RecordingItem>(listPayload, 'recordings'));
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setLoading(false);
    }
  };

  const saveRewindBuffer = async (): Promise<void> => {
    if (saving) {
      return;
    }
    setSaving(true);
    try {
      const created = await apiClient.saveRewind(30, rewindNotes.trim() || 'Rewind capture');
      recordingsList.update((prev) => [created, ...prev]);
      setSelected(created);
      pushToast('info', `Saved recording ${created.filename}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setSaving(false);
    }
  };

  const replayRecording = async (item: RecordingItem): Promise<void> => {
    setBusyStem(item.id);
    try {
      await apiClient.replayRecording(item.id);
      const halSnap = await apiClient.getHalStatus();
      daemonStatus.update((prev) => ({
        ...prev,
        hal_backend: halSnap.backend ?? 'file',
        hal_endpoint: halSnap.endpoint ?? item.id,
        sim_active: Boolean(halSnap.simulation_active),
      }));
      pushToast('info', `Replaying ${item.id} on live waterfall.`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyStem('');
    }
  };

  const decodeAdsb = async (item: RecordingItem): Promise<void> => {
    setBusyStem(item.id);
    try {
      const res = await apiClient.decodeRecordingAdsb(item.id);
      pushToast('info', `Decoded ${res.count} Mode-S ADS-B frame(s) from ${item.id}.`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyStem('');
    }
  };

  const deleteRecording = async (item: RecordingItem): Promise<void> => {
    setBusyStem(item.id);
    setConfirmDeleteStem('');
    try {
      await apiClient.deleteRecording(item.id);
      recordingsList.update((prev) => prev.filter((r) => r.id !== item.id));
      if (selected?.id === item.id) {
        setSelected(null);
      }
      pushToast('info', `Deleted ${item.id}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setBusyStem('');
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="SigMF IQ Recording Library">
      <div {...stylex.props(ourStyles.panel)}>
        <h2>SigMF IQ Recording Library</h2>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <input
            type="text"
            value={rewindNotes}
            placeholder="Capture metadata notes..."
            data-testid="library.rewind_notes"
            aria-label="Capture notes"
            title={TOOLTIPS.libraryNotes}
            style={{ flex: UI_LAYOUT.growFlex220 }}
            onChange={(ev) => setRewindNotes(ev.target.value)}
          />
          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            disabled={saving}
            data-testid="library.save_rewind"
            aria-label="Save 30 second IQ rewind capture"
            title={TOOLTIPS.librarySaveRewind}
            onClick={() => void saveRewindBuffer()}
          >
            {saving ? 'Saving...' : 'Save 30s IQ Capture'}
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            disabled={loading}
            data-testid="library.refresh"
            aria-label="Refresh recording catalog"
            title={TOOLTIPS.libraryRefresh}
            onClick={() => void refreshLibrary()}
          >
            Refresh
          </button>
        </div>
      </div>

      <div {...stylex.props(ourStyles.panel)} data-testid="library.list">
        {recordings.length === 0 ? (
          <p {...stylex.props(ourStyles.muted)} data-testid="library.empty">
            No SigMF recordings saved yet. Click Save 30s IQ Capture above to persist a recording.
          </p>
        ) : (
          recordings.map((item) => (
            <div key={item.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
              <div>
                <strong>{item.filename}</strong>
                <div {...stylex.props(ourStyles.muted)}>
                  {formatFrequencyHz(item.center_hz)} | {item.duration_s.toFixed(1)}s | {formatBytes(item.size_bytes)}
                </div>
              </div>
              <div {...stylex.props(ourStyles.rowWrap)}>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="library.inspect_rec" data-item={item.id} aria-label={`Inspect ${item.id}`} title={TOOLTIPS.libraryInspect} onClick={() => setSelected(item)}>Inspect</button>
                <a href={apiClient.recordingMetaUrl(item.id)} download={`${item.id}.sigmf-meta`} {...stylex.props(ourStyles.button)} data-testid="library.export_rec" aria-label={`Export metadata for ${item.id}`} title={TOOLTIPS.libraryExportMeta}>Export Meta</a>
                <a href={apiClient.recordingDataUrl(item.id)} download={`${item.id}.sigmf-data`} {...stylex.props(ourStyles.button)} data-testid="library.download_iq" aria-label={`Download IQ for ${item.id}`} title={TOOLTIPS.libraryDownloadIq}>Download IQ</a>
                <button type="button" {...stylex.props(ourStyles.button)} disabled={busyStem === item.id} data-testid="library.replay_rec" aria-label={`Replay ${item.id}`} title={TOOLTIPS.libraryReplay} onClick={() => void replayRecording(item)}>Replay</button>
                <button type="button" {...stylex.props(ourStyles.button)} disabled={busyStem === item.id} data-testid="library.decode_adsb" aria-label={`Decode ADS-B ${item.id}`} title={TOOLTIPS.libraryExportMeta} onClick={() => void decodeAdsb(item)}>Decode ADS-B</button>
                {confirmDeleteStem === item.id ? (
                  <>
                    <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="library.delete_confirm" aria-label={`Confirm delete ${item.id}`} title={TOOLTIPS.libraryDeleteConfirm} onClick={() => void deleteRecording(item)}>Confirm Delete</button>
                    <button type="button" {...stylex.props(ourStyles.button)} data-testid="library.delete_cancel" aria-label={`Keep ${item.id}`} title={TOOLTIPS.libraryDeleteCancel} onClick={() => setConfirmDeleteStem('')}>Cancel</button>
                  </>
                ) : (
                  <button type="button" {...stylex.props(ourStyles.button)} data-testid="library.delete_rec" aria-label={`Delete ${item.id}`} title={TOOLTIPS.libraryDelete} onClick={() => setConfirmDeleteStem(item.id)}>Delete</button> // noqa: 67
                )}
              </div>
            </div>
          ))
        )}
      </div>

      {selected ? (
        <div {...stylex.props(ourStyles.panel)} data-testid="library.metadata_panel">
          <strong>SigMF Metadata: {selected.filename}</strong>
          <pre {...stylex.props(ourStyles.mono)} style={{ whiteSpace: 'pre-wrap', margin: 0 }}>
            {JSON.stringify(selected, null, 2)}
          </pre>
        </div>
      ) : null}
    </section>
  );
}
