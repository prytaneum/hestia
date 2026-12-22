import { members } from './core/members';
import { client, type Unlisten } from './core/transport';
import type {
  InstallEvent,
  JavaUpdate,
  Release,
  Runtime,
  Vendor,
} from './generated/desktop';

export type {
  Arch,
  InstallEvent,
  InstallStatus,
  JavaUpdate,
  Release,
  Runtime,
  RuntimeSource,
  Vendor,
} from './generated/desktop';

export const VENDORS = members<Vendor>({
  mojang: true,
  adoptium: true,
  zulu: true,
});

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
