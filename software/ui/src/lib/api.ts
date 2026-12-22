import { ApiClientError, toFriendlyError } from './errors';
import * as normalizers from './normalizers';
import { handleWasmApi, isStaticClientOrigin, stepWasmFrame } from './wasmBridge';
import { UI_STRINGS } from './strings';
import type {
  ConfigResponse,
  DaemonStatus,
  FirmwareDryRunResult,
  FirmwareManifest,
  HardwareProfile,
  InterfacePack,
  LinkBudgetResult,
  PlanResult,
  PowerBudgetResult,
  RecordingItem,
  RfExposureResult,
  SafetyStateSnapshot,
  SelfTestReport,
  SimScenario,
  StreamFrame,
  SystemConfig,
  TaskRecipe,
  TransmitKeyResult,
  TransmitLogEntry,
  TransmitPreflightRequest,
  TransmitPreflightResult,
  WorkbenchGenerateResult,
} from './types';

export interface HealthResponse {
  ok: boolean;
  status?: string;
  version?: string;
  lan_ips?: string[];
}

export interface PlanRequest {
  freq_hz: number;
  mode: string;
  bandwidth_hz?: number;
  active_sdr?: string;
  active_antenna?: string;
  active_amplifier?: string | null;
  active_filter?: string | null;
}

export interface RfExposureRequest {
  power_w: number;
  antenna_gain_dbi: number;
  freq_mhz: number;
  distance_m: number;
  duty_cycle: number;
}

export interface LinkBudgetRequest {
  tx_power_dbm: number;
  tx_gain_dbi: number;
  rx_gain_dbi: number;
  freq_mhz: number;
  distance_km: number;
  bandwidth_hz: number;
  noise_figure_db: number;
  required_snr_db: number;
}

export interface PowerBudgetRequest {
  tx_power_w: number;
  efficiency: number;
  supply_v: number;
  cable_length_m: number;
  awg: number;
  battery_wh: number;
  duty_cycle: number;
  ambient_c: number;
}

export interface WorkbenchGenerateRequest {
  prompt: string;
  kind: 'decoder' | 'task' | 'pack' | 'theme' | 'profile' | 'modulator';
  run_in_sim: boolean;
}

export class RadioApiClient {
  private readonly baseUrl: string;
  private readonly timeoutMs: number;

  public constructor(baseUrl: string = '', timeoutMs: number = 8000) {
    this.baseUrl = baseUrl.replace(/\/+$/, '');
    this.timeoutMs = timeoutMs;
  }

  public getBaseUrl(): string {
    return this.baseUrl;
  }

  private async requestJson<TResponse>(
    method: 'GET' | 'POST' | 'PUT' | 'DELETE',
    path: string,
    payload?: unknown,
  ): Promise<TResponse> {
    if (isStaticClientOrigin()) {
      return (await handleWasmApi(method, path, payload)) as TResponse;
    }
    const controller = new AbortController();
    const timerHandle = setTimeout(() => controller.abort(), this.timeoutMs);
    const url = `${this.baseUrl}${path}`;
    try {
      const headers: Record<string, string> = {
        Accept: 'application/json',
      };
      const init: RequestInit = {
        method,
        headers,
        signal: controller.signal,
      };
      if (payload !== undefined) {
        headers['Content-Type'] = 'application/json';
        init.body = JSON.stringify(payload);
      }
      const response = await fetch(url, init);
      const rawText = await response.text();
      let parsedBody: Record<string, unknown> | unknown = {};
      if (rawText.trim().length > 0) {
        try {
          parsedBody = JSON.parse(rawText) as Record<string, unknown>;
        } catch {
          parsedBody = { message: rawText.slice(0, 140) };
        }
      }
      if (!response.ok) {
        const record = typeof parsedBody === 'object' && parsedBody !== null
          ? (parsedBody as Record<string, unknown>)
          : {};
        const msgRaw =
          (typeof record.message === 'string' && record.message) ||
          (typeof record.error === 'string' && record.error) ||
          (typeof record.detail === 'string' && record.detail) ||
          `Daemon returned HTTP ${response.status}`;
        throw new ApiClientError(response.status, msgRaw.split('\n')[0].slice(0, 160));
      }
      return parsedBody as TResponse;
    } catch (err: unknown) {
      if (err instanceof ApiClientError) {
        throw err;
      }
      throw new ApiClientError(0, toFriendlyError(err));
    } finally {
      clearTimeout(timerHandle);
    }
  }

  public health(): Promise<HealthResponse> {
    return this.requestJson<HealthResponse>('GET', '/api/v1/health');
  }

  public async status(): Promise<DaemonStatus> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/status');
    return normalizers.normalizeDaemonStatus(raw);
  }

  public getConfig(): Promise<ConfigResponse> {
    return this.requestJson<ConfigResponse>('GET', '/api/v1/config');
  }

  public putConfig(payload: { config?: SystemConfig; raw_yaml?: string }): Promise<ConfigResponse> {
    return this.requestJson<ConfigResponse>('PUT', '/api/v1/config', payload);
  }

  public revertConfig(): Promise<ConfigResponse> {
    return this.requestJson<ConfigResponse>('POST', '/api/v1/config/revert', {});
  }

  public getBandplans(): Promise<{ ok: boolean; active_region: string; regions: string[] }> {
    return this.requestJson<{ ok: boolean; active_region: string; regions: string[] }>('GET', '/api/v1/bandplans');
  }

  public decodeRecordingAdsb(stem: string): Promise<{ ok: boolean; count: number; stem: string }> {
    const encoded = encodeURIComponent(stem);
    return this.requestJson<{ ok: boolean; count: number; stem: string }>(
      'POST',
      `/api/v1/library/recordings/${encoded}/decode-adsb`,
      {},
    );
  }

  public ingestDecoderEvents(payload: string): Promise<{ ok: boolean; added: number }> {
    return this.requestJson<{ ok: boolean; added: number }>('POST', '/api/v1/decoders/ingest', { payload });
  }

  public async getTasks(): Promise<TaskRecipe[]> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/tasks');
    return normalizers.normalizeTasks(raw);
  }

  public activateTask(taskId: string): Promise<{ activated: boolean; status: DaemonStatus; message?: string }> {
    const encodedId = encodeURIComponent(taskId);
    return this.requestJson<{ activated: boolean; status: DaemonStatus; message?: string }>(
      'POST',
      `/api/v1/tasks/${encodedId}/activate`,
      {},
    );
  }

  public getProfiles(): Promise<{ profiles: HardwareProfile[] } | HardwareProfile[]> {
    return this.requestJson<{ profiles: HardwareProfile[] } | HardwareProfile[]>(
      'GET',
      '/api/v1/profiles',
    );
  }

  public async runPlan(req: PlanRequest): Promise<PlanResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/plan', {
      freq_hz: req.freq_hz,
      mode: req.mode,
      sdr_id: req.active_sdr,
      antenna_id: req.active_antenna,
      amplifier_id: req.active_amplifier ?? undefined,
      filter_id: req.active_filter ?? undefined,
    });
    return normalizers.normalizePlan(raw);
  }

  public tuneRadio(req: {
    freq_hz?: number;
    mode?: string;
    bandwidth_hz?: number;
    sample_rate_hz?: number;
    squelch_db?: number;
  }): Promise<{ ok: boolean; radio: SystemConfig['radio']; config: SystemConfig; raw_yaml: string }> {
    return this.requestJson<{
      ok: boolean;
      radio: SystemConfig['radio'];
      config: SystemConfig;
      raw_yaml: string;
    }>('POST', '/api/v1/radio/tune', req);
  }

  public getHalStatus(): Promise<{
    backend: string;
    endpoint: string | null;
    simulation_active: boolean;
    last_error: string | null;
  }> {
    return this.requestJson('GET', '/api/v1/hal');
  }

  public connectHal(payload: {
    backend: string;
    endpoint?: string;
    stem?: string;
  }): Promise<{ ok: boolean; backend: string; endpoint?: string | null; simulation_active: boolean }> {
    return this.requestJson('POST', '/api/v1/hal/connect', payload);
  }

  public disconnectHal(): Promise<{ ok: boolean; backend: string; simulation_active: boolean }> {
    return this.requestJson('POST', '/api/v1/hal/disconnect', {});
  }

  public async runSelfTest(): Promise<SelfTestReport> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/self-test', {});
    return normalizers.normalizeSelfTest(raw);
  }

  public async transmitPreflight(req: TransmitPreflightRequest): Promise<TransmitPreflightResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/transmit/preflight', {
      freq_hz: req.freq_hz,
      occupied_bw_hz: req.bandwidth_hz,
      mode: req.mode,
      desired_power_w: req.power_w,
      dummy_load_verified: req.dummy_load,
      lpf_missing_confirmed: !req.lpf_engaged,
      typed_confirm_token: req.confirmation_text || null,
      station_identifier: req.station_id,
    });
    return normalizers.normalizePreflight(raw);
  }

  public async transmitKey(req: TransmitPreflightRequest): Promise<TransmitKeyResult> {
    const raw = await this.requestJson<Record<string, unknown>>('POST', '/api/v1/transmit/key', {
      freq_hz: req.freq_hz,
      occupied_bw_hz: req.bandwidth_hz,
      mode: req.mode,
      desired_power_w: req.power_w,
      dummy_load_verified: req.dummy_load,
      lpf_missing_confirmed: !req.lpf_engaged,
      typed_confirm_token: req.confirmation_text || null,
      station_identifier: req.station_id,
    });
    const preflight = normalizers.normalizePreflight(raw.preflight ?? raw);
    const keyed = typeof raw.keyed === 'boolean' ? raw.keyed : Boolean(raw.tx_active);
    return {
      keyed,
      tx_active: Boolean(raw.tx_active ?? keyed),
      message: typeof raw.message === 'string'
        ? raw.message
        : (typeof raw.blocked_by === 'string' ? raw.blocked_by : preflight.band_advisory),
      preflight,
    };
  }

  public transmitUnkey(): Promise<{ keyed: boolean; tx_active: boolean; message?: string }> {
    return this.requestJson<{ keyed: boolean; tx_active: boolean; message?: string }>(
      'POST',
      '/api/v1/transmit/unkey',
      {},
    );
  }

  public async getTransmitLog(): Promise<TransmitLogEntry[]> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/transmit/log');
    return normalizers.normalizeTransmitLog(raw);
  }

  public async getSafetyState(): Promise<SafetyStateSnapshot> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/safety/state');
    return normalizers.normalizeSafetyState(raw);
  }

  public async setSafetyArm(armed: boolean): Promise<SafetyStateSnapshot> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/safety/arm', { armed });
    return normalizers.normalizeSafetyState(raw);
  }

  public async resetSafety(): Promise<SafetyStateSnapshot> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/safety/reset', {
      clear_sim_faults: true,
    });
    return normalizers.normalizeSafetyState(raw);
  }

  public getSimScenarios(): Promise<{ scenarios: SimScenario[] } | SimScenario[]> {
    return this.requestJson<{ scenarios: SimScenario[] } | SimScenario[]>(
      'GET',
      '/api/v1/sim/scenarios',
    );
  }

  public setSimScenario(scenarioId: string): Promise<{ scenario_id: string }> {
    return this.requestJson<{ scenario_id: string }>('POST', '/api/v1/sim/fault', {
      scenario_id: scenarioId,
    });
  }

  public async injectSimFault(faultKind: string, active: boolean): Promise<SafetyStateSnapshot> {
    let patch: Record<string, boolean>;
    if (faultKind === 'clear') {
      patch = {
        swr_spike: false,
        interlock_open: false,
        heartbeat_loss: false,
        thermal_throttle: false,
        unplugged_antenna: false,
        low_battery: false,
      };
    } else if (faultKind === 'open_interlock') {
      patch = { interlock_open: active };
    } else if (faultKind === 'overtemp') {
      patch = { thermal_throttle: active };
    } else {
      patch = { [faultKind]: active };
    }
    const raw = await this.requestJson<Record<string, unknown>>('POST', '/api/v1/sim/fault', { patch });
    return normalizers.normalizeSafetyState(raw.safety_state ?? raw);
  }

  public async setSimAntenna(
    antennaId: string,
    dummyLoadEngaged: boolean,
  ): Promise<{ active_antenna: string; dummy_load_engaged: boolean }> {
    const raw = await this.requestJson<Record<string, unknown>>('POST', '/api/v1/sim/antenna', {
      antenna_id: antennaId,
      dummy_load_engaged: dummyLoadEngaged,
    });
    const tel = (raw.telemetry ?? {}) as Record<string, unknown>;
    return {
      active_antenna: typeof tel.active_antenna_id === 'string' ? tel.active_antenna_id : antennaId,
      dummy_load_engaged: typeof tel.dummy_load_engaged === 'boolean' ? tel.dummy_load_engaged : dummyLoadEngaged,
    };
  }

  public async calcRfExposure(req: RfExposureRequest): Promise<RfExposureResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/tools/rf-exposure', {
      ...req,
      freq_hz: req.freq_mhz * 1_000_000,
      ground_reflection: true,
    });
    return normalizers.normalizeRfExposure(raw);
  }

  public async calcLinkBudget(req: LinkBudgetRequest): Promise<LinkBudgetResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/tools/link-budget', {
      ...req,
      freq_hz: req.freq_mhz * 1_000_000,
      distance_m: req.distance_km * 1000,
      tx_loss_db: 0,
      rx_loss_db: 0,
    });
    return normalizers.normalizeLinkBudget(raw);
  }

  public async calcPowerBudget(req: PowerBudgetRequest): Promise<PowerBudgetResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/tools/power-budget', {
      ...req,
      rf_power_w: req.tx_power_w,
      cable_awg: req.awg,
      ambient_temp_c: req.ambient_c,
      heatsink_c_per_w: 1.5,
    });
    return normalizers.normalizePowerBudget(raw);
  }

  public getPacks(): Promise<{ packs: InterfacePack[] } | InterfacePack[]> {
    return this.requestJson<{ packs: InterfacePack[] } | InterfacePack[]>('GET', '/api/v1/packs');
  }

  public async getFirmwareCatalog(): Promise<{ catalog: FirmwareManifest[]; active_slot?: string }> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/firmware/catalog');
    const normalized = normalizers.normalizeFirmwareCatalog(raw);
    return { catalog: normalized.catalog, active_slot: normalized.activeSlot };
  }

  public async runFirmwareDryRun(req: { variant: string; target_arch: string; sha256: string }): Promise<FirmwareDryRunResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/firmware/flash-dryrun', req);
    return normalizers.normalizeFirmwareDryRun(raw);
  }

  public async generateWorkbench(req: WorkbenchGenerateRequest): Promise<WorkbenchGenerateResult> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/workbench/generate', {
      ...req,
      artifact_kind: req.kind,
    });
    return normalizers.normalizeWorkbench(raw);
  }

  public async getRecordings(): Promise<RecordingItem[]> {
    const raw = await this.requestJson<unknown>('GET', '/api/v1/library/recordings');
    const list = normalizeArrayPayload<unknown>(raw, 'recordings');
    return list.map((entry) => normalizers.normalizeRecording(entry));
  }

  public async saveRewind(seconds: number, notes: string): Promise<RecordingItem> {
    const raw = await this.requestJson<unknown>('POST', '/api/v1/library/rewind-save', {
      seconds,
      description: notes,
    });
    return normalizers.normalizeRecording(raw);
  }

  public deleteRecording(stem: string): Promise<{ ok: boolean; deleted: string }> {
    return this.requestJson('DELETE', `/api/v1/library/recordings/${encodeURIComponent(stem)}`);
  }

  public replayRecording(stem: string): Promise<{ ok: boolean; backend: string; stem: string }> {
    return this.requestJson('POST', `/api/v1/library/recordings/${encodeURIComponent(stem)}/replay`, {});
  }

  public recordingMetaUrl(stem: string): string {
    return `${this.baseUrl}/api/v1/library/recordings/${encodeURIComponent(stem)}/meta`;
  }

  public recordingDataUrl(stem: string): string {
    return `${this.baseUrl}/api/v1/library/recordings/${encodeURIComponent(stem)}/data`;
  }
}

export function buildWebSocketUrl(baseUrl: string = ''): string {
  if (/^https?:\/\//i.test(baseUrl)) {
    return `${baseUrl.replace(/^http/i, 'ws').replace(/\/+$/, '')}/ws/stream`;
  }
  if (typeof window !== 'undefined' && window.location) {
    const wsProto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    return `${wsProto}//${window.location.host}/ws/stream`;
  }
  const fallbackIp = '127.0.0.1';
  const fallbackPort = 8080;
  return `ws://${fallbackIp}:${fallbackPort}/ws/stream`;
}

export class RadioStreamClient {
  private readonly wsUrl: string;
  private socket: WebSocket | null = null;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private wasmTimer: ReturnType<typeof setInterval> | null = null;
  private reconnectDelayMs = 600;
  private stopped = false;

  private readonly onFrame: (frame: StreamFrame) => void;
  private readonly onStatus: (connected: boolean, message?: string) => void;

  public constructor(
    onFrame: (frame: StreamFrame) => void,
    onStatus: (connected: boolean, message?: string) => void,
    wsUrl?: string,
  ) {
    this.onFrame = onFrame;
    this.onStatus = onStatus;
    this.wsUrl = wsUrl ?? buildWebSocketUrl();
  }

  public connect(): void {
    this.stopped = false;
    if (isStaticClientOrigin()) {
      this.onStatus(true);
      if (this.wasmTimer === null && typeof setInterval !== 'undefined') {
        const pump = (): void => {
          if (this.stopped) {
            return;
          }
          void stepWasmFrame()
            .then((raw) => {
              if (this.stopped) {
                return;
              }
              const normalized = normalizers.normalizeStreamFrame(raw);
              if (normalized) {
                this.onFrame(normalized);
              }
            })
            .catch(() => {});
        };
        pump();
        this.wasmTimer = setInterval(pump, 66);
      }
      return;
    }
    if (typeof WebSocket === 'undefined') {
      this.onStatus(false, UI_STRINGS.daemonOfflineDetail);
      return;
    }
    this.cleanupSocket();
    try {
      this.socket = new WebSocket(this.wsUrl);
      this.socket.onopen = (): void => {
        this.reconnectDelayMs = 600;
        this.onStatus(true);
      };
      this.socket.onmessage = (event: MessageEvent): void => {
        if (typeof event.data !== 'string') {
          return;
        }
        try {
          const parsed = JSON.parse(event.data) as unknown;
          const normalized = normalizers.normalizeStreamFrame(parsed);
          if (normalized) {
            this.onFrame(normalized);
          }
        } catch {
          // Ignore transient malformed WS frame without flapping link state
        }
      };
      this.socket.onerror = (): void => {
        this.onStatus(false, UI_STRINGS.networkFailureFriendly);
      };
      this.socket.onclose = (): void => {
        this.onStatus(false);
        this.scheduleReconnect();
      };
    } catch {
      this.onStatus(false, UI_STRINGS.networkFailureFriendly);
      this.scheduleReconnect();
    }
  }

  public disconnect(): void {
    this.stopped = true;
    if (this.wasmTimer !== null) {
      clearInterval(this.wasmTimer);
      this.wasmTimer = null;
    }
    if (this.reconnectTimer !== null) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
    this.cleanupSocket();
  }

  private cleanupSocket(): void {
    if (this.socket) {
      this.socket.onopen = null;
      this.socket.onmessage = null;
      this.socket.onerror = null;
      this.socket.onclose = null;
      try {
        this.socket.close();
      } catch {
        // Ignore close errors on already-closed sockets
      }
      this.socket = null;
    }
  }

  private scheduleReconnect(): void {
    if (this.stopped || this.reconnectTimer !== null) {
      return;
    }
    const waitMs = this.reconnectDelayMs;
    this.reconnectDelayMs = Math.min(5000, Math.round(this.reconnectDelayMs * 1.6));
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      if (!this.stopped) {
        this.connect();
      }
    }, waitMs);
  }
}

export function normalizeArrayPayload<TItem>(
  rawPayload: unknown,
  nestedKey: string,
): TItem[] {
  if (Array.isArray(rawPayload)) {
    return rawPayload as TItem[];
  }
  if (rawPayload && typeof rawPayload === 'object') {
    const record = rawPayload as Record<string, unknown>;
    const inner = record[nestedKey];
    if (Array.isArray(inner)) {
      return inner as TItem[];
    }
  }
  return [];
}

export const apiClient = new RadioApiClient(
  (typeof import.meta !== 'undefined' && import.meta.env && typeof import.meta.env.VITE_API_BASE === 'string')
    ? import.meta.env.VITE_API_BASE
    : '',
);
