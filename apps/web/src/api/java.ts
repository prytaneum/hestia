import type { AppError } from './core/error';
import { client, type Unlisten } from './core/transport';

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

export interface JavaUpdate {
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
  runtimes: () => client.call<Runtime[]>('java', 'runtimes'),
  detect: () => client.call<Runtime[]>('java', 'detect'),
  catalog: (major: number) =>
    client.call<Release[]>('java', 'catalog', { major }),
  install: (id: string) => client.call<void>('java', 'install', { id }),
  update: (id: string) => client.call<void>('java', 'update', { id }),
  installStatus: () => client.call<InstallEvent[]>('java', 'install_status'),
  dismissInstall: (id: string) =>
    client.call<void>('java', 'install_dismiss', { id }),
  remove: (id: string) => client.call<void>('java', 'remove_runtime', { id }),
  updates: () => client.call<JavaUpdate[]>('java', 'updates'),
  addCustom: (path: string) =>
    client.call<Runtime>('java', 'add_custom', { path }),
  vendor: () => client.call<Vendor>('java', 'vendor'),
  setVendor: (vendor: Vendor) =>
    client.call<void>('java', 'set_vendor', { vendor }),
  onInstallProgress: (
    handler: (event: InstallEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<InstallEvent>(INSTALL_PROGRESS_EVENT, handler),
};
