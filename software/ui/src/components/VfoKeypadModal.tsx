import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { pushToast } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { daemonStatus, showVfoKeypad, tuneRadio } from '../lib/stores';
import { ourLayout } from '../lib/tokens.stylex';
import { formatFrequencyHz, TOOLTIPS } from '../lib/strings';
import { ourStyles } from '../styles';

const KEYPAD_KEYS: string[] = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '0', '00'];
const QUICK_FREQS: Array<{ label: string; mhz: string; mode: string; bwHz: number }> = [
  { label: 'FM 100.1', mhz: '100.100', mode: 'FM', bwHz: 200_000 },
  { label: '2m 146.52', mhz: '146.520', mode: 'NFM', bwHz: 12_500 },
  { label: 'WX 162.55', mhz: '162.550', mode: 'NFM', bwHz: 16_000 },
  { label: '20m 14.074', mhz: '14.074', mode: 'FT8', bwHz: 3_000 },
];

const gridStyles = stylex.create({
  grid: {
    display: 'grid',
    gridTemplateColumns: ourLayout.keypadGridCols,
    gap: ourLayout.gridGapPx,
  },
});

export function VfoKeypadModal(): React.ReactElement | null {
  const open = useObservable(showVfoKeypad);
  const status = useObservable(daemonStatus);
  const [digitBuffer, setDigitBuffer] = useState<string>('');

  if (!open) {
    return null;
  }

  const pressDigit = (token: string): void => {
    if (token === '.' && digitBuffer.includes('.')) {
      return;
    }
    if (digitBuffer.length >= 12) {
      return;
    }
    setDigitBuffer((prev) => `${prev}${token}`);
  };

  const applyUnits = (multiplierHz: number): void => {
    const parsedFreq = Number(digitBuffer);
    if (!Number.isFinite(parsedFreq) || parsedFreq <= 0) {
      pushToast('warn', 'Enter a positive frequency using the keypad first.');
      return;
    }
    const nextHz = Math.round(parsedFreq * multiplierHz);
    void tuneRadio(nextHz);
    pushToast('info', `Tuned ${formatFrequencyHz(nextHz)}`);
    setDigitBuffer('');
    showVfoKeypad.set(false);
  };

  const applyQuickChip = (mhzText: string, mode: string, bwHz: number): void => {
    const nextHz = Math.round(Number(mhzText) * 1_000_000);
    void tuneRadio(nextHz, mode, bwHz);
    pushToast('info', `Tuned ${formatFrequencyHz(nextHz)} (${mode})`);
    setDigitBuffer('');
    showVfoKeypad.set(false);
  };

  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="Direct VFO Keypad" data-testid="keypad.modal">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2>Direct VFO Keypad</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="keypad.close"
            aria-label="Close direct VFO keypad"
            title={TOOLTIPS.closeModal}
            onClick={() => showVfoKeypad.set(false)}
          >
            Close
          </button>
        </div>

        <div {...stylex.props(ourStyles.panelElevated)}>
          <span {...stylex.props(ourStyles.muted)}>
            Current: {formatFrequencyHz(status.center_hz)} ({status.mode})
          </span>
          <strong {...stylex.props(ourStyles.mono)} data-testid="keypad.display">
            {digitBuffer || '0.000'}
          </strong>
        </div>

        <div {...stylex.props(gridStyles.grid)} data-testid="keypad.grid">
          {KEYPAD_KEYS.map((keyToken) => (
            <button
              key={keyToken}
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="keypad.digit_btn"
              data-item={keyToken === '.' ? 'dot' : keyToken}
              aria-label={`Enter keypad digit ${keyToken}`}
              title={`Key ${keyToken}`}
              onClick={() => pressDigit(keyToken)}
            >
              {keyToken}
            </button>
          ))}
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="keypad.backspace"
            aria-label="Delete last keypad digit"
            title={TOOLTIPS.keypadBackspace}
            onClick={() => setDigitBuffer((prev) => prev.slice(0, -1))}
          >
            Backspace
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="keypad.clear"
            aria-label="Clear keypad entry"
            title={TOOLTIPS.keypadClear}
            onClick={() => setDigitBuffer('')}
          >
            Clear
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="keypad.apply_khz"
            aria-label="Apply keypad frequency in kilohertz"
            title={TOOLTIPS.keypadSetKhz}
            onClick={() => applyUnits(1_000)}
          >
            Enter kHz
          </button>
          <button
            type="button"
            {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
            data-testid="keypad.apply_mhz"
            aria-label="Apply keypad frequency in megahertz"
            title={TOOLTIPS.keypadSetMhz}
            onClick={() => applyUnits(1_000_000)}
          >
            Enter MHz
          </button>
        </div>

        <div {...stylex.props(ourStyles.rowWrap)}>
          {QUICK_FREQS.map((chip) => (
            <button
              key={chip.mhz}
              type="button"
              {...stylex.props(ourStyles.button)}
              data-testid="keypad.chip_btn"
              data-item={String(parseFloat(chip.mhz))}
              aria-label={`Quick tune ${chip.label}`}
              title={`Tune ${chip.mhz} MHz ${chip.mode}`}
              onClick={() => applyQuickChip(chip.mhz, chip.mode, chip.bwHz)}
            >
              {chip.label}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
