import type { InstanceStatus } from '@/api/instance';
import type { ById } from '@/lib/by-id';
import { m } from '@/paraglide/messages.js';

export type Statuses = ById<InstanceStatus>;

export type RunningStatus = Extract<InstanceStatus, { state: 'running' }>;

export type PreparingStatus = Extract<
  InstanceStatus,
  {
    state:
      | 'resolving'
      | 'java'
      | 'downloading'
      | 'processing'
      | 'copying'
      | 'exporting'
      | 'starting';
  }
>;

export function isPreparing(
  status: InstanceStatus | undefined,
): status is PreparingStatus {
  return (
    status !== undefined &&
    [
      'resolving',
      'java',
      'downloading',
      'processing',
      'copying',
      'exporting',
      'starting',
    ].includes(status.state)
  );
}

export function isCrash(status: InstanceStatus | undefined) {
  return (
    status?.state === 'exited' && status.code !== null && status.code !== 0
  );
}

export function isBusy(status: InstanceStatus | undefined) {
  return isPreparing(status) || status?.state === 'running';
}

export function stageLabel(status: PreparingStatus): string {
  switch (status.state) {
    case 'java':
      return m['app.instances.status.java']();
    case 'downloading':
      return m['app.instances.status.downloading']();
    case 'processing':
      return m['app.instances.status.processing']();
    case 'copying':
      return m['app.instances.status.copying']();
    case 'exporting':
      return m['app.instances.status.exporting']();
    case 'starting':
      return m['app.instances.status.starting']();
    default:
      return m['app.instances.status.resolving']();
  }
}

export function stageFill(status: PreparingStatus): number | null {
  if (
    status.state !== 'java' &&
    status.state !== 'downloading' &&
    status.state !== 'processing' &&
    status.state !== 'copying' &&
    status.state !== 'exporting'
  )
    return null;
  return status.total > 0 ? Math.min(1, status.done / status.total) : null;
}
