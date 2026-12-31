import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { useConfirmPulse } from '@dontkwo/astryx-ui';
import { apiClient } from '../lib/api';
import { pushToast } from '../lib/errors';
import { useObservable } from '../lib/observable';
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
import { UI_LAYOUT } from '../lib/theme';
import type { ViewId } from '../lib/types';
import { ourStyles } from '../styles';

interface PaletteAction {
  id: string;
  label: string;
  subtitle: string;
  run: () => void;
}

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

export function QuickTuneModal(): React.ReactElement | null {
  const open = useObservable(showQuickPalette);
  const bmList = useObservable(bookmarks);
  const tasks = useObservable(taskList);
  const [query, setQuery] = useState<string>('');
  const { pulseProps, triggerPulse } = useConfirmPulse();

  if (!open) {
    return null;
  }

  const closeModal = (): void => {
    showQuickPalette.set(false);
    setQuery('');
  };

  const buildActions = (qText: string): PaletteAction[] => {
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

    for (const bm of bmList) {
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

    for (const task of tasks) {
      if (!lowered || task.title.toLowerCase().includes(lowered)) {
        items.push({
          id: `task_${task.id}`,
          label: `Task: ${task.title} (${formatFrequencyHz(task.center_hz)})`,
          subtitle: task.category,
          run: () => {
            void apiClient.activateTask(task.id).then(() => refreshAllDaemonData());
            activeView.set('explore');
            closeModal();
          },
        });
      }
    }

    for (const vw of VIEW_SHORTCUTS) {
      if (!lowered || vw.label.toLowerCase().includes(lowered)) {
        items.push({
          id: `view_${vw.id}`,
          label: `Go to ${vw.label}`,
          subtitle: 'Workspace View',
          run: () => {
            activeView.set(vw.id);
            closeModal();
          },
        });
      }
    }

    return items.slice(0, 12);
  };

  const actions = buildActions(query);
  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="Quick Tune and Command Search" data-testid="palette.modal">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2>Quick Tune &amp; Command Palette</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="palette.close"
            aria-label="Close Quick Tune palette"
            title={TOOLTIPS.closeModal}
            onClick={closeModal}
          >
            Close
          </button>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="palette.open_keypad"
            aria-label="Open direct numeric VFO keypad"
            title={TOOLTIPS.paletteOpenKeypad}
            onClick={() => {
              closeModal();
              showVfoKeypad.set(true);
            }}
          >
            VFO Keypad
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="palette.open_controls"
            aria-label="Open controllers and companion setup"
            title={TOOLTIPS.paletteOpenControls}
            onClick={() => {
              closeModal();
              showControlsModal.set(true);
            }}
          >
            Controls
          </button>
        </div>

        <form
          {...stylex.props(ourStyles.rowWrap)}
          onSubmit={(ev) => {
            ev.preventDefault();
            if (actions.length > 0) {
              triggerPulse();
              actions[0].run();
            }
          }}
        >
          <input
            type="text"
            value={query}
            placeholder="Type frequency (146.520 MHz), task, or workspace..."
            data-testid="palette.search_input"
            aria-label="Quick tune frequency or command input"
            title={TOOLTIPS.paletteInput}
            style={{ flex: UI_LAYOUT.growFlex240 }}
            onChange={(ev) => setQuery(ev.target.value)}
          />
          <button
            type="submit"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            className={`${stylex.props(ourStyles.button, ourStyles.buttonPrimary).className ?? ''} ${pulseProps.className}`.trim()}
            data-pulse={pulseProps['data-pulse']}
            data-testid="palette.go_btn"
            aria-label="Execute top matching command"
            title={TOOLTIPS.paletteGo}
          >
            Go
          </button>
        </form>

        <div {...stylex.props(ourStyles.stack)} data-testid="palette.results">
          {actions.length === 0 ? (
            <p {...stylex.props(ourStyles.muted)} data-testid="palette.empty">
              No matching frequency, preset, or workspace command found.
            </p>
          ) : (
            actions.map((item, idx) => (
              <button
                key={item.id}
                type="button"
                {...stylex.props(ourStyles.button, ourStyles.rowBetween)}
                data-testid="palette.item_btn"
                data-item={String(idx)}
                aria-label={item.label}
                title={item.label}
                onClick={item.run}
              >
                <span>{item.label}</span>
                <span {...stylex.props(ourStyles.muted)}>{item.subtitle}</span>
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
