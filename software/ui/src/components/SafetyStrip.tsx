import React, { useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { ExpandMorph } from '@dontkwo/astryx-ui';
import { useObservable } from '../lib/observable';
import { activeSkin, connectionState, daemonStatus } from '../lib/stores';
import { formatAlertCode, formatFrequencyHz, formatHardwareName, TOOLTIPS, UI_STRINGS } from '../lib/strings';
import { UI_LAYOUT } from '../lib/theme';
import { ourStyles } from '../styles';

export function SafetyStrip(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const conn = useObservable(connectionState);
  const skin = useObservable(activeSkin);
  const [expanded, setExpanded] = useState<boolean>(false);

  const safety = status.safety_state;
  const telemetry = status.telemetry;
  const stateLabel =
    status.tx_active || safety.state === 'KEYED'
      ? 'TX ACTIVE'
      : safety.state === 'FAULT'
        ? `FAULT: ${formatAlertCode(safety.fault_reason) || 'Safety trip'}`
        : safety.armed
          ? 'ARMED (READY)'
          : 'RX READY';

  const stateBadgeStyle =
    status.tx_active || safety.state === 'FAULT'
      ? ourStyles.badgeDanger
      : safety.armed
        ? ourStyles.badgeAccent
        : ourStyles.badgeOk;

  const isMobile = skin === 'mobile';
  const showDetails = !isMobile || expanded;

  return (
    <header
      {...stylex.props(ourStyles.safetyStrip, isMobile && ourStyles.safetyStripCompact)}
      data-testid="safety.strip"
      aria-label="Radio Safety and Telemetry Strip"
    >
      <div
        style={{
          display: 'flex',
          flexDirection: 'row',
          flexWrap: isMobile ? 'nowrap' : 'wrap',
          alignItems: 'center',
          justifyContent: 'space-between',
          gap: isMobile ? UI_LAYOUT.mobileBadgeGap : UI_LAYOUT.desktopStripGap,
          width: isMobile ? '100%' : 'auto',
        }}
      >
        <div
          style={{
            display: 'flex',
            flexDirection: 'row',
            flexWrap: isMobile ? 'nowrap' : 'wrap',
            alignItems: 'center',
            gap: isMobile ? UI_LAYOUT.mobileBadgeGap : UI_LAYOUT.desktopStripGap,
            minWidth: 0,
            overflow: 'hidden',
          }}
        >
          <span
            {...stylex.props(ourStyles.badge, stateBadgeStyle)}
            data-testid="safety.state_badge"
          >
            {stateLabel}
          </span>

          {!isMobile && status.sim_active ? (
            <span
              {...stylex.props(ourStyles.badge, ourStyles.badgeAccent)}
              data-testid="safety.sim_badge"
            >
              {UI_STRINGS.simActiveLabel}
            </span>
          ) : null}

          <span
            {...stylex.props(ourStyles.badge, ourStyles.mono)}
            data-testid="safety.frequency"
          >
            {formatFrequencyHz(status.center_hz)}
          </span>

          <span {...stylex.props(ourStyles.badge)} data-testid="safety.mode">
            {status.mode}
          </span>

          {!isMobile ? (
            <span
              {...stylex.props(ourStyles.badge, telemetry.swr >= 2.5 && ourStyles.badgeDanger)}
              data-testid="safety.swr"
            >
              SWR {telemetry.swr.toFixed(2)}:1
            </span>
          ) : null}
        </div>

        <button
          type="button"
          {...stylex.props(ourStyles.button)}
          style={isMobile ? { padding: UI_LAYOUT.compactBtnPad, flexShrink: 0 } : undefined}
          data-testid="safety.details_toggle"
          aria-label={isMobile ? 'Toggle radio safety details' : 'Toggle extended telemetry badges'}
          title={TOOLTIPS.safetyDetailsToggle}
          onClick={() => setExpanded((prev) => !prev)}
        >
          {isMobile ? (expanded ? 'Hide' : 'Details') : expanded ? 'Compact' : 'Telemetry'}
        </button>
      </div>

      <div {...stylex.props(ourStyles.rowWrap)}>
        <ExpandMorph open={showDetails}>
          <div {...stylex.props(ourStyles.rowWrap)} style={{ paddingTop: isMobile && expanded ? UI_LAYOUT.mobileTopPad : 0 }}>
            {isMobile && status.sim_active ? (
              <span
                {...stylex.props(ourStyles.badge, ourStyles.badgeAccent)}
                data-testid="safety.sim_badge"
              >
                {UI_STRINGS.simActiveLabel}
              </span>
            ) : null}
            {isMobile ? (
              <span
                {...stylex.props(ourStyles.badge, telemetry.swr >= 2.5 && ourStyles.badgeDanger)}
                data-testid="safety.swr"
              >
                SWR {telemetry.swr.toFixed(2)}:1
              </span>
            ) : null}
            <span {...stylex.props(ourStyles.badge)} data-testid="safety.tx_power">
              TX {telemetry.forward_power_w.toFixed(1)} W
            </span>
            <span {...stylex.props(ourStyles.badge)} data-testid="safety.interlock">
              Interlock {safety.interlock_closed ? 'CLOSED (SAFE)' : 'OPEN'}
            </span>
            <span {...stylex.props(ourStyles.badge)} data-testid="safety.exposure">
              Safe Dist {telemetry.rf_exposure_safe_m.toFixed(2)} m
            </span>
            <span {...stylex.props(ourStyles.badge)} data-testid="safety.route">
              {telemetry.dummy_load_engaged ? 'Dummy Load' : formatHardwareName(telemetry.active_antenna)}
            </span>
            <span
              {...stylex.props(
                ourStyles.badge,
                conn === 'online'
                  ? ourStyles.badgeOk
                  : conn === 'connecting'
                    ? ourStyles.badgeAccent
                    : ourStyles.badgeDanger,
              )}
              data-testid="safety.daemon_link"
            >
              {conn === 'online' ? 'Daemon Online' : conn === 'connecting' ? 'Connecting' : 'Offline'}
            </span>
          </div>
        </ExpandMorph>
      </div>
    </header>
  );
}
