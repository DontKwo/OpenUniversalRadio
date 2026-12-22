import type { RadioTierItem, ViewId } from './types';

export interface GlossaryEntry {
  id: string;
  term: string;
  summary: string;
  safetyNote: string;
}

export interface LessonItem {
  id: string;
  title: string;
  level: 'beginner' | 'intermediate' | 'expert';
  summary: string;
  practiceFreqHz: number;
  practiceMode: string;
  scenarioId: string;
  question: string;
  choices: string[];
  correctIndex: number;
  explanation: string;
}

export const UI_STRINGS = {
  appName: 'Open Universal Radio',
  daemonOfflineTitle: 'Daemon link offline or starting',
  daemonOfflineDetail: 'Unable to reach our-daemon REST or WebSocket service. Start our-daemon or retry below.',
  retryConnection: 'Retry Connection',
  dismissBanner: 'Dismiss',
  simActiveLabel: 'SIMULATION',
  noHardcodedError: 'Unexpected interface error occurred. Review your active settings or retry the action.',
  networkFailureFriendly: 'Radio daemon did not respond. Check that our-daemon is running and try again.',
  timeoutFriendly: 'Request timed out while waiting for radio hardware or simulator response.',
  validationFriendly: 'Entered parameters are outside allowed physical or schema limits.',
  confirmRevertConfig: 'Revert configuration to the last verified good backup? Unsaved editor changes will be replaced.',
  confirmFaultInject: 'Inject this virtual hardware fault inside OUR-Sim?',
  confirmFlashDryRun: 'Run dry-run SHA-256 verification and A/B boot slot simulation for this firmware image?',
  confirmWorkbenchApply: 'Approve these permissions and previewed artifact changes?',
} as const;

export const TOOLTIPS = {
  retryConnection: 'Retry connection to radio daemon',
  dismissBanner: 'Dismiss notification banner',
  closeMenu: 'Close workspace menu',
  closeModal: 'Close dialog window',
  openHomeTiles: 'Open home tiles dashboard',
  skinDesktop: 'Desktop workspace layout',
  skinPortable: 'Portable bezel hardware shell layout',
  skinMobile: 'Mobile compact single-handed layout',
  complexitySelect: 'Select beginner, intermediate, or expert interface depth',
  runSelfTest: 'Open one-tap self-test diagnostics',
  openGodMode: 'Open simulator fault and antenna drawer',
  openWhy: 'Explain current screen and RF glossary',
  openQuickTune: 'Quick tune and command search',
  openControls: 'Controllers, shortcuts, and companion tablet setup',
  paletteOpenKeypad: 'Open touch numeric VFO keypad',
  paletteOpenControls: 'Controls and companion tablet setup',
  paletteInput: 'Quick tune or jump command input',
  paletteGo: 'Go to top matching station or screen',
  keypadBackspace: 'Delete last keypad digit',
  keypadClear: 'Clear keypad entry buffer',
  keypadSetKhz: 'Apply entered frequency in kilohertz',
  keypadSetMhz: 'Apply entered frequency in megahertz',
  wakeLockToggle: 'Keep screen awake during mobile or tablet operation',
  exploreFreqInput: 'Center frequency in megahertz',
  exploreModeSelect: 'Select demodulator mode',
  exploreBwInput: 'Channel filter bandwidth in kilohertz',
  exploreTuneBtn: 'Apply frequency and demodulator mode',
  exploreStepDownLarge: 'Step down frequency by 100 kilohertz',
  exploreStepDownSmall: 'Step down frequency by 1 kilohertz',
  exploreStepUpSmall: 'Step up frequency by 1 kilohertz',
  exploreStepUpLarge: 'Step up frequency by 100 kilohertz',
  explorePeakHold: 'Toggle spectrum peak hold envelope trace',
  exploreSnapPeak: 'Center VFO on strongest detected signal peak',
  exploreScanChannels: 'Scan saved channels and pause above squelch',
  explorePaletteSelect: 'Select color-blind-safe waterfall palette',
  exploreRewindSave: 'Save last 30 seconds of IQ rewind buffer',
  exploreAudioToggle: 'Toggle live receiver Web Audio monitor',
  exploreVolume: 'Adjust Web Audio monitor volume',
  exploreSquelch: 'Adjust Web Audio squelch threshold',
  exploreBookmarkLabel: 'Enter custom bookmark name',
  exploreBookmarkSave: 'Save current frequency bookmark',
  exploreBookmarkDelete: 'Request bookmark deletion',
  exploreBookmarkDeleteConfirm: 'Confirm remove saved bookmark',
  exploreBookmarkDeleteCancel: 'Keep saved bookmark',
  exploreOpenLibrary: 'View saved SigMF IQ recordings',
  waterfallCanvas: 'Click, drag horizontally, wheel scroll, or use arrow keys to tune',
  copyPrimaryCompanion: 'Copy primary companion URL to clipboard',
  moreWorkspaces: 'More radio workspaces menu',
  safetyDetailsToggle: 'Expand or collapse safety telemetry badges',
  selftestClose: 'Close diagnostic self-test modal',
  selftestRerun: 'Re-run full system self-test',
  godmodeClose: 'Close simulator drawer',
  godmodeScenario: 'Switch active virtual RF scenario',
  godmodeAntenna: 'Swap active virtual antenna',
  godmodeDummyLoad: 'Toggle T/R dummy load relay in OUR-Sim',
  godmodeFaultSwr: 'Simulate SWR above 3.0 trip on Safety Controller',
  godmodeFaultInterlock: 'Simulate open DE-9 hardware interlock loop',
  godmodeFaultHeartbeat: 'Simulate host watchdog heartbeat loss',
  godmodeFaultOvertemp: 'Simulate amplifier overtemperature shutdown',
  godmodeFaultClear: 'Clear all virtual hardware faults',
  bezelKnob: 'Drag, scroll wheel, or use arrow keys to tune VFO',
  bezelVfoDown: 'Tune bezel VFO down one step',
  bezelVfoUp: 'Tune bezel VFO up one step',
  bezelStepSelect: 'Select rotary VFO tuning step size',
  bezelArmToggle: 'Toggle guarded Safety Controller arm switch',
  bezelPttTrigger: 'Push-To-Talk hardware trigger via TransmitService',
  whyClose: 'Close reference and glossary drawer',
  whyTabGlossary: 'View RF glossary and current screen context',
  whyTabTiers: 'View modular radio hardware tiers and upgrades',
  whySearchGlossary: 'Search RF glossary entries',
  whySearchTiers: 'Search hardware radio tiers',
  alertsRuleLabel: 'Watch rule description',
  alertsRuleFreq: 'Target watch frequency in megahertz',
  alertsRuleTol: 'Watch tolerance bandwidth in kilohertz',
  alertsRuleThreshold: 'Occupancy trigger level in dBFS',
  alertsAddRule: 'Add frequency occupancy watch rule',
  alertsToggleRule: 'Enable or pause watch rule',
  alertsTuneRule: 'Tune radio to watch frequency',
  alertsDeleteConfirm: 'Confirm remove watch rule',
  alertsDeleteCancel: 'Keep watch rule',
  alertsDeleteRule: 'Delete watch rule',
  alertsClearHistory: 'Clear alert trigger log',
  alertsClearConfirm: 'Confirm clear trigger log',
  alertsClearCancel: 'Keep trigger alert history',
  engExpPower: 'Enter RF output power in watts',
  engExpGain: 'Enter antenna gain in dBi',
  engExpFreq: 'Enter exposure test frequency in megahertz',
  engExpDist: 'Enter evaluation distance in meters',
  engExpCalc: 'Calculate controlled and uncontrolled safe distance',
  engLinkTxDbm: 'Enter transmitter power in dBm',
  engLinkFreq: 'Enter link path frequency in megahertz',
  engLinkDist: 'Enter link path distance in kilometers',
  engLinkCalc: 'Calculate free space path loss and link margin',
  engPwrTxW: 'Enter transmit RF output in watts',
  engPwrSupplyV: 'Enter DC supply voltage in volts',
  engPwrAwg: 'Enter feed cable wire gauge AWG',
  engPwrBatteryWh: 'Enter usable battery capacity in watt-hours',
  engPwrCalc: 'Calculate DC current, voltage drop, and runtime',
  engTwinFreq: 'Enter digital twin test frequency in megahertz',
  engTwinAntenna: 'Select station antenna profile for evaluation',
  engTwinRun: 'Evaluate station signal chain digital twin',
  homeQuickExplore: 'Open live spectrum waterfall workspace',
  homeSeeAllTasks: 'View all Listen task recipes',
  homeViewTiers: 'Open hardware tiers guide in reference drawer',
  homeLearnBuild: 'Open guided RF simulator labs',
  learnResetQuiz: 'Reset RF quiz answers',
  learnSelectAnswer: 'Select RF quiz answer option',
  libraryNotes: 'Enter capture metadata description',
  librarySaveRewind: 'Persist last 30s IQ rewind buffer to disk',
  libraryRefresh: 'Refresh SigMF recording catalog',
  libraryInspect: 'Inspect SigMF recording metadata',
  libraryReplay: 'Replay recording in live waterfall',
  libraryExportMeta: 'Download SigMF JSON metadata (.sigmf-meta)',
  libraryDownloadIq: 'Download raw SigMF IQ samples (.sigmf-data)',
  libraryDeleteConfirm: 'Confirm delete SigMF recording',
  libraryDeleteCancel: 'Keep SigMF recording',
  libraryDelete: 'Delete SigMF recording',
  listenAudioToggle: 'Enable or mute Listen Web Audio monitor',
  listenVolume: 'Adjust Listen audio volume',
  listenSquelch: 'Adjust Listen audio squelch gate',
  listenCategory: 'Filter listening tasks by category',
  listenRefresh: 'Refresh task list and antenna suitability',
  lookupSearch: 'Search decoded callsigns, aircraft, ships, or packets',
  mapsRange: 'Select offline radar map range scale',
  mapsLat: 'Enter reference station latitude',
  mapsLon: 'Enter reference station longitude',
  mapsShowAdsb: 'Toggle ADS-B aircraft layer on radar map',
  mapsShowAis: 'Toggle AIS vessels layer on radar map',
  mapsShowAprs: 'Toggle APRS stations layer on radar map',
  mapsTuneTarget: 'Tune radio to plotted station frequency',
  settingsHalSelect: 'Select radio hardware or simulator backend',
  settingsHalEndpoint: 'Enter network TCP host:port endpoint',
  settingsHalStem: 'Enter saved SigMF recording stem',
  topbarMoreOptions: 'Open developer tools, bezel simulation, and help menu',
  mobileNavMore: 'Open additional workspaces',
  mobileMoreClose: 'Close workspace drawer',
  settingsHalConnect: 'Connect selected radio source',
  settingsHalDisconnect: 'Disconnect hardware and return to OUR-Sim',
  settingsPolicySelect: 'Select regulatory policy mode',
  settingsRegionInput: 'Enter regional band plan code',
  settingsStationId: 'Enter optional station callsign identifier',
  settingsYamlEditor: 'Edit active single-file YAML configuration',
  settingsSaveConfig: 'Save configuration form settings',
  settingsApplyYaml: 'Validate and apply raw YAML editor changes',
  settingsRevertBtn: 'Revert to last known good configuration',
  settingsRevertConfirm: 'Confirm configuration rollback to last good backup',
  settingsRevertCancel: 'Cancel configuration rollback',
  settingsFwDryRun: 'Verify SHA-256 and simulate A/B flash transition',
  settingsWbPrompt: 'Describe the template you want',
  settingsWbKind: 'Select generated artifact category',
  settingsWbGenerate: 'Generate artifact and simulate inside OUR-Sim',
  settingsWbApprove: 'Approve permissions diff and stage artifact',
  settingsWbDiscard: 'Discard generated workbench preview',
  txPreset40m: 'Preset 7.030 MHz 40m QRP CW channel',
  txPreset20m: 'Preset 14.074 MHz 20m FT8 digital channel',
  txPreset10m: 'Preset 28.400 MHz 10m USB calling channel',
  txPreset2m: 'Preset 146.520 MHz 2m NFM simplex channel',
  txPreset70cm: 'Preset 446.000 MHz 70cm NFM simplex channel',
  txPreset1215: 'Test Hard Floor guard on 121.5 MHz emergency band',
  txPresetAirband: 'Test 124.850 MHz sensitive band confirmation prompt',
  txFreqInput: 'Enter transmit frequency in megahertz',
  txModeSelect: 'Select transmit modulation mode',
  txBwInput: 'Enter occupied transmit bandwidth in kilohertz',
  txPowerInput: 'Enter requested transmit output power in watts',
  txStationId: 'Enter optional transmit station callsign',
  txLpfCheck: 'Confirm matching band low-pass filter installed',
  txDummyLoadToggle: 'Switch output between 50 ohm dummy load and live antenna',
  txDummyLoadConfirm: 'Confirm switching TX route to live antenna',
  txDummyLoadCancel: 'Keep 50 ohm dummy load engaged',
  txConfirmInput: 'Type CONFIRM to acknowledge sensitive band advisory',
  txPreflightBtn: 'Run TransmitService compliance preflight check',
  txArmBtn: 'Request arming hardware Safety Controller',
  txArmConfirm: 'Confirm arming Safety Controller for RF output',
  txArmCancel: 'Keep Safety Controller disarmed',
  txResetFaultBtn: 'Request reset of latched Safety Controller fault',
  txResetFaultConfirm: 'Confirm clearing latched hardware fault',
  txResetFaultCancel: 'Keep current latched fault state',
  txKeyBtn: 'Key transmitter PTT through TransmitService',
  txUnkeyBtn: 'Immediately drop RF transmitter keying',
} as const;

export const VIEW_TITLES: Record<ViewId, { label: string; subtitle: string; why: string }> = {
  home: {
    label: 'Home',
    subtitle: 'Goal-driven radio workspace across receive, transmit, maps, and engineering',
    why: 'Start from what you want to hear or test instead of memorizing frequencies first.',
  },
  listen: {
    label: 'Listen',
    subtitle: 'One-tap reception tasks with honest antenna suitability checks',
    why: 'Every antenna has a narrow sweet spot. Task cards compare your connected antenna against the target frequency before tuning.',
  },
  explore: {
    label: 'Explore',
    subtitle: 'Live spectrum analyzer, scrolling waterfall, and 30-second IQ rewind buffer',
    why: 'A waterfall plots frequency across width, signal strength as brightness or color, and time moving downward so short bursts stay visible.',
  },
  lookup: {
    label: 'Look Up',
    subtitle: 'Simulated ADS-B aircraft, AIS vessels, NOAA weather passes and APRS packets from OUR-Sim',
    why: 'Digital telemetry stations broadcast structured packets on standardized channels that OUR decoders parse into live tables.',
  },
  transmit: {
    label: 'Transmit',
    subtitle: 'Hard Floor compliance, drive ladder, Safety Controller arming, and PTT control',
    why: 'Every transmit path routes through TransmitService so ITU Radio Regulations Hard Floor bands, LPF checks, and amplifier ratings are verified before keying.',
  },
  library: {
    label: 'Library',
    subtitle: 'Recorded SigMF IQ captures, metadata inspection, and rewind buffer persistence',
    why: 'Saving raw IQ lets you replay real RF worlds offline, run different decoders later, and reproduce signal bugs deterministically.',
  },
  maps: {
    label: 'Maps',
    subtitle: 'Offline local azimuth and range radar plot for ADS-B, AIS, and APRS tracks',
    why: 'Plotting decoded positions locally on range rings helps verify antenna directional horizon without relying on external internet maps.',
  },
  engineering: {
    label: 'Engineering',
    subtitle: 'FCC OET-65 exposure, link budget, DC power drop, digital twin, and SWR plot',
    why: 'Real stations fail from voltage drop, antenna mismatch, or overdrive before software limits. Engineering calculators model physical margins beforehand.',
  },
  learn: {
    label: 'Learn',
    subtitle: 'Guided RF lessons, OUR-Sim lab presets, and interactive check questions',
    why: 'Practicing inside OUR-Sim lets you observe modulation, SWR faults, and Hard Floor behavior safely with zero radiated RF.',
  },
  alerts: {
    label: 'Alerts',
    subtitle: 'Spectrum occupancy watch rules and automatic threshold event log',
    why: 'Watch rules monitor narrow channels in the live FFT stream and record timestamped bursts above your squelch threshold.',
  },
  settings: {
    label: 'Settings',
    subtitle: 'Policy mode, 6 themes, live YAML editor, firmware dry-run, and Template Workbench',
    why: 'One YAML config drives every screen size and hardware class, with one-tap rollback to the last known good configuration.',
  },
};

export const GLOSSARY_ENTRIES: GlossaryEntry[] = [
  {
    id: 'hard_floor',
    term: 'ITU RR 2024 Hard Floor',
    summary: 'A small set of distress, radionavigation, and passive science bands where transmit is blocked globally unless in dummy-load or simulator mode.',
    safetyNote: 'Checks cover center frequency plus occupied bandwidth, local oscillator leakage, and image spurs.',
  },
  {
    id: 'safety_controller',
    term: 'Safety Controller & Interlock',
    summary: 'An independent microcontroller with a hardware watchdog and sub-1 ms analog SWR trip that drops amplifier keying if heartbeat or interlock opens.',
    safetyNote: 'Required above P0 (50 mW); starts disarmed on power-up and after any latched fault.',
  },
  {
    id: 'drive_ladder',
    term: 'Drive Ladder & Attenuators',
    summary: 'Calibrated gain and attenuation stages between SDR exciter, driver, and power amplifier so no input exceeds max dBm ratings.',
    safetyNote: 'Overdriving an amplifier distorts modulation, generates splatter harmonics, and can destroy input transistors.',
  },
  {
    id: 'lpf',
    term: 'Low-Pass Filter (LPF)',
    summary: 'Band-specific filter removing second, third, and higher harmonics before signals reach the directional coupler and antenna.',
    safetyNote: 'Mandatory for clean emissions, especially with square-wave clock outputs or wideband SDR exciters.',
  },
  {
    id: 'oet65',
    term: 'FCC OET-65 RF Exposure',
    summary: 'Power density safe-distance calculation S = P * G / (4 * pi * R^2) including ground reflection margin.',
    safetyNote: 'Compare uncontrolled public and controlled occupational limits before keying above P1.',
  },
  {
    id: 'sigmf',
    term: 'SigMF IQ Recording',
    summary: 'Signal Metadata Format pairing raw interleaved IQ sample streams with JSON center frequency, sample rate, and hardware records.',
    safetyNote: 'Enables reproducible offline analysis and simulator calibration.',
  },
];

export const RF_LESSONS: LessonItem[] = [
  {
    id: 'lesson_fm_vs_nfm',
    title: 'Wide FM Broadcast vs Narrowband FM Utility',
    level: 'beginner',
    summary: 'Compare 200 kHz broadcast FM width against 12.5 kHz VHF marine and weather channels on the waterfall.',
    practiceFreqHz: 98_500_000,
    practiceMode: 'FM',
    scenarioId: 'fm_city_broadcast',
    question: 'Why does a broadcast FM station appear much wider on the waterfall than a NOAA weather channel?',
    choices: [
      'Broadcast FM uses +/-75 kHz deviation (~200 kHz occupied bandwidth) versus +/-5 kHz for NFM.',
      'Broadcast FM transmits at lower frequency so pixels stretch automatically.',
      'Weather channels use negative frequencies that fold into half width.',
    ],
    correctIndex: 0,
    explanation: 'Wider frequency deviation carries stereo and RDS music fidelity, occupying roughly 200 kHz compared to 12 to 16 kHz for NFM voice.',
  },
  {
    id: 'lesson_hardfloor_1215',
    title: 'Hard Floor Protection on 121.5 MHz Emergency',
    level: 'intermediate',
    summary: 'Test how TransmitService enforces ITU RR 5.200 on 121.5 MHz while distinguishing 118-137 MHz advisory confirmations.',
    practiceFreqHz: 121_500_000,
    practiceMode: 'AM',
    scenarioId: 'vhf_safety_and_aprs',
    question: 'What happens if an emission image or sideband overlaps 121.5 MHz +/- 12.5 kHz on a real antenna?',
    choices: [
      'TransmitService blocks keying with ITU RR 5.200 citation regardless of license class.',
      'TransmitService lowers TX power to 10 mW and allows keying.',
      'Only Strict mode checks 121.5 MHz.',
    ],
    correctIndex: 0,
    explanation: 'The Hard Floor checks occupied bandwidth, LO leakage, and image spurs in all modes except dummy-load and simulator diagnostic tests.',
  },
  {
    id: 'lesson_swr_lpf',
    title: 'SWR Trip Thresholds and Low-Pass Filtering',
    level: 'expert',
    summary: 'Explore how reflected power trips the Safety Controller latch and why harmonics require per-band LPFs.',
    practiceFreqHz: 14_074_000,
    practiceMode: 'USB',
    scenarioId: 'hf_20m_digital_contest',
    question: 'Where should the directional SWR coupler sit in a P1-P4 transmit chain?',
    choices: [
      'Nearest the antenna after the low-pass filter and T/R relay so it measures true forward and reflected antenna power.',
      'Between the SDR output and the driver input before filtering.',
      'Inside the DC power supply lead.',
    ],
    correctIndex: 0,
    explanation: 'Placing the coupler closest to the antenna measures actual load mismatch and protects the amplifier output stage.',
  },
];

export function formatTemplate(
  template: string,
  values: Record<string, string | number>,
): string {
  let rendered = template;
  for (const [paramKey, paramValue] of Object.entries(values)) {
    rendered = rendered.replaceAll(`{${paramKey}}`, String(paramValue));
  }
  return rendered;
}

export function formatFrequencyHz(freqHz: number): string {
  if (!Number.isFinite(freqHz) || freqHz <= 0) {
    return '0.000 MHz';
  }
  if (freqHz >= 1_000_000_000) {
    return `${(freqHz / 1_000_000_000).toFixed(6)} GHz`;
  }
  if (freqHz >= 1_000_000) {
    return `${(freqHz / 1_000_000).toFixed(3)} MHz`;
  }
  if (freqHz >= 1_000) {
    return `${(freqHz / 1_000).toFixed(2)} kHz`;
  }
  return `${freqHz.toFixed(0)} Hz`;
}

export function formatHardwareName(hardwareId: string): string {
  const known: Record<string, string> = {
    ant_telescopic_whip: 'Telescopic Whip',
    ant_vdipole_137: '137 MHz V-Dipole',
    ant_discone_wideband: 'Wideband Discone',
    ant_efhw_wire: 'End-Fed Half-Wave Wire',
    ant_adsb_1090: '1090 MHz ADS-B Collinear',
    ant_dummy_load_100w: '100 W 50-Ohm Dummy Load',
    ant_gnss_active_patch: 'GNSS Active Patch',
    rtl_sdr_v4: 'RTL-SDR Blog V4',
    hackrf_pro: 'HackRF Pro',
    adalm_pluto: 'ADALM-Pluto',
    hermes_lite_2: 'Hermes-Lite 2',
    sdrplay_rspdx_r2: 'SDRplay RSPdx R2',
    airspy_hf_discovery: 'Airspy HF+ Discovery',
    krakensdr_5ch: 'KrakenSDR 5-Channel',
    amp_p1_vhf_5w: 'P1 5 W VHF/UHF Amplifier',
    amp_p2_hf_100w: 'P2 100 W HF Amplifier',
    amp_p3_ldmos_1kw: 'P3 1.5 kW LDMOS Amplifier',
    flt_fm_notch: 'FM Broadcast Notch Filter',
    flt_hf_vhf_lpf_bank: 'HF/VHF LPF Bank',
    lna_wideband_spf5189z: 'Wideband LNA',
    our_sim: 'OUR-Sim Engine',
    our_sim_client: 'OUR-Sim WASM',
  };
  if (known[hardwareId]) {
    return known[hardwareId];
  }
  return hardwareId
    .replace(/^ant_|^amp_|^flt_|^lna_/, '')
    .replace(/_/g, ' ')
    .replace(/\b\w/g, (ch) => ch.toUpperCase());
}

export function formatAlertCode(code: string | null | undefined): string {
  if (!code) {
    return '';
  }
  const known: Record<string, string> = {
    drive_ladder: 'Antenna tuner or drive step mismatch detected',
    hard_floor: 'Blocked by ITU RR 2024 Hard Floor protection',
    safety_controller_disarmed: 'Safety controller must be armed above 50 mW',
    safety_controller_fault: 'Latched hardware safety fault active',
    analog_swr_trip: 'High reflected SWR fault latched',
    interlock_open: 'Hardware DE-9 safety interlock is open',
    heartbeat_timeout: 'Watchdog heartbeat signal lost',
    thermal_over_limit: 'Power amplifier thermal limit exceeded',
    supply_out_of_range: 'DC supply voltage out of safe range',
    relay_sense_mismatch: 'T/R relay sense mismatch detected',
    tot_expired: 'Time-out timer limit reached',
    missing_lpf_confirm: 'Confirm per-band low-pass filter before transmit',
    typed_confirmation_required: 'Type CONFIRM to acknowledge sensitive band',
    overload_clipping: 'ADC input overload clipping',
    swr_spike: 'High SWR fault simulation active',
    thermal_throttle: 'Amplifier thermal throttle simulation',
    low_battery: 'Low battery voltage alert',
    gps_loss: 'GNSS lock lost',
    unplugged_antenna: 'No antenna detected on port',
    heartbeat_loss: 'Watchdog heartbeat fault simulated',
  };
  if (known[code]) {
    return known[code];
  }
  return code
    .replace(/_/g, ' ')
    .replace(/^\w/, (ch) => ch.toUpperCase());
}

export function formatBytes(sizeBytes: number): string {
  if (!Number.isFinite(sizeBytes) || sizeBytes < 1024) {
    return `${Math.max(0, Math.round(sizeBytes))} B`;
  }
  if (sizeBytes < 1024 * 1024) {
    return `${(sizeBytes / 1024).toFixed(1)} KB`;
  }
  if (sizeBytes < 1024 * 1024 * 1024) {
    return `${(sizeBytes / (1024 * 1024)).toFixed(2)} MB`;
  }
  return `${(sizeBytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

export const RADIO_TIER_ITEMS: RadioTierItem[] = [
  {
    id: 'our_sim',
    name: 'OUR-Sim',
    budget: '$0.00',
    bomCost: '$0',
    timeSkill: '1 min (None)',
    summary: 'Virtual RF simulator with 6 synthetic worlds, 7 demodulators, and 30s SigMF IQ capture.',
    keyParts: 'Any PC, Mac, Linux laptop, or phone browser',
    upgradeRole: 'Plug in RTL-SDR to transition directly into OUR-Nano with zero reinstallation.',
    zeroSoldering: true,
  },
  {
    id: 'our_nano',
    name: 'OUR-Nano',
    budget: '$55 - $95',
    bomCost: '$65 - $90',
    timeSkill: '15 min (Zero soldering)',
    summary: 'Lowest cost real receiver covering 500 kHz to 1.76 GHz (aircraft, weather sats, marine, ham).',
    keyParts: 'RTL-SDR Blog V4 kit, Mix-31 USB ferrites, FM notch, 3D cradle',
    upgradeRole: 'Becomes secondary spectrum monitor in OUR-Bench and OUR-Field.',
    zeroSoldering: true,
  },
  {
    id: 'our_pocket',
    name: 'OUR-Pocket',
    budget: '$78 - $135',
    bomCost: '$79 - $133',
    timeSkill: '30 min (Light / jumpers)',
    summary: 'Handheld companion with physical VFO knob, 2.8" color screen, LoRa packet radio, and 4.5h battery.',
    keyParts: 'ESP32-S3 / RP2040, Si4732 DSP, Si5351A exciter, SX1262 LoRa, LiPo',
    upgradeRole: 'Autonomous field sensor node or CW keyer for OUR-Field or OUR-Pro.',
    zeroSoldering: false,
  },
  {
    id: 'our_bench',
    name: 'OUR-Bench',
    budget: '$115 - $475',
    bomCost: '$119 - $469',
    timeSkill: '20 min (Zero soldering)',
    summary: 'Safe full-duplex laboratory loopback with 50 dB attenuators and 50-ohm dummy load.',
    keyParts: 'SX1262 or ADALM-Pluto, RTL-SDR V4, 50 dB attenuators, dummy load, LPF',
    upgradeRole: 'Pluto and RTL-SDR transfer directly into OUR-Field; attenuators test OUR-Pro.',
    zeroSoldering: true,
  },
  {
    id: 'our_field',
    name: 'OUR-Field',
    budget: '$640 - $1,050',
    bomCost: '$678 - $1,045',
    timeSkill: '45 min (Zero soldering)',
    summary: 'Flagship standalone 7" touchscreen portable transceiver with dual SDRs, GPS, and 4h+ battery.',
    keyParts: 'Intel N100 / Pi 4, 7" 800x480 touch, ADALM-Pluto, RTL-SDR V4, GNSS, 86 Wh sled',
    upgradeRole: 'Acts as front panel display and digital exciter for OUR-Pro 100 W go-box.',
    zeroSoldering: true,
  },
  {
    id: 'our_pro',
    name: 'OUR-Pro',
    budget: '$1,380 - $2,450',
    bomCost: '$1,420 - $2,431',
    timeSkill: '2 - 3 hours (Light harness)',
    summary: '100 W HF/VHF emergency net go-box in 2020 extrusion with hardware safety controller.',
    keyParts: 'Hermes-Lite 2 / FT-891, 100 W PA, 6-band LPF, RP2040 Safety Controller, LiFePO4',
    upgradeRole: 'LPF, directional coupler, and controller transfer into OUR-Apex.',
    zeroSoldering: false,
  },
  {
    id: 'our_apex',
    name: 'OUR-Apex',
    budget: '$4,900 - $10,500',
    bomCost: '$5,070 - $10,290',
    timeSkill: '4 - 6 hours (Moderate wiring)',
    summary: 'Legal limit 1.5 kW PA station + 5-channel coherent KrakenSDR direction-finding 3U rack.',
    keyParts: '19" 3U rack, 1.5 kW LDMOS PA, 50 V 50 A PSU, KrakenSDR, GPSDO, dual MCU',
    upgradeRole: 'Universal base station hub for satellite dishes and remote contest stations.',
    zeroSoldering: false,
  },
  {
    id: 'custom_build',
    name: 'Custom Builds',
    budget: 'Flexible',
    bomCost: 'User defined',
    timeSkill: '15 min to hours',
    summary: 'Combine hardware you already own (HackRF, Pluto, LimeSDR, Airspy, old PC/tablet).',
    keyParts: 'User-selected SDR, compute platform, brackets from our_common.scad',
    upgradeRole: '100% interoperable with all OUR accessories and safety controllers.',
    zeroSoldering: true,
  },
];
