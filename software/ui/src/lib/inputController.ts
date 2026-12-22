import { getStoreValue } from './observable';
import { apiClient } from './api';
import { pushToast } from './errors';
import {
  activeComplexity,
  activeInputKind,
  activeSkin,
  activeView,
  audioEnabled,
  connectedGamepads,
  daemonStatus,
  lastInputSummary,
  showControlsModal,
  showGodModeDrawer,
  showQuickPalette,
  showSelfTestModal,
  showVfoKeypad,
  showWhyDrawer,
  toggleAudioMonitor,
  tuneRadio,
  tuningStepHz,
  wakeLockActive,
} from './stores';
import type { DeviceSkin, ViewId } from './types';

export type NavDirection = 'up' | 'down' | 'left' | 'right';

interface WakeLockSentinelLike {
  release: () => Promise<void>;
  addEventListener?: (type: string, cb: () => void) => void;
}

interface NavigatorWithWakeLock {
  wakeLock?: {
    request: (type: 'screen') => Promise<WakeLockSentinelLike>;
  };
}

let activeWakeLock: WakeLockSentinelLike | null = null;

const BASE_VIEW_ORDER: ViewId[] = [
  'home',
  'listen',
  'explore',
  'lookup',
  'transmit',
  'library',
  'maps',
  'engineering',
  'learn',
  'alerts',
  'settings',
];

const SKIN_ORDER: DeviceSkin[] = ['desktop', 'portable', 'mobile'];

function getVisibleViews(): ViewId[] {
  const level = getStoreValue(activeComplexity);
  return level === 'beginner'
    ? BASE_VIEW_ORDER.filter((view) => view !== 'engineering')
    : BASE_VIEW_ORDER;
}

export function stepWorkspaceView(delta: number): void {
  const views = getVisibleViews();
  const currentIdx = views.indexOf(getStoreValue(activeView));
  const nextIdx = (Math.max(0, currentIdx) + delta + views.length) % views.length;
  const nextView = views[nextIdx];
  activeView.set(nextView);
  lastInputSummary.set(`View -> ${nextView}`);
}

export function cycleDeviceSkin(): void {
  const current = getStoreValue(activeSkin);
  const nextSkin = SKIN_ORDER[(SKIN_ORDER.indexOf(current) + 1) % SKIN_ORDER.length];
  activeSkin.set(nextSkin);
  lastInputSummary.set(`Layout -> ${nextSkin}`);
}

export function stepTuneBySteps(steps: number): void {
  const status = getStoreValue(daemonStatus);
  const stepHz = Math.max(100, getStoreValue(tuningStepHz));
  const nextHz = Math.max(1_000, status.center_hz + steps * stepHz);
  void tuneRadio(nextHz);
  const khzDelta = ((steps * stepHz) / 1000).toFixed(0);
  lastInputSummary.set(`Tune ${steps >= 0 ? '+' : ''}${khzDelta} kHz`);
}

function isTextEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName.toLowerCase();
  if (tag === 'input' || tag === 'textarea' || tag === 'select') {
    return true;
  }
  return target.isContentEditable;
}

function closeTopOverlayOrUnkey(): boolean {
  const status = getStoreValue(daemonStatus);
  if (status.tx_active) {
    void apiClient
      .transmitUnkey()
      .then((res) => {
        daemonStatus.update((prev) => ({ ...prev, tx_active: res.tx_active }));
        pushToast('warn', 'Emergency TX Unkey triggered.');
      })
      .catch(() => undefined);
    return true;
  }
  if (getStoreValue(showVfoKeypad)) {
    showVfoKeypad.set(false);
    return true;
  }
  if (getStoreValue(showQuickPalette)) {
    showQuickPalette.set(false);
    return true;
  }
  if (getStoreValue(showControlsModal)) {
    showControlsModal.set(false);
    return true;
  }
  if (getStoreValue(showSelfTestModal)) {
    showSelfTestModal.set(false);
    return true;
  }
  if (getStoreValue(showGodModeDrawer)) {
    showGodModeDrawer.set(false);
    return true;
  }
  if (getStoreValue(showWhyDrawer)) {
    showWhyDrawer.set(false);
    return true;
  }
  return false;
}

function getFocusableScopeRoot(): ParentNode {
  if (typeof document === 'undefined') {
    throw new Error('DOM unavailable');
  }
  const dialogs = Array.from(document.querySelectorAll('[role="dialog"], .ui-focus-scrim [role="dialog"]'));
  if (dialogs.length > 0) {
    return dialogs[dialogs.length - 1];
  }
  return document;
}

function isElementVisibleAndEnabled(el: HTMLElement): boolean {
  if (el.hasAttribute('disabled') || el.getAttribute('aria-disabled') === 'true') {
    return false;
  }
  const rect = el.getBoundingClientRect();
  return rect.width > 0 && rect.height > 0;
}

export function navigateSpatialFocus(direction: NavDirection): HTMLElement | null {
  if (typeof document === 'undefined') {
    return null;
  }
  const root = getFocusableScopeRoot();
  const candidates = Array.from(
    root.querySelectorAll<HTMLElement>(
      'button, a[href], input, select, textarea, [tabindex="0"]',
    ),
  ).filter(isElementVisibleAndEnabled);

  if (candidates.length === 0) {
    return null;
  }

  const active = document.activeElement instanceof HTMLElement ? document.activeElement : null;
  if (!active || !candidates.includes(active)) {
    candidates[0].focus();
    candidates[0].scrollIntoView({ block: 'nearest', inline: 'nearest' });
    return candidates[0];
  }

  const cur = active.getBoundingClientRect();
  const cx = cur.left + cur.width / 2;
  const cy = cur.top + cur.height / 2;

  let best: HTMLElement | null = null;
  let bestScore = Number.POSITIVE_INFINITY;

  for (const el of candidates) {
    if (el === active) {
      continue;
    }
    const r = el.getBoundingClientRect();
    const tx = r.left + r.width / 2;
    const ty = r.top + r.height / 2;
    const dx = tx - cx;
    const dy = ty - cy;

    let primary = 0;
    let secondary = 0;
    if (direction === 'right') {
      if (dx <= 4) continue;
      primary = dx;
      secondary = Math.abs(dy);
    } else if (direction === 'left') {
      if (dx >= -4) continue;
      primary = -dx;
      secondary = Math.abs(dy);
    } else if (direction === 'down') {
      if (dy <= 4) continue;
      primary = dy;
      secondary = Math.abs(dx);
    } else {
      if (dy >= -4) continue;
      primary = -dy;
      secondary = Math.abs(dx);
    }

    const score = primary + secondary * 2.4;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }

  if (best) {
    best.focus();
    best.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }
  return best;
}

export function activateFocusedElement(): boolean {
  if (typeof document === 'undefined') {
    return false;
  }
  const active = document.activeElement;
  if (active instanceof HTMLElement && isElementVisibleAndEnabled(active)) {
    active.click();
    return true;
  }
  return false;
}

export async function toggleScreenWakeLock(nextEnabled: boolean): Promise<boolean> {
  if (typeof navigator === 'undefined') {
    wakeLockActive.set(false);
    return false;
  }
  if (!nextEnabled) {
    if (activeWakeLock) {
      try {
        await activeWakeLock.release();
      } catch (err: unknown) {
        lastInputSummary.set(err instanceof Error ? err.message : 'Wake lock released');
      }
      activeWakeLock = null;
    }
    wakeLockActive.set(false);
    return false;
  }
  const nav = navigator as unknown as NavigatorWithWakeLock;
  if (!nav.wakeLock || typeof nav.wakeLock.request !== 'function') {
    wakeLockActive.set(false);
    pushToast('warn', 'Screen Wake Lock is unavailable in this browser; keep screen awake via OS settings.');
    return false;
  }
  try {
    activeWakeLock = await nav.wakeLock.request('screen');
    activeWakeLock.addEventListener?.('release', () => {
      wakeLockActive.set(false);
      activeWakeLock = null;
    });
    wakeLockActive.set(true);
    pushToast('info', 'Screen Wake Lock enabled for portable/tablet operation.');
    return true;
  } catch {
    wakeLockActive.set(false);
    pushToast('warn', 'Could not lock screen awake right now.');
    return false;
  }
}

function handleGlobalKeyDown(event: KeyboardEvent): void {
  activeInputKind.set('keyboard');

  if (event.key === 'Escape') {
    if (closeTopOverlayOrUnkey()) {
      event.preventDefault();
      lastInputSummary.set('Key: Esc (Close / Safe RX)');
    }
    return;
  }

  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    showQuickPalette.update((v) => !v);
    lastInputSummary.set('Key: Ctrl+K (Quick Tune)');
    return;
  }

  if (isTextEditableTarget(event.target)) {
    return;
  }

  const targetEl = event.target instanceof HTMLElement ? event.target : null;
  const insideCanvas = targetEl?.tagName.toLowerCase() === 'canvas';
  const insideDial = targetEl?.getAttribute('role') === 'slider';

  if (event.key === '/' && !event.ctrlKey && !event.metaKey) {
    event.preventDefault();
    showQuickPalette.set(true);
    lastInputSummary.set('Key: / (Quick Tune)');
    return;
  }
  if (event.key === '?') {
    event.preventDefault();
    showControlsModal.update((v) => !v);
    lastInputSummary.set('Key: ? (Controls & Devices)');
    return;
  }
  if (event.key.toLowerCase() === 'k' && !event.ctrlKey && !event.metaKey && !event.altKey) {
    event.preventDefault();
    showVfoKeypad.update((v) => !v);
    lastInputSummary.set('Key: K (VFO Keypad)');
    return;
  }
  if (event.key.toLowerCase() === 'm' && !event.ctrlKey && !event.metaKey && !event.altKey) {
    event.preventDefault();
    const nextAudio = !getStoreValue(audioEnabled);
    toggleAudioMonitor(nextAudio);
    lastInputSummary.set(`Key: M (Audio ${nextAudio ? 'ON' : 'OFF'})`);
    return;
  }
  if (event.key === '[' || event.key === '{') {
    event.preventDefault();
    stepTuneBySteps(event.shiftKey || event.key === '{' ? -10 : -1);
    return;
  }
  if (event.key === ']' || event.key === '}') {
    event.preventDefault();
    stepTuneBySteps(event.shiftKey || event.key === '}' ? 10 : 1);
    return;
  }

  if (!insideCanvas && !insideDial) {
    if (event.key === 'ArrowUp') {
      event.preventDefault();
      navigateSpatialFocus('up');
      lastInputSummary.set('D-Pad: Up');
    } else if (event.key === 'ArrowDown') {
      event.preventDefault();
      navigateSpatialFocus('down');
      lastInputSummary.set('D-Pad: Down');
    } else if (event.key === 'ArrowLeft') {
      event.preventDefault();
      navigateSpatialFocus('left');
      lastInputSummary.set('D-Pad: Left');
    } else if (event.key === 'ArrowRight') {
      event.preventDefault();
      navigateSpatialFocus('right');
      lastInputSummary.set('D-Pad: Right');
    }
  }
}

export function installInputController(): () => void {
  if (typeof window === 'undefined') {
    return () => undefined;
  }

  let prevButtons = new Map<number, boolean[]>();
  let lastStickStepMs = 0;
  let lastDpadRepeatMs = 0;
  let gamepadPollTimer: ReturnType<typeof setInterval> | null = null;

  function syncConnectedGamepads(): void {
    if (typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') {
      return;
    }
    const pads = Array.from(navigator.getGamepads()).filter((gp): gp is Gamepad => Boolean(gp && gp.connected));
    connectedGamepads.set(pads.map((gp) => gp.id));
    if (pads.length > 0 && gamepadPollTimer === null) {
      gamepadPollTimer = setInterval(pollGamepads, 70);
    } else if (pads.length === 0 && gamepadPollTimer !== null) {
      clearInterval(gamepadPollTimer);
      gamepadPollTimer = null;
      prevButtons = new Map<number, boolean[]>();
    }
  }

  function pollGamepads(): void {
    if (typeof navigator === 'undefined' || typeof navigator.getGamepads !== 'function') {
      return;
    }
    const pads = Array.from(navigator.getGamepads()).filter((gp): gp is Gamepad => Boolean(gp && gp.connected));
    const nowMs = Date.now();

    for (const gp of pads) {
      const prior = prevButtons.get(gp.index) ?? [];
      const current = gp.buttons.map((b) => b.pressed);
      const justPressed = (idx: number): boolean => Boolean(current[idx] && !prior[idx]);

      if (justPressed(0)) {
        activeInputKind.set('gamepad');
        activateFocusedElement();
        lastInputSummary.set('Gamepad A (Select)');
      }
      if (justPressed(1)) {
        activeInputKind.set('gamepad');
        if (!closeTopOverlayOrUnkey()) {
          activeView.set('home');
        }
        lastInputSummary.set('Gamepad B (Back / Safe RX)');
      }
      if (justPressed(2)) {
        activeInputKind.set('gamepad');
        const nextAudio = !getStoreValue(audioEnabled);
        toggleAudioMonitor(nextAudio);
        lastInputSummary.set(`Gamepad X (Audio ${nextAudio ? 'ON' : 'OFF'})`);
      }
      if (justPressed(3)) {
        activeInputKind.set('gamepad');
        showVfoKeypad.update((v) => !v);
        lastInputSummary.set('Gamepad Y (VFO Keypad)');
      }
      if (justPressed(4)) {
        activeInputKind.set('gamepad');
        stepWorkspaceView(-1);
        lastInputSummary.set('Gamepad LB (Prev View)');
      }
      if (justPressed(5)) {
        activeInputKind.set('gamepad');
        stepWorkspaceView(1);
        lastInputSummary.set('Gamepad RB (Next View)');
      }
      if (justPressed(8)) {
        activeInputKind.set('gamepad');
        cycleDeviceSkin();
        lastInputSummary.set('Gamepad Back (Cycle Skin)');
      }
      if (justPressed(9)) {
        activeInputKind.set('gamepad');
        showQuickPalette.update((v) => !v);
        lastInputSummary.set('Gamepad Start (Quick Tune)');
      }

      const dpadDir: NavDirection | null =
        current[12] ? 'up' : current[13] ? 'down' : current[14] ? 'left' : current[15] ? 'right' : null;
      const dpadEdge = justPressed(12) || justPressed(13) || justPressed(14) || justPressed(15);
      if (dpadDir && (dpadEdge || nowMs - lastDpadRepeatMs > 220)) {
        activeInputKind.set('gamepad');
        navigateSpatialFocus(dpadDir);
        lastInputSummary.set(`Gamepad D-Pad ${dpadDir}`);
        lastDpadRepeatMs = nowMs;
      }

      const leftAxisX = gp.axes[0] ?? 0;
      const rightAxisX = gp.axes[2] ?? 0;
      if (Math.abs(leftAxisX) > 0.55 && nowMs - lastStickStepMs > 180) {
        activeInputKind.set('gamepad');
        stepTuneBySteps(leftAxisX > 0 ? 1 : -1);
        lastStickStepMs = nowMs;
      } else if (Math.abs(rightAxisX) > 0.55 && nowMs - lastStickStepMs > 200) {
        activeInputKind.set('gamepad');
        stepTuneBySteps(rightAxisX > 0 ? 10 : -10);
        lastStickStepMs = nowMs;
      }

      prevButtons.set(gp.index, current);
    }
  }

  function onPointerDown(event: PointerEvent): void {
    if (event.pointerType === 'touch') {
      activeInputKind.set('touch');
      lastInputSummary.set('Touchscreen active');
    } else if (event.pointerType === 'mouse' || event.pointerType === 'pen') {
      activeInputKind.set('pointer');
    }
  }

  function onTouchStart(): void {
    activeInputKind.set('touch');
    lastInputSummary.set('Touchscreen active');
  }

  function onGamepadConnected(): void {
    activeInputKind.set('gamepad');
    syncConnectedGamepads();
    const names = getStoreValue(connectedGamepads);
    if (names.length > 0) {
      pushToast('info', `Controller paired: ${names[0]}`);
      lastInputSummary.set(`Gamepad: ${names[0]}`);
    }
  }

  function onGamepadDisconnected(): void {
    syncConnectedGamepads();
  }

  window.addEventListener('keydown', handleGlobalKeyDown);
  window.addEventListener('pointerdown', onPointerDown, { passive: true });
  window.addEventListener('touchstart', onTouchStart, { passive: true });
  window.addEventListener('gamepadconnected', onGamepadConnected);
  window.addEventListener('gamepaddisconnected', onGamepadDisconnected);
  syncConnectedGamepads();

  return () => {
    window.removeEventListener('keydown', handleGlobalKeyDown);
    window.removeEventListener('pointerdown', onPointerDown);
    window.removeEventListener('touchstart', onTouchStart);
    window.removeEventListener('gamepadconnected', onGamepadConnected);
    window.removeEventListener('gamepaddisconnected', onGamepadDisconnected);
    if (gamepadPollTimer !== null) {
      clearInterval(gamepadPollTimer);
      gamepadPollTimer = null;
    }
  };
}
