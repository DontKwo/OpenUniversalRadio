export type ThemeId =
  | 'modern-dark'
  | 'modern-light'
  | 'high-contrast'
  | 'retro-dial'
  | 'dark-tactical'
  | 'large-print';

export type PaletteId =
  | 'viridis'
  | 'inferno'
  | 'cividis'
  | 'teal-amber'
  | 'high-contrast-mono';

export type DeviceSkin = 'desktop' | 'portable' | 'mobile';
export type ComplexityLevel = 'beginner' | 'intermediate' | 'expert';
export type PolicyMode = 'open' | 'strict' | 'classroom' | 'receive_only';
export type RadioMode = 'FM' | 'NFM' | 'AM' | 'USB' | 'LSB' | 'CW' | 'FT8' | 'APRS';

export type ViewId =
  | 'home'
  | 'listen'
  | 'explore'
  | 'lookup'
  | 'transmit'
  | 'library'
  | 'maps'
  | 'engineering'
  | 'learn'
  | 'alerts'
  | 'settings';

export type ConnectionState = 'online' | 'connecting' | 'offline';

export interface RadioConfigBlock {
  center_hz: number;
  sample_rate_hz: number;
  mode: RadioMode;
  active_sdr: string;
  active_antenna: string;
  active_amplifier: string | null;
  active_filter: string | null;
  dummy_load_engaged: boolean;
  squelch_db: number;
  bandwidth_hz?: number;
  tx_power_limit_w: number | null;
  tot_seconds: number;
}

export interface BookmarkItem {
  id: string;
  label: string;
  freq_hz: number;
  mode: RadioMode | string;
  bandwidth_hz: number;
}

export interface HalStatusResponse {
  backend: string;
  endpoint: string | null;
  simulation_active: boolean;
  last_error: string | null;
}

export interface SystemConfig {
  version: string;
  build_class: 'class0_laptop' | 'class1_portable' | 'class2_tethered' | 'class3_lite_mcu' | 'class4_power_addon';
  firmware_variant: string;
  region: string;
  policy_mode: PolicyMode;
  complexity: ComplexityLevel;
  theme_id: ThemeId;
  station_identifier?: string;
  licence_class?: string;
  language?: string;
  units?: 'metric' | 'imperial';
  startup_task?: string;
  radio: RadioConfigBlock;
}

export interface ConfigResponse {
  config: SystemConfig;
  raw_yaml: string;
  has_backup?: boolean;
}

export interface SafetyFlags {
  armed: boolean;
  interlock_closed: boolean;
  heartbeat_ok: boolean;
  relay_confirmed: boolean;
  swr_ok: boolean;
  thermal_ok: boolean;
  supply_ok: boolean;
  tot_ok: boolean;
}

export interface SafetyStateSnapshot {
  state: 'IDLE' | 'ARMED' | 'KEYED' | 'FAULT' | string;
  fault_reason: string | null;
  armed: boolean;
  interlock_closed: boolean;
  heartbeat_ok: boolean;
  relay_confirmed: boolean;
  dummy_load_engaged: boolean;
  swr: number;
  temp_c: number;
  supply_v: number;
  tot_remaining_s: number;
  flags?: Partial<SafetyFlags>;
}

export interface TelemetrySnapshot {
  forward_power_w: number;
  reflected_power_w: number;
  swr: number;
  pa_temp_c: number;
  supply_v: number;
  supply_a: number;
  rf_exposure_safe_m: number;
  active_antenna: string;
  dummy_load_engaged: boolean;
  noise_floor_dbfs: number;
  active_scenario?: string;
  faults?: string[];
}

export interface DecodedEvent {
  id: string;
  kind: 'adsb' | 'ais' | 'aprs' | 'weather_sat' | 'rds' | 'pager' | 'ism' | string;
  timestamp: string;
  freq_hz: number;
  callsign_or_id: string;
  summary: string;
  lat?: number | null;
  lon?: number | null;
  altitude_m?: number | null;
  speed_knots?: number | null;
  heading_deg?: number | null;
  snr_db?: number | null;
  elevation_deg?: number | null;
  doppler_hz?: number | null;
  next_pass_utc?: string | null;
  source?: 'simulated' | 'decoded' | 'external_decoder' | string;
}

export interface DaemonStatus {
  healthy: boolean;
  variant: string;
  build_class: string;
  sim_active: boolean;
  hal_backend?: string;
  hal_endpoint?: string | null;
  tx_active: boolean;
  center_hz: number;
  sample_rate_hz: number;
  bandwidth_hz: number;
  mode: string;
  s_meter_dbm: number;
  policy_mode: PolicyMode;
  active_task_id?: string | null;
  safety_state: SafetyStateSnapshot;
  telemetry: TelemetrySnapshot;
}

export interface StreamFrame {
  center_hz: number;
  sample_rate_hz: number;
  bandwidth_hz?: number;
  spectrum_dbfs: number[];
  s_meter_dbm: number;
  decoded_events: DecodedEvent[];
  safety_state: SafetyStateSnapshot;
  tx_active: boolean;
  sim_active: boolean;
  hal_backend?: string;
  telemetry: TelemetrySnapshot;
  mode?: string;
  audio_pcm_b64?: string | null;
}

export interface TaskRecipe {
  id: string;
  title: string;
  category: string;
  direction: 'rx' | 'tx' | 'trx';
  center_hz: number;
  search_min_hz?: number;
  search_max_hz?: number;
  mode: string;
  bandwidth_hz: number;
  decoder: string | null;
  recommended_antenna: string;
  recommended_filter: string | null;
  summary: string;
  why_text: string;
  suitability?: 'good' | 'weak' | 'wont_work' | string;
  status_chip?: string;
  recommended_now?: boolean;
}

export interface HardwareProfile {
  id: string;
  kind: 'sdr' | 'antenna' | 'amplifier' | 'filter' | 'lna' | 'converter';
  name: string;
  min_hz: number;
  max_hz: number;
  max_sample_rate_hz?: number;
  can_tx?: boolean;
  full_duplex?: boolean;
  max_rx_input_dbm?: number;
  tx_power_max_w?: number;
  required_drive_dbm?: number;
  max_input_drive_dbm?: number;
  gain_db?: number;
  noise_figure_db?: number;
  efficiency?: number;
  dc_input_w?: number;
  supply_voltage_v?: number;
  clock_ppm?: number;
  bias_tee_v?: number;
  connector: string;
  expected_swr?: number;
  power_rating_w?: number;
  datasheet_source: string;
}

export interface PlanStage {
  name: string;
  kind: string;
  gain_db: number;
  drive_dbm?: number;
  attenuation_db?: number;
}

export interface PlanResult {
  feasible: boolean;
  true_center_hz: number;
  sample_rate_hz: number;
  antenna_score: 'good' | 'weak' | 'wont_work' | string;
  antenna_reason: string;
  chain: PlanStage[];
  warnings: string[];
  recommended_filter: string | null;
  expected_swr: number;
}

export interface SelfTestCheck {
  subsystem: string;
  status: 'pass' | 'warn' | 'fail';
  detail: string;
  remediation: string;
}

export interface SelfTestReport {
  overall_status: 'pass' | 'warn' | 'fail';
  timestamp: string;
  checks: SelfTestCheck[];
}

export interface DriveLadderStep {
  stage: string;
  input_dbm: number;
  attenuator_db: number;
  output_dbm: number;
  max_allowed_dbm: number;
  within_rating: boolean;
}

export interface TransmitPreflightRequest {
  freq_hz: number;
  mode: string;
  bandwidth_hz: number;
  power_w: number;
  dummy_load: boolean;
  lpf_engaged: boolean;
  confirmation_text: string;
  station_id: string;
}

export interface TransmitPreflightResult {
  allowed: boolean;
  hardfloor_blocked: boolean;
  would_block: boolean;
  citation: string | null;
  band_advisory: string;
  requires_typed_confirm: boolean;
  requires_lpf_confirm: boolean;
  drive_ladder: DriveLadderStep[];
  drive_ladder_notice?: string | null;
  rf_exposure_safe_m: number;
  reasons: string[];
}

export interface TransmitKeyResult {
  keyed: boolean;
  tx_active: boolean;
  message: string;
  preflight: TransmitPreflightResult;
}

export interface TransmitLogEntry {
  id: string;
  timestamp: string;
  freq_hz: number;
  mode: string;
  power_w: number;
  dummy_load: boolean;
  station_id: string;
  outcome: 'KEYED' | 'BLOCKED' | 'UNKEYED' | 'FAULT' | string;
  citation: string | null;
  notes: string;
}

export interface SimScenario {
  id: string;
  title: string;
  seed: number;
  sample_rate_hz: number;
  center_hz: number;
  noise_floor_dbfs: number;
  emitters: Array<{
    id: string;
    label: string;
    freq_hz: number;
    modulation: string;
    power_dbfs: number;
    bandwidth_hz: number;
    payload?: string;
  }>;
}

export interface RfExposureResult {
  power_density_mw_cm2: number;
  uncontrolled_limit_mw_cm2: number;
  controlled_limit_mw_cm2: number;
  safe_distance_uncontrolled_m: number;
  safe_distance_controlled_m: number;
  compliant_at_test_distance: boolean;
}

export interface LinkBudgetResult {
  fspl_db: number;
  eirp_dbm: number;
  rx_power_dbm: number;
  noise_floor_dbm: number;
  snr_db: number;
  link_margin_db: number;
}

export interface PowerBudgetResult {
  dc_input_w: number;
  dc_current_a: number;
  voltage_drop_v: number;
  load_voltage_v: number;
  battery_runtime_hours: number;
  thermal_rise_c: number;
  wire_safe: boolean;
}

export interface InterfacePack {
  id: string;
  name: string;
  version: string;
  author: string;
  license: string;
  screen_sizes: string[];
  permissions: string[];
  tokens: Record<string, string | number>;
}

export interface FirmwareManifest {
  variant: string;
  target_arch: string;
  version: string;
  sha256: string;
  size_bytes: number;
  rollback_capable: boolean;
  flash_method: 'uf2' | 'webserial' | 'pi_tryboot_ab' | 'native_installer' | string;
  active_slot?: string;
}

export interface FirmwareDryRunResult {
  verified: boolean;
  sha256_match: boolean;
  computed_sha256: string;
  from_slot: string;
  to_slot: string;
  rollback_armed: boolean;
  steps: string[];
  message: string;
}

export interface WorkbenchGenerateResult {
  artifact_name: string;
  artifact_kind: string;
  summary: string;
  code_preview: string;
  sim_verified: boolean;
  sim_report: string;
  requested_permissions: string[];
  added_permissions: string[];
  removed_permissions: string[];
  requires_human_review: boolean;
}

export interface RecordingItem {
  id: string;
  filename: string;
  created_utc: string;
  center_hz: number;
  sample_rate_hz: number;
  duration_s: number;
  size_bytes: number;
  format: 'sigmf' | 'wav' | 'iq' | string;
  notes: string;
  sigmf_meta?: Record<string, unknown>;
}

export interface AlertRule {
  id: string;
  label: string;
  freq_hz: number;
  tolerance_hz: number;
  threshold_dbfs: number;
  enabled: boolean;
}

export interface AlertEvent {
  id: string;
  rule_id: string;
  label: string;
  timestamp: string;
  freq_hz: number;
  peak_dbfs: number;
}

export interface FriendlyToast {
  id: string;
  severity: 'info' | 'warn' | 'error';
  message: string;
  detail?: string;
}

export interface SpectrumPeak {
  index: number;
  freq_hz: number;
  power_dbfs: number;
  label: string;
}

export interface RadioTierItem {
  id: string;
  name: string;
  budget: string;
  bomCost: string;
  timeSkill: string;
  summary: string;
  keyParts: string;
  upgradeRole: string;
  zeroSoldering: boolean;
}
