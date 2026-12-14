import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import { client } from './client';
import type { AppError } from './error';

export const VENDORS = ['mojang', 'adoptium', 'zulu'] as const;

export type Vendor = (typeof VENDORS)[number];
export type Arch = 'x64' | 'x86' | 'arm64';

export type RuntimeSource =
  | { kind: 'managed'; vendor: Vendor }
  | { kind: 'custom' }
  | { kind: 'detected' };

export interface Runtime {
  id: string;
  source: RuntimeSource;
  major: number;
  version: string;
  vendor: string;
  arch: Arch;
  executable: string;
}

export interface Release {
  id: string;
  vendor: Vendor;
  major: number;
  version: string;
  revision: string;
}

export interface Update {
  runtime: string;
  installed: string;
  available: Release;
}

export type InstallStatus =
  | { state: 'running'; done: number; total: number }
  | { state: 'completed'; runtime: Runtime }
  | { state: 'failed'; error: AppError };

export type InstallEvent = { id: string } & InstallStatus;

const INSTALL_PROGRESS_EVENT = 'java:install-progress';

export const javaApi = {
  runtimes: () => client.call<Runtime[]>('plugin:java|runtimes'),
  detect: () => client.call<Runtime[]>('plugin:java|detect'),
  catalog: (major: number) =>
    client.call<Release[]>('plugin:java|catalog', { major }),
  install: (id: string) => client.call<void>('plugin:java|install', { id }),
  update: (id: string) => client.call<void>('plugin:java|update', { id }),
  installStatus: () =>
    client.call<InstallEvent[]>('plugin:java|install_status'),
  dismissInstall: (id: string) =>
    client.call<void>('plugin:java|install_dismiss', { id }),
  remove: (id: string) =>
    client.call<void>('plugin:java|remove_runtime', { id }),
  updates: () => client.call<Update[]>('plugin:java|updates'),
  addCustom: (path: string) =>
    client.call<Runtime>('plugin:java|add_custom', { path }),
  vendor: () => client.call<Vendor>('plugin:java|vendor'),
  setVendor: (vendor: Vendor) =>
    client.call<void>('plugin:java|set_vendor', { vendor }),
  onInstallProgress: (
    handler: (event: InstallEvent) => void,
  ): Promise<UnlistenFn> =>
    listen<InstallEvent>(INSTALL_PROGRESS_EVENT, (event) =>
      handler(event.payload),
    ),
};
