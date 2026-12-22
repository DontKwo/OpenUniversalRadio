import { createObservable } from './observable';
import { UI_STRINGS } from './strings';
import type { FriendlyToast } from './types';

export const toastQueue = createObservable<FriendlyToast[]>([]);

let nextToastSeq = 1;

export class ApiClientError extends Error {
  public readonly statusCode: number;
  public readonly friendlyMessage: string;

  public constructor(statusCode: number, friendlyMessage: string) {
    super(friendlyMessage);
    this.name = 'ApiClientError';
    this.statusCode = statusCode;
    this.friendlyMessage = friendlyMessage;
  }
}

export function toFriendlyError(err: unknown): string {
  if (err instanceof ApiClientError) {
    return err.friendlyMessage;
  }
  if (err instanceof DOMException && err.name === 'AbortError') {
    return UI_STRINGS.timeoutFriendly;
  }
  if (err instanceof TypeError) {
    return UI_STRINGS.networkFailureFriendly;
  }
  if (err instanceof Error) {
    const cleanLine = err.message.split('\n')[0].trim();
    if (cleanLine.length > 0 && cleanLine.length <= 160 && !cleanLine.includes('at ')) {
      return cleanLine;
    }
  }
  return UI_STRINGS.noHardcodedError;
}

export function pushToast(
  severity: 'info' | 'warn' | 'error',
  message: string,
  detail?: string,
): void {
  const id = `toast_${nextToastSeq}`;
  nextToastSeq += 1;
  toastQueue.update((items) => {
    const trimmed = items.filter((item) => item.message !== message).slice(-1);
    return [...trimmed, { id, severity, message, detail }];
  });
  if ((severity === 'info' || severity === 'warn') && typeof setTimeout !== 'undefined') {
    const timeoutMs = severity === 'warn' ? 5500 : 4500;
    setTimeout(() => dismissToast(id), timeoutMs);
  }
}

export function dismissToast(toastId: string): void {
  toastQueue.update((items) => items.filter((item) => item.id !== toastId));
}

export function installGlobalErrorHandlers(): void {
  if (typeof window === 'undefined') {
    return;
  }
  window.onerror = (
    _message: string | Event,
    _source?: string,
    _lineno?: number,
    _colno?: number,
    errorObj?: Error,
  ): boolean => {
    pushToast('error', toFriendlyError(errorObj ?? _message));
    return true;
  };
  window.onunhandledrejection = (event: PromiseRejectionEvent): void => {
    pushToast('error', toFriendlyError(event.reason));
    event.preventDefault();
  };
}
