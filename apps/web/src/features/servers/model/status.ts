import type { ServerStatus } from '@/api/server';
import { m } from '@/paraglide/messages.js';

export type PreparingStatus = Extract<
  ServerStatus,
  {
    state:
      | 'resolving'
      | 'java'
      | 'downloading'
      | 'processing'
      | 'copying'
      | 'starting';
  }
>;

export function isPreparing(status: ServerStatus): status is PreparingStatus {
  return [
    'resolving',
    'java',
    'downloading',
    'processing',
    'copying',
    'starting',
  ].includes(status.state);
}

export function isAlive(status: ServerStatus): boolean {
  return ['starting', 'running', 'stopping'].includes(status.state);
}

export function isSettling(status: ServerStatus): boolean {
  return isPreparing(status) || status.state === 'stopping';
}

export function isBusy(status: ServerStatus): boolean {
  return isPreparing(status) || isAlive(status);
}

export function stageLabel(status: PreparingStatus): string {
  switch (status.state) {
    case 'resolving':
      return m['app.servers.status.resolving']();
    case 'java':
      return m['app.servers.status.java']();
    case 'downloading':
      return m['app.servers.status.downloading']();
    case 'processing':
      return m['app.servers.status.processing']();
    case 'copying':
      return m['app.servers.status.copying']();
    case 'starting':
      return m['app.servers.status.starting']();
  }
}

export function stageFill(status: PreparingStatus): number | null {
  if (!('total' in status)) return null;
  return status.total > 0 ? Math.min(1, status.done / status.total) : null;
}
