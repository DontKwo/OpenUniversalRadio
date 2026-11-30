<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { daemonStatus, refreshAllDaemonData, tuneRadio, tuningStepHz } from '../lib/stores';
  import { formatFrequencyHz } from '../lib/strings';

  let dialAngleDeg = 0;
  let dragging = false;
  let lastPointerX = 0;
  let busyPtt = false;
  let busyArm = false;

  $: safety = $daemonStatus.safety_state;
  $: telemetry = $daemonStatus.telemetry;
  $: isFault = safety.state === 'FAULT' || !safety.interlock_closed;

  function stepFrequency(steps: number): void {
    const delta = steps * $tuningStepHz;
    dialAngleDeg = (dialAngleDeg + steps * 24) % 360;
    void tuneRadio($daemonStatus.center_hz + delta);
  }

  function handleKnobWheel(event: WheelEvent): void {
    event.preventDefault();
    const direction = event.deltaY < 0 ? 1 : -1;
    stepFrequency(direction);
  }

  function handleKnobKeyDown(event: KeyboardEvent): void {
    if (event.key === 'ArrowRight' || event.key === 'ArrowUp') {
      event.preventDefault();
      stepFrequency(1);
    } else if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') {
      event.preventDefault();
      stepFrequency(-1);
    }
  }

  function handleKnobPointerDown(event: PointerEvent): void {
    dragging = true;
    lastPointerX = event.clientX;
  }

  function handleKnobPointerMove(event: PointerEvent): void {
    if (!dragging) {
      return;
    }
    const diffX = event.clientX - lastPointerX;
    if (Math.abs(diffX) >= 12) {
      const steps = diffX > 0 ? 1 : -1;
      lastPointerX = event.clientX;
      stepFrequency(steps);
    }
  }

  function handleStepSelect(event: Event): void {
    const selectEl = event.currentTarget as HTMLSelectElement;
    tuningStepHz.set(Number(selectEl.value));
  }

  function handleKnobPointerUp(): void {
    dragging = false;
  }

  async function toggleHardwareArm(): Promise<void> {
    if (busyArm) {
      return;
    }
    busyArm = true;
    try {
      const updated = await apiClient.setSafetyArm(!safety.armed);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updated }));
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyArm = false;
    }
  }

  async function toggleHardwarePtt(): Promise<void> {
    if (busyPtt) {
      return;
    }
    busyPtt = true;
    try {
      if ($daemonStatus.tx_active) {
        const res = await apiClient.transmitUnkey();
        daemonStatus.update((prev) => ({ ...prev, tx_active: res.tx_active }));
      } else {
        const res = await apiClient.transmitKey({
          freq_hz: $daemonStatus.center_hz,
          mode: $daemonStatus.mode,
          bandwidth_hz: $daemonStatus.bandwidth_hz,
          power_w: 5,
          dummy_load: telemetry.dummy_load_engaged,
          lpf_engaged: true,
          confirmation_text: '',
          station_id: 'PORTABLE',
        });
        if (!res.keyed) {
          pushToast('warn', res.message);
        }
        await refreshAllDaemonData();
      }
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyPtt = false;
    }
  }
</script>

<div class="bezel-outer" data-testid="bezel.chassis">
  <div class="bezel-chassis">
    <div class="bezel-screen" data-testid="bezel.screen">
      <slot />
    </div>

    <aside class="bezel-hardware-panel" aria-label="Portable hardware front-panel controls">
      <div class="row-wrap" style="justify-content: space-between;">
        <strong>OUR-Field 800x480</strong>
        <span class="row-wrap" data-testid="bezel.tx_led">
          <span
            class={isFault ? 'led-dot led-fault' : $daemonStatus.tx_active ? 'led-dot led-tx' : 'led-dot led-rx'}
            aria-hidden="true"
          ></span>
          <span>{isFault ? 'FAULT' : $daemonStatus.tx_active ? 'TX LED' : 'RX LED'}</span>
        </span>
      </div>

      <div
        class="vfo-dial"
        role="slider"
        tabindex="0"
        data-testid="bezel.vfo_knob"
        aria-label="Rotary VFO frequency tuning knob"
        aria-valuemin={500}
        aria-valuemax={6000000000}
        aria-valuenow={$daemonStatus.center_hz}
        title="Drag, scroll wheel, or use arrow keys to tune frequency"
        on:wheel={handleKnobWheel}
        on:keydown={handleKnobKeyDown}
        on:pointerdown={handleKnobPointerDown}
        on:pointermove={handleKnobPointerMove}
        on:pointerup={handleKnobPointerUp}
        on:pointerleave={handleKnobPointerUp}
      >
        <span class="mono">{formatFrequencyHz($daemonStatus.center_hz)}</span>
        <span class="muted-text">VFO {dialAngleDeg} deg</span>
      </div>

      <div class="row-wrap" style="justify-content: center;">
        <button
          type="button"
          data-testid="bezel.vfo_down"
          aria-label="Step frequency down"
          title="Tune Down One Step"
          on:click={() => stepFrequency(-1)}
        >
          - Step
        </button>
        <button
          type="button"
          data-testid="bezel.vfo_up"
          aria-label="Step frequency up"
          title="Tune Up One Step"
          on:click={() => stepFrequency(1)}
        >
          + Step
        </button>
      </div>

      <div class="field-group">
        <label class="field-label" for="bezel-step-select">VFO Step</label>
        <select
          id="bezel-step-select"
          data-testid="bezel.step_select"
          aria-label="Select rotary VFO tuning step size"
          title="Rotary Tuning Step Size"
          value={$tuningStepHz}
          on:change={handleStepSelect}
        >
          <option value={1000}>1 kHz</option>
          <option value={12500}>12.5 kHz</option>
          <option value={25000}>25 kHz</option>
          <option value={100000}>100 kHz</option>
          <option value={1000000}>1 MHz</option>
        </select>
      </div>

      <button
        type="button"
        class={safety.armed ? 'btn-tx' : ''}
        aria-pressed={safety.armed}
        disabled={busyArm}
        data-testid="bezel.arm_toggle"
        aria-label="Toggle guarded hardware safety arm switch"
        title="Guarded Safety Controller Arm Switch"
        on:click={toggleHardwareArm}
      >
        {safety.armed ? 'ARMED (Disarm)' : 'SAFE (Arm TX)'}
      </button>

      <button
        type="button"
        class={$daemonStatus.tx_active ? 'btn-danger' : 'btn-tx'}
        aria-pressed={$daemonStatus.tx_active}
        disabled={busyPtt}
        data-testid="bezel.ptt_trigger"
        aria-label="Hardware PTT transmit toggle trigger"
        title="Push-To-Talk Hardware Trigger via TransmitService"
        on:click={toggleHardwarePtt}
      >
        {$daemonStatus.tx_active ? 'UNKEY PTT' : 'KEY PTT'}
      </button>

      <div class="card-elevated stack" data-testid="bezel.sma_ports">
        <strong>RF Ports</strong>
        <span>RX SMA: {telemetry.active_antenna}</span>
        <span>TX Route: {telemetry.dummy_load_engaged ? '50 Ohm Dummy Load' : 'Antenna Relay'}</span>
        <span>Interlock: {safety.interlock_closed ? 'Closed' : 'OPEN'}</span>
      </div>
    </aside>
  </div>
</div>
