import { listen } from '@tauri-apps/api/event';
import { useEffect } from 'react';
import { system } from '@/api';
import { logger } from '@/lib/log';

const log = logger('archive');

const ARCHIVE_OPENED = 'archive-opened';

let pending: string | null = null;
const listeners = new Set<(path: string) => void>();

function deliver(path: string): void {
  if (listeners.size === 0) {
    pending = path;
    return;
  }
  for (const listener of listeners) listener(path);
}

let started = false;

export function watchOpenedArchives(): void {
  if (started) return;
  started = true;
  // The launch argument was captured before the webview existed, so it is
  // waiting on the shell rather than arriving as an event.
  system
    .pendingArchive()
    .then((path) => {
      if (path) deliver(path);
    })
    .catch((error) => log.warn('cannot read the opened archive', error));
  listen<string>(ARCHIVE_OPENED, (event) => deliver(event.payload)).catch(
    (error) => log.warn('cannot listen for opened archives', error),
  );
}

export function useOpenedArchive(onOpen: (path: string) => void): void {
  useEffect(() => {
    listeners.add(onOpen);
    if (pending) {
      const path = pending;
      pending = null;
      onOpen(path);
    }
    return () => {
      listeners.delete(onOpen);
    };
  }, [onOpen]);
}
