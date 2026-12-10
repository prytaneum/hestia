import { call } from './core/ipc';
import type {
  InstanceSyncStatus,
  SyncConfig,
  SyncOption,
  SyncSource,
  SyncUnit,
} from './types/instance';

export function get(): Promise<SyncConfig> {
  return call('sync.get');
}

export function sources(unit: SyncUnit): Promise<SyncSource[]> {
  return call('sync.sources', { unit });
}

export function enable(unit: SyncUnit, source = ''): Promise<SyncConfig> {
  return call('sync.enable', { unit, source });
}

export function disable(unit: SyncUnit): Promise<SyncConfig> {
  return call('sync.disable', { unit });
}

export function setUnsynced(unsynced: string[]): Promise<SyncConfig> {
  return call('sync.options.keys', { unsynced });
}

export async function options(): Promise<SyncOption[]> {
  const result = await call('sync.options.get');
  return result.options;
}

export async function setOption(
  key: string,
  value: string,
): Promise<SyncOption[]> {
  const result = await call('sync.options.set', { key, value });
  return result.options;
}

export function status(): Promise<InstanceSyncStatus[]> {
  return call('sync.status');
}

export function setInstanceUnit(
  instance: string,
  unit: SyncUnit,
  shared: boolean | null,
): Promise<InstanceSyncStatus> {
  return call('instance.sync.unit', {
    instance,
    unit,
    shared: shared ?? undefined,
  });
}

export function setInstanceUnsynced(
  instance: string,
  unsynced: string[],
): Promise<InstanceSyncStatus> {
  return call('instance.sync.keys', { instance, unsynced });
}
