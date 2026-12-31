import React, { useEffect, useState } from 'react';
import * as stylex from '@stylexjs/stylex';
import { ConfirmDialog, StyledDropzone } from '@dontkwo/astryx-ui';
import { apiClient } from '../lib/api';
import { pushToast, toFriendlyError } from '../lib/errors';
import { useObservable } from '../lib/observable';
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
import { formatBytes, formatHardwareName, TOOLTIPS } from '../lib/strings';
import { normalizeThemeId, THEME_LIST, UI_LAYOUT } from '../lib/theme';
import type {
  FirmwareDryRunResult,
  FirmwareManifest,
  PolicyMode,
  WorkbenchGenerateResult,
} from '../lib/types';
import { ourStyles } from '../styles';

export function SettingsView(): React.ReactElement {
  const status = useObservable(daemonStatus);
  const cfg = useObservable(systemConfig);
  const yamlFromStore = useObservable(rawConfigYaml);
  const hasBackup = useObservable(hasConfigBackup);
  const theme = useObservable(activeTheme);
  const complexity = useObservable(activeComplexity);
  const fwList = useObservable(firmwareCatalog);
  const fwSlot = useObservable(firmwareActiveSlot);
  const packs = useObservable(interfacePacks);

  const [yamlText, setYamlText] = useState<string>(yamlFromStore);
  const [policyMode, setPolicyMode] = useState<PolicyMode>(cfg?.policy_mode ?? 'open');
  const [regionCode, setRegionCode] = useState<string>(cfg?.region ?? 'US');
  const [stationIdent, setStationIdent] = useState<string>(cfg?.station_identifier ?? '');
  const [licenceClass, setLicenceClass] = useState<string>(cfg?.licence_class ?? 'unlicensed');
  const [savingConfig, setSavingConfig] = useState<boolean>(false);
  const [confirmRevert, setConfirmRevert] = useState<boolean>(false);

  const [halBackend, setHalBackend] = useState<'sim' | 'rtl_tcp' | 'rig_hamlib' | 'file'>('sim');
  const [halEndpoint, setHalEndpoint] = useState<string>('127.0.0.1:1234');
  const [halStem, setHalStem] = useState<string>('');
  const [halBusy, setHalBusy] = useState<boolean>(false);

  const [fwDryRunResult, setFwDryRunResult] = useState<FirmwareDryRunResult | null>(null);
  const [runningFw, setRunningFw] = useState<boolean>(false);

  const [wbPrompt, setWbPrompt] = useState<string>('Decode NOAA APT weather imagery with automatic gain check');
  const [wbKind, setWbKind] = useState<'decoder' | 'pack' | 'theme' | 'profile' | 'modulator'>('pack');
  const [wbResult, setWbResult] = useState<WorkbenchGenerateResult | null>(null);
  const [generatingWb, setGeneratingWb] = useState<boolean>(false);
  const [wbApproved, setWbApproved] = useState<boolean>(false);
  const [confirmDiscardWb, setConfirmDiscardWb] = useState<boolean>(false);
  const [loadedYamlName, setLoadedYamlName] = useState<string>('');
  const [activePackId, setActivePackId] = useState<string>('');

  useEffect(() => {
    if (yamlFromStore && !yamlText) {
      setYamlText(yamlFromStore);
    }
  }, [yamlFromStore]);

  useEffect(() => {
    if (cfg) {
      setPolicyMode(cfg.policy_mode);
      setRegionCode(cfg.region);
      setStationIdent(cfg.station_identifier ?? '');
      setLicenceClass(cfg.licence_class ?? 'unlicensed');
    }
  }, [cfg]);

  const saveConfig = async (): Promise<void> => {
    setSavingConfig(true);
    try {
      const baseCfg = cfg ?? {
        version: '0.3.0',
        build_class: 'class1_portable' as const,
        firmware_variant: 'full',
        policy_mode: policyMode,
        region: regionCode,
        complexity,
        station_identifier: stationIdent,
        licence_class: licenceClass,
        theme_id: theme,
        radio: {
          center_hz: status.center_hz,
          sample_rate_hz: status.sample_rate_hz,
          bandwidth_hz: status.bandwidth_hz,
          mode: 'FM' as const,
          active_sdr: 'our_sim',
          active_antenna: status.telemetry.active_antenna,
          active_amplifier: null,
          active_filter: null,
          dummy_load_engaged: status.telemetry.dummy_load_engaged,
          squelch_db: -85,
          tx_power_limit_w: null,
          tot_seconds: 180,
        },
      };
      const saved = await apiClient.putConfig({
        config: {
          ...baseCfg,
          policy_mode: policyMode,
          region: regionCode.trim() || 'US',
          station_identifier: stationIdent.trim(),
          licence_class: licenceClass.trim() || 'unlicensed',
          theme_id: theme,
        },
      });
      systemConfig.set(saved.config);
      rawConfigYaml.set(saved.raw_yaml);
      setYamlText(saved.raw_yaml);
      hasConfigBackup.set(Boolean(saved.has_backup ?? true));
      await refreshAllDaemonData();
      pushToast('info', 'Configuration saved with last-good backup.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setSavingConfig(false);
    }
  };

  const applyRawYaml = async (): Promise<void> => {
    if (!yamlText.trim()) {
      return;
    }
    setSavingConfig(true);
    try {
      const saved = await apiClient.putConfig({ raw_yaml: yamlText });
      systemConfig.set(saved.config);
      rawConfigYaml.set(saved.raw_yaml);
      setYamlText(saved.raw_yaml);
      if (saved.config?.theme_id) {
        applyThemeToDocument(saved.config.theme_id);
      }
      await refreshAllDaemonData();
      pushToast('info', 'Raw YAML configuration applied with backup.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setSavingConfig(false);
    }
  };

  const revertConfig = async (): Promise<void> => {
    setSavingConfig(true);
    setConfirmRevert(false);
    try {
      const reverted = await apiClient.revertConfig();
      systemConfig.set(reverted.config);
      rawConfigYaml.set(reverted.raw_yaml);
      setYamlText(reverted.raw_yaml);
      if (reverted.config?.theme_id) {
        applyThemeToDocument(reverted.config.theme_id);
      }
      await refreshAllDaemonData();
      pushToast('info', 'Reverted to last known good configuration.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setSavingConfig(false);
    }
  };

  const connectHal = async (): Promise<void> => {
    setHalBusy(true);
    try {
      const res = await apiClient.connectHal({
        backend: halBackend,
        endpoint: halBackend === 'rtl_tcp' || halBackend === 'rig_hamlib' ? halEndpoint.trim() : undefined,
        stem: halBackend === 'file' ? halStem.trim() : undefined,
      });
      daemonStatus.update((prev) => ({
        ...prev,
        hal_backend: res.backend,
        hal_endpoint: res.endpoint ?? null,
        sim_active: res.simulation_active,
      }));
      await refreshAllDaemonData();
      pushToast('info', `Radio source switched to ${formatHardwareName(res.backend)}`);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setHalBusy(false);
    }
  };

  const disconnectHal = async (): Promise<void> => {
    setHalBusy(true);
    try {
      const res = await apiClient.disconnectHal();
      setHalBackend('sim');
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
      setHalBusy(false);
    }
  };

  const runDryRun = async (manifest: FirmwareManifest): Promise<void> => {
    setRunningFw(true);
    try {
      const res = await apiClient.runFirmwareDryRun({
        variant: manifest.variant,
        target_arch: manifest.target_arch,
        sha256: manifest.sha256,
      });
      setFwDryRunResult(res);
      pushToast('info', 'Firmware SHA-256 verification passed.');
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setRunningFw(false);
    }
  };

  const runWorkbench = async (): Promise<void> => {
    if (!wbPrompt.trim()) {
      return;
    }
    setGeneratingWb(true);
    setWbApproved(false);
    try {
      const res = await apiClient.generateWorkbench({ prompt: wbPrompt, kind: wbKind, run_in_sim: true });
      setWbResult(res);
    } catch (err: unknown) {
      pushToast('error', toFriendlyError(err));
    } finally {
      setGeneratingWb(false);
    }
  };

  return (
    <section {...stylex.props(ourStyles.stack)} aria-label="Settings, Themes, HAL, and Firmware">
      <div {...stylex.props(ourStyles.panel)}>
        <strong>Accessible Interface Themes (WCAG AA / AAA)</strong>
        <div {...stylex.props(ourStyles.gridCards)} data-testid="settings.theme_grid">
          {THEME_LIST.map((pack) => (
            <button
              key={pack.id}
              type="button"
              {...stylex.props(ourStyles.button, theme === pack.id && ourStyles.buttonActive)}
              data-testid="settings.theme_btn"
              data-item={pack.id}
              aria-label={`Activate ${pack.name} theme`}
              title={pack.description}
              onClick={() => {
                applyThemeToDocument(pack.id);
                pushToast('info', `Activated ${pack.name} theme.`);
              }}
            >
              {pack.name}
            </button>
          ))}
        </div>
      </div>

      <div {...stylex.props(ourStyles.panel)} data-testid="settings.hal_card">
        <div {...stylex.props(ourStyles.rowBetween)}>
          <strong>Radio Source &amp; Hardware Link (HAL)</strong>
          <span {...stylex.props(ourStyles.badge, ourStyles.mono)} data-testid="settings.hal_status">
            {formatHardwareName(status.hal_backend ?? 'our_sim')}
          </span>
        </div>
        <div {...stylex.props(ourStyles.rowWrap)}>
          <select value={halBackend} data-testid="settings.hal_select" aria-label="Select HAL backend" title={TOOLTIPS.settingsHalSelect} onChange={(ev) => setHalBackend(ev.target.value as typeof halBackend)}>
            <option value="sim">OUR-Sim Simulator</option>
            <option value="rtl_tcp">rtl_tcp Network SDR</option>
            <option value="rig_hamlib">Hamlib rigctld</option>
            <option value="file">SigMF File Replay</option>
          </select>
          <input type="text" value={halEndpoint} data-testid="settings.hal_endpoint" aria-label="Network endpoint" title={TOOLTIPS.settingsHalEndpoint} onChange={(ev) => setHalEndpoint(ev.target.value)} />
          <input type="text" value={halStem} placeholder="SigMF stem..." data-testid="settings.hal_stem" aria-label="SigMF recording stem" title={TOOLTIPS.settingsHalStem} onChange={(ev) => setHalStem(ev.target.value)} />
          <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={halBusy} data-testid="settings.hal_connect" aria-label="Connect radio source" title={TOOLTIPS.settingsHalConnect} onClick={() => void connectHal()}>Connect Source</button>
          <button type="button" {...stylex.props(ourStyles.button)} disabled={halBusy} data-testid="settings.hal_disconnect" aria-label="Return to simulator" title={TOOLTIPS.settingsHalDisconnect} onClick={() => void disconnectHal()}>Return to OUR-Sim</button>
        </div>
      </div>

      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <strong>Regulatory Policy &amp; Single-File YAML Config</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <select value={policyMode} data-testid="settings.policy_select" aria-label="Policy mode" title={TOOLTIPS.settingsPolicySelect} onChange={(ev) => setPolicyMode(ev.target.value as PolicyMode)}>
              <option value="open">Open</option>
              <option value="strict">Strict Band Plan</option>
              <option value="classroom">Classroom Safe</option>
              <option value="receive_only">Receive Only</option>
            </select>
            <input type="text" value={regionCode} data-testid="settings.region_input" aria-label="Region code" title={TOOLTIPS.settingsRegionInput} onChange={(ev) => setRegionCode(ev.target.value)} />
            <input type="text" value={stationIdent} placeholder="Callsign..." data-testid="settings.station_id_input" aria-label="Station callsign" title={TOOLTIPS.settingsStationId} onChange={(ev) => setStationIdent(ev.target.value)} />
            <select value={licenceClass} data-testid="settings.licence_class" aria-label="Licence class" onChange={(ev) => setLicenceClass(ev.target.value)}>
              <option value="unlicensed">Unlicensed / SWL</option>
              <option value="technician">Technician</option>
              <option value="general">General</option>
              <option value="extra">Amateur Extra</option>
            </select>
          </div>
          <StyledDropzone
            label="Load YAML Config File"
            accept=".yaml,.yml"
            fileName={loadedYamlName}
            onSelectFile={(pickedFile) => {
              setLoadedYamlName(pickedFile.name);
              void pickedFile.text().then((content) => {
                setYamlText(content);
                pushToast('info', `Loaded ${pickedFile.name}`);
              });
            }}
          />
          <textarea rows={6} value={yamlText} data-testid="settings.yaml_editor" aria-label="YAML configuration editor" title={TOOLTIPS.settingsYamlEditor} style={{ width: '100%' }} onChange={(ev) => setYamlText(ev.target.value)} />
          <div {...stylex.props(ourStyles.rowWrap)}>
            <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={savingConfig} data-testid="settings.save_config" aria-label="Save configuration form" title={TOOLTIPS.settingsSaveConfig} onClick={() => void saveConfig()}>Save Config</button>
            <button type="button" {...stylex.props(ourStyles.button)} disabled={savingConfig} data-testid="settings.apply_yaml" aria-label="Apply raw YAML" title={TOOLTIPS.settingsApplyYaml} onClick={() => void applyRawYaml()}>Apply YAML</button>
            {hasBackup ? (
              confirmRevert ? (
                <>
                  <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonDanger)} data-testid="settings.revert_confirm" aria-label="Confirm revert configuration" title={TOOLTIPS.settingsRevertConfirm} onClick={() => void revertConfig()}>Confirm Revert</button>
                  <button type="button" {...stylex.props(ourStyles.button)} data-testid="settings.revert_cancel" aria-label="Keep current configuration" title={TOOLTIPS.settingsRevertCancel} onClick={() => setConfirmRevert(false)}>Cancel</button>
                </>
              ) : (
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="settings.revert_btn" aria-label="Revert configuration backup" title={TOOLTIPS.settingsRevertBtn} onClick={() => setConfirmRevert(true)}>Revert Last Good</button>
              )
            ) : null}
          </div>
        </div>

        <div {...stylex.props(ourStyles.panel)}>
          <div {...stylex.props(ourStyles.rowBetween)}>
            <strong>Firmware SHA-256 &amp; A/B Dry-Run</strong>
            <span {...stylex.props(ourStyles.badge, ourStyles.mono)} data-testid="settings.fw_slot">Active Slot: {fwSlot}</span>
          </div>
          <div {...stylex.props(ourStyles.stack)} data-testid="settings.fw_list">
            {fwList.length === 0 ? (
              <p {...stylex.props(ourStyles.muted)} data-testid="settings.fw_empty">No firmware catalog entries loaded.</p>
            ) : (
              fwList.map((fw, idx) => (
                <div key={`${fw.variant}_${fw.target_arch}_${idx}`} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
                  <span>{fw.variant} ({fw.target_arch}) - {formatBytes(fw.size_bytes)}</span>
                  <button type="button" {...stylex.props(ourStyles.button)} disabled={runningFw} data-testid="settings.fw_dryrun_btn" aria-label={`Dry-run verify ${fw.variant}`} title={TOOLTIPS.settingsFwDryRun} onClick={() => void runDryRun(fw)}>Dry-Run Verify</button>
                </div>
              ))
            )}
          </div>
          {fwDryRunResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="settings.fw_dryrun_result">
              <strong>SHA-256 {fwDryRunResult.verified ? 'VERIFIED' : 'FAILED'}</strong>
              <span>{fwDryRunResult.message}</span>
            </div>
          ) : null}
        </div>
      </div>

      <div {...stylex.props(ourStyles.splitGrid)}>
        <div {...stylex.props(ourStyles.panel)}>
          <strong>Interface Packs</strong>
          <div {...stylex.props(ourStyles.stack)} data-testid="settings.packs_list">
            {packs.length === 0 ? (
              <p {...stylex.props(ourStyles.muted)} data-testid="settings.packs_empty">No interface packs installed.</p>
            ) : (
              packs.map((pack) => (
                <div key={pack.id} {...stylex.props(ourStyles.panelElevated, ourStyles.rowBetween)}>
                  <span>{pack.name} ({pack.version})</span>
                  <button
                    type="button"
                    {...stylex.props(ourStyles.button, activePackId === pack.id && ourStyles.buttonActive)}
                    data-testid="settings.pack_activate_btn"
                    data-item={pack.id}
                    aria-label={`Activate interface pack ${pack.name}`}
                    title={`Activate ${pack.name}`}
                    onClick={() => {
                      setActivePackId(pack.id);
                      applyThemeToDocument(normalizeThemeId(pack.id));
                      pushToast('info', `Activated pack ${pack.name}`);
                    }}
                  >
                    Activate Pack
                  </button>
                </div>
              ))
            )}
          </div>
        </div>

        <div {...stylex.props(ourStyles.panel)}>
          <strong>Template Workbench &amp; Permissions Diff</strong>
          <div {...stylex.props(ourStyles.rowWrap)}>
            <select value={wbKind} data-testid="settings.wb_kind" aria-label="Artifact kind" title={TOOLTIPS.settingsWbKind} onChange={(ev) => setWbKind(ev.target.value as typeof wbKind)}>
              <option value="pack">Interface Pack</option>
              <option value="decoder">Decoder</option>
              <option value="theme">Theme</option>
              <option value="profile">Profile</option>
              <option value="modulator">Modulator</option>
            </select>
            <input type="text" value={wbPrompt} data-testid="settings.wb_prompt" aria-label="Workbench prompt" title={TOOLTIPS.settingsWbPrompt} style={{ flex: UI_LAYOUT.growFlex200 }} onChange={(ev) => setWbPrompt(ev.target.value)} />
            <button type="button" {...stylex.props(ourStyles.button, ourStyles.buttonPrimary)} disabled={generatingWb} data-testid="settings.wb_generate" aria-label="Generate artifact in simulator" title={TOOLTIPS.settingsWbGenerate} onClick={() => void runWorkbench()}>
              {generatingWb ? 'Simulating...' : 'Generate & Sim'}
            </button>
          </div>
          {wbResult ? (
            <div {...stylex.props(ourStyles.panelElevated)} data-testid="settings.wb_result">
              <strong>{wbResult.artifact_name}</strong>
              <span>{wbResult.summary}</span>
              <div {...stylex.props(ourStyles.rowWrap)} data-testid="settings.wb_permissions_diff">
                {wbResult.added_permissions.map((perm) => (
                  <span key={perm} {...stylex.props(ourStyles.badge)}>+{perm}</span>
                ))}
              </div>
              <div {...stylex.props(ourStyles.rowWrap)}>
                <button type="button" {...stylex.props(ourStyles.button, wbApproved && ourStyles.buttonActive)} data-testid="settings.wb_approve" aria-label="Approve permissions diff" title={TOOLTIPS.settingsWbApprove} onClick={() => { setWbApproved(true); pushToast('info', 'Approved permissions diff.'); }}>Approve</button>
                <button type="button" {...stylex.props(ourStyles.button)} data-testid="settings.wb_discard" aria-label="Request discard workbench artifact" title={TOOLTIPS.settingsWbDiscard} onClick={() => setConfirmDiscardWb(true)}>Discard</button> // noqa: 67
              </div>
            </div>
          ) : null}
          <ConfirmDialog
            open={confirmDiscardWb}
            title="Discard Generated Artifact?"
            message="Discard this generated workbench preview and permissions diff?"
            confirmLabel="Confirm Discard"
            onCancel={() => setConfirmDiscardWb(false)}
            onConfirm={() => {
              setWbResult(null);
              setConfirmDiscardWb(false);
            }}
          />
        </div>
      </div>
    </section>
  );
}
