import type { NavigateOptions } from '@tanstack/react-router';

import {
  type ContentFile,
  type ContentKind,
  type ContentTarget,
  contentApi,
  type Environment,
  type Folder,
  type Imported,
  type InstallReport,
  type InstallRequest,
  type ProviderId,
} from '@/api/content';
import type { Instance } from '@/api/instance';

export interface AvailableUpdate {
  fileName: string;
  provider: ProviderId;
  projectId: string;
  versionId: string;
  version: string;
}

export interface ContentStore {
  id: string;
  page: (kind?: ContentKind) => NavigateOptions;
  list: (folder: Folder) => Promise<ContentFile[]>;
  updates: (folder: Folder) => Promise<AvailableUpdate[]>;
  install: (folder: Folder, request: InstallRequest) => Promise<InstallReport>;
  importFile: (path: string, world?: string) => Promise<Imported>;
  toggle: (
    folder: Folder,
    fileName: string,
    enabled: boolean,
  ) => Promise<unknown>;
  remove: (folder: Folder, fileName: string) => Promise<unknown>;
  openFolder?: (folder: Folder) => Promise<void>;
}

export interface ContentHost {
  name: string;
  store: ContentStore;
  target: ContentTarget;
  environment?: Environment;
  unavailable?: Partial<Record<ProviderId, string>>;
}

export function instanceStore(id: string): ContentStore {
  return {
    id,
    page: (kind) => ({
      to: '/instances/$instanceId',
      params: { instanceId: id },
      search: { tab: kind === 'world' ? 'worlds' : 'content' },
    }),
    list: (folder) => contentApi.list(id, folder),
    updates: async (folder) =>
      (await contentApi.updates(id, folder)).map(({ fileName, version }) => ({
        fileName,
        provider: version.provider,
        projectId: version.projectId,
        versionId: version.id,
        version: version.number,
      })),
    install: (folder, request) => contentApi.install(id, folder, request),
    importFile: (path, world) => contentApi.importFile(id, path, world),
    toggle: (folder, fileName, enabled) =>
      contentApi.toggle(id, folder, fileName, enabled),
    remove: (folder, fileName) => contentApi.remove(id, folder, fileName),
    openFolder: (folder) => contentApi.openFolder(id, folder),
  };
}

export function instanceHost(instance: Instance): ContentHost {
  return {
    name: instance.name,
    store: instanceStore(instance.id),
    target: { gameVersion: instance.gameVersion, loaders: [instance.loader] },
  };
}
