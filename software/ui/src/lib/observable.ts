import { useSyncExternalStore } from 'react';

export type Unsubscribe = () => void;

export interface ObservableStore<TVal> {
  get: () => TVal;
  set: (next: TVal) => void;
  update: (updater: (prev: TVal) => TVal) => void;
  subscribe: (listener: (val: TVal) => void) => Unsubscribe;
}

export function createObservable<TVal>(initialValue: TVal): ObservableStore<TVal> {
  let current = initialValue;
  const listeners = new Set<(val: TVal) => void>();

  const notify = (): void => {
    for (const listener of listeners) {
      listener(current);
    }
  };

  return {
    get: (): TVal => current,
    set: (next: TVal): void => {
      if (Object.is(current, next)) {
        return;
      }
      current = next;
      notify();
    },
    update: (updater: (prev: TVal) => TVal): void => {
      const next = updater(current);
      if (Object.is(current, next)) {
        return;
      }
      current = next;
      notify();
    },
    subscribe: (listener: (val: TVal) => void): Unsubscribe => {
      listeners.add(listener);
      listener(current);
      return (): void => {
        listeners.delete(listener);
      };
    },
  };
}

export function getStoreValue<TVal>(store: ObservableStore<TVal>): TVal {
  return store.get();
}

export function useObservable<TVal>(store: ObservableStore<TVal>): TVal {
  return useSyncExternalStore(
    (onStoreChange) => store.subscribe(() => onStoreChange()),
    () => store.get(),
    () => store.get(),
  );
}
