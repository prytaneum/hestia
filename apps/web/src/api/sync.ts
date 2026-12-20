import { client } from './client';

export const SYNC_KINDS = [
  'options',
  'servers',
  'commands',
  'hotbars',
  'resource_packs',
] as const;

export type SyncKind = (typeof SYNC_KINDS)[number];

export interface SyncStatus {
  kind: SyncKind;
  enabled: boolean;
}

export interface InstanceSync {
  kind: SyncKind;
  included: boolean;
}

export interface SharedOption {
  key: string;
  value: string;
  synced: boolean;
}

export const syncApi = {
  status: () => client.call<SyncStatus[]>('plugin:instance|sync_status'),
  sources: (kind: SyncKind) =>
    client.call<string[]>('plugin:instance|sync_sources', { kind }),
  enable: (kind: SyncKind, source: string | null) =>
    client.call<void>('plugin:instance|enable_sync', { kind, source }),
  disable: (kind: SyncKind) =>
    client.call<void>('plugin:instance|disable_sync', { kind }),
  instance: (id: string) =>
    client.call<InstanceSync[]>('plugin:instance|instance_sync', { id }),
  setInstance: (id: string, kind: SyncKind, included: boolean) =>
    client.call<void>('plugin:instance|set_instance_sync', {
      id,
      kind,
      included,
    }),
  options: () => client.call<SharedOption[]>('plugin:instance|shared_options'),
  setOption: (key: string, value: string) =>
    client.call<void>('plugin:instance|set_shared_option', { key, value }),
  setOptionSynced: (key: string, synced: boolean) =>
    client.call<void>('plugin:instance|set_option_synced', { key, synced }),
};
