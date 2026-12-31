import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { apiClient } from '../lib/api';
import { toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
import { selfTestReport, showSelfTestModal } from '../lib/stores';
import { TOOLTIPS } from '../lib/strings';
import { ourStyles } from '../styles';

export function SelfTestModal(): React.ReactElement | null {
  const open = useObservable(showSelfTestModal);
  const report = useObservable(selfTestReport);
  const [running, setRunning] = useState<boolean>(false);
  const [errorText, setErrorText] = useState<string>('');

  const runSelfTest = async (): Promise<void> => {
    setRunning(true);
    setErrorText('');
    try {
      const next = await apiClient.runSelfTest();
      selfTestReport.set(next);
    } catch (err: unknown) {
      setErrorText(toFriendlyError(err));
    } finally {
      setRunning(false);
    }
  };

  useEffect(() => {
    if (open && !report && !running) {
      void runSelfTest();
    }
  }, [open]);

  if (!open) {
    return null;
  }

  const scrimProps = stylex.props(ourStyles.scrim);
  const modalProps = stylex.props(ourStyles.modalPanel);

  return (
    <div {...scrimProps} className={`ui-focus-scrim ${scrimProps.className ?? ''}`.trim()} role="presentation">
      <div {...modalProps} className={`ui-focus-panel ui-mask-reveal ${modalProps.className ?? ''}`.trim()} role="dialog" aria-modal="true" aria-label="System Diagnostic Self-Test" data-testid="selftest.modal">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <h2>System Self-Test</h2>
          <button
            type="button"
            {...stylex.props(ourStyles.button)}
            data-testid="selftest.close"
            aria-label="Close self-test modal"
            title={TOOLTIPS.selftestClose}
            onClick={() => showSelfTestModal.set(false)}
          >
            Close
          </button>
        </div>

        {errorText ? (
          <div {...stylex.props(ourStyles.panelElevated)} role="alert" data-testid="selftest.error">
            {errorText}
          </div>
        ) : null}

        {report ? (
          <div {...stylex.props(ourStyles.stack)} data-testid="selftest.results">
            {report.checks.map((chk) => (
              <div key={chk.subsystem} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
                <div>
                  <strong>{chk.subsystem}</strong>
                  <div {...stylex.props(ourStyles.muted)}>{chk.detail}</div>
                </div>
                <span
                  {...stylex.props(
                    ourStyles.badge,
                    chk.status === 'pass' ? ourStyles.badgeOk : ourStyles.badgeDanger,
                  )}
                >
                  {chk.status.toUpperCase()}
                </span>
              </div>
            ))}
          </div>
        ) : null}

        <button
          type="button"
          {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)}
          disabled={running}
          data-testid="selftest.rerun"
          aria-label="Re-run diagnostic self-test"
          title={TOOLTIPS.selftestRerun}
          onClick={() => void runSelfTest()}
        >
          {running ? 'Running Diagnostics...' : 'Re-Run Self-Test'}
        </button>
      </div>
    </div>
  );
}
