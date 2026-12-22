import type { PaletteId, ThemeId } from './types';

export const CANVAS_FONT_MONO = '12px ui-monospace, monospace';
export const CANVAS_FONT_SANS = '12px ui-sans-serif, sans-serif';

export interface ThemeTokenSet {
  id: ThemeId;
  name: string;
  description: string;
  colorScheme: 'dark' | 'light';
  fontScale: number;
  touchMinPx: number;
  bgPrimary: string;
  bgSecondary: string;
  bgElevated: string;
  bgInput: string;
  textPrimary: string;
  textSecondary: string;
  textMuted: string;
  borderSubtle: string;
  borderStrong: string;
  accentPrimary: string;
  accentText: string;
  accentContrast: string;
  txHighlight: string;
  txText: string;
  txContrast: string;
  dangerFill: string;
  dangerText: string;
  dangerContrast: string;
  successFill: string;
  successText: string;
  successContrast: string;
  warnFill: string;
  warnText: string;
  warnContrast: string;
}

export const THEME_PACKS: Record<ThemeId, ThemeTokenSet> = {
  'modern-dark': {
    id: 'modern-dark',
    name: 'Modern Dark',
    description: 'Deep slate navy with electric teal and amber TX accents',
    colorScheme: 'dark',
    fontScale: 1.0,
    touchMinPx: 44,
    bgPrimary: '#0B1220',
    bgSecondary: '#111B2E',
    bgElevated: '#18263F',
    bgInput: '#0E1729',
    textPrimary: '#F1F5F9',
    textSecondary: '#C2D0E3',
    textMuted: '#9FB3CE',
    borderSubtle: '#4E6B94',
    borderStrong: '#5273A8',
    accentPrimary: '#2DD4BF',
    accentText: '#5EEAD4',
    accentContrast: '#041E1B',
    txHighlight: '#F59E0B',
    txText: '#FCD34D',
    txContrast: '#1C1002',
    dangerFill: '#B91C1C',
    dangerText: '#FCA5A5',
    dangerContrast: '#FFFFFF',
    successFill: '#047857',
    successText: '#6EE7B7',
    successContrast: '#FFFFFF',
    warnFill: '#B45309',
    warnText: '#FCD34D',
    warnContrast: '#FFFFFF',
  },
  'modern-light': {
    id: 'modern-light',
    name: 'Modern Light',
    description: 'Crisp daylight field visibility with high-contrast slate ink',
    colorScheme: 'light',
    fontScale: 1.0,
    touchMinPx: 44,
    bgPrimary: '#F4F7FB',
    bgSecondary: '#FFFFFF',
    bgElevated: '#E6EDF6',
    bgInput: '#FFFFFF',
    textPrimary: '#0F172A',
    textSecondary: '#1E293B',
    textMuted: '#475569',
    borderSubtle: '#8292A6',
    borderStrong: '#475569',
    accentPrimary: '#0F766E',
    accentText: '#0F766E',
    accentContrast: '#FFFFFF',
    txHighlight: '#B45309',
    txText: '#92400E',
    txContrast: '#FFFFFF',
    dangerFill: '#B91C1C',
    dangerText: '#991B1B',
    dangerContrast: '#FFFFFF',
    successFill: '#047857',
    successText: '#065F46',
    successContrast: '#FFFFFF',
    warnFill: '#B45309',
    warnText: '#92400E',
    warnContrast: '#FFFFFF',
  },
  'high-contrast': {
    id: 'high-contrast',
    name: 'High-Contrast AAA',
    description: 'WCAG AAA yellow and cyan on pure black',
    colorScheme: 'dark',
    fontScale: 1.05,
    touchMinPx: 48,
    bgPrimary: '#000000',
    bgSecondary: '#070707',
    bgElevated: '#121212',
    bgInput: '#000000',
    textPrimary: '#FFFFFF',
    textSecondary: '#FEF08A',
    textMuted: '#67E8F9',
    borderSubtle: '#67E8F9',
    borderStrong: '#FACC15',
    accentPrimary: '#22D3EE',
    accentText: '#67E8F9',
    accentContrast: '#000000',
    txHighlight: '#FACC15',
    txText: '#FEF08A',
    txContrast: '#000000',
    dangerFill: '#FCA5A5',
    dangerText: '#FECACA',
    dangerContrast: '#000000',
    successFill: '#6EE7B7',
    successText: '#A7F3D0',
    successContrast: '#000000',
    warnFill: '#FDE047',
    warnText: '#FEF08A',
    warnContrast: '#000000',
  },
  'retro-dial': {
    id: 'retro-dial',
    name: 'Retro Dial',
    description: 'Warm nixie-amber readout with brushed phosphor green scale',
    colorScheme: 'dark',
    fontScale: 1.0,
    touchMinPx: 44,
    bgPrimary: '#14100C',
    bgSecondary: '#1D1711',
    bgElevated: '#281F17',
    bgInput: '#120E0A',
    textPrimary: '#FFE8C2',
    textSecondary: '#FDBA74',
    textMuted: '#86EFAC',
    borderSubtle: '#8B6A46',
    borderStrong: '#D97706',
    accentPrimary: '#4ADE80',
    accentText: '#86EFAC',
    accentContrast: '#052E16',
    txHighlight: '#FB923C',
    txText: '#FDBA74',
    txContrast: '#1A0A00',
    dangerFill: '#B91C1C',
    dangerText: '#FCA5A5',
    dangerContrast: '#FFFFFF',
    successFill: '#15803D',
    successText: '#86EFAC',
    successContrast: '#FFFFFF',
    warnFill: '#B45309',
    warnText: '#FCD34D',
    warnContrast: '#FFFFFF',
  },
  'dark-tactical': {
    id: 'dark-tactical',
    name: 'Dark Tactical',
    description: 'Low-glare night operations emerald and crimson telemetry',
    colorScheme: 'dark',
    fontScale: 1.0,
    touchMinPx: 44,
    bgPrimary: '#0B0D0E',
    bgSecondary: '#121618',
    bgElevated: '#1A2023',
    bgInput: '#0D1012',
    textPrimary: '#E5ECE9',
    textSecondary: '#9EE6BE',
    textMuted: '#A8BDB4',
    borderSubtle: '#556D63',
    borderStrong: '#34D399',
    accentPrimary: '#10B981',
    accentText: '#6EE7B7',
    accentContrast: '#031B12',
    txHighlight: '#F87171',
    txText: '#FCA5A5',
    txContrast: '#1A0303',
    dangerFill: '#B91C1C',
    dangerText: '#FCA5A5',
    dangerContrast: '#FFFFFF',
    successFill: '#047857',
    successText: '#6EE7B7',
    successContrast: '#FFFFFF',
    warnFill: '#B45309',
    warnText: '#FCD34D',
    warnContrast: '#FFFFFF',
  },
  'large-print': {
    id: 'large-print',
    name: 'Large-Print',
    description: '1.35x scaled typography and oversized field touch targets',
    colorScheme: 'dark',
    fontScale: 1.35,
    touchMinPx: 56,
    bgPrimary: '#0D131F',
    bgSecondary: '#151E30',
    bgElevated: '#1E2B44',
    bgInput: '#0A101B',
    textPrimary: '#FFFFFF',
    textSecondary: '#DCE6F5',
    textMuted: '#B8C9E3',
    borderSubtle: '#56729E',
    borderStrong: '#7DD3FC',
    accentPrimary: '#38BDF8',
    accentText: '#7DD3FC',
    accentContrast: '#041B29',
    txHighlight: '#F59E0B',
    txText: '#FCD34D',
    txContrast: '#1B0F02',
    dangerFill: '#B91C1C',
    dangerText: '#FCA5A5',
    dangerContrast: '#FFFFFF',
    successFill: '#047857',
    successText: '#6EE7B7',
    successContrast: '#FFFFFF',
    warnFill: '#B45309',
    warnText: '#FCD34D',
    warnContrast: '#FFFFFF',
  },
};

export const THEME_LIST: ThemeTokenSet[] = [
  THEME_PACKS['modern-dark'],
  THEME_PACKS['modern-light'],
  THEME_PACKS['high-contrast'],
  THEME_PACKS['retro-dial'],
  THEME_PACKS['dark-tactical'],
  THEME_PACKS['large-print'],
];

export interface WaterfallPaletteDef {
  id: PaletteId;
  label: string;
  stops: Array<[number, number, number]>;
}

export const WATERFALL_PALETTES: Record<PaletteId, WaterfallPaletteDef> = {
  viridis: {
    id: 'viridis',
    label: 'Viridis (Color-Blind Safe)',
    stops: [
      [68, 1, 84],
      [59, 82, 139],
      [33, 145, 140],
      [94, 201, 98],
      [253, 231, 37],
    ],
  },
  inferno: {
    id: 'inferno',
    label: 'Inferno (High Dynamic)',
    stops: [
      [0, 0, 4],
      [87, 16, 110],
      [188, 55, 84],
      [249, 142, 9],
      [252, 255, 164],
    ],
  },
  cividis: {
    id: 'cividis',
    label: 'Cividis (Deuteranopia Safe)',
    stops: [
      [0, 32, 76],
      [65, 77, 107],
      [124, 123, 120],
      [189, 175, 111],
      [253, 231, 55],
    ],
  },
  'teal-amber': {
    id: 'teal-amber',
    label: 'Teal-Amber Tactical',
    stops: [
      [11, 18, 32],
      [15, 76, 92],
      [45, 212, 191],
      [245, 158, 11],
      [254, 243, 199],
    ],
  },
  'high-contrast-mono': {
    id: 'high-contrast-mono',
    label: 'High-Contrast Mono',
    stops: [
      [0, 0, 0],
      [64, 64, 64],
      [140, 140, 140],
      [210, 210, 210],
      [255, 255, 255],
    ],
  },
};

export const WATERFALL_PALETTE_LIST: WaterfallPaletteDef[] = [
  WATERFALL_PALETTES['viridis'],
  WATERFALL_PALETTES['inferno'],
  WATERFALL_PALETTES['cividis'],
  WATERFALL_PALETTES['teal-amber'],
  WATERFALL_PALETTES['high-contrast-mono'],
];

export function samplePaletteRgb(paletteId: PaletteId, normalized: number): [number, number, number] {
  const clamped = Math.max(0, Math.min(1, normalized));
  const stops = WATERFALL_PALETTES[paletteId].stops;
  const scaled = clamped * (stops.length - 1);
  const lowIndex = Math.floor(scaled);
  const highIndex = Math.min(stops.length - 1, lowIndex + 1);
  const frac = scaled - lowIndex;
  const lowStop = stops[lowIndex];
  const highStop = stops[highIndex];
  const red = Math.round(lowStop[0] + (highStop[0] - lowStop[0]) * frac);
  const green = Math.round(lowStop[1] + (highStop[1] - lowStop[1]) * frac);
  const blue = Math.round(lowStop[2] + (highStop[2] - lowStop[2]) * frac);
  return [red, green, blue];
}

export function parseHexRgb(hexColor: string): [number, number, number] {
  const cleaned = hexColor.replace('#', '');
  const red = parseInt(cleaned.slice(0, 2), 16);
  const green = parseInt(cleaned.slice(2, 4), 16);
  const blue = parseInt(cleaned.slice(4, 6), 16);
  return [red, green, blue];
}

function linearizeChannel(channel255: number): number {
  const ratio = channel255 / 255;
  if (ratio <= 0.03928) {
    return ratio / 12.92;
  }
  return Math.pow((ratio + 0.055) / 1.055, 2.4);
}

export function relativeLuminance(hexColor: string): number {
  const [red, green, blue] = parseHexRgb(hexColor);
  const redTerm = 0.2126 * linearizeChannel(red);
  const greenTerm = 0.7152 * linearizeChannel(green);
  const blueTerm = 0.0722 * linearizeChannel(blue);
  return redTerm + greenTerm + blueTerm;
}

export function computeContrastRatio(foregroundHex: string, backgroundHex: string): number {
  const lumOne = relativeLuminance(foregroundHex);
  const lumTwo = relativeLuminance(backgroundHex);
  const lighter = Math.max(lumOne, lumTwo);
  const darker = Math.min(lumOne, lumTwo);
  return (lighter + 0.05) / (darker + 0.05);
}

export interface CanvasThemeColors {
  bgPrimary: string;
  bgSecondary: string;
  textPrimary: string;
  textMuted: string;
  borderSubtle: string;
  accentPrimary: string;
  txHighlight: string;
  dangerText: string;
  successText: string;
}

export function normalizeThemeId(raw: string): ThemeId {
  const slug = raw.trim().toLowerCase().replace(/_/g, '-');
  if (slug === 'high-contrast-aa') {
    return 'high-contrast';
  }
  if (slug in THEME_PACKS) {
    return slug as ThemeId;
  }
  return 'modern-dark';
}

export function getCanvasThemeColors(themeId: ThemeId): CanvasThemeColors {
  const pack = THEME_PACKS[themeId] ?? THEME_PACKS['modern-dark'];
  return {
    bgPrimary: pack.bgPrimary,
    bgSecondary: pack.bgSecondary,
    textPrimary: pack.textPrimary,
    textMuted: pack.textMuted,
    borderSubtle: pack.borderSubtle,
    accentPrimary: pack.accentPrimary,
    txHighlight: pack.txHighlight,
    dangerText: pack.dangerText,
    successText: pack.successText,
  };
}

export const UI_LAYOUT = {
  offscreenOffset: '-999px',
  sidebarGridCols: '216px minmax(0, 1fr)',
  cardGridCols: 'repeat(auto-fit, minmax(240px, 1fr))',
  splitGridCols: 'repeat(auto-fit, minmax(320px, 1fr))',
  bezelGridCols: 'minmax(0, 1fr) 210px',
  keypadGridCols: 'repeat(3, minmax(0, 1fr))',
  bezelTileCols: 'repeat(2, minmax(0, 1fr))',
  bottomScrollPad: '88px',
  fieldMinWidth: '140px',
  fieldFlex: '1 1 160px',
  growFlex200: '1 1 200px',
  growFlex220: '1 1 220px',
  growFlex240: '1 1 240px',
  growFlex260: '1 1 260px',
  ctlMinSize: '44px',
  btnPad: '8px 14px',
  badgePad: '4px 10px',
  stripPad: '6px 14px',
  stripPadCompact: '4px 8px',
  topBarPad: '8px 14px',
  mobileNavPad: '6px 8px calc(6px + env(safe-area-inset-bottom))',
  knobSize: '84px',
  knobDotSize: '10px',
  borderWidth2: '2px',
  radiusSmall: '8px',
  gapZero: '0px',
  gap4: '4px',
  gap6: '6px',
  gap8: '8px',
  textSmallPx: '12px',
  modalMaxW: '640px',
  bezelMaxW: '800px',
  bezelMinH: '460px',
  radarMaxW: '520px',
  toastMaxW: '360px',
  toastRight: '16px',
  toastTopDesktop: '52px',
  toastBottomDesktop: '16px',
  toastBottomMobile: '84px',
  mobileBadgeGap: '4px',
  mobileTopPad: '6px',
  compactBtnPad: '0 10px',
  desktopStripGap: '8px',
  gridGapPx: '8px',
} as const;
