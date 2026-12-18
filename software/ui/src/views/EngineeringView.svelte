<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import { computeNonOverlappingLabels } from '../lib/geometry';
  import { daemonStatus, profileList } from '../lib/stores';
  import { TOOLTIPS } from '../lib/strings';
  import type {
    LinkBudgetResult,
    PlanResult,
    PowerBudgetResult,
    RfExposureResult,
  } from '../lib/types';

  let expPowerW = 50;
  let expGainDbi = 3;
  let expFreqMhz = 146.52;
  let expDistanceM = 3.0;
  let expDuty = 0.5;
  let expResult: RfExposureResult | null = null;

  let linkTxDbm = 37;
  let linkTxGain = 3;
  let linkRxGain = 3;
  let linkFreqMhz = 146.52;
  let linkDistKm = 25;
  let linkBwHz = 12500;
  let linkNfDb = 4;
  let linkReqSnr = 10;
  let linkResult: LinkBudgetResult | null = null;

  let pwrTxW = 100;
  let pwrEff = 0.5;
  let pwrSupplyV = 13.8;
  let pwrCableM = 2.0;
  let pwrAwg = 10;
  let pwrBatteryWh = 600;
  let pwrDuty = 0.25;
  let pwrAmbientC = 25;
  let pwrResult: PowerBudgetResult | null = null;

  let twinFreqMhz = 146.52;
  let twinAntennaId = 'ant_telescopic_whip';
  let twinAntennaInitialized = false;
  let twinResult: PlanResult | null = null;
  let busyTool = false;

  $: if (!twinAntennaInitialized && $daemonStatus.telemetry.active_antenna) {
    twinAntennaId = $daemonStatus.telemetry.active_antenna;
    twinAntennaInitialized = true;
  }
  $: antennas = $profileList.filter((item) => item.kind === 'antenna');
  $: swrPoints = [1.0, 1.15, 1.3, 1.55, 2.0, 2.75].map((swrVal, idx) => ({
    idx,
    freqLabel: `${(twinFreqMhz - 5 + idx * 2).toFixed(1)}`,
    swr: idx === 2 ? Math.max(1.05, twinResult?.expected_swr ?? 1.2) : swrVal,
  }));
  $: swrAxisLabels = computeNonOverlappingLabels(
    swrPoints.map((pt) => ({
      id: `swr_${pt.idx}`,
      text: pt.freqLabel,
      anchorX: 49 + pt.idx * 52,
      anchorY: 138,
      boxWidth: 42,
      boxHeight: 14,
    })),
    360,
    150,
    2,
  );

  async function computeExposure(): Promise<void> {
    busyTool = true;
    try {
      expResult = await apiClient.calcRfExposure({
        power_w: expPowerW,
        antenna_gain_dbi: expGainDbi,
        freq_mhz: expFreqMhz,
        distance_m: expDistanceM,
        duty_cycle: expDuty,
      });
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyTool = false;
    }
  }

  async function computeLink(): Promise<void> {
    busyTool = true;
    try {
      linkResult = await apiClient.calcLinkBudget({
        tx_power_dbm: linkTxDbm,
        tx_gain_dbi: linkTxGain,
        rx_gain_dbi: linkRxGain,
        freq_mhz: linkFreqMhz,
        distance_km: linkDistKm,
        bandwidth_hz: linkBwHz,
        noise_figure_db: linkNfDb,
        required_snr_db: linkReqSnr,
      });
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyTool = false;
    }
  }

  async function computePower(): Promise<void> {
    busyTool = true;
    try {
      pwrResult = await apiClient.calcPowerBudget({
        tx_power_w: pwrTxW,
        efficiency: pwrEff,
        supply_v: pwrSupplyV,
        cable_length_m: pwrCableM,
        awg: pwrAwg,
        battery_wh: pwrBatteryWh,
        duty_cycle: pwrDuty,
        ambient_c: pwrAmbientC,
      });
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyTool = false;
    }
  }

  async function runDigitalTwin(): Promise<void> {
    busyTool = true;
    try {
      twinResult = await apiClient.runPlan({
        freq_hz: twinFreqMhz * 1_000_000,
        mode: $daemonStatus.mode,
        active_antenna: twinAntennaId,
      });
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      busyTool = false;
    }
  }
</script>

<section class="stack" aria-label="RF Engineering Calculators and Digital Twin">
  <div class="grid-two">
    <div class="panel stack">
      <strong>FCC OET-65 RF Exposure Calculator</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="eng.exp_power">Power (W)</label>
          <input
            id="eng.exp_power"
            type="number"
            step="any"
            data-testid="eng.exp_power"
            aria-label="RF output power in watts"
            title={TOOLTIPS.engExpPower}
            bind:value={expPowerW}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.exp_gain">Gain (dBi)</label>
          <input
            id="eng.exp_gain"
            type="number"
            step="any"
            data-testid="eng.exp_gain"
            aria-label="Antenna gain in dBi"
            title={TOOLTIPS.engExpGain}
            bind:value={expGainDbi}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.exp_freq">Freq (MHz)</label>
          <input
            id="eng.exp_freq"
            type="number"
            step="any"
            data-testid="eng.exp_freq"
            aria-label="Frequency in MHz"
            title={TOOLTIPS.engExpFreq}
            bind:value={expFreqMhz}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.exp_dist">Test Dist (m)</label>
          <input
            id="eng.exp_dist"
            type="number"
            step="any"
            data-testid="eng.exp_dist"
            aria-label="Evaluation distance in meters"
            title={TOOLTIPS.engExpDist}
            bind:value={expDistanceM}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
      </div>
      <button
        type="button"
        class="btn-primary"
        disabled={busyTool}
        data-testid="eng.exp_calc"
        aria-label="Compute FCC OET-65 safe distance"
        title={TOOLTIPS.engExpCalc}
        on:click={computeExposure}
      >
        Compute Safe Distance
      </button>
      {#if expResult}
        <div class="panel-elevated stack mono" data-testid="eng.exp_result">
          <span>Power Density: {expResult.power_density_mw_cm2.toFixed(4)} mW/cm^2</span>
          <span>Uncontrolled Safe Dist: {expResult.safe_distance_uncontrolled_m.toFixed(2)} m</span>
          <span>Controlled Safe Dist: {expResult.safe_distance_controlled_m.toFixed(2)} m</span>
          <span>Status: {expResult.compliant_at_test_distance ? 'COMPLIANT' : 'EXCEEDS LIMIT'}</span>
        </div>
      {/if}
    </div>

    <div class="panel stack">
      <strong>Link Budget &amp; Path Loss</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="eng.link_tx_dbm">TX (dBm)</label>
          <input
            id="eng.link_tx_dbm"
            type="number"
            step="any"
            data-testid="eng.link_tx_dbm"
            aria-label="Transmit power in dBm"
            title={TOOLTIPS.engLinkTxDbm}
            bind:value={linkTxDbm}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.link_freq">Freq (MHz)</label>
          <input
            id="eng.link_freq"
            type="number"
            step="any"
            data-testid="eng.link_freq"
            aria-label="Link frequency in MHz"
            title={TOOLTIPS.engLinkFreq}
            bind:value={linkFreqMhz}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.link_dist">Distance (km)</label>
          <input
            id="eng.link_dist"
            type="number"
            step="any"
            data-testid="eng.link_dist"
            aria-label="Path distance in kilometers"
            title={TOOLTIPS.engLinkDist}
            bind:value={linkDistKm}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
      </div>
      <button
        type="button"
        class="btn-primary"
        disabled={busyTool}
        data-testid="eng.link_calc"
        aria-label="Compute free space path loss and link margin"
        title={TOOLTIPS.engLinkCalc}
        on:click={computeLink}
      >
        Compute Link Budget
      </button>
      {#if linkResult}
        <div class="panel-elevated stack mono" data-testid="eng.link_result">
          <span>FSPL: {linkResult.fspl_db.toFixed(1)} dB | EIRP: {linkResult.eirp_dbm.toFixed(1)} dBm</span>
          <span>RX Signal: {linkResult.rx_power_dbm.toFixed(1)} dBm | SNR: {linkResult.snr_db.toFixed(1)} dB</span>
          <span>Link Margin: {linkResult.link_margin_db.toFixed(1)} dB</span>
        </div>
      {/if}
    </div>

    <div class="panel stack">
      <strong>DC Power, AWG Voltage Drop &amp; Runtime</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="eng.pwr_tx_w">RF Out (W)</label>
          <input
            id="eng.pwr_tx_w"
            type="number"
            step="any"
            data-testid="eng.pwr_tx_w"
            aria-label="RF output power in watts"
            title={TOOLTIPS.engPwrTxW}
            bind:value={pwrTxW}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.pwr_supply_v">Supply (V)</label>
          <input
            id="eng.pwr_supply_v"
            type="number"
            step="any"
            data-testid="eng.pwr_supply_v"
            aria-label="DC supply voltage"
            title={TOOLTIPS.engPwrSupplyV}
            bind:value={pwrSupplyV}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.pwr_awg">Cable AWG</label>
          <input
            id="eng.pwr_awg"
            type="number"
            data-testid="eng.pwr_awg"
            aria-label="Wire gauge AWG"
            title={TOOLTIPS.engPwrAwg}
            bind:value={pwrAwg}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.pwr_battery_wh">Battery (Wh)</label>
          <input
            id="eng.pwr_battery_wh"
            type="number"
            step="any"
            data-testid="eng.pwr_battery_wh"
            aria-label="Battery usable watt hours"
            title={TOOLTIPS.engPwrBatteryWh}
            bind:value={pwrBatteryWh}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
      </div>
      <button
        type="button"
        class="btn-primary"
        disabled={busyTool}
        data-testid="eng.pwr_calc"
        aria-label="Compute DC current, voltage drop, and runtime"
        title={TOOLTIPS.engPwrCalc}
        on:click={computePower}
      >
        Compute Power Budget
      </button>
      {#if pwrResult}
        <div class="panel-elevated stack mono" data-testid="eng.pwr_result">
          <span>DC Current: {pwrResult.dc_current_a.toFixed(1)} A | Drop: {pwrResult.voltage_drop_v.toFixed(2)} V</span>
          <span>Battery Runtime: {pwrResult.battery_runtime_hours.toFixed(2)} h | PA Rise: {pwrResult.thermal_rise_c.toFixed(1)} C</span>
          <span>Conductor Check: {pwrResult.wire_safe ? 'SAFE' : 'UNDERSIZED WIRE'}</span>
        </div>
      {/if}
    </div>

    <div class="panel stack">
      <strong>Station Digital Twin &amp; Virtual SWR Sweep</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="eng.twin_freq">Test Freq (MHz)</label>
          <input
            id="eng.twin_freq"
            type="number"
            step="any"
            data-testid="eng.twin_freq"
            aria-label="Digital twin test frequency MHz"
            title={TOOLTIPS.engTwinFreq}
            bind:value={twinFreqMhz}
            on:wheel|preventDefault={(evt) => evt.currentTarget.blur()}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="eng.twin_antenna">Antenna Profile</label>
          <select
            id="eng.twin_antenna"
            data-testid="eng.twin_antenna"
            aria-label="Select antenna profile for digital twin check"
            title={TOOLTIPS.engTwinAntenna}
            bind:value={twinAntennaId}
          >
            {#if antennas.length === 0}
              <option value="ant_telescopic_whip">Telescopic Whip</option>
              <option value="ant_adsb_1090">1090 MHz ADS-B Collinear</option>
            {:else}
              {#each antennas as ant (ant.id)}
                <option value={ant.id}>{ant.name}</option>
              {/each}
            {/if}
          </select>
        </div>
      </div>

      <button
        type="button"
        class="btn-primary"
        disabled={busyTool}
        data-testid="eng.twin_run"
        aria-label="Run Station Digital Twin signal chain plan"
        title={TOOLTIPS.engTwinRun}
        on:click={runDigitalTwin}
      >
        Evaluate Station Twin
      </button>

      {#if twinResult}
        <div class="panel-elevated stack" data-testid="eng.twin_result">
          <div>
            <strong>Suitability:</strong> {twinResult.antenna_score} ({twinResult.antenna_reason})
          </div>
          <div class="mono">Expected SWR: {twinResult.expected_swr.toFixed(2)}:1</div>
        </div>
      {/if}

      <svg
        width="100%"
        viewBox="0 0 360 150"
        class="swr-chart-svg"
        role="img"
        aria-label="Virtual SWR analyzer sweep chart"
        data-testid="eng.swr_svg"
      >
        <line x1="25" y1="120" x2="345" y2="120" stroke="var(--border-subtle)" stroke-width="1" />
        <line x1="25" y1="60" x2="345" y2="60" stroke="var(--tx-highlight)" stroke-width="1" stroke-dasharray="4 4" />
        <text x="30" y="54" fill="var(--tx-text)" font-size="12">2.0:1 Limit</text>
        {#each swrPoints as pt (pt.idx)}
          <rect
            x={35 + pt.idx * 52}
            y={Math.max(20, 120 - (pt.swr - 1.0) * 45)}
            width="28"
            height={Math.min(100, Math.max(8, (pt.swr - 1.0) * 45))}
            fill={pt.swr >= 2.0 ? 'var(--danger-fill)' : 'var(--accent-primary)'}
          />
        {/each}
        {#each swrAxisLabels as lbl (lbl.id)}
          <text x={lbl.x} y={lbl.y} text-anchor="middle" fill="var(--text-muted)" font-size="12">{lbl.text}</text>
        {/each}
      </svg>
    </div>
  </div>
</section>
