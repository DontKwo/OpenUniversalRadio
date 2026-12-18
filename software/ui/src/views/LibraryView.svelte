<script lang="ts">
  import { apiClient, normalizeArrayPayload } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { daemonStatus, recordingsList } from '../lib/stores';
  import { formatBytes, formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import type { RecordingItem } from '../lib/types';

  let selectedRecording: RecordingItem | null = null;
  let saving = false;
  let loading = false;
  let busyStem = '';
  let confirmDeleteStem = '';
  let rewindNotes = 'Manual SigMF rewind capture';

  async function refreshLibrary(): Promise<void> {
    loading = true;
    try {
      const listPayload = await apiClient.getRecordings();
      recordingsList.set(normalizeArrayPayload<RecordingItem>(listPayload, 'recordings'));
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      loading = false;
    }
  }

  async function saveRewindBuffer(): Promise<void> {
    if (saving) {
      return;
    }
    saving = true;
    try {
      const created = await apiClient.saveRewind(30, rewindNotes.trim() || 'Rewind capture');
      recordingsList.update((prev) => [created, ...prev]);
      selectedRecording = created;
      pushToast('info', `Saved recording ${created.filename}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      saving = false;
    }
  }

  async function replayInWaterfall(item: RecordingItem): Promise<void> {
    if (busyStem) {
      return;
    }
    busyStem = item.id;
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
      busyStem = '';
    }
  }

  async function decodeAdsbFromRecording(item: RecordingItem): Promise<void> {
    if (busyStem) {
      return;
    }
    busyStem = item.id;
    try {
      const res = await apiClient.decodeRecordingAdsb(item.id);
      pushToast('info', `Decoded ${res.count} Mode-S ADS-B frame(s) from ${item.id}.`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyStem = '';
    }
  }

  async function confirmDeleteRecording(item: RecordingItem): Promise<void> {
    if (busyStem) {
      return;
    }
    busyStem = item.id;
    confirmDeleteStem = '';
    try {
      await apiClient.deleteRecording(item.id);
      recordingsList.update((prev) => prev.filter((rec) => rec.id !== item.id));
      if (selectedRecording?.id === item.id) {
        selectedRecording = null;
      }
      pushToast('info', `Deleted recording ${item.id}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyStem = '';
    }
  }

  function downloadFromDaemon(url: string, downloadName: string): void {
    const linkEl = document.createElement('a');
    linkEl.href = url;
    linkEl.download = downloadName;
    document.body.appendChild(linkEl);
    linkEl.click();
    document.body.removeChild(linkEl);
  }

  function downloadSigmfMetadata(item: RecordingItem): void {
    if (item.id) {
      downloadFromDaemon(apiClient.recordingMetaUrl(item.id), `${item.id}.sigmf-meta`);
      pushToast('info', `Downloading ${item.id}.sigmf-meta`);
      return;
    }
    const metaPayload = item.sigmf_meta ?? {
      global: {
        'core:datatype': 'cf32_le',
        'core:sample_rate': item.sample_rate_hz,
        'core:description': item.notes,
        'core:recorder': 'Open Universal Radio',
      },
      captures: [
        {
          'core:sample_start': 0,
          'core:frequency': item.center_hz,
          'core:datetime': item.created_utc,
        },
      ],
      annotations: [],
    };
    const jsonText = JSON.stringify(metaPayload, null, 2);
    const blob = new Blob([jsonText], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    downloadFromDaemon(url, `${item.filename}.sigmf-meta`);
    URL.revokeObjectURL(url);
    pushToast('info', `Exported ${item.filename}.sigmf-meta`);
  }
</script>

<section class="stack" aria-label="SigMF IQ Library">
  <div class="panel row-wrap" style="justify-content: space-between;">
    <div class="row-wrap">
      <div class="field-group">
        <label class="field-label" for="library.rewind_notes">Rewind Capture Label</label>
        <input
          id="library.rewind_notes"
          type="text"
          data-testid="library.rewind_notes"
          aria-label="Notes label for saved rewind capture"
          title={TOOLTIPS.libraryNotes}
          bind:value={rewindNotes}
        />
      </div>

      <button
        type="button"
        class="btn-primary"
        disabled={saving}
        data-testid="library.save_rewind"
        aria-label="Save rolling 30 second IQ rewind buffer"
        title={TOOLTIPS.librarySaveRewind}
        on:click={saveRewindBuffer}
      >
        {saving ? 'Saving Buffer...' : `Save Rewind Buffer (${formatFrequencyHz($daemonStatus.center_hz)})`}
      </button>
    </div>

    <button
      type="button"
      disabled={loading}
      data-testid="library.refresh"
      aria-label="Refresh recorded captures list"
      title={TOOLTIPS.libraryRefresh}
      on:click={refreshLibrary}
    >
      {loading ? 'Loading...' : 'Refresh Library'}
    </button>
  </div>

  <div class="grid-two">
    <div class="panel stack">
      <strong>Recorded SigMF &amp; IQ Captures</strong>
      {#if $recordingsList.length === 0}
        <p class="muted-text" data-testid="library.empty">
          No IQ recordings found yet. Click Save Rewind Buffer to capture the rolling buffer.
        </p>
      {:else}
        <div class="table-scroll">
          <table data-testid="library.table">
            <thead>
              <tr>
                <th>Filename</th>
                <th>Frequency</th>
                <th>Duration</th>
                <th>Size</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {#each $recordingsList as rec (rec.id)}
                <tr>
                  <td class="mono">{rec.filename}</td>
                  <td class="mono">{formatFrequencyHz(rec.center_hz)}</td>
                  <td class="mono">{rec.duration_s.toFixed(1)} s</td>
                  <td class="mono">{formatBytes(rec.size_bytes)}</td>
                  <td class="row-wrap">
                    <button
                      type="button"
                      data-testid="library.inspect_rec"
                      data-item={rec.id}
                      aria-label={`Inspect SigMF metadata for ${rec.filename}`}
                      title={TOOLTIPS.libraryInspect}
                      on:click={() => (selectedRecording = rec)}
                    >
                      Inspect
                    </button>
                    <button
                      type="button"
                      class="btn-primary"
                      disabled={busyStem === rec.id}
                      data-testid="library.replay_rec"
                      data-item={rec.id}
                      aria-label={`Replay ${rec.filename} through waterfall`}
                      title={TOOLTIPS.libraryReplay}
                      on:click={() => replayInWaterfall(rec)}
                    >
                      Replay
                    </button>
                    <button
                      type="button"
                      disabled={busyStem === rec.id}
                      data-testid="library.decode_adsb"
                      data-item={rec.id}
                      aria-label={`Decode 1090 MHz ADS-B Mode-S frames from ${rec.filename}`}
                      title="Decode 1090 MHz ADS-B Mode-S frames from IQ recording"
                      on:click={() => decodeAdsbFromRecording(rec)}
                    >
                      Decode ADS-B
                    </button>
                    <button
                      type="button"
                      data-testid="library.export_rec"
                      data-item={rec.id}
                      aria-label={`Download SigMF metadata JSON for ${rec.filename}`}
                      title={TOOLTIPS.libraryExportMeta}
                      on:click={() => downloadSigmfMetadata(rec)}
                    >
                      Meta
                    </button>
                    <a
                      class="badge badge-neutral"
                      href={apiClient.recordingDataUrl(rec.id)}
                      download={`${rec.id}.sigmf-data`}
                      data-testid="library.download_iq"
                      data-item={rec.id}
                      aria-label={`Download raw IQ samples for ${rec.filename}`}
                      title={TOOLTIPS.libraryDownloadIq}
                    >
                      IQ
                    </a>
                    {#if confirmDeleteStem === rec.id}
                      <button
                        type="button"
                        class="btn-danger"
                        disabled={busyStem === rec.id}
                        data-testid="library.delete_confirm"
                        data-item={rec.id}
                        aria-label={`Confirm deletion of ${rec.filename}`}
                        title={TOOLTIPS.libraryDeleteConfirm}
                        on:click={() => confirmDeleteRecording(rec)}
                      >
                        Confirm Delete
                      </button>
                      <button
                        type="button"
                        data-testid="library.delete_cancel"
                        data-item={rec.id}
                        aria-label={`Cancel deletion of ${rec.filename}`}
                        title={TOOLTIPS.libraryDeleteCancel}
                        on:click={() => (confirmDeleteStem = '')}
                      >
                        Cancel
                      </button>
                    {:else}
                      <button
                        type="button"
                        class="btn-danger"
                        disabled={busyStem === rec.id}
                        data-testid="library.delete_rec"
                        data-item={rec.id}
                        aria-label={`Delete recording ${rec.filename}`}
                        title={TOOLTIPS.libraryDelete}
                        on:click={() => (confirmDeleteStem = rec.id)}
                      >
                        Delete
                      </button>
                    {/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </div>

    <div class="panel stack" data-testid="library.inspector">
      <strong>SigMF Metadata Viewer</strong>
      {#if !selectedRecording}
        <p class="muted-text">Select a recording row to inspect sample rate, frequency, and SigMF fields.</p>
      {:else}
        <div class="panel-elevated stack">
          <div><strong>File:</strong> <span class="mono">{selectedRecording.filename}</span></div>
          <div><strong>Format:</strong> <span class="mono">{selectedRecording.format}</span></div>
          <div><strong>Center:</strong> <span class="mono">{formatFrequencyHz(selectedRecording.center_hz)}</span></div>
          <div><strong>Sample Rate:</strong> <span class="mono">{(selectedRecording.sample_rate_hz / 1_000_000).toFixed(3)} Msps</span></div>
          <div><strong>Recorded:</strong> <span class="mono">{selectedRecording.created_utc}</span></div>
          <div><strong>Notes:</strong> {selectedRecording.notes}</div>
        </div>
      {/if}
    </div>
  </div>
</section>
