<script lang="ts">
  import { connectionState, daemonStatus } from '../lib/stores';
  import { formatFrequencyHz, UI_STRINGS } from '../lib/strings';
  import SvgIcon from './SvgIcon.svelte';

  let showExtraMobile = false;

  $: safety = $daemonStatus.safety_state;
  $: telemetry = $daemonStatus.telemetry;
  $: hasFault = safety.state === 'FAULT' || !safety.interlock_closed || !safety.heartbeat_ok || Boolean(safety.fault_reason);
  $: stateLabel = hasFault ? 'FAULT' : $daemonStatus.tx_active ? 'TX LIVE' : 'RX READY';
  $: stateBadgeClass = hasFault ? 'badge badge-fault' : $daemonStatus.tx_active ? 'badge badge-tx' : 'badge badge-rx';
  $: interlockText = safety.interlock_closed ? 'Interlock CLOSED' : 'Interlock OPEN';
  $: armText = safety.armed ? 'ARMED' : 'SAFE';
  $: halBadgeText = $daemonStatus.sim_active
    ? UI_STRINGS.simActiveLabel
    : ($daemonStatus.hal_backend ?? 'hw').toUpperCase();
</script>

<header
  class="safety-strip"
  data-testid="safety.strip"
  aria-label="Persistent radio safety and telemetry status strip"
>
  <div class="safety-group">
    <span
      class={stateBadgeClass}
      role={hasFault ? 'alert' : undefined}
      aria-live={hasFault ? 'assertive' : 'polite'}
      data-testid="safety.state_badge"
    >
      <SvgIcon name="shield" sizePx={16} />
      {stateLabel}
    </span>

    <span
      class={$daemonStatus.sim_active ? 'badge badge-sim' : 'badge badge-accent'}
      data-testid="safety.sim_badge"
    >
      {halBadgeText}
    </span>

    <span class="mono badge badge-neutral" data-testid="safety.frequency">
      {formatFrequencyHz($daemonStatus.center_hz)}
    </span>

    <span
      class={telemetry.swr >= 2.5 ? 'badge badge-fault mono' : 'badge badge-neutral mono'}
      data-testid="safety.swr"
    >
      SWR {telemetry.swr.toFixed(2)}:1
    </span>

    <button
      type="button"
      class="safety-details-toggle"
      aria-expanded={showExtraMobile}
      data-testid="safety.details_toggle"
      aria-label="Toggle extra telemetry details on narrow screens"
      title="Expand or Collapse Safety Telemetry Badges"
      on:click={() => (showExtraMobile = !showExtraMobile)}
    >
      {showExtraMobile ? 'Hide' : 'More'}
    </button>
  </div>

  <div class={showExtraMobile ? 'safety-group' : 'safety-group safety-extra-collapsed'}>
    <span class="badge badge-neutral" data-testid="safety.mode">
      {$daemonStatus.mode}
    </span>

    <span class="badge badge-neutral mono" data-testid="safety.tx_power">
      TX {telemetry.forward_power_w.toFixed(1)} W
    </span>

    <span
      class={safety.interlock_closed ? 'badge badge-neutral' : 'badge badge-fault'}
      data-testid="safety.interlock"
    >
      {interlockText} ({armText})
    </span>

    <span class="badge badge-neutral mono" data-testid="safety.exposure">
      Safe Dist {telemetry.rf_exposure_safe_m.toFixed(2)} m
    </span>

    <span class="badge badge-neutral" data-testid="safety.route">
      {telemetry.dummy_load_engaged ? 'Dummy Load' : telemetry.active_antenna}
    </span>

    <span
      class={$connectionState === 'online' ? 'badge badge-rx' : 'badge badge-warn'}
      data-testid="safety.daemon_link"
    >
      {$connectionState === 'online' ? 'Daemon Online' : $connectionState === 'connecting' ? 'Connecting' : 'Offline'}
    </span>
  </div>
</header>
