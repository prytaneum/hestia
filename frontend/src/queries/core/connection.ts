import { useSyncExternalStore } from 'react';

import { logger } from '@/lib/log';
import { type ConnectionState, onConnectionChange } from '../../api';

const log = logger('connection');

let state: ConnectionState = 'connected';
const listeners = new Set<() => void>();
let watching = false;

function ensureWatcher(): void {
  if (watching) return;
  watching = true;
  onConnectionChange((next) => {
    if (next !== state)
      log.warn({ from: state, to: next }, 'daemon connection');
    state = next;
    for (const listener of listeners) listener();
  }).catch(() => {
    // Outside the Tauri shell (plain `vite dev`) there is no bridge to watch.
  });
}

function subscribe(listener: () => void): () => void {
  ensureWatcher();
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function useConnection(): ConnectionState {
  return useSyncExternalStore(subscribe, () => state);
}
