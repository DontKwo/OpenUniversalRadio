<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { apiClient, normalizeArrayPayload } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { daemonStatus, refreshAllDaemonData, transmitLog } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';
  import type { TransmitPreflightResult } from '../lib/types';

  let txFreqMhz = '146.520';
  let txMode = 'NFM';
  let txBandwidthKhz = 12.5;
  let txPowerW = 5;
  let dummyLoad = true;
  let lpfEngaged = true;
  let confirmText = '';
  let stationId = 'OUR-BENCH';

  let preflight: TransmitPreflightResult | null = null;
  let checkingPreflight = false;
  let busyKey = false;
  let busySafety = false;
  let confirmLiveAntennaPending = false;
  let confirmArmPending = false;
  let confirmResetPending = false;

  $: safety = $daemonStatus.safety_state;
  $: dummyLoad = $daemonStatus.telemetry.dummy_load_engaged;
  $: parsedFreqHz = Math.round((Number(txFreqMhz) || 0) * 1_000_000);
  $: isSensitiveBand = parsedFreqHz >= 118_000_000 && parsedFreqHz <= 137_000_000;
  $: needsConfirm = Boolean(preflight?.requires_typed_confirm || isSensitiveBand);
  $: preflightBlocked = Boolean(preflight && !preflight.allowed);

  async function runPreflight(): Promise<void> {
    if (parsedFreqHz <= 0) {
      return;
    }
    checkingPreflight = true;
    try {
      preflight = await apiClient.transmitPreflight({
        freq_hz: parsedFreqHz,
        mode: txMode,
        bandwidth_hz: Math.max(100, Number(txBandwidthKhz) || 12.5) * 1000,
        power_w: txPowerW,
        dummy_load: dummyLoad,
        lpf_engaged: lpfEngaged,
        confirmation_text: confirmText.trim(),
        station_id: stationId.trim(),
      });
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      checkingPreflight = false;
    }
  }

  async function applyDummyLoad(nextDummy: boolean): Promise<void> {
    if (busySafety) {
      return;
    }
    busySafety = true;
    confirmLiveAntennaPending = false;
    try {
      await apiClient.setSimAntenna($daemonStatus.telemetry.active_antenna, nextDummy);
      daemonStatus.update((prev) => ({
        ...prev,
        telemetry: { ...prev.telemetry, dummy_load_engaged: nextDummy },
      }));
      await runPreflight();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busySafety = false;
    }
  }

  function requestToggleDummyLoad(): void {
    if (dummyLoad) {
      confirmLiveAntennaPending = true;
      return;
    }
    void applyDummyLoad(true);
  }

  async function applyArmState(armed: boolean): Promise<void> {
    if (busySafety) {
      return;
    }
    busySafety = true;
    confirmArmPending = false;
    try {
      const updated = await apiClient.setSafetyArm(armed);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updated }));
      await runPreflight();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busySafety = false;
    }
  }

  function requestArmToggle(): void {
    if (!safety.armed) {
      confirmArmPending = true;
      return;
    }
    void applyArmState(false);
  }

  async function executeResetFault(): Promise<void> {
    if (busySafety) {
      return;
    }
    busySafety = true;
    confirmResetPending = false;
    try {
      const updated = await apiClient.resetSafety();
      daemonStatus.update((prev) => ({ ...prev, safety_state: updated }));
      pushToast('info', 'Safety Controller reset requested.');
      await refreshAllDaemonData();
      await runPreflight();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busySafety = false;
    }
  }

  async function handleKeyPtt(): Promise<void> {
    if (busyKey) {
      return;
    }
    busyKey = true;
    try {
      const result = await apiClient.transmitKey({
        freq_hz: parsedFreqHz,
        mode: txMode,
        bandwidth_hz: Math.max(100, Number(txBandwidthKhz) || 12.5) * 1000,
        power_w: txPowerW,
        dummy_load: dummyLoad,
        lpf_engaged: lpfEngaged,
        confirmation_text: confirmText.trim(),
        station_id: stationId.trim(),
      });
      preflight = result.preflight;
      daemonStatus.update((prev) => ({ ...prev, tx_active: result.tx_active }));
      if (!result.keyed) {
        pushToast('warn', result.message);
      } else {
        pushToast('info', result.message || 'Transmit keyed through TransmitService.');
      }
      const logs = await apiClient.getTransmitLog();
      transmitLog.set(normalizeArrayPayload(logs, 'entries'));
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyKey = false;
    }
  }

  async function handleUnkeyPtt(): Promise<void> {
    if (busyKey) {
      return;
    }
    busyKey = true;
    try {
      const result = await apiClient.transmitUnkey();
      daemonStatus.update((prev) => ({ ...prev, tx_active: result.tx_active }));
      const logs = await apiClient.getTransmitLog();
      transmitLog.set(normalizeArrayPayload(logs, 'entries'));
      pushToast('info', 'Transmit unkeyed.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyKey = false;
    }
  }

  async function applyPreset(freqMhzStr: string, modeVal: string, bwKhzVal: number): Promise<void> {
    txFreqMhz = freqMhzStr;
    txMode = modeVal;
    txBandwidthKhz = bwKhzVal;
    await tick();
    await runPreflight();
  }

  onMount(() => {
    void runPreflight();
  });
</script>

<section class="stack" aria-label="Transmit Safety Console">
  <div class="card row-wrap" style="justify-content: space-between;">
    <div class="stack" style="gap: 0.2rem;">
      <h2 style="margin: 0;">Transmit Safety Console</h2>
      <span class="muted-text">
        All transmit gates route strictly through TransmitService, Hard Floor (ITU RR 2024), and Safety Controller.
      </span>
    </div>
    <div class="row-wrap">
      <button
        type="button"
        data-testid="tx.preset_40m"
        aria-label="Preset 7.030 MHz 40m QRP CW calling frequency"
        title="Preset 7.030 MHz CW"
        on:click={() => applyPreset('7.030', 'CW', 0.5)}
      >
        7.030 MHz (40m)
      </button>
      <button
        type="button"
        data-testid="tx.preset_20m"
        aria-label="Preset 14.074 MHz 20m FT8 digital frequency"
        title="Preset 14.074 MHz FT8"
        on:click={() => applyPreset('14.074', 'FT8', 3.0)}
      >
        14.074 MHz (20m)
      </button>
      <button
        type="button"
        data-testid="tx.preset_10m"
        aria-label="Preset 28.400 MHz 10m USB calling frequency"
        title="Preset 28.400 MHz USB"
        on:click={() => applyPreset('28.400', 'USB', 2.8)}
      >
        28.400 MHz (10m)
      </button>
      <button
        type="button"
        data-testid="tx.preset_2m"
        aria-label="Test 146.520 MHz 2m simplex frequency"
        title="Preset 146.520 MHz NFM"
        on:click={() => applyPreset('146.520', 'NFM', 12.5)}
      >
        146.520 MHz (2m)
      </button>
      <button
        type="button"
        data-testid="tx.preset_70cm"
        aria-label="Preset 446.000 MHz 70cm simplex calling frequency"
        title="Preset 446.000 MHz NFM"
        on:click={() => applyPreset('446.000', 'NFM', 12.5)}
      >
        446.000 MHz (70cm)
      </button>
      <button
        type="button"
        data-testid="tx.preset_1215"
        aria-label="Test 121.500 MHz emergency Hard Floor check"
        title="Test Hard Floor 121.5 MHz"
        on:click={() => applyPreset('121.500', 'AM', 12.5)}
      >
        121.5 MHz (Hard Floor)
      </button>
      <button
        type="button"
        data-testid="tx.preset_airband"
        aria-label="Test 124.850 MHz sensitive band confirmation"
        title="Test 124.850 MHz Sensitive Band"
        on:click={() => applyPreset('124.850', 'AM', 12.5)}
      >
        124.850 MHz (Advisory)
      </button>
    </div>
  </div>

  <div class="grid-two">
    <div class="card stack">
      <strong>Emission Parameters &amp; Safeguards</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="tx-freq-mhz">TX Frequency (MHz)</label>
          <input
            id="tx-freq-mhz"
            type="number"
            step="0.001"
            min="0.001"
            data-testid="tx.freq_input"
            aria-label="Transmit frequency in megahertz"
            title="Enter Transmit Frequency in MHz"
            bind:value={txFreqMhz}
            on:change={runPreflight}
          />
        </div>

        <div class="field-group">
          <label class="field-label" for="tx-mode">Mode</label>
          <select
            id="tx-mode"
            data-testid="tx.mode_select"
            aria-label="Transmit modulation mode"
            title="Select Transmit Mode"
            bind:value={txMode}
            on:change={runPreflight}
          >
            <option value="FM">FM</option>
            <option value="NFM">NFM</option>
            <option value="AM">AM</option>
            <option value="USB">USB</option>
            <option value="LSB">LSB</option>
            <option value="CW">CW</option>
            <option value="FT8">FT8</option>
            <option value="APRS">APRS</option>
          </select>
        </div>

        <div class="field-group">
          <label class="field-label" for="tx-bw-khz">Bandwidth (kHz)</label>
          <input
            id="tx-bw-khz"
            type="number"
            step="0.5"
            min="0.1"
            max="200"
            data-testid="tx.bw_input"
            aria-label="Occupied transmit bandwidth in kilohertz"
            title="Occupied Transmit Bandwidth (kHz)"
            bind:value={txBandwidthKhz}
            on:change={runPreflight}
          />
        </div>

        <div class="field-group">
          <label class="field-label" for="tx-power-w">Requested Power (W)</label>
          <input
            id="tx-power-w"
            type="number"
            step="0.5"
            min="0.01"
            max="1500"
            data-testid="tx.power_input"
            aria-label="Requested transmit power in watts"
            title="Requested Output Power (W)"
            bind:value={txPowerW}
            on:change={runPreflight}
          />
        </div>

        <div class="field-group">
          <label class="field-label" for="tx-station-id">Station ID (Optional Label)</label>
          <input
            id="tx-station-id"
            type="text"
            data-testid="tx.station_id"
            aria-label="Optional station identifier label for audit log"
            title="Optional Station Callsign or Identifier"
            bind:value={stationId}
          />
        </div>
      </div>

      <div class="row-wrap">
        <label class="check-label" for="tx-lpf-check">
          <input
            id="tx-lpf-check"
            type="checkbox"
            data-testid="tx.lpf_checkbox"
            aria-label="Confirm matching low-pass filter is engaged"
            title="Confirm Band Low-Pass Filter Installed"
            bind:checked={lpfEngaged}
            on:change={runPreflight}
          />
          <span>Per-band Low-Pass Filter (LPF) engaged</span>
        </label>

        {#if !confirmLiveAntennaPending}
          <button
            type="button"
            class={dummyLoad ? 'btn-active' : 'btn-warn'}
            disabled={busySafety}
            aria-pressed={!dummyLoad}
            data-testid="tx.dummy_load_toggle"
            aria-label="Toggle between 50 Ohm dummy load and antenna"
            title="Switch Output Between Dummy Load and Antenna"
            on:click={requestToggleDummyLoad}
          >
            {dummyLoad ? 'Route: 50 Ohm Dummy Load' : 'Route: LIVE ANTENNA'}
          </button>
        {:else}
          <div class="row-wrap" role="alert">
            <button
              type="button"
              class="btn-warn"
              disabled={busySafety}
              data-testid="tx.dummy_load_confirm"
              aria-label="Confirm switching transmit route to live antenna"
              title="Confirm Live Antenna Route"
              on:click={() => applyDummyLoad(false)}
            >
              Confirm Live Antenna
            </button>
            <button
              type="button"
              disabled={busySafety}
              data-testid="tx.dummy_load_cancel"
              aria-label="Cancel switching to live antenna"
              title="Keep 50 Ohm Dummy Load"
              on:click={() => (confirmLiveAntennaPending = false)}
            >
              Keep Dummy Load
            </button>
          </div>
        {/if}
      </div>

      {#if !lpfEngaged}
        <div class="card-elevated" role="alert" data-testid="tx.lpf_warning">
          <strong>LPF Warning:</strong> Transmitting without a matching band low-pass filter emits harmonics above legal and hardware masks.
        </div>
      {/if}

      {#if needsConfirm}
        <div class="field-group">
          <label class="field-label" for="tx-confirm-box">
            Sensitive Band Confirmation: type <strong class="mono">CONFIRM</strong>
          </label>
          <input
            id="tx-confirm-box"
            type="text"
            data-testid="tx.confirm_input"
            aria-label="Type CONFIRM for sensitive band transmit acknowledgment"
            title="Type CONFIRM to acknowledge sensitive band advisory"
            placeholder="Type CONFIRM"
            bind:value={confirmText}
            on:input={runPreflight}
          />
        </div>
      {/if}

      <div class="row-wrap">
        <button
          type="button"
          disabled={checkingPreflight}
          data-testid="tx.preflight_btn"
          aria-label="Evaluate transmit preflight compliance"
          title="Run TransmitService Preflight Check"
          on:click={runPreflight}
        >
          {checkingPreflight ? 'Checking Preflight...' : 'Check Preflight'}
        </button>

        {#if !confirmArmPending}
          <button
            type="button"
            class={safety.armed ? 'btn-tx' : ''}
            disabled={busySafety}
            aria-pressed={safety.armed}
            data-testid="tx.arm_btn"
            aria-label="Toggle Safety Controller Arm switch"
            title="Toggle Hardware Safety Controller Arm Switch"
            on:click={requestArmToggle}
          >
            {safety.armed ? 'Safety: ARMED' : 'Safety: SAFE (Arm)'}
          </button>
        {:else}
          <button
            type="button"
            class="btn-tx"
            disabled={busySafety}
            data-testid="tx.arm_confirm"
            aria-label="Confirm arming Safety Controller for RF output"
            title="Confirm Arm Safety Controller"
            on:click={() => applyArmState(true)}
          >
            Confirm Arm TX
          </button>
          <button
            type="button"
            disabled={busySafety}
            data-testid="tx.arm_cancel"
            aria-label="Cancel arming Safety Controller"
            title="Stay Safe"
            on:click={() => (confirmArmPending = false)}
          >
            Cancel
          </button>
        {/if}

        {#if !confirmResetPending}
          <button
            type="button"
            disabled={busySafety}
            data-testid="tx.reset_fault_btn"
            aria-label="Reset latched Safety Controller fault"
            title="Manual Reset of Latched Safety Fault"
            on:click={() => (confirmResetPending = true)}
          >
            Reset Fault
          </button>
        {:else}
          <button
            type="button"
            class="btn-warn"
            disabled={busySafety}
            data-testid="tx.reset_fault_confirm"
            aria-label="Confirm clearing latched Safety Controller fault"
            title="Confirm Fault Reset"
            on:click={executeResetFault}
          >
            Confirm Reset
          </button>
          <button
            type="button"
            disabled={busySafety}
            data-testid="tx.reset_fault_cancel"
            aria-label="Cancel fault reset"
            title="Keep Fault State"
            on:click={() => (confirmResetPending = false)}
          >
            Cancel
          </button>
        {/if}
      </div>

      <div class="row-wrap">
        <button
          type="button"
          class="btn-tx"
          disabled={busyKey || preflightBlocked || $daemonStatus.tx_active}
          data-testid="tx.key_btn"
          aria-label="Key transmitter through TransmitService"
          title="Key Transmitter (PTT)"
          on:click={handleKeyPtt}
        >
          {$daemonStatus.tx_active ? 'TRANSMITTING' : 'KEY TRANSMIT (PTT)'}
        </button>

        <button
          type="button"
          class="btn-danger"
          disabled={busyKey}
          data-testid="tx.unkey_btn"
          aria-label="Immediately drop transmission"
          title="Unkey Transmitter Immediately"
          on:click={handleUnkeyPtt}
        >
          UNKEY IMMEDIATELY
        </button>

        <span class="badge badge-neutral mono" data-testid="tx.tot_timer">
          TOT: {safety.tot_remaining_s}s
        </span>
      </div>
    </div>

    <div class="card stack" data-testid="tx.compliance_panel">
      <strong>Hard Floor &amp; Safety Controller Compliance</strong>
      {#if preflight}
        <div class="row-wrap">
          <span
            class={preflight.hardfloor_blocked
              ? 'badge badge-fault'
              : preflight.would_block
                ? 'badge badge-warn'
                : preflight.allowed
                  ? 'badge badge-rx'
                  : 'badge badge-warn'}
            data-testid="tx.verdict_badge"
          >
            {preflight.hardfloor_blocked
              ? 'BLOCKED BY HARD FLOOR'
              : preflight.would_block
                ? 'SIM/DUMMY: WOULD BLOCK ON ANTENNA'
                : preflight.allowed
                  ? 'PREFLIGHT READY'
                  : 'ACTION REQUIRED'}
          </span>
          {#if preflight.citation}
            <span class="badge badge-fault mono" data-testid="tx.citation_badge">
              Citation: {preflight.citation}
            </span>
          {/if}
        </div>

        <p>{preflight.band_advisory}</p>
        <div class="card-elevated row-wrap" style="justify-content: space-between;">
          <span>OET-65 Safe Distance:</span>
          <strong class="mono" data-testid="tx.exposure_gauge">
            {preflight.rf_exposure_safe_m.toFixed(2)} meters
          </strong>
        </div>

        {#if preflight.reasons.length > 0}
          <ul style="margin: 0; padding-left: 1.2rem;">
            {#each preflight.reasons as reason, idx (`reason_${idx}`)}
              <li>{reason}</li>
            {/each}
          </ul>
        {/if}

        <strong>Drive Ladder &amp; Attenuator Chain</strong>
        {#if preflight.drive_ladder.length === 0}
          <span class="muted-text">No external amplifier stages active (direct SDR exciter).</span>
        {:else}
          <div class="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Stage</th>
                  <th>In (dBm)</th>
                  <th>Atten (dB)</th>
                  <th>Out (dBm)</th>
                  <th>Status</th>
                </tr>
              </thead>
              <tbody>
                {#each preflight.drive_ladder as step (step.stage)}
                  <tr>
                    <td>{step.stage}</td>
                    <td class="mono">{step.input_dbm.toFixed(1)}</td>
                    <td class="mono">{step.attenuator_db.toFixed(1)}</td>
                    <td class="mono">{step.output_dbm.toFixed(1)}</td>
                    <td>
                      <span class={step.within_rating ? 'badge badge-rx' : 'badge badge-fault'}>
                        {step.within_rating ? 'OK' : 'OVERDRIVE'}
                      </span>
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      {:else}
        <p class="muted-text">Evaluating preflight compliance against TransmitService...</p>
      {/if}

      <div class="card-elevated stack">
        <strong>Safety Controller Interlocks</strong>
        <div class="row-wrap">
          <span class={safety.interlock_closed ? 'badge badge-rx' : 'badge badge-fault'}>
            Loop: {safety.interlock_closed ? 'Closed' : 'OPEN'}
          </span>
          <span class={safety.heartbeat_ok ? 'badge badge-rx' : 'badge badge-fault'}>
            Heartbeat: {safety.heartbeat_ok ? 'Alive' : 'LOST'}
          </span>
          <span class="badge badge-neutral mono">Temp: {safety.temp_c.toFixed(1)} C</span>
          <span class="badge badge-neutral mono">Supply: {safety.supply_v.toFixed(1)} V</span>
        </div>
        {#if safety.fault_reason}
          <span class="muted-text">Latched Fault: {safety.fault_reason}</span>
        {/if}
      </div>
    </div>
  </div>

  <div class="card stack">
    <strong>Live Transmit Audit Log</strong>
    {#if $transmitLog.length === 0}
      <p class="muted-text" data-testid="tx.log_empty">No transmit attempts logged in this session yet.</p>
    {:else}
      <div class="table-scroll">
        <table data-testid="tx.audit_log">
          <thead>
            <tr>
              <th>Time</th>
              <th>Frequency</th>
              <th>Mode</th>
              <th>Power</th>
              <th>Route</th>
              <th>Outcome</th>
              <th>Notes / Citation</th>
            </tr>
          </thead>
          <tbody>
            {#each $transmitLog as entry (entry.id)}
              <tr>
                <td class="mono">{entry.timestamp}</td>
                <td class="mono">{formatFrequencyHz(entry.freq_hz)}</td>
                <td>{entry.mode}</td>
                <td class="mono">{entry.power_w.toFixed(2)} W</td>
                <td>{entry.dummy_load ? 'Dummy Load' : 'Antenna'}</td>
                <td>
                  <span class={entry.outcome === 'BLOCKED' || entry.outcome === 'FAULT' ? 'badge badge-fault' : 'badge badge-neutral'}>
                    {entry.outcome}
                  </span>
                </td>
                <td>{entry.citation ? `${entry.citation}: ` : ''}{entry.notes}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>
</section>
