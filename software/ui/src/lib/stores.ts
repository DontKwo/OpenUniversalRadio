import { createObservable, getStoreValue, type ObservableStore } from './observable';
import { apiClient, normalizeArrayPayload, RadioStreamClient } from './api';
import { webAudioMonitor } from './audio';
import { pushToast, toFriendlyError } from './errors';
import { detectSpectrumPeaks } from './geometry';
import { normalizeThemeId, THEME_PACKS } from './theme';
import type {
  AlertEvent,
  AlertRule,
  BookmarkItem,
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

function readStored<TVal>(key: string, fallback: TVal): TVal {
  if (typeof window === 'undefined' || !window.localStorage) {
    return fallback;
  }
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) {
      return fallback;
    }
    return JSON.parse(raw) as TVal;
  } catch {
    return fallback;
  }
}

function writeStored(key: string, value: unknown): void {
  if (typeof window === 'undefined' || !window.localStorage) {
    return;
  }
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Ignore storage quota errors
  }
}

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
  hal_backend: 'our_sim',
  hal_endpoint: null,
  tx_active: false,
  center_hz: 100_100_000,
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
    active_antenna: 'ant_telescopic_whip',
    dummy_load_engaged: true,
    noise_floor_dbfs: -96,
    active_scenario: 'fm_city_broadcast',
    faults: [],
  },
};

export const BAND_PRESETS: BookmarkItem[] = [
  { id: 'preset.fm', label: 'FM Broadcast', freq_hz: 100_100_000, mode: 'FM', bandwidth_hz: 200_000 },
  { id: 'preset.noaa', label: 'NOAA WX', freq_hz: 162_550_000, mode: 'NFM', bandwidth_hz: 16_000 },
  { id: 'preset.air', label: 'Airband', freq_hz: 124_850_000, mode: 'AM', bandwidth_hz: 12_500 },
  { id: 'preset.2m', label: '2m Simplex', freq_hz: 146_520_000, mode: 'NFM', bandwidth_hz: 12_500 },
  { id: 'preset.aprs', label: 'APRS 2m', freq_hz: 144_390_000, mode: 'APRS', bandwidth_hz: 16_000 },
  { id: 'preset.70cm', label: '70cm Simplex', freq_hz: 446_000_000, mode: 'NFM', bandwidth_hz: 12_500 },
  { id: 'preset.ism915', label: 'ISM 915', freq_hz: 915_000_000, mode: 'NFM', bandwidth_hz: 250_000 },
  { id: 'preset.adsb', label: 'ADS-B 1090', freq_hz: 1_090_000_000, mode: 'AM', bandwidth_hz: 2_000_000 },
  { id: 'preset.20m_ft8', label: '20m FT8', freq_hz: 14_074_000, mode: 'FT8', bandwidth_hz: 3_000 },
];

const initialSkin: DeviceSkin =
  typeof window !== 'undefined' && window.innerWidth <= 600 ? 'mobile' : 'desktop';

export const activeView = createObservable<ViewId>('home');
export const activeSkin = createObservable<DeviceSkin>(initialSkin);
export const activeTheme = createObservable<ThemeId>(readStored<ThemeId>('our.theme', 'modern-dark'));
export const activePalette = createObservable<PaletteId>(readStored<PaletteId>('our.palette', 'viridis'));
export const activeComplexity = createObservable<ComplexityLevel>(
  readStored<ComplexityLevel>('our.complexity', 'beginner'),
);
export const tuningStepHz = createObservable<number>(readStored<number>('our.step_hz', 25_000));
export const connectionState = createObservable<ConnectionState>('connecting');
export const offlineReason = createObservable<string>('');
export const audioEnabled = createObservable<boolean>(false);
export const audioVolume = createObservable<number>(readStored<number>('our.audio_vol', 0.55));
export const squelchDb = createObservable<number>(-85);

export const showSelfTestModal = createObservable<boolean>(false);
export const showGodModeDrawer = createObservable<boolean>(false);
export const showWhyDrawer = createObservable<boolean>(false);
export const showQuickPalette = createObservable<boolean>(false);
export const showVfoKeypad = createObservable<boolean>(false);
export const showControlsModal = createObservable<boolean>(false);
export const whyDrawerTab = createObservable<'glossary' | 'tiers'>('glossary');

export type PointerDeviceKind = 'pointer' | 'touch' | 'keyboard' | 'gamepad';
export const activeInputKind = createObservable<PointerDeviceKind>('pointer');
export const connectedGamepads = createObservable<string[]>([]);
export const lastInputSummary = createObservable<string>('Mouse & Keyboard ready');
export const companionLanIps = createObservable<string[]>([]);
export const wakeLockActive = createObservable<boolean>(false);
export const peakHoldEnabled = createObservable<boolean>(false);
export const bookmarkScanActive = createObservable<boolean>(false);

export const daemonStatus = createObservable<DaemonStatus>(DEFAULT_STATUS);
export const systemConfig = createObservable<SystemConfig | null>(null);
export const rawConfigYaml = createObservable<string>('');
export const hasConfigBackup = createObservable<boolean>(false);
export const activeScenarioId = createObservable<string>('fm_city_broadcast');
export const spectrumDbfs = createObservable<number[]>([]);
export const waterfallHistory = createObservable<number[][]>([]);
export const decodedEvents = createObservable<DecodedEvent[]>([]);

export const taskList = createObservable<TaskRecipe[]>([]);
export const profileList = createObservable<HardwareProfile[]>([]);
export const simScenarios = createObservable<SimScenario[]>([]);
export const transmitLog = createObservable<TransmitLogEntry[]>([]);
export const interfacePacks = createObservable<InterfacePack[]>([]);
export const firmwareCatalog = createObservable<FirmwareManifest[]>([]);
export const firmwareActiveSlot = createObservable<string>('A');
export const recordingsList = createObservable<RecordingItem[]>([]);
export const selfTestReport = createObservable<SelfTestReport | null>(null);

export const bookmarks = createObservable<BookmarkItem[]>(readStored<BookmarkItem[]>('our.bookmarks', []));

export const alertRules = createObservable<AlertRule[]>(
  readStored<AlertRule[]>('our.alert_rules', [
    {
      id: 'rule.noaa_wx',
      label: 'NOAA Weather Carrier Watch',
      freq_hz: 162_550_000,
      tolerance_hz: 25_000,
      threshold_dbfs: -65,
      enabled: true,
    },
    {
      id: 'rule.aprs_2m',
      label: 'APRS National Packet Burst',
      freq_hz: 144_390_000,
      tolerance_hz: 15_000,
      threshold_dbfs: -70,
      enabled: true,
    },
  ]),
);
export const alertEvents = createObservable<AlertEvent[]>([]);

activePalette.subscribe((val) => writeStored('our.palette', val));
tuningStepHz.subscribe((val) => writeStored('our.step_hz', val));
bookmarks.subscribe((val) => writeStored('our.bookmarks', val));
alertRules.subscribe((val) => writeStored('our.alert_rules', val));

export const spectrumPeaks: ObservableStore<SpectrumPeak[]> = createObservable<SpectrumPeak[]>([]);
const recomputePeaks = (): void => {
  const bins = spectrumDbfs.get();
  const status = daemonStatus.get();
  spectrumPeaks.set(detectSpectrumPeaks(bins, status.center_hz, status.sample_rate_hz, 6));
};
spectrumDbfs.subscribe(recomputePeaks);
daemonStatus.subscribe(recomputePeaks);

let streamClient: RadioStreamClient | null = null;
let alertEventSeq = 1;
let lastAlertMs = 0;
let squelchSaveTimer: ReturnType<typeof setTimeout> | null = null;
let complexityLoadedFromStorage = readStored<string>('our.complexity_set', '') === '1';

export function setUserComplexity(nextLevel: ComplexityLevel): void {
  complexityLoadedFromStorage = true;
  writeStored('our.complexity_set', '1');
  writeStored('our.complexity', nextLevel);
  activeComplexity.set(nextLevel);
}

export function applyThemeToDocument(themeId: ThemeId | string): void {
  const normalized = normalizeThemeId(String(themeId));
  activeTheme.set(normalized);
  writeStored('our.theme', normalized);
  if (typeof document !== 'undefined') {
    const pack = THEME_PACKS[normalized];
    const root = document.documentElement;
    root.setAttribute('data-theme', pack.colorScheme === 'light' ? 'light' : 'dark');
    root.setAttribute('data-our-theme', normalized);
    root.style.colorScheme = pack.colorScheme;
    root.style.setProperty('--ui-bg', pack.bgPrimary);
    root.style.setProperty('--ui-surface', pack.bgSecondary);
    root.style.setProperty('--ui-surface-2', pack.bgElevated);
    root.style.setProperty('--ui-border', pack.borderSubtle);
    root.style.setProperty('--ui-text', pack.textPrimary);
    root.style.setProperty('--ui-muted', pack.textMuted);
    root.style.setProperty('--ui-accent', pack.accentPrimary);
    root.style.setProperty('--ui-accent-text', pack.accentContrast);
    root.style.setProperty('--ui-success', pack.successFill);
    root.style.setProperty('--ui-danger', pack.dangerFill);
    root.style.fontSize = `${Math.round(pack.fontScale * 100)}%`;
  }
}

export function toggleAudioMonitor(nextState: boolean): void {
  webAudioMonitor.setVolume(getStoreValue(audioVolume));
  const actual = webAudioMonitor.toggle(nextState);
  audioEnabled.set(actual);
}

export function updateAudioVolume(nextVolume: number): void {
  const clamped = Math.max(0, Math.min(1, nextVolume));
  audioVolume.set(clamped);
  writeStored('our.audio_vol', clamped);
  webAudioMonitor.setVolume(clamped);
}

export function updateSquelch(nextDb: number): void {
  squelchDb.set(nextDb);
  webAudioMonitor.setSquelchDb(nextDb);
  if (squelchSaveTimer !== null) {
    clearTimeout(squelchSaveTimer);
  }
  squelchSaveTimer = setTimeout(() => {
    void apiClient.tuneRadio({ squelch_db: nextDb }).catch(() => {});
  }, 250);
}

export function addBookmark(label: string, freqHz: number, mode: string, bandwidthHz: number): void {
  const created: BookmarkItem = {
    id: `bm_${Date.now()}`,
    label: label.trim() || `${(freqHz / 1_000_000).toFixed(3)} MHz`,
    freq_hz: freqHz,
    mode,
    bandwidth_hz: bandwidthHz,
  };
  bookmarks.update((prev) => [created, ...prev].slice(0, 24));
  pushToast('info', `Saved bookmark "${created.label}"`);
}

export function removeBookmark(id: string): void {
  bookmarks.update((prev) => prev.filter((item) => item.id !== id));
}

function evaluateSpectrumAlerts(bins: number[], centerHz: number, sampleRateHz: number): void {
  const nowMs = Date.now();
  if (nowMs - lastAlertMs < 4000 || bins.length < 4 || sampleRateHz <= 0) {
    return;
  }
  const rules = getStoreValue(alertRules);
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
    bandwidth_hz: frame.bandwidth_hz ?? prev.bandwidth_hz,
    mode: frame.mode ?? prev.mode,
    s_meter_dbm: frame.s_meter_dbm,
    tx_active: frame.tx_active,
    sim_active: frame.sim_active,
    hal_backend: frame.hal_backend ?? prev.hal_backend,
    safety_state: frame.safety_state ?? prev.safety_state,
    telemetry: frame.telemetry ?? prev.telemetry,
  }));
  spectrumDbfs.set(frame.spectrum_dbfs);
  waterfallHistory.update((rows) => [frame.spectrum_dbfs, ...rows].slice(0, 96));
  if (Array.isArray(frame.decoded_events)) {
    decodedEvents.set(frame.decoded_events);
  }
  if (frame.audio_pcm_b64) {
    webAudioMonitor.pushPcm16Base64(frame.audio_pcm_b64, frame.s_meter_dbm);
  }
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
      healthRes,
    ] = await Promise.allSettled([
      apiClient.getConfig(),
      apiClient.getTasks(),
      apiClient.getProfiles(),
      apiClient.getSimScenarios(),
      apiClient.getTransmitLog(),
      apiClient.getPacks(),
      apiClient.getFirmwareCatalog(),
      apiClient.getRecordings(),
      apiClient.health(),
    ]);

    if (cfgRes.status === 'fulfilled') {
      const normalizedCfgTheme = cfgRes.value.config?.theme_id
        ? normalizeThemeId(cfgRes.value.config.theme_id)
        : undefined;
      const cfgNormalized = cfgRes.value.config && normalizedCfgTheme
        ? { ...cfgRes.value.config, theme_id: normalizedCfgTheme }
        : cfgRes.value.config;
      systemConfig.set(cfgNormalized);
      rawConfigYaml.set(cfgRes.value.raw_yaml ?? '');
      hasConfigBackup.set(Boolean(cfgRes.value.has_backup));
      if (normalizedCfgTheme && readStored<string>('our.theme', '') === '') {
        applyThemeToDocument(normalizedCfgTheme);
      }
      if (cfgRes.value.config?.complexity && !complexityLoadedFromStorage) {
        activeComplexity.set(cfgRes.value.config.complexity);
      }
      if (typeof cfgRes.value.config?.radio?.squelch_db === 'number') {
        squelchDb.set(cfgRes.value.config.radio.squelch_db);
        webAudioMonitor.setSquelchDb(cfgRes.value.config.radio.squelch_db);
      }
    }
    if (tasksRes.status === 'fulfilled') {
      taskList.set(tasksRes.value);
    }
    if (profilesRes.status === 'fulfilled') {
      profileList.set(normalizeArrayPayload<HardwareProfile>(profilesRes.value, 'profiles'));
    }
    if (scenariosRes.status === 'fulfilled') {
      const scenPayload = scenariosRes.value as { active_scenario_id?: string; scenarios?: SimScenario[] };
      if (typeof scenPayload?.active_scenario_id === 'string') {
        activeScenarioId.set(scenPayload.active_scenario_id);
      }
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
    if (healthRes.status === 'fulfilled' && Array.isArray(healthRes.value.lan_ips)) {
      companionLanIps.set(healthRes.value.lan_ips);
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
  let wasOffline = getStoreValue(connectionState) !== 'online';
  streamClient = new RadioStreamClient(
    handleStreamFrame,
    (connected: boolean, message?: string): void => {
      if (connected) {
        connectionState.set('online');
        offlineReason.set('');
        if (wasOffline) {
          wasOffline = false;
          void refreshAllDaemonData();
        }
      } else {
        wasOffline = true;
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
  const currentStatus = getStoreValue(daemonStatus);
  const modeToUse = nextMode ?? currentStatus.mode;
  const bwToUse = nextBandwidthHz ?? currentStatus.bandwidth_hz;

  daemonStatus.update((prev) => ({
    ...prev,
    center_hz: clampedFreq,
    mode: modeToUse,
    bandwidth_hz: bwToUse,
  }));

  try {
    const res = await apiClient.tuneRadio({
      freq_hz: clampedFreq,
      mode: modeToUse,
      bandwidth_hz: bwToUse,
    });
    daemonStatus.update((prev) => ({
      ...prev,
      center_hz: res.radio.center_hz,
      sample_rate_hz: res.radio.sample_rate_hz,
      bandwidth_hz: res.radio.bandwidth_hz ?? bwToUse,
      mode: res.radio.mode,
    }));
    if (res.config) {
      systemConfig.set(res.config);
      rawConfigYaml.set(res.raw_yaml ?? '');
    }
  } catch (err: unknown) {
    pushToast('warn', toFriendlyError(err));
  }
}

export function parseQuickFrequencyHz(rawInput: string): number | null {
  const cleaned = rawInput.trim().toLowerCase().replace(/,/g, '');
  const match = cleaned.match(/^([0-9]+(?:\.[0-9]+)?)\s*(ghz|g|mhz|m|khz|k|hz|h)?$/);
  if (!match) {
    return null;
  }
  const num = Number(match[1]);
  if (!Number.isFinite(num) || num <= 0) {
    return null;
  }
  const unit = match[2] ?? '';
  if (unit === 'ghz' || unit === 'g') {
    return Math.round(num * 1_000_000_000);
  }
  if (unit === 'mhz' || unit === 'm') {
    return Math.round(num * 1_000_000);
  }
  if (unit === 'khz' || unit === 'k') {
    return Math.round(num * 1_000);
  }
  if (unit === 'hz' || unit === 'h') {
    return Math.round(num);
  }
  if (num < 5_000) {
    return Math.round(num * 1_000_000);
  }
  if (num < 500_000) {
    return Math.round(num * 1_000);
  }
  return Math.round(num);
}
