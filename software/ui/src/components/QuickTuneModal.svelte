<script lang="ts">
  import { pushToast } from '../lib/errors';
  import { apiClient } from '../lib/api';
  import {
    activeView,
    BAND_PRESETS,
    bookmarks,
    parseQuickFrequencyHz,
    refreshAllDaemonData,
    showControlsModal,
    showQuickPalette,
    showVfoKeypad,
    taskList,
    tuneRadio,
  } from '../lib/stores';
  import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
  import type { ViewId } from '../lib/types';

  interface PaletteAction {
    id: string;
    label: string;
    subtitle: string;
    run: () => void;
  }

  let query = '';

  const VIEW_SHORTCUTS: Array<{ id: ViewId; label: string }> = [
    { id: 'home', label: 'Home Tiles' },
    { id: 'listen', label: 'Listen & Audio' },
    { id: 'explore', label: 'Explore Spectrum' },
    { id: 'lookup', label: 'Look Up Decodes' },
    { id: 'transmit', label: 'Transmit Console' },
    { id: 'library', label: 'SigMF Library' },
    { id: 'maps', label: 'Offline Radar Maps' },
    { id: 'engineering', label: 'Engineering Lab' },
    { id: 'learn', label: 'Learn & Quiz' },
    { id: 'alerts', label: 'Occupancy Alerts' },
    { id: 'settings', label: 'Settings & Firmware' },
  ];

  function closeModal(): void {
    showQuickPalette.set(false);
    query = '';
  }

  function buildActions(qText: string): PaletteAction[] {
    const cleanQ = qText.trim();
    const lowered = cleanQ.toLowerCase();
    const items: PaletteAction[] = [];

    const parsedHz = cleanQ ? parseQuickFrequencyHz(cleanQ) : null;
    if (parsedHz !== null) {
      items.push({
        id: `freq_${parsedHz}`,
        label: `Tune directly to ${formatFrequencyHz(parsedHz)}`,
        subtitle: 'Instant VFO Frequency Jump',
        run: () => {
          void tuneRadio(parsedHz);
          activeView.set('explore');
          pushToast('info', `Tuned ${formatFrequencyHz(parsedHz)}`);
          closeModal();
        },
      });
    }

    for (const preset of BAND_PRESETS) {
      if (!lowered || preset.label.toLowerCase().includes(lowered)) {
        items.push({
          id: `preset_${preset.id}`,
          label: `${preset.label} (${formatFrequencyHz(preset.freq_hz)})`,
          subtitle: `${preset.mode} | Band Preset`,
          run: () => {
            void tuneRadio(preset.freq_hz, preset.mode, preset.bandwidth_hz);
            activeView.set('explore');
            closeModal();
          },
        });
      }
    }

    for (const bm of $bookmarks) {
      if (!lowered || bm.label.toLowerCase().includes(lowered)) {
        items.push({
          id: `bm_${bm.id}`,
          label: `${bm.label} (${formatFrequencyHz(bm.freq_hz)})`,
          subtitle: `${bm.mode} | Saved Bookmark`,
          run: () => {
            void tuneRadio(bm.freq_hz, bm.mode, bm.bandwidth_hz);
            activeView.set('explore');
            closeModal();
          },
        });
      }
    }

    for (const task of $taskList) {
      if (!lowered || task.title.toLowerCase().includes(lowered) || task.category.toLowerCase().includes(lowered)) {
        items.push({
          id: `task_${task.id}`,
          label: task.title,
          subtitle: `${formatFrequencyHz(task.center_hz)} | Listening Task`,
          run: () => {
            void apiClient
              .activateTask(task.id)
              .then(() => refreshAllDaemonData())
              .catch((err: unknown) => pushToast('error', err instanceof Error ? err.message : 'Task failed'));
            activeView.set('listen');
            closeModal();
          },
        });
      }
    }

    for (const v of VIEW_SHORTCUTS) {
      if (!lowered || v.label.toLowerCase().includes(lowered)) {
        items.push({
          id: `view_${v.id}`,
          label: `Open ${v.label}`,
          subtitle: 'Switch Workspace Screen',
          run: () => {
            activeView.set(v.id);
            closeModal();
          },
        });
      }
    }

    return items.slice(0, 12);
  }

  $: results = buildActions(query);

  function handleFormSubmit(): void {
    if (results.length > 0) {
      results[0].run();
    }
  }
</script>

{#if $showQuickPalette}
  <div class="modal-backdrop ui-focus-scrim" role="dialog" aria-modal="true" aria-label="Quick Tune and Command Palette">
    <div class="modal-panel ui-mask-reveal stack" data-testid="palette.modal">
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 style="margin: 0;">Quick Tune &amp; Command Palette</h2>
        <div class="row-wrap">
          <button
            type="button"
            data-testid="palette.open_keypad"
            aria-label="Open direct VFO numeric keypad"
            title={TOOLTIPS.paletteOpenKeypad}
            on:click={() => {
              closeModal();
              showVfoKeypad.set(true);
            }}
          >
            VFO Keypad
          </button>
          <button
            type="button"
            data-testid="palette.open_controls"
            aria-label="Open controls and companion tablet hub"
            title={TOOLTIPS.paletteOpenControls}
            on:click={() => {
              closeModal();
              showControlsModal.set(true);
            }}
          >
            Controls
          </button>
          <button
            type="button"
            data-testid="palette.close"
            aria-label="Close quick tune command palette"
            title={TOOLTIPS.closeModal}
            on:click={closeModal}
          >
            Close
          </button>
        </div>
      </div>

      <form class="row-wrap" on:submit|preventDefault={handleFormSubmit}>
        <input
          type="search"
          style="flex: 1;"
          data-testid="palette.search_input"
          aria-label="Type a frequency like 146.520 MHz, task name, bookmark, or screen"
          title={TOOLTIPS.paletteInput}
          placeholder="Type frequency (146.52, 7.074M, 1090) or workspace..."
          bind:value={query}
        />
        <button
          type="submit"
          class="btn-primary ui-pulse-confirm"
          disabled={results.length === 0}
          data-testid="palette.go_btn"
          aria-label="Execute top matching frequency or command"
          title={TOOLTIPS.paletteGo}
        >
          Go
        </button>
      </form>

      {#if results.length === 0}
        <p class="muted-text" data-testid="palette.empty">
          No matching frequency, preset, task, or workspace. Try entering digits like 146.520 or 162.550.
        </p>
      {:else}
        <div class="stack" data-testid="palette.results">
          {#each results as item, idx (item.id)}
            <button
              type="button"
              class={idx === 0 ? 'btn-active row-wrap' : 'row-wrap'}
              style="justify-content: space-between; text-align: left;"
              data-testid="palette.item_btn"
              data-item={idx}
              aria-label={`Run command ${item.label}`}
              title={item.subtitle}
              on:click={item.run}
            >
              <span><strong>{item.label}</strong></span>
              <span class="muted-text">{item.subtitle}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
{/if}
