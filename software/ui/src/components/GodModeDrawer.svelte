<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activeScenarioId,
    daemonStatus,
    profileList,
    refreshAllDaemonData,
    showGodModeDrawer,
    simScenarios,
  } from '../lib/stores';

  let busy = false;
  let selectedScenarioId = '';
  let selectedAntennaId = 'ant_telescopic_whip';

  $: if ($daemonStatus.telemetry.active_antenna) {
    selectedAntennaId = $daemonStatus.telemetry.active_antenna;
  }
  $: if ($activeScenarioId) {
    selectedScenarioId = $activeScenarioId;
  } else if (!selectedScenarioId && $simScenarios.length > 0) {
    selectedScenarioId = $daemonStatus.telemetry.active_scenario ?? $simScenarios[0].id;
  }
  $: antennaProfiles = $profileList.filter((profile) => profile.kind === 'antenna');

  function closeDrawer(): void {
    showGodModeDrawer.set(false);
  }

  function handleWindowKey(event: KeyboardEvent): void {
    if (event.key === 'Escape' && $showGodModeDrawer) {
      closeDrawer();
    }
  }

  async function applyScenario(event: Event): Promise<void> {
    const nextScenario = (event.currentTarget as HTMLSelectElement).value;
    selectedScenarioId = nextScenario;
    busy = true;
    try {
      await apiClient.setSimScenario(nextScenario);
      await refreshAllDaemonData();
      pushToast('info', `Simulator scenario switched to ${nextScenario}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busy = false;
    }
  }

  async function applyAntenna(nextAntenna: string, dummyLoad: boolean): Promise<void> {
    busy = true;
    try {
      const updated = await apiClient.setSimAntenna(nextAntenna, dummyLoad);
      daemonStatus.update((prev) => ({
        ...prev,
        telemetry: {
          ...prev.telemetry,
          active_antenna: updated.active_antenna,
          dummy_load_engaged: updated.dummy_load_engaged,
        },
      }));
      await refreshAllDaemonData();
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busy = false;
    }
  }

  async function handleAntennaSelect(event: Event): Promise<void> {
    const selectEl = event.currentTarget as HTMLSelectElement;
    await applyAntenna(selectEl.value, $daemonStatus.telemetry.dummy_load_engaged);
  }

  async function triggerFault(faultKind: string, active: boolean): Promise<void> {
    busy = true;
    try {
      const updatedSafety = await apiClient.injectSimFault(faultKind, active);
      daemonStatus.update((prev) => ({ ...prev, safety_state: updatedSafety }));
      await refreshAllDaemonData();
      pushToast(active ? 'warn' : 'info', active ? `Injected simulator fault: ${faultKind}` : 'Cleared simulator faults');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window on:keydown={handleWindowKey} />

{#if $showGodModeDrawer}
  <div
    class="drawer-backdrop"
    role="presentation"
    on:click|self={closeDrawer}
  >
    <div
      class="drawer-panel stack"
      role="dialog"
      aria-modal="true"
      aria-labelledby="godmode-title"
      data-testid="godmode.drawer"
    >
      <div class="row-wrap" style="justify-content: space-between;">
        <h2 id="godmode-title">OUR-Sim God-Mode Panel</h2>
        <button
          type="button"
          data-testid="godmode.close"
          aria-label="Close God-Mode Simulator drawer"
          title="Close Simulator Drawer"
          on:click={closeDrawer}
        >
          Close
        </button>
      </div>

      <div class="field-group">
        <label class="field-label" for="godmode-scenario">RF World Scenario</label>
        <select
          id="godmode-scenario"
          disabled={busy || $simScenarios.length === 0}
          data-testid="godmode.scenario_select"
          aria-label="Select OUR-Sim RF world scenario"
          title="Switch Active Virtual RF Scenario"
          value={selectedScenarioId}
          on:change={applyScenario}
        >
          {#if $simScenarios.length === 0}
            <option value="">No scenarios loaded</option>
          {:else}
            {#each $simScenarios as scenario (scenario.id)}
              <option value={scenario.id}>{scenario.title}</option>
            {/each}
          {/if}
        </select>
      </div>

      <div class="field-group">
        <label class="field-label" for="godmode-antenna">Connected Virtual Antenna</label>
        <select
          id="godmode-antenna"
          disabled={busy}
          data-testid="godmode.antenna_select"
          aria-label="Swap virtual antenna profile"
          title="Swap Active Virtual Antenna"
          value={selectedAntennaId}
          on:change={handleAntennaSelect}
        >
          {#if antennaProfiles.length === 0}
            <option value="ant_telescopic_whip">Telescopic Whip</option>
            <option value="ant_adsb_1090">1090 MHz ADS-B Collinear</option>
            <option value="ant_efhw_wire">EFHW Multiband Wire</option>
          {:else}
            {#each antennaProfiles as ant (ant.id)}
              <option value={ant.id}>{ant.name}</option>
            {/each}
          {/if}
        </select>
      </div>

      <button
        type="button"
        class={$daemonStatus.telemetry.dummy_load_engaged ? 'btn-active' : ''}
        disabled={busy}
        data-testid="godmode.dummy_load_toggle"
        aria-label="Toggle 50 Ohm dummy load relay"
        title="Toggle T/R Dummy Load Relay in OUR-Sim"
        on:click={() => applyAntenna(selectedAntennaId, !$daemonStatus.telemetry.dummy_load_engaged)}
      >
        {$daemonStatus.telemetry.dummy_load_engaged ? 'Dummy Load Relay: ENGAGED' : 'Dummy Load Relay: BYPASSED (Antenna)'}
      </button>

      <div class="card-elevated stack">
        <strong>Inject Virtual Hardware Faults</strong>
        <button
          type="button"
          class="btn-danger"
          disabled={busy}
          data-testid="godmode.fault_swr"
          aria-label="Inject high SWR spike fault"
          title="Simulate SWR > 3.0 Trip on Safety Controller"
          on:click={() => triggerFault('swr_spike', true)}
        >
          Inject SWR Spike
        </button>

        <button
          type="button"
          class="btn-danger"
          disabled={busy}
          data-testid="godmode.fault_interlock"
          aria-label="Inject open interlock loop fault"
          title="Simulate Open DE-9 Hardware Interlock Loop"
          on:click={() => triggerFault('open_interlock', true)}
        >
          Open Interlock Loop
        </button>

        <button
          type="button"
          class="btn-danger"
          disabled={busy}
          data-testid="godmode.fault_heartbeat"
          aria-label="Inject host heartbeat loss fault"
          title="Simulate Host Watchdog Heartbeat Loss"
          on:click={() => triggerFault('heartbeat_loss', true)}
        >
          Simulate Heartbeat Loss
        </button>

        <button
          type="button"
          class="btn-danger"
          disabled={busy}
          data-testid="godmode.fault_overtemp"
          aria-label="Inject PA overtemperature fault"
          title="Simulate Amplifier Overtemperature Shutdown"
          on:click={() => triggerFault('overtemp', true)}
        >
          Inject PA Overtemp
        </button>

        <button
          type="button"
          class="btn-primary"
          disabled={busy}
          data-testid="godmode.fault_clear"
          aria-label="Clear all injected simulator faults"
          title="Clear Virtual Hardware Faults"
          on:click={() => triggerFault('clear', false)}
        >
          Clear All Faults
        </button>
      </div>
    </div>
  </div>
{/if}
