<script lang="ts">
  import { apiClient } from '../lib/api';
  import { pushToast, toFriendlyError } from '../lib/errors';
  import {
    activeTheme,
    applyThemeToDocument,
    firmwareActiveSlot,
    firmwareCatalog,
    hasConfigBackup,
    interfacePacks,
    rawConfigYaml,
    refreshAllDaemonData,
    systemConfig,
  } from '../lib/stores';
  import { formatBytes } from '../lib/strings';
  import { THEME_LIST } from '../lib/theme';
  import type {
    FirmwareDryRunResult,
    FirmwareManifest,
    PolicyMode,
    ThemeId,
    WorkbenchGenerateResult,
  } from '../lib/types';

  let yamlText = '';
  let policyMode: PolicyMode = 'open';
  let regionCode = 'US';
  let stationIdent = '';
  let savingConfig = false;
  let confirmRevertPending = false;

  let fwDryRunResult: FirmwareDryRunResult | null = null;
  let runningFwDryRun = false;

  let wbPrompt = 'Decode NOAA APT weather imagery with automatic gain check';
  let wbKind: 'decoder' | 'task' | 'theme' | 'profile' | 'modulator' = 'task';
  let wbResult: WorkbenchGenerateResult | null = null;
  let generatingWb = false;
  let wbApproved = false;

  $: if ($rawConfigYaml && !yamlText) {
    yamlText = $rawConfigYaml;
  }
  $: if ($systemConfig) {
    policyMode = $systemConfig.policy_mode;
    regionCode = $systemConfig.region;
    stationIdent = $systemConfig.station_identifier ?? '';
  }

  function themeTestId(themeId: ThemeId): string {
    return `settings.theme_${themeId.replace(/-/g, '_')}`;
  }

  async function selectTheme(themeId: ThemeId): Promise<void> {
    applyThemeToDocument(themeId);
    if ($systemConfig) {
      const updatedCfg = { ...$systemConfig, theme_id: themeId };
      systemConfig.set(updatedCfg);
    }
  }

  async function saveConfiguration(): Promise<void> {
    if (savingConfig) {
      return;
    }
    savingConfig = true;
    try {
      const nextCfg = $systemConfig
        ? {
            ...$systemConfig,
            policy_mode: policyMode,
            region: regionCode,
            station_identifier: stationIdent,
            theme_id: $activeTheme,
          }
        : undefined;
      const saved = await apiClient.putConfig({
        config: nextCfg,
        raw_yaml: yamlText.trim().length > 0 ? yamlText : undefined,
      });
      systemConfig.set(saved.config);
      rawConfigYaml.set(saved.raw_yaml);
      yamlText = saved.raw_yaml;
      hasConfigBackup.set(Boolean(saved.has_backup ?? true));
      await refreshAllDaemonData();
      pushToast('info', 'Configuration saved with last-good backup.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      savingConfig = false;
    }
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
</script>

<section class="stack" aria-label="Settings, Themes, Firmware, and AI Workbench">
  <div class="card stack">
    <strong>Interface Pack Theme Switcher (WCAG AA/AAA)</strong>
    <div class="grid-cards" data-testid="settings.theme_grid">
      {#each THEME_LIST as pack (pack.id)}
        <button
          type="button"
          class={$activeTheme === pack.id ? 'btn-active stack' : 'stack'}
          style="align-items: flex-start; text-align: left;"
          data-testid={themeTestId(pack.id)}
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
    <div class="card stack">
      <strong>Single-Config Policy &amp; YAML Editor</strong>
      <div class="row-wrap">
        <div class="field-group">
          <label class="field-label" for="settings-policy">Policy Mode</label>
          <select
            id="settings-policy"
            data-testid="settings.policy_select"
            aria-label="Select regulatory policy enforcement mode"
            title="Policy Mode"
            bind:value={policyMode}
          >
            <option value="open">Open (Hard Floor + Advisory)</option>
            <option value="strict">Strict (Band Plan Enforced)</option>
            <option value="classroom">Classroom (Sim TX Only)</option>
            <option value="receive_only">Receive-Only</option>
          </select>
        </div>

        <div class="field-group">
          <label class="field-label" for="settings-region">Region</label>
          <input
            id="settings-region"
            type="text"
            data-testid="settings.region_input"
            aria-label="Regulatory region code"
            title="Region Band Plan Code"
            bind:value={regionCode}
          />
        </div>

        <div class="field-group">
          <label class="field-label" for="settings-station-id">Station ID</label>
          <input
            id="settings-station-id"
            type="text"
            data-testid="settings.station_id_input"
            aria-label="Optional station callsign identifier"
            title="Station Identifier"
            bind:value={stationIdent}
          />
        </div>
      </div>

      <div class="field-group">
        <label class="field-label" for="settings-yaml">Live YAML Configuration</label>
        <textarea
          id="settings-yaml"
          rows="8"
          class="mono"
          data-testid="settings.yaml_editor"
          aria-label="Raw YAML single system configuration editor"
          title="Edit Active System Configuration YAML"
          bind:value={yamlText}
        ></textarea>
      </div>

      <div class="row-wrap">
        <button
          type="button"
          class="btn-primary"
          disabled={savingConfig}
          data-testid="settings.save_config"
          aria-label="Save configuration and store last-good backup"
          title="Save Configuration"
          on:click={saveConfiguration}
        >
          {savingConfig ? 'Saving...' : 'Save Configuration'}
        </button>

        {#if !confirmRevertPending}
          <button
            type="button"
            class="btn-danger"
            disabled={savingConfig}
            data-testid="settings.revert_btn"
            aria-label="Revert to last known good configuration"
            title="Revert to Last Good Config"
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
            title="Confirm Configuration Rollback"
            on:click={executeRevertConfig}
          >
            Confirm Rollback
          </button>
          <button
            type="button"
            data-testid="settings.revert_cancel"
            aria-label="Cancel configuration rollback"
            title="Cancel Rollback"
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

    <div class="card stack">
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
            <div class="card-elevated row-wrap" style="justify-content: space-between;">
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
                data-testid={`settings.fw_dryrun_${fw.variant.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}_${fw.target_arch.replace(/[^a-z0-9_]/gi, '_').toLowerCase()}`}
                aria-label={`Verify SHA-256 and simulate A/B flash dry-run for ${fw.variant}`}
                title="Verify SHA-256 and Simulate Flash Transition"
                on:click={() => runFirmwareDryRun(fw)}
              >
                {runningFwDryRun ? 'Verifying...' : 'Dry-Run Flash'}
              </button>
            </div>
          {/each}
        </div>
      {/if}

      {#if fwDryRunResult}
        <div class="card-elevated stack" data-testid="settings.fw_dryrun_result">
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
    <div class="card stack">
      <strong>AI Workbench (Prompt-to-Artifact with Permissions Diff)</strong>
      <div class="row-wrap">
        <div class="field-group" style="flex: 1;">
          <label class="field-label" for="wb-prompt">Plain-Language Prompt</label>
          <input
            id="wb-prompt"
            type="text"
            data-testid="settings.wb_prompt"
            aria-label="Describe radio decoder, task, theme, or profile to generate"
            title="Enter AI Workbench Generation Prompt"
            bind:value={wbPrompt}
          />
        </div>
        <div class="field-group">
          <label class="field-label" for="wb-kind">Artifact Kind</label>
          <select
            id="wb-kind"
            data-testid="settings.wb_kind"
            aria-label="Select artifact category to generate"
            title="Artifact Type"
            bind:value={wbKind}
          >
            <option value="task">Task Recipe</option>
            <option value="decoder">Decoder</option>
            <option value="theme">Interface Pack</option>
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
        title="Generate & Verify in OUR-Sim"
        on:click={runWorkbenchGenerate}
      >
        {generatingWb ? 'Generating & Simulating...' : 'Generate & Sim-Verify'}
      </button>

      {#if wbResult}
        <div class="card-elevated stack" data-testid="settings.wb_result">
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

          <pre class="card mono" style="overflow-x: auto; margin: 0; font-size: 0.85rem;">{wbResult.code_preview}</pre>

          <div class="row-wrap">
            <button
              type="button"
              class="btn-primary"
              disabled={wbApproved}
              data-testid="settings.wb_approve"
              aria-label="Approve permissions diff and stage artifact"
              title="Approve Permissions and Stage"
              on:click={() => {
                wbApproved = true;
                pushToast('info', `Approved permissions for ${wbResult?.artifact_name ?? 'artifact'}.`);
              }}
            >
              {wbApproved ? 'Permissions Approved' : 'Approve Permissions Diff'}
            </button>
            <button
              type="button"
              data-testid="settings.wb_discard"
              aria-label="Discard generated workbench preview"
              title="Discard Preview"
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

    <div class="card stack">
      <strong>Installed Interface Packs &amp; Permissions</strong>
      {#if $interfacePacks.length === 0}
        <p class="muted-text" data-testid="settings.packs_empty">
          Default built-in packs active. Connect to our-daemon to inspect installed pack manifests.
        </p>
      {:else}
        <div class="stack" data-testid="settings.packs_list">
          {#each $interfacePacks as pack (pack.id)}
            <div class="card-elevated stack">
              <div class="row-wrap" style="justify-content: space-between;">
                <strong>{pack.name} v{pack.version}</strong>
                <span class="muted-text">by {pack.author}</span>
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
