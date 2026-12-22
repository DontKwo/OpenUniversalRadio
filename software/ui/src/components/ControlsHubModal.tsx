import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { pushToast } from '../lib/errors';
import { useObservable } from '../lib/observable';
import {
  activeInputKind,
  companionLanIps,
  connectedGamepads,
  lastInputSummary,
  showControlsModal,
  wakeLockActive,
} from '../lib/stores';
import { toggleScreenWakeLock } from '../lib/inputController';
import { TOOLTIPS } from '../lib/strings';
import { ourStyles } from '../styles';

export function ControlsHubModal(): React.ReactElement | null {
  const open = useObservable(showControlsModal);
  const inputKind = useObservable(activeInputKind);
  const gamepads = useObservable(connectedGamepads);
  const lastInput = useObservable(lastInputSummary);
  const lanIps = useObservable(companionLanIps);
  const wakeLock = useObservable(wakeLockActive);
  const [copied, setCopied] = useState<boolean>(false);

  if (!open) {
    return null;
  }

  const currentOrigin = typeof window !== 'undefined' ? window.location.origin : 'http://127.0.0.1:8080';
  const companionUrl = lanIps.length > 0 ? `http://${lanIps[0]}:8080` : currentOrigin;

  const copyPrimaryUrl = async (): Promise<void> => {
    try {
      if (typeof navigator !== 'undefined' && navigator.clipboard) {
        await navigator.clipboard.writeText(companionUrl);
        setCopied(true);
        pushToast('info', `Copied companion URL ${companionUrl}`);
      }
    } catch {
      pushToast('warn', 'Copy permission unavailable; copy URL manually.');
    }
  };

  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="Controllers and Companion Hub" data-testid="controls.modal">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2>Controllers &amp; Companion Hub</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="controls.close"
            aria-label="Close controls modal"
            title={TOOLTIPS.closeModal}
            onClick={() => showControlsModal.set(false)}
          >
            Close
          </button>
        </div>

        <div {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)} data-testid="controls.live_status">
          <span>Active input: {inputKind.toUpperCase()}</span>
          <span {...stylex.props(ourStyles.muted)}>{lastInput}</span>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button, wakeLock && ourStyles.buttonActive)}
            data-testid="controls.wakelock_btn"
            aria-label="Toggle screen wake lock"
            title={TOOLTIPS.wakeLockToggle}
            onClick={() => void toggleScreenWakeLock(!wakeLock)}
          >
            {wakeLock ? 'Screen Wake Lock ON' : 'Keep Screen Awake'}
          </button>
        </div>

        <div {...stylex.props(ourStyles.panel)} data-testid="controls.companion_panel">
          <strong>Companion Phone / Tablet Access</strong>
          <code {...stylex.props(ourStyles.badge, ourStyles.mono)} data-testid="controls.origin_url">
            {companionUrl}
          </code>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="controls.copy_primary"
            aria-label="Copy companion access URL"
            title={TOOLTIPS.copyPrimaryCompanion}
            onClick={() => void copyPrimaryUrl()}
          >
            {copied ? 'Copied URL' : 'Copy Companion URL'}
          </button>
          <span {...stylex.props(ourStyles.muted)}>
            Gamepads detected: {gamepads.length > 0 ? gamepads.join(', ') : 'None (plug USB or pair Bluetooth)'}
          </span>
        </div>
      </div>
    </div>
  );
}
