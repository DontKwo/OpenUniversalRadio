<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activeComplexity,
    activeTheme,
    applyThemeToDocument,
    daemonStatus,
    firmwareActiveSlot,
    firmwareCatalog,
    hasConfigBackup,
    interfacePacks,
    rawConfigYaml,
    refreshAllDaemonData,
    systemConfig,
  } from '../lib/stores';
  import { formatBytes, TOOLTIPS } from '../lib/strings';
  import { normalizeThemeId, THEME_LIST } from '../lib/theme';
  import type {
    FirmwareDryRunResult,
    FirmwareManifest,
    InterfacePack,
    PolicyMode,
    ThemeId,
    WorkbenchGenerateResult,
  } from '../lib/types';

  let yamlText = '';
  let policyMode: PolicyMode = 'open';
  let regionCode = 'US';
  let stationIdent = '';
  let licenceClass = 'unlicensed';
  let configSynced = false;
  let savingConfig = false;
  let confirmRevertPending = false;

  let halBackendInput: 'sim' | 'rtl_tcp' | 'rig_hamlib' | 'file' = 'sim';
  let halEndpointInput = '127.0.0.1:1234';
  let halStemInput = '';
  let halBusy = false;

  let fwDryRunResult: FirmwareDryRunResult | null = null;
  let runningFwDryRun = false;

  let wbPrompt = 'Decode NOAA APT weather imagery with automatic gain check';
  let wbKind: 'decoder' | 'pack' | 'theme' | 'profile' | 'modulator' = 'pack';
  let wbResult: WorkbenchGenerateResult | null = null;
  let generatingWb = false;
  let wbApproved = false;
  let activePackId = '';

  $: if ($rawConfigYaml && !yamlText) {
    yamlText = $rawConfigYaml;
  }
  $: if ($systemConfig && !configSynced) {
    policyMode = $systemConfig.policy_mode;
    regionCode = $systemConfig.region;
    stationIdent = $systemConfig.station_identifier ?? '';
    licenceClass = $systemConfig.licence_class ?? 'unlicensed';
    configSynced = true;
  }

  function selectTheme(themeId: ThemeId): void {
    applyThemeToDocument(themeId);
    pushToast('info', `Activated ${themeId} theme.`);
  }

  async function saveConfiguration(): Promise<void> {
    if (savingConfig) {
      return;
    }
    savingConfig = true;
    try {
      const baseCfg = $systemConfig ?? {
        version: '0.2.0',
        build_class: 'class1_portable' as const,
        firmware_variant: 'full',
        policy_mode: policyMode,
        region: regionCode,
        complexity: $activeComplexity,
        station_identifier: stationIdent,
        licence_class: licenceClass,
        theme_id: $activeTheme,
        radio: {
          center_hz: $daemonStatus.center_hz,
          sample_rate_hz: $daemonStatus.sample_rate_hz,
          bandwidth_hz: $daemonStatus.bandwidth_hz,
          mode: 'FM' as const,
          active_sdr: 'sdr_our_sim',
          active_antenna: $daemonStatus.telemetry.active_antenna,
          active_amplifier: null,
          active_filter: null,
          dummy_load_engaged: $daemonStatus.telemetry.dummy_load_engaged,
          squelch_db: -85,
          tx_power_limit_w: null,
          tot_seconds: 180,
        },
      };
      const nextCfg = {
        ...baseCfg,
        policy_mode: policyMode,
        region: regionCode.trim() || 'US',
        station_identifier: stationIdent.trim(),
        licence_class: licenceClass.trim() || 'unlicensed',
        theme_id: $activeTheme,
      };
      const saved = await apiClient.putConfig({ config: nextCfg });
      systemConfig.set(saved.config);
      rawConfigYaml.set(saved.raw_yaml);
      yamlText = saved.raw_yaml;
      policyMode = saved.config.policy_mode;
      regionCode = saved.config.region;
      stationIdent = saved.config.station_identifier ?? '';
      licenceClass = saved.config.licence_class ?? 'unlicensed';
      hasConfigBackup.set(Boolean(saved.has_backup ?? true));
      await refreshAllDaemonData();
      pushToast('info', 'Configuration form saved with last-good backup.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      savingConfig = false;
    }
  }

  async function applyRawYaml(): Promise<void> {
    if (savingConfig || yamlText.trim().length === 0) {
      return;
    }
    savingConfig = true;
    try {
      const saved = await apiClient.putConfig({ raw_yaml: yamlText });
      systemConfig.set(saved.config);
      rawConfigYaml.set(saved.raw_yaml);
      yamlText = saved.raw_yaml;
      policyMode = saved.config.policy_mode;
      regionCode = saved.config.region;
      stationIdent = saved.config.station_identifier ?? '';
      if (saved.config?.theme_id) {
        applyThemeToDocument(saved.config.theme_id);
      }
      hasConfigBackup.set(Boolean(saved.has_backup ?? true));
      await refreshAllDaemonData();
      pushToast('info', 'Raw YAML configuration applied with backup.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      savingConfig = false;
    }
  }

  async function connectHalBackend(): Promise<void> {
    if (halBusy) {
      return;
    }
    halBusy = true;
    try {
      const res = await apiClient.connectHal({
        backend: halBackendInput,
        endpoint: halBackendInput === 'rtl_tcp' || halBackendInput === 'rig_hamlib' ? halEndpointInput.trim() : undefined,
        stem: halBackendInput === 'file' ? halStemInput.trim() : undefined,
      });
      daemonStatus.update((prev) => ({
        ...prev,
        hal_backend: res.backend,
        hal_endpoint: res.endpoint ?? null,
        sim_active: res.simulation_active,
      }));
      await refreshAllDaemonData();
      pushToast('info', `Radio source switched to ${res.backend}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      halBusy = false;
    }
  }

  async function disconnectHalBackend(): Promise<void> {
    if (halBusy) {
      return;
    }
    halBusy = true;
    try {
      const res = await apiClient.disconnectHal();
      halBackendInput = 'sim';
      daemonStatus.update((prev) => ({
        ...prev,
        hal_backend: res.backend,
        hal_endpoint: null,
        sim_active: res.simulation_active,
      }));
      await refreshAllDaemonData();
      pushToast('info', 'Returned radio source to OUR-Sim.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      halBusy = false;
    }
  }

  function activatePack(pack: InterfacePack): void {
    activePackId = pack.id;
    applyThemeToDocument(normalizeThemeId(pack.id));
    pushToast('info', `Activated interface pack: ${pack.name}`);
  }

  async function executeRevertConfig(): Promise<void> {
    if (savingConfig) {
      return;
    }
    savingConfig = true;
    confirmRevertPending = false;
    try {
      const reverted = await apiClient.revertConfig();
      systemConfig.set(reverted.config);
      rawConfigYaml.set(reverted.raw_yaml);
      yamlText = reverted.raw_yaml;
      policyMode = reverted.config.policy_mode;
      regionCode = reverted.config.region;
      stationIdent = reverted.config.station_identifier ?? '';
      licenceClass = reverted.config.licence_class ?? 'unlicensed';
      if (reverted.config?.theme_id) {
        applyThemeToDocument(reverted.config.theme_id);
      }
      await refreshAllDaemonData();
      pushToast('info', 'Reverted to last known good configuration.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      savingConfig = false;
    }
  }

  async function runFirmwareDryRun(manifest: FirmwareManifest): Promise<void> {
    if (runningFwDryRun) {
      return;
    }
    runningFwDryRun = true;
    try {
      fwDryRunResult = await apiClient.runFirmwareDryRun({
        variant: manifest.variant,
        target_arch: manifest.target_arch,
        sha256: manifest.sha256,
      });
      pushToast('info', `Firmware dry-run verified for ${manifest.variant} (${manifest.target_arch})`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      runningFwDryRun = false;
    }
  }

  async function runWorkbenchGenerate(): Promise<void> {
    if (generatingWb || wbPrompt.trim().length < 3) {
      return;
    }
    generatingWb = true;
    wbApproved = false;
    try {
      wbResult = await apiClient.generateWorkbench({
        prompt: wbPrompt.trim(),
        kind: wbKind,
        run_in_sim: true,
      });
      pushToast('info', `Generated ${wbResult.artifact_name}; review permissions diff below.`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      generatingWb = false;
    }
  }

  function approveWorkbenchArtifact(): void {
    if (!wbResult) {
      return;
    }
    wbApproved = true;
    if (wbKind === 'pack' || wbKind === 'theme') {
      interfacePacks.update((prev) => [
        {
          id: `wb_${Date.now()}`,
          name: wbResult?.artifact_name ?? 'Workbench Pack',
          version: '0.2.0',
          author: 'Template Workbench (Approved)',
          license: 'MIT',
          screen_sizes: ['desktop', 'mobile'],
          permissions: wbResult?.requested_permissions ?? [],
          tokens: {},
        },
        ...prev,
      ]);
    }
    pushToast('info', `Approved and staged ${wbResult.artifact_name}.`);
  }
</script>

<section class="stack" aria-label="Settings, Radio Source, Themes, Firmware, and Template Workbench">
  <div class="panel stack" data-testid="settings.hal_card">
    <div class="row-wrap" style="justify-content: space-between;">
      <strong>Hardware Radio Source (HAL)</strong>
      <span class="badge badge-neutral mono" data-testid="settings.hal_status">
        Active: {$daemonStatus.hal_backend}{$daemonStatus.hal_endpoint ? ` (${$daemonStatus.hal_endpoint})` : ''}
      </span>
    </div>
    <div class="row-wrap">
      <div class="field-group">
        <label class="field-label" for="settings.hal_select">Backend Driver</label>
        <select
          id="settings.hal_select"
          data-testid="settings.hal_select"
          aria-label="Select live hardware or simulator HAL backend"
          title={TOOLTIPS.settingsHalSelect}
          bind:value={halBackendInput}
          on:change={() => {
            if (halBackendInput === 'rtl_tcp') halEndpointInput = '127.0.0.1:1234';
            if (halBackendInput === 'rig_hamlib') halEndpointInput = '127.0.0.1:4532';
          }}
        >
          <option value="sim">OUR-Sim (Built-In Digital Twin)</option>
          <option value="rtl_tcp">RTL-SDR (rtl_tcp TCP/IP)</option>
          <option value="rig_hamlib">Rig Control (Hamlib rigctld)</option>
          <option value="file">SigMF IQ Recording Replay</option>
        </select>
      </div>

      {#if halBackendInput === 'rtl_tcp' || halBackendInput === 'rig_hamlib'}
        <div class="field-group" style="flex: 1;">
          <label class="field-label" for="settings.hal_endpoint">Host : Port Endpoint</label>
          <input
            id="settings.hal_endpoint"
            type="text"
            class="mono"
            data-testid="settings.hal_endpoint"
            aria-label="Network host and port for radio hardware server"
            title={TOOLTIPS.settingsHalEndpoint}
            bind:value={halEndpointInput}
          />
        </div>
      {:else if halBackendInput === 'file'}
        <div class="field-group" style="flex: 1;">
          <label class="field-label" for="settings.hal_stem">Recording Stem</label>
          <input
            id="settings.hal_stem"
            type="text"
            class="mono"
            data-testid="settings.hal_stem"
            aria-label="Saved SigMF recording stem name"
            title={TOOLTIPS.settingsHalStem}
            placeholder="rewind_2026..."
            bind:value={halStemInput}
          />
        </div>
      {/if}

      <button
        type="button"
        class="btn-primary"
        disabled={halBusy}
        data-testid="settings.hal_connect"
        aria-label="Connect selected hardware radio backend"
        title={TOOLTIPS.settingsHalConnect}
        on:click={connectHalBackend}
      >
        {halBusy ? 'Connecting...' : 'Switch Radio Source'}
      </button>

      <button
        type="button"
        disabled={halBusy || $daemonStatus.hal_backend === 'our_sim'}
        data-testid="settings.hal_disconnect"
        aria-label="Disconnect live radio hardware and return to OUR-Sim"
        title={TOOLTIPS.settingsHalDisconnect}
        on:click={disconnectHalBackend}
      >
        Return to OUR-Sim
      </button>
    </div>
  </div>

  <div class="panel stack">
    <strong>Interface Pack Theme Switcher (WCAG AA/AAA)</strong>
    <div class="grid-panels" data-testid="settings.theme_grid">
      {#each THEME_LIST as pack (pack.id)}
        <button
          type="button"
          class={$activeTheme === pack.id ? 'btn-active stack' : 'stack'}
          style="align-items: flex-start; text-align: left;"
          aria-pressed={$activeTheme === pack.id}
          data-testid="settings.theme_btn"
          data-item={pack.id}
          aria-label={`Activate ${pack.name} interface theme`}
          title={pack.description}
          on:click={() => selectTheme(pack.id)}
        >
          <strong>{pack.name}</strong>
          <span class="muted-text">{pack.description}</span>
        </button>
      {/each}
    </div>
  </div>

  <div class="grid-two">
    <div class="panel stack">
      <strong>Single-Config Policy &amp; YAML Editor</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="settings.policy_select">Policy Mode</label>
          <select
            id="settings.policy_select"
            data-testid="settings.policy_select"
            aria-label="Select regulatory policy enforcement mode"
            title={TOOLTIPS.settingsPolicySelect}
            bind:value={policyMode}
          >
            <option value="open">Open (Hard Floor + Advisory)</option>
            <option value="strict">Strict (Band Plan Enforced)</option>
            <option value="classroom">Classroom (Sim TX Only)</option>
            <option value="receive_only">Receive-Only</option>
          </select>
        </div>

        <div class="field-group">
          <label class="field-label" for="settings.region_input">Region</label>
          <input
            id="settings.region_input"
            type="text"
            list="settings-region-options"
            data-testid="settings.region_input"
            aria-label="Regulatory region code"
            title={TOOLTIPS.settingsRegionInput}
            bind:value={regionCode}
          />
          <datalist id="settings-region-options">
            <option value="US"></option>
            <option value="IARU_R1"></option>
          </datalist>
        </div>

        <div class="field-group">
          <label class="field-label" for="settings.station_id_input">Station ID</label>
          <input
            id="settings.station_id_input"
            type="text"
            data-testid="settings.station_id_input"
            aria-label="Optional station callsign identifier"
            title={TOOLTIPS.settingsStationId}
            bind:value={stationIdent}
          />
        </div>

        <div class="field-group">
          <label class="field-label" for="settings.licence_class">Licence Class</label>
          <select
            id="settings.licence_class"
            data-testid="settings.licence_class"
            aria-label="Operator amateur licence class"
            title="Select operator amateur licence class for real TX gate checks"
            bind:value={licenceClass}
          >
            <option value="unlicensed">Unlicensed (RX / Sim Only)</option>
            <option value="technician">US Technician</option>
            <option value="general">US General</option>
            <option value="extra">US Amateur Extra</option>
            <option value="foundation">IARU Foundation</option>
            <option value="intermediate">IARU Intermediate</option>
            <option value="full">IARU Full / CEPT HAREC</option>
          </select>
        </div>
      </div>

      <div class="field-group">
        <label class="field-label" for="settings.yaml_editor">Live YAML Configuration</label>
        <textarea
          id="settings.yaml_editor"
          rows="8"
          class="mono"
          data-testid="settings.yaml_editor"
          aria-label="Raw YAML single system configuration editor"
          title={TOOLTIPS.settingsYamlEditor}
          bind:value={yamlText}
        ></textarea>
      </div>

      <div class="row-wrap">
        <button
          type="button"
          class="btn-primary"
          disabled={savingConfig}
          data-testid="settings.save_config"
          aria-label="Save policy, region, station ID, and active theme"
          title={TOOLTIPS.settingsSaveConfig}
          on:click={saveConfiguration}
        >
          {savingConfig ? 'Saving...' : 'Save Configuration'}
        </button>

        <button
          type="button"
          disabled={savingConfig || yamlText.trim().length === 0}
          data-testid="settings.apply_yaml"
          aria-label="Validate and apply raw YAML configuration editor contents"
          title={TOOLTIPS.settingsApplyYaml}
          on:click={applyRawYaml}
        >
          Apply Raw YAML
        </button>

        {#if !confirmRevertPending}
          <button
            type="button"
            class="btn-danger"
            disabled={savingConfig}
            data-testid="settings.revert_btn"
            aria-label="Revert to last known good configuration"
            title={TOOLTIPS.settingsRevertBtn}
            on:click={() => (confirmRevertPending = true)}
          >
            Revert to Last Good Config
          </button>
        {:else}
          <button
            type="button"
            class="btn-danger"
            disabled={savingConfig}
            data-testid="settings.revert_confirm"
            aria-label="Confirm revert to last good configuration"
            title={TOOLTIPS.settingsRevertConfirm}
            on:click={executeRevertConfig}
          >
            Confirm Rollback
          </button>
          <button
            type="button"
            data-testid="settings.revert_cancel"
            aria-label="Cancel configuration rollback"
            title={TOOLTIPS.settingsRevertCancel}
            on:click={() => (confirmRevertPending = false)}
          >
            Cancel
          </button>
        {/if}
      </div>
      {#if $hasConfigBackup}
        <span class="muted-text">Last known good backup is armed for instant rollback.</span>
      {/if}
    </div>

    <div class="panel stack">
      <div class="row-wrap" style="justify-content: space-between;">
        <strong>Firmware Manager &amp; A/B Reflasher</strong>
        <span class="badge badge-neutral mono" data-testid="settings.fw_slot">
          Active Boot Slot: {$firmwareActiveSlot} (Tryboot A/B)
        </span>
      </div>

      {#if $firmwareCatalog.length === 0}
        <p class="muted-text" data-testid="settings.fw_empty">
          No firmware manifests fetched from daemon yet.
        </p>
      {:else}
        <div class="stack" data-testid="settings.fw_list">
          {#each $firmwareCatalog as fw (`${fw.variant}_${fw.target_arch}`)}
            <div class="panel-elevated row-wrap" style="justify-content: space-between;">
              <div class="stack" style="gap: 0.15rem;">
                <strong>{fw.variant} ({fw.target_arch}) v{fw.version}</strong>
                <span class="mono muted-text">
                  Method: {fw.flash_method} | {formatBytes(fw.size_bytes)} | Rollback: {fw.rollback_capable ? 'Yes' : 'No'}
                </span>
                <span class="mono muted-text">SHA-256: {fw.sha256.slice(0, 16)}...</span>
              </div>
              <button
                type="button"
                class="btn-primary"
                disabled={runningFwDryRun}
                data-testid="settings.fw_dryrun_btn"
                data-item={`${fw.variant}_${fw.target_arch}`}
                aria-label={`Verify SHA-256 and simulate A/B flash dry-run for ${fw.variant}`}
                title={TOOLTIPS.settingsFwDryRun}
                on:click={() => runFirmwareDryRun(fw)}
              >
                {runningFwDryRun ? 'Verifying...' : 'Dry-Run Flash'}
              </button>
            </div>
          {/each}
        </div>
      {/if}

      {#if fwDryRunResult}
        <div class="panel-elevated stack" data-testid="settings.fw_dryrun_result">
          <div class="row-wrap">
            <span class={fwDryRunResult.verified ? 'badge badge-rx' : 'badge badge-fault'}>
              {fwDryRunResult.verified ? 'SHA-256 VERIFIED' : 'VERIFICATION FAILED'}
            </span>
            <span class="mono">Slot {fwDryRunResult.from_slot} -&gt; {fwDryRunResult.to_slot}</span>
            <span class="badge badge-neutral">
              Rollback Armed: {fwDryRunResult.rollback_armed ? 'YES' : 'NO'}
            </span>
          </div>
          <span>{fwDryRunResult.message}</span>
        </div>
      {/if}
    </div>
  </div>

  <div class="grid-two">
    <div class="panel stack">
      <strong>Template Workbench (Prompt-to-Artifact with Permissions Diff)</strong>
      <div class="row-wrap">
        <div class="field-group" style="flex: 1;">
          <label class="field-label" for="settings.wb_prompt">Plain-Language Prompt</label>
          <input
            id="settings.wb_prompt"
            type="text"
            data-testid="settings.wb_prompt"
            aria-label="Describe radio decoder, pack, theme, or profile to generate"
            title={TOOLTIPS.settingsWbPrompt}
            bind:value={wbPrompt}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="settings.wb_kind">Artifact Kind</label>
          <select
            id="settings.wb_kind"
            data-testid="settings.wb_kind"
            aria-label="Select artifact category to generate"
            title={TOOLTIPS.settingsWbKind}
            bind:value={wbKind}
          >
            <option value="pack">Task / Interface Pack</option>
            <option value="decoder">Decoder</option>
            <option value="theme">Theme Pack</option>
            <option value="profile">Hardware Profile</option>
            <option value="modulator">Modulator (TX Review)</option>
          </select>
        </div>
      </div>

      <button
        type="button"
        class="btn-primary"
        disabled={generatingWb}
        data-testid="settings.wb_generate"
        aria-label="Generate artifact and inspect permissions diff in OUR-Sim"
        title={TOOLTIPS.settingsWbGenerate}
        on:click={runWorkbenchGenerate}
      >
        {generatingWb ? 'Generating & Simulating...' : 'Generate & Sim-Verify'}
      </button>

      {#if wbResult}
        <div class="panel-elevated stack" data-testid="settings.wb_result">
          <div class="row-wrap" style="justify-content: space-between;">
            <strong>{wbResult.artifact_name} ({wbResult.artifact_kind})</strong>
            <span class={wbResult.sim_verified ? 'badge badge-rx' : 'badge badge-warn'}>
              {wbResult.sim_verified ? 'OUR-Sim Verified' : 'Sim Check Pending'}
            </span>
          </div>
          <span>{wbResult.summary}</span>

          <div class="row-wrap" data-testid="settings.wb_permissions_diff">
            <strong>Permissions Diff:</strong>
            {#each wbResult.added_permissions as addedPerm (`add_${addedPerm}`)}
              <span class="badge badge-warn">+ {addedPerm}</span>
            {/each}
            {#each wbResult.requested_permissions as reqPerm (`req_${reqPerm}`)}
              <span class="badge badge-neutral">Req: {reqPerm}</span>
            {/each}
            {#each wbResult.removed_permissions as remPerm (`rem_${remPerm}`)}
              <span class="badge badge-rx">- {remPerm}</span>
            {/each}
          </div>

          <pre class="panel mono" style="overflow-x: auto; margin: 0; font-size: 0.85rem;">{wbResult.code_preview}</pre>

          <div class="row-wrap">
            <button
              type="button"
              class="btn-primary"
              disabled={wbApproved}
              data-testid="settings.wb_approve"
              aria-label="Approve permissions diff and stage artifact"
              title={TOOLTIPS.settingsWbApprove}
              on:click={approveWorkbenchArtifact}
            >
              {wbApproved ? 'Permissions Approved' : 'Approve Permissions Diff'}
            </button>
            <button
              type="button"
              data-testid="settings.wb_discard"
              aria-label="Discard generated workbench preview"
              title={TOOLTIPS.settingsWbDiscard}
              on:click={() => {
                wbResult = null;
                wbApproved = false;
              }}
            >
              Discard
            </button>
          </div>
        </div>
      {/if}
    </div>

    <div class="panel stack">
      <strong>Installed Interface Packs &amp; Permissions</strong>
      {#if $interfacePacks.length === 0}
        <p class="muted-text" data-testid="settings.packs_empty">
          Default built-in packs active. Connect to our-daemon to inspect installed pack manifests.
        </p>
      {:else}
        <div class="stack" data-testid="settings.packs_list">
          {#each $interfacePacks as pack (pack.id)}
            <div class="panel-elevated stack">
              <div class="row-wrap" style="justify-content: space-between;">
                <div>
                  <strong>{pack.name} v{pack.version}</strong>
                  <span class="muted-text"> by {pack.author}</span>
                </div>
                <button
                  type="button"
                  class={activePackId === pack.id ? 'btn-active' : ''}
                  aria-pressed={activePackId === pack.id}
                  data-testid="settings.pack_activate_btn"
                  data-item={pack.id}
                  aria-label={`Activate interface pack ${pack.name}`}
                  title={`Activate ${pack.name}`}
                  on:click={() => activatePack(pack)}
                >
                  {activePackId === pack.id ? 'Active' : 'Activate'}
                </button>
              </div>
              <div class="row-wrap">
                {#each pack.permissions as perm (`${pack.id}_${perm}`)}
                  <span class="badge badge-neutral">{perm}</span>
                {/each}
              </div>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</section>
