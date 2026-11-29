import { derived, get, writable } from 'svelte/store';
import { apiClient, normalizeArrayPayload, RadioStreamClient } from './api';
import { webAudioMonitor } from './audio';
import { pushToast, toFriendlyError } from './errors';
import { detectSpectrumPeaks } from './geometry';
import type {
  AlertEvent,
  AlertRule,
  ComplexityLevel,
  ConnectionState,
  DaemonStatus,
  DecodedEvent,
  DeviceSkin,
  FirmwareManifest,
  HardwareProfile,
  InterfacePack,
  PaletteId,
  RecordingItem,
  SafetyStateSnapshot,
  SelfTestReport,
  SimScenario,
  SpectrumPeak,
  StreamFrame,
  SystemConfig,
  TaskRecipe,
  ThemeId,
  TransmitLogEntry,
  ViewId,
} from './types';

const DEFAULT_SAFETY_STATE: SafetyStateSnapshot = {
  state: 'IDLE',
  fault_reason: null,
  armed: false,
  interlock_closed: true,
  heartbeat_ok: true,
  relay_confirmed: true,
  dummy_load_engaged: true,
  swr: 1.1,
  temp_c: 28.5,
  supply_v: 13.8,
  tot_remaining_s: 180,
};

const DEFAULT_STATUS: DaemonStatus = {
  healthy: false,
  variant: 'full',
  build_class: 'class1_portable',
  sim_active: true,
  tx_active: false,
  center_hz: 98_500_000,
  sample_rate_hz: 2_400_000,
  bandwidth_hz: 200_000,
  mode: 'FM',
  s_meter_dbm: -72,
  policy_mode: 'open',
  active_task_id: null,
  safety_state: DEFAULT_SAFETY_STATE,
  telemetry: {
    forward_power_w: 0,
    reflected_power_w: 0,
    swr: 1.1,
    pa_temp_c: 28.5,
    supply_v: 13.8,
    supply_a: 0.9,
    rf_exposure_safe_m: 0.4,
    active_antenna: 'telescopic_whip',
    dummy_load_engaged: true,
    noise_floor_dbfs: -96,
    active_scenario: 'vhf_starter',
    faults: [],
  },
};

export const activeView = writable<ViewId>('home');
export const activeSkin = writable<DeviceSkin>('desktop');
export const activeTheme = writable<ThemeId>('modern-dark');
export const activePalette = writable<PaletteId>('viridis');
export const activeComplexity = writable<ComplexityLevel>('beginner');
export const tuningStepHz = writable<number>(25_000);
export const connectionState = writable<ConnectionState>('connecting');
export const offlineReason = writable<string>('');
export const audioEnabled = writable<boolean>(false);
export const squelchDb = writable<number>(-95);

export const showSelfTestModal = writable<boolean>(false);
export const showGodModeDrawer = writable<boolean>(false);
export const showWhyDrawer = writable<boolean>(false);

export const daemonStatus = writable<DaemonStatus>(DEFAULT_STATUS);
export const systemConfig = writable<SystemConfig | null>(null);
export const rawConfigYaml = writable<string>('');
export const hasConfigBackup = writable<boolean>(false);
export const spectrumDbfs = writable<number[]>([]);
export const waterfallHistory = writable<number[][]>([]);
export const decodedEvents = writable<DecodedEvent[]>([]);

export const taskList = writable<TaskRecipe[]>([]);
export const profileList = writable<HardwareProfile[]>([]);
export const simScenarios = writable<SimScenario[]>([]);
export const transmitLog = writable<TransmitLogEntry[]>([]);
export const interfacePacks = writable<InterfacePack[]>([]);
export const firmwareCatalog = writable<FirmwareManifest[]>([]);
export const firmwareActiveSlot = writable<string>('A');
export const recordingsList = writable<RecordingItem[]>([]);
export const selfTestReport = writable<SelfTestReport | null>(null);

export const alertRules = writable<AlertRule[]>([
  {
    id: 'rule_noaa_wx',
    label: 'NOAA Weather Carrier Watch',
    freq_hz: 162_550_000,
    tolerance_hz: 25_000,
    threshold_dbfs: -65,
    enabled: true,
  },
  {
    id: 'rule_aprs_2m',
    label: 'APRS National Packet Burst',
    freq_hz: 144_390_000,
    tolerance_hz: 15_000,
    threshold_dbfs: -70,
    enabled: true,
  },
]);
export const alertEvents = writable<AlertEvent[]>([]);

export const spectrumPeaks = derived(
  [spectrumDbfs, daemonStatus],
  ([bins, status]): SpectrumPeak[] =>
    detectSpectrumPeaks(bins, status.center_hz, status.sample_rate_hz, 6),
);

let streamClient: RadioStreamClient | null = null;
let alertEventSeq = 1;
let lastAlertMs = 0;

export function applyThemeToDocument(themeId: ThemeId): void {
  activeTheme.set(themeId);
  if (typeof document !== 'undefined') {
    document.documentElement.setAttribute('data-theme', themeId);
  }
}

export function toggleAudioMonitor(nextState: boolean): void {
  const actual = webAudioMonitor.toggle(nextState);
  audioEnabled.set(actual);
}

export function updateSquelch(nextDb: number): void {
  squelchDb.set(nextDb);
  webAudioMonitor.setSquelchDb(nextDb);
}

function evaluateSpectrumAlerts(bins: number[], centerHz: number, sampleRateHz: number): void {
  const nowMs = Date.now();
  if (nowMs - lastAlertMs < 4000 || bins.length < 4 || sampleRateHz <= 0) {
    return;
  }
  const rules = get(alertRules);
  const startHz = centerHz - sampleRateHz / 2;
  const stepHz = sampleRateHz / Math.max(1, bins.length - 1);

  for (const rule of rules) {
    if (!rule.enabled) {
      continue;
    }
    const minFreq = rule.freq_hz - rule.tolerance_hz;
    const maxFreq = rule.freq_hz + rule.tolerance_hz;
    if (maxFreq < startHz || minFreq > startHz + sampleRateHz) {
      continue;
    }
    const minIdx = Math.max(0, Math.floor((minFreq - startHz) / stepHz));
    const maxIdx = Math.min(bins.length - 1, Math.ceil((maxFreq - startHz) / stepHz));
    let maxPower = -160;
    for (let idx = minIdx; idx <= maxIdx; idx += 1) {
      if (bins[idx] > maxPower) {
        maxPower = bins[idx];
      }
    }
    if (maxPower >= rule.threshold_dbfs) {
      lastAlertMs = nowMs;
      const evtId = `alert_evt_${alertEventSeq}`;
      alertEventSeq += 1;
      const newEvt: AlertEvent = {
        id: evtId,
        rule_id: rule.id,
        label: rule.label,
        timestamp: new Date().toISOString(),
        freq_hz: rule.freq_hz,
        peak_dbfs: Number(maxPower.toFixed(1)),
      };
      alertEvents.update((prev) => [newEvt, ...prev].slice(0, 40));
      break;
    }
  }
}

function handleStreamFrame(frame: StreamFrame): void {
  connectionState.set('online');
  offlineReason.set('');
  daemonStatus.update((prev) => ({
    ...prev,
    healthy: true,
    center_hz: frame.center_hz,
    sample_rate_hz: frame.sample_rate_hz,
    mode: frame.mode ?? prev.mode,
    s_meter_dbm: frame.s_meter_dbm,
    tx_active: frame.tx_active,
    sim_active: frame.sim_active,
    safety_state: frame.safety_state ?? prev.safety_state,
    telemetry: frame.telemetry ?? prev.telemetry,
  }));
  spectrumDbfs.set(frame.spectrum_dbfs);
  waterfallHistory.update((rows) => [frame.spectrum_dbfs, ...rows].slice(0, 96));
  if (Array.isArray(frame.decoded_events) && frame.decoded_events.length > 0) {
    decodedEvents.set(frame.decoded_events);
  }
  webAudioMonitor.updateFromSignal(frame.s_meter_dbm, frame.mode ?? 'FM');
  evaluateSpectrumAlerts(frame.spectrum_dbfs, frame.center_hz, frame.sample_rate_hz);
}

export async function refreshAllDaemonData(): Promise<void> {
  connectionState.set('connecting');
  try {
    const status = await apiClient.status();
    daemonStatus.set(status);
    connectionState.set('online');
    offlineReason.set('');

    const [
      cfgRes,
      tasksRes,
      profilesRes,
      scenariosRes,
      logRes,
      packsRes,
      fwRes,
      recRes,
    ] = await Promise.allSettled([
      apiClient.getConfig(),
      apiClient.getTasks(),
      apiClient.getProfiles(),
      apiClient.getSimScenarios(),
      apiClient.getTransmitLog(),
      apiClient.getPacks(),
      apiClient.getFirmwareCatalog(),
      apiClient.getRecordings(),
    ]);

    if (cfgRes.status === 'fulfilled') {
      systemConfig.set(cfgRes.value.config);
      rawConfigYaml.set(cfgRes.value.raw_yaml ?? '');
      hasConfigBackup.set(Boolean(cfgRes.value.has_backup));
      if (cfgRes.value.config?.theme_id) {
        applyThemeToDocument(cfgRes.value.config.theme_id);
      }
      if (cfgRes.value.config?.complexity) {
        activeComplexity.set(cfgRes.value.config.complexity);
      }
    }
    if (tasksRes.status === 'fulfilled') {
      taskList.set(tasksRes.value);
    }
    if (profilesRes.status === 'fulfilled') {
      profileList.set(normalizeArrayPayload<HardwareProfile>(profilesRes.value, 'profiles'));
    }
    if (scenariosRes.status === 'fulfilled') {
      simScenarios.set(normalizeArrayPayload<SimScenario>(scenariosRes.value, 'scenarios'));
    }
    if (logRes.status === 'fulfilled') {
      transmitLog.set(logRes.value);
    }
    if (packsRes.status === 'fulfilled') {
      interfacePacks.set(normalizeArrayPayload<InterfacePack>(packsRes.value, 'packs'));
    }
    if (fwRes.status === 'fulfilled') {
      const fwPayload = fwRes.value;
      firmwareCatalog.set(fwPayload.catalog);
      if (fwPayload.active_slot) {
        firmwareActiveSlot.set(fwPayload.active_slot);
      }
    }
    if (recRes.status === 'fulfilled') {
      recordingsList.set(recRes.value);
    }
  } catch (err: unknown) {
    connectionState.set('offline');
    offlineReason.set(toFriendlyError(err));
  }
}

export function startLiveStream(): void {
  if (streamClient) {
    streamClient.disconnect();
  }
  streamClient = new RadioStreamClient(
    handleStreamFrame,
    (connected: boolean, message?: string): void => {
      if (connected) {
        connectionState.set('online');
        offlineReason.set('');
      } else {
        connectionState.set('offline');
        if (message) {
          offlineReason.set(message);
        }
      }
    },
  );
  streamClient.connect();
}

export function stopLiveStream(): void {
  if (streamClient) {
    streamClient.disconnect();
    streamClient = null;
  }
}

export async function tuneRadio(
  nextFreqHz: number,
  nextMode?: string,
  nextBandwidthHz?: number,
): Promise<void> {
  const clampedFreq = Math.max(500, Math.round(nextFreqHz));
  const currentStatus = get(daemonStatus);
  const modeToUse = nextMode ?? currentStatus.mode;
  const bwToUse = nextBandwidthHz ?? currentStatus.bandwidth_hz;

  daemonStatus.update((prev) => ({
    ...prev,
    center_hz: clampedFreq,
    mode: modeToUse,
    bandwidth_hz: bwToUse,
  }));

  try {
    const planRes = await apiClient.runPlan({
      freq_hz: clampedFreq,
      mode: modeToUse,
      bandwidth_hz: bwToUse,
      active_sdr: get(systemConfig)?.radio.active_sdr,
      active_antenna: currentStatus.telemetry.active_antenna,
    });
    daemonStatus.update((prev) => ({
      ...prev,
      center_hz: planRes.true_center_hz ?? clampedFreq,
      sample_rate_hz: planRes.sample_rate_hz ?? prev.sample_rate_hz,
    }));
  } catch (err: unknown) {
    pushToast('warn', toFriendlyError(err));
  }
}
