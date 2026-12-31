import type {
  DaemonStatus,
  FirmwareDryRunResult,
  FirmwareManifest,
  LinkBudgetResult,
  PlanResult,
  PowerBudgetResult,
  RecordingItem,
  RfExposureResult,
  SafetyStateSnapshot,
  SelfTestCheck,
  SelfTestReport,
  StreamFrame,
  SystemConfig,
  TaskRecipe,
  TelemetrySnapshot,
  TransmitLogEntry,
  TransmitPreflightResult,
  WorkbenchGenerateResult,
} from './types';

function asRecord(value: unknown): Record<string, unknown> {
  if (value && typeof value === 'object' && !Array.isArray(value)) {
    return value as Record<string, unknown>;
  }
  return {};
}

function asNumber(value: unknown, fallback: number): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
}

function asString(value: unknown, fallback: string = ''): string {
  return typeof value === 'string' ? value : fallback;
}

function asBool(value: unknown, fallback: boolean = false): boolean {
  return typeof value === 'boolean' ? value : fallback;
}

export function normalizeSafetyState(raw: unknown, fallbackDummyLoad: boolean = true): SafetyStateSnapshot {
  const rec = asRecord(raw);
  const rawState = asString(rec.state, 'IDLE');
  const reasonVal = typeof rec.reason === 'string'
    ? rec.reason
    : typeof rec.fault_reason === 'string'
      ? rec.fault_reason
      : null;

  let mappedState = rawState;
  let armed = asBool(rec.armed, false);
  if (rawState === 'ArmedIdle' || rawState === 'armed_idle') {
    mappedState = 'ARMED';
    armed = true;
  } else if (rawState === 'Transmitting' || rawState === 'transmitting') {
    mappedState = 'KEYED';
    armed = true;
  } else if (rawState === 'LatchedFault' || rawState === 'latched_fault') {
    mappedState = 'FAULT';
  } else if (rawState === 'Disarmed' || rawState === 'PowerUpOff' || rawState === 'disarmed' || rawState === 'power_up_off') {
    mappedState = 'IDLE';
    armed = false;
  }

  return {
    state: mappedState,
    fault_reason: reasonVal,
    armed,
    interlock_closed: asBool(rec.interlock_closed, reasonVal !== 'interlock_open'),
    heartbeat_ok: asBool(rec.heartbeat_ok, reasonVal !== 'heartbeat_timeout'),
    relay_confirmed: asBool(rec.relay_confirmed, reasonVal !== 'relay_sense_mismatch'),
    dummy_load_engaged: asBool(rec.dummy_load_engaged, fallbackDummyLoad),
    swr: asNumber(rec.swr, 1.1),
    temp_c: asNumber(rec.temp_c, 28.5),
    supply_v: asNumber(rec.supply_v, 13.8),
    tot_remaining_s: asNumber(rec.tot_remaining_s, 180),
  };
}

export function normalizeTelemetry(raw: unknown, fallbackNoiseFloor: number = -96): TelemetrySnapshot {
  const rec = asRecord(raw);
  return {
    forward_power_w: asNumber(rec.forward_power_w, 0),
    reflected_power_w: asNumber(rec.reflected_power_w, 0),
    swr: asNumber(rec.swr ?? rec.measured_swr, 1.1),
    pa_temp_c: asNumber(rec.pa_temp_c, 28.5),
    supply_v: asNumber(rec.supply_v ?? rec.battery_v, 13.8),
    supply_a: asNumber(rec.supply_a, 0.9),
    rf_exposure_safe_m: asNumber(rec.rf_exposure_safe_m, 0.4),
    active_antenna: asString(rec.active_antenna ?? rec.active_antenna_id, 'telescopic_whip'),
    dummy_load_engaged: asBool(rec.dummy_load_engaged, true),
    noise_floor_dbfs: asNumber(rec.noise_floor_dbfs, fallbackNoiseFloor),
    active_scenario: typeof rec.active_scenario === 'string' ? rec.active_scenario : undefined,
    faults: Array.isArray(rec.faults) ? (rec.faults as string[]) : [],
  };
}

export function normalizeStreamFrame(raw: unknown): StreamFrame | null {
  const rec = asRecord(raw);
  const spectrumRaw = Array.isArray(rec.spectrum_dbfs)
    ? rec.spectrum_dbfs
    : Array.isArray(rec.bins_dbfs)
      ? rec.bins_dbfs
      : null;
  if (!spectrumRaw) {
    return null;
  }
  const noiseFloor = asNumber(rec.noise_floor_dbfs, -96);
  const telemetry = normalizeTelemetry(rec.telemetry ?? rec.sim_telemetry, noiseFloor);
  const safety = normalizeSafetyState(rec.safety_state, telemetry.dummy_load_engaged);
  safety.swr = telemetry.swr;
  safety.temp_c = telemetry.pa_temp_c;
  safety.supply_v = telemetry.supply_v;

  return {
    center_hz: asNumber(rec.center_hz, 98_500_000),
    sample_rate_hz: asNumber(rec.sample_rate_hz, 2_400_000),
    bandwidth_hz: asNumber(rec.bandwidth_hz, 200_000),
    spectrum_dbfs: spectrumRaw.map((bin) => asNumber(bin, -110)),
    s_meter_dbm: asNumber(rec.s_meter_dbm ?? rec.peak_dbfs, -85),
    decoded_events: normalizeDecodedEvents(rec.decoded_events),
    safety_state: safety,
    tx_active: asBool(rec.tx_active, false),
    sim_active: asBool(rec.simulation_banner ?? rec.sim_active, true),
    hal_backend: typeof rec.hal_backend === 'string' ? rec.hal_backend : undefined,
    telemetry,
    mode: typeof rec.mode === 'string' ? rec.mode : undefined,
    audio_pcm_b64: typeof rec.audio_pcm_b64 === 'string' ? rec.audio_pcm_b64 : null,
  };
}

export function normalizeDecodedEvents(raw: unknown): StreamFrame['decoded_events'] {
  if (!Array.isArray(raw)) {
    return [];
  }
  return raw.map((entry, idx) => {
    const rec = asRecord(entry);
    const proto = asString(rec.kind ?? rec.protocol, 'sig').toLowerCase();
    const mappedKind = proto === 'hi-21cm' ? 'weather_sat' : proto;
    return {
      id: asString(rec.id, `ev_${idx}`),
      kind: mappedKind,
      timestamp: asString(rec.timestamp, ''),
      freq_hz: asNumber(rec.freq_hz, 0),
      callsign_or_id: asString(rec.callsign_or_id, 'STATION'),
      summary: asString(rec.summary, ''),
      lat: typeof rec.lat === 'number' ? rec.lat : null,
      lon: typeof rec.lon === 'number' ? rec.lon : null,
      altitude_m: typeof rec.altitude_m === 'number' ? rec.altitude_m : null,
      snr_db: typeof rec.snr_db === 'number' ? rec.snr_db : null,
      source: asString(rec.source, 'simulated'),
    };
  });
}

export function normalizeTasks(raw: unknown): TaskRecipe[] {
  const list = Array.isArray(raw)
    ? raw
    : Array.isArray(asRecord(raw).tasks)
      ? (asRecord(raw).tasks as unknown[])
      : [];

  return list.map((item) => {
    const rec = asRecord(item);
    if (rec.task && typeof rec.task === 'object') {
      const innerTask = asRecord(rec.task);
      const antScore = asRecord(rec.antenna_score);
      return {
        ...(innerTask as unknown as TaskRecipe),
        suitability: asString(antScore.score, 'good'),
        status_chip: asString(rec.status_chip, asString(antScore.reason, 'Ready')),
        recommended_now: asString(antScore.score) === 'good',
      };
    }
    return rec as unknown as TaskRecipe;
  });
}

export function normalizeSelfTest(raw: unknown): SelfTestReport {
  const rec = asRecord(raw);
  const rawChecks = Array.isArray(rec.checks) ? rec.checks : [];
  const checks: SelfTestCheck[] = rawChecks.map((entry) => {
    const item = asRecord(entry);
    const passed = typeof item.passed === 'boolean' ? item.passed : item.status === 'pass';
    return {
      subsystem: asString(item.subsystem || item.name, 'Subsystem'),
      status: (typeof item.status === 'string'
        ? item.status
        : passed
          ? 'pass'
          : 'fail') as SelfTestCheck['status'],
      detail: asString(item.detail, ''),
      remediation: asString(item.remediation ?? item.fix_hint, ''),
    };
  });
  const summaryStatus = typeof rec.overall_status === 'string'
    ? (rec.overall_status as SelfTestReport['overall_status'])
    : asBool(rec.ok, true)
      ? 'pass'
      : 'fail';
  return {
    overall_status: summaryStatus,
    timestamp: asString(rec.timestamp, new Date().toISOString()),
    checks,
  };
}

export function normalizeFirmwareCatalog(raw: unknown): { catalog: FirmwareManifest[]; activeSlot: string } {
  const rec = asRecord(raw);
  const list = Array.isArray(raw)
    ? raw
    : Array.isArray(rec.catalog)
      ? (rec.catalog as unknown[])
      : Array.isArray(rec.variants)
        ? (rec.variants as unknown[])
        : [];
  const catalog = list.map((entry) => {
    const item = asRecord(entry);
    if (item.manifest && typeof item.manifest === 'object') {
      return item.manifest as FirmwareManifest;
    }
    return item as unknown as FirmwareManifest;
  });
  return {
    catalog,
    activeSlot: asString(rec.active_slot, 'A'),
  };
}

export function normalizeFirmwareDryRun(raw: unknown): FirmwareDryRunResult {
  const rec = asRecord(raw);
  const manifest = asRecord(rec.manifest);
  const steps = Array.isArray(rec.steps) ? (rec.steps as string[]) : [];
  const activeSlot = asString(rec.active_slot, 'slot_b');
  const nextSlot = asString(rec.next_slot, activeSlot);
  const rolledBack = asBool(rec.rolled_back, false);
  const verifiedVal = asBool(rec.verified, asBool(rec.ok, true));
  return {
    verified: verifiedVal,
    sha256_match: asBool(rec.sha256_match, verifiedVal),
    computed_sha256: asString(rec.computed_sha256, asString(manifest.sha256, '')),
    from_slot: asString(rec.from_slot, 'slot_a'),
    to_slot: asString(rec.to_slot, nextSlot),
    rollback_armed: asBool(rec.rollback_armed, !rolledBack && asBool(manifest.rollback_capable, true)),
    steps,
    message: asString(rec.message, steps.join(' ') || 'Dry-run verification completed.'),
  };
}

export function normalizeDaemonStatus(raw: unknown): DaemonStatus {
  const rec = asRecord(raw);
  const cfg = asRecord(rec.config) as Partial<SystemConfig>;
  const radio = asRecord(cfg.radio);
  const telemetry = normalizeTelemetry(rec.telemetry ?? rec.sim_telemetry ?? rec.sim);
  const safety = normalizeSafetyState(rec.safety_state, telemetry.dummy_load_engaged);
  return {
    healthy: asBool(rec.healthy, true),
    variant: asString(rec.variant ?? rec.compile_variant, asString(cfg.firmware_variant, 'full')),
    build_class: asString(rec.build_class, asString(cfg.build_class, 'class1_portable')) as DaemonStatus['build_class'],
    sim_active: asBool(rec.sim_active ?? rec.simulation_banner, true),
    hal_backend: asString(rec.hal_backend, 'our_sim'),
    hal_endpoint: typeof rec.hal_endpoint === 'string' ? rec.hal_endpoint : null,
    tx_active: asBool(rec.tx_active, false),
    center_hz: asNumber(rec.center_hz ?? radio.center_hz, 100_100_000),
    sample_rate_hz: asNumber(rec.sample_rate_hz ?? radio.sample_rate_hz, 2_400_000),
    bandwidth_hz: asNumber(rec.bandwidth_hz ?? radio.bandwidth_hz, 200_000),
    mode: asString(rec.mode ?? radio.mode, 'FM'),
    s_meter_dbm: asNumber(rec.s_meter_dbm, -72),
    policy_mode: asString(rec.policy_mode ?? cfg.policy_mode, 'open') as DaemonStatus['policy_mode'],
    active_task_id: typeof rec.active_task_id === 'string' ? rec.active_task_id : null,
    safety_state: safety,
    telemetry,
  };
}

export function normalizeWorkbench(raw: unknown): WorkbenchGenerateResult {
  const rec = asRecord(raw);
  const diff = asRecord(rec.permissions_diff);
  const simVer = asRecord(rec.sim_verification);
  return {
    artifact_name: asString(rec.artifact_name, 'workbench_custom_artifact'),
    artifact_kind: asString(rec.artifact_kind, 'task_recipe'),
    summary: asString(rec.summary ?? rec.prompt, 'Generated artifact preview'),
    code_preview: asString(rec.code_preview ?? rec.yaml_preview, ''),
    sim_verified: asBool(rec.sim_verified ?? simVer.passed, true),
    sim_report: asString(rec.sim_report ?? simVer.notes, 'Verified in OUR-Sim'),
    requested_permissions: Array.isArray(rec.requested_permissions)
      ? (rec.requested_permissions as string[])
      : Array.isArray(diff.added)
        ? (diff.added as string[])
        : [],
    added_permissions: Array.isArray(rec.added_permissions)
      ? (rec.added_permissions as string[])
      : Array.isArray(diff.added)
        ? (diff.added as string[])
        : [],
    removed_permissions: Array.isArray(rec.removed_permissions)
      ? (rec.removed_permissions as string[])
      : Array.isArray(diff.removed)
        ? (diff.removed as string[])
        : [],
    requires_human_review: asBool(rec.requires_human_review ?? diff.requires_human_review, false),
  };
}

export function normalizeRecording(raw: unknown): RecordingItem {
  const outer = asRecord(raw);
  const rec = outer.recording && typeof outer.recording === 'object'
    ? asRecord(outer.recording)
    : outer;
  if (typeof rec.stem === 'string') {
    const sr = asNumber(rec.sample_rate_hz, 2_400_000);
    const count = asNumber(rec.sample_count, 1024);
    return {
      id: rec.stem,
      filename: `${rec.stem}.sigmf-data`,
      created_utc: asString(rec.datetime, new Date().toISOString()),
      center_hz: asNumber(rec.center_hz, 98_500_000),
      sample_rate_hz: sr,
      duration_s: count / Math.max(1, sr),
      size_bytes: count * 8,
      format: 'sigmf',
      notes: asString(rec.description, 'SigMF IQ Capture'),
    };
  }
  return {
    id: asString(rec.id, 'capture_0'),
    filename: asString(rec.filename, 'capture.sigmf-data'),
    created_utc: asString(rec.created_utc, new Date().toISOString()),
    center_hz: asNumber(rec.center_hz, 100_100_000),
    sample_rate_hz: asNumber(rec.sample_rate_hz, 2_400_000),
    duration_s: asNumber(rec.duration_s, 1.0),
    size_bytes: asNumber(rec.size_bytes, 1024),
    format: asString(rec.format, 'sigmf'),
    notes: asString(rec.notes, 'SigMF IQ Capture'),
  };
}

const BLOCK_REASON_LABELS: Record<string, string> = {
  hard_floor: 'Blocked by ITU RR 2024 Hard Floor (safety-of-life, radionavigation, or passive science).',
  drive_ladder: 'Hardware drive ladder or filter rating check refused transmission.',
  station_id_required: 'Valid operator callsign / station ID is required before any non-simulator transmit.',
  licence_class_required: 'Operator licence class (Technician/General/Extra/Full) is required for amateur TX outside simulator.',
  policy_strict_bandplan: 'Strict Policy blocked transmit outside allowed regional allocation.',
  policy_strict_power_limit: 'Strict Policy blocked transmit exceeding regional allocation power limit.',
  policy_receive_only: 'Policy Mode or firmware variant is Receive-Only.',
  policy_classroom_sim_only: 'Classroom Policy restricts transmit to OUR-Sim closed simulator.',
  missing_lpf_confirm: 'Confirm per-band Low-Pass Filter state before keying on live hardware.',
  typed_confirmation_required: 'Sensitive band or sweep requires typing CONFIRM before keying.',
  safety_controller_disarmed: 'Safety Controller must be ARMED before transmitting above 50 mW.',
  safety_controller_fault: 'Safety Controller latched a hardware fault; resolve and Reset Fault.',
  invalid_parameters: 'Frequency, bandwidth, or requested power parameters are out of range.',
};

export function normalizePreflight(raw: unknown): TransmitPreflightResult {
  const rec = asRecord(raw);
  const hf = asRecord(rec.hardfloor);
  const exposure = asRecord(rec.rf_exposure);
  const hits = Array.isArray(hf.hits) ? (hf.hits as Array<Record<string, unknown>>) : [];
  const citations = Array.isArray(hf.citations)
    ? (hf.citations as string[])
    : hits.map((hit) => asString(hit.citation)).filter((cite) => cite.length > 0);
  const rawReasons = Array.isArray(rec.reasons)
    ? (rec.reasons as string[])
    : Array.isArray(rec.warnings)
      ? (rec.warnings as string[])
      : [];
  const blockedBy = typeof rec.blocked_by === 'string' ? rec.blocked_by : null;
  const inferredBlocked = Boolean(hf.blocked_by_hardfloor) || blockedBy === 'hard_floor' || (hf.allowed === false && !asBool(hf.would_block, false));
  const hardfloorBlocked = typeof rec.hardfloor_blocked === 'boolean' ? rec.hardfloor_blocked : inferredBlocked;
  const reasons = [...rawReasons];
  const blockedLabel = blockedBy ? (BLOCK_REASON_LABELS[blockedBy] ?? blockedBy) : null;
  if (blockedLabel && !reasons.some((r) => r.includes(blockedLabel))) {
    reasons.unshift(blockedLabel);
  }
  let driveLadder: TransmitPreflightResult['drive_ladder'] = [];
  let driveLadderNotice: string | null = null;
  if (Array.isArray(rec.drive_ladder)) {
    driveLadder = rec.drive_ladder as TransmitPreflightResult['drive_ladder'];
  } else if (rec.drive_ladder && typeof rec.drive_ladder === 'object') {
    const dl = asRecord(rec.drive_ladder);
    const ampIn = asNumber(dl.amp_input_dbm, asNumber(dl.sdr_output_dbm, 0));
    const isOutsideRange =
      dl.outside_amplifier_range === true ||
      (dl.feasible === false &&
        (ampIn <= -99.0 || (typeof dl.refusal_reason === 'string' && dl.refusal_reason.toLowerCase().includes('outside'))));
    if (isOutsideRange) {
      driveLadderNotice = asString(dl.refusal_reason, 'Outside amplifier range');
    } else if (typeof dl.sdr_output_dbm === 'number') {
      driveLadder = [
        {
          stage: 'Exciter -> Attenuator -> PA',
          input_dbm: dl.sdr_output_dbm,
          attenuator_db: asNumber(dl.required_attenuator_db, 0),
          output_dbm: ampIn,
          max_allowed_dbm: asNumber(dl.max_allowed_dbm, 17.0),
          within_rating: asBool(dl.feasible, true),
        },
      ];
    }
  }

  const fallbackAdvisory =
    rawReasons[0] ??
    blockedLabel ??
    'Evaluated against ITU RR 2024 Hard Floor and regional band plan.';

  return {
    allowed: asBool(rec.allowed, false),
    hardfloor_blocked: hardfloorBlocked,
    would_block: asBool(rec.would_block ?? hf.would_block, false),
    citation: (typeof rec.citation === 'string' ? rec.citation : citations[0]) ?? null,
    band_advisory: asString(rec.band_advisory, fallbackAdvisory),
    requires_typed_confirm: asBool(rec.requires_typed_confirm, false),
    requires_lpf_confirm: asBool(rec.requires_lpf_confirm, false) || blockedBy === 'missing_lpf_confirm',
    drive_ladder: driveLadder,
    drive_ladder_notice: driveLadderNotice,
    rf_exposure_safe_m: asNumber(
      rec.rf_exposure_safe_m ?? exposure.uncontrolled_safe_distance_m,
      0.5,
    ),
    reasons,
  };
}

export function normalizeTransmitLog(raw: unknown): TransmitLogEntry[] {
  const list = Array.isArray(raw)
    ? raw
    : Array.isArray(asRecord(raw).entries)
      ? (asRecord(raw).entries as unknown[])
      : [];
  return list.map((entry) => {
    const rec = asRecord(entry);
    if (typeof rec.center_hz === 'number') {
      const blockedCode = typeof rec.blocked_by === 'string' ? rec.blocked_by : '';
      const mappedNote = blockedCode
        ? (BLOCK_REASON_LABELS[blockedCode] ?? blockedCode)
        : 'Verified through TransmitService';
      return {
        id: String(rec.id ?? rec.timestamp ?? Math.random()),
        timestamp: asString(rec.timestamp, ''),
        freq_hz: rec.center_hz,
        mode: asString(rec.mode, 'NFM'),
        power_w: asNumber(rec.power_w, 0),
        dummy_load: asBool(rec.dummy_load_verified, true),
        station_id: asString(rec.station_identifier, ''),
        outcome: asBool(rec.allowed, false) ? 'KEYED' : 'BLOCKED',
        citation: null,
        notes: mappedNote,
      };
    }
    return rec as unknown as TransmitLogEntry;
  });
}

export function normalizeRfExposure(raw: unknown): RfExposureResult {
  const rec = asRecord(raw);
  const mpeCtrl = asNumber(rec.mpe_controlled_w_m2, 50) / 10;
  const mpeUnctrl = asNumber(rec.mpe_uncontrolled_w_m2, 10) / 10;
  const fallbackPdMw = asNumber(rec.power_density_at_1m_w_m2, 0) / 10;
  const pdMw = typeof rec.power_density_mw_cm2 === 'number' ? rec.power_density_mw_cm2 : fallbackPdMw;
  const safeUnctrl = asNumber(rec.safe_distance_uncontrolled_m ?? rec.uncontrolled_safe_distance_m, 0);
  const safeCtrl = asNumber(rec.safe_distance_controlled_m ?? rec.controlled_safe_distance_m, 0);
  return {
    power_density_mw_cm2: pdMw,
    uncontrolled_limit_mw_cm2: asNumber(rec.uncontrolled_limit_mw_cm2, mpeUnctrl),
    controlled_limit_mw_cm2: asNumber(rec.controlled_limit_mw_cm2, mpeCtrl),
    safe_distance_uncontrolled_m: safeUnctrl,
    safe_distance_controlled_m: safeCtrl,
    compliant_at_test_distance: asBool(rec.compliant_at_test_distance, pdMw <= mpeUnctrl),
  };
}

export function normalizeLinkBudget(raw: unknown): LinkBudgetResult {
  const rec = asRecord(raw);
  return {
    fspl_db: asNumber(rec.fspl_db ?? rec.free_space_path_loss_db, 0),
    eirp_dbm: asNumber(rec.eirp_dbm, 0),
    rx_power_dbm: asNumber(rec.rx_power_dbm, 0),
    noise_floor_dbm: asNumber(rec.noise_floor_dbm, -120),
    snr_db: asNumber(rec.snr_db, 0),
    link_margin_db: asNumber(rec.link_margin_db, 0),
  };
}

export function normalizePowerBudget(raw: unknown): PowerBudgetResult {
  const rec = asRecord(raw);
  return {
    dc_input_w: asNumber(rec.dc_input_w, 0),
    dc_current_a: asNumber(rec.dc_current_a ?? rec.peak_current_a, 0),
    voltage_drop_v: asNumber(rec.voltage_drop_v, 0),
    load_voltage_v: asNumber(rec.load_voltage_v, 13.8),
    battery_runtime_hours: asNumber(rec.battery_runtime_hours, 0),
    thermal_rise_c: asNumber(rec.thermal_rise_c ?? rec.heatsink_temp_c, 25),
    wire_safe: asBool(rec.wire_safe, asNumber(rec.voltage_drop_v, 0) < 0.8),
  };
}

export function normalizePlan(raw: unknown): PlanResult {
  const rec = asRecord(raw);
  const antScore = asRecord(rec.antenna_score);
  if (typeof rec.true_freq_hz === 'number') {
    return {
      feasible: asBool(rec.feasible, true),
      true_center_hz: rec.true_freq_hz,
      sample_rate_hz: asNumber(rec.sample_rate_hz, 2_400_000),
      antenna_score: asString(antScore.score, 'good'),
      antenna_reason: asString(antScore.reason, ''),
      chain: [],
      warnings: Array.isArray(rec.warnings) ? (rec.warnings as string[]) : [],
      recommended_filter: null,
      expected_swr: asNumber(antScore.expected_swr, 1.3),
    };
  }
  return rec as unknown as PlanResult;
}
