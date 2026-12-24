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
import type { Instance, LoaderKind } from '@/api/instance';

import { needsLoader } from './kinds';

export interface AvailableUpdate {
  fileName: string;
  provider: ProviderId;
  projectId: string;
  versionId: string;
  version: string;
}

export interface StoredFile extends ContentFile {
  path?: string;
}

export interface SavedWorld {
  name: string;
  active: boolean;
  lastPlayed: string | null;
}

export interface WorldStore {
  list: () => Promise<SavedWorld[]>;
  use: (name: string) => Promise<unknown>;
  download: (name: string, target: string) => Promise<void>;
  remove: (name: string) => Promise<unknown>;
}

export interface ContentStore {
  id: string;
  catalog: string | null;
  page: (kind?: ContentKind) => NavigateOptions;
  list: (folder: Folder) => Promise<StoredFile[]>;
  updates: (folder: Folder) => Promise<AvailableUpdate[]>;
  install: (folder: Folder, request: InstallRequest) => Promise<InstallReport>;
  importFile: (path: string, world?: string) => Promise<Imported>;
  toggle: (
    folder: Folder,
    fileName: string,
    enabled: boolean,
  ) => Promise<unknown>;
  track: (
    folder: Folder,
    fileName: string,
    provider: ProviderId,
  ) => Promise<unknown>;
  remove: (folder: Folder, fileName: string) => Promise<unknown>;
  openFolder?: (folder: Folder) => Promise<void>;
  worlds?: WorldStore;
}

export interface ContentHost {
  name: string;
  platform?: string;
  store: ContentStore;
  target: ContentTarget;
  showFile?: (path: string) => void;
  onWorldChange?: () => void;
  environment?: Environment;
}

export function instanceStore(id: string): ContentStore {
  return {
    id,
    catalog: null,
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
    track: (folder, fileName, provider) =>
      contentApi.track(id, folder, fileName, provider),
    remove: (folder, fileName) => contentApi.remove(id, folder, fileName),
    openFolder: (folder) => contentApi.openFolder(id, folder),
  };
}

const LOADER_NAMES: Partial<Record<LoaderKind, string>> = {
  fabric: 'Fabric',
  quilt: 'Quilt',
  forge: 'Forge',
  neoforge: 'NeoForge',
};

export function instanceHost(instance: Instance): ContentHost {
  return {
    name: instance.name,
    platform: LOADER_NAMES[instance.loader],
    store: instanceStore(instance.id),
    target: { gameVersion: instance.gameVersion, loaders: [instance.loader] },
  };
}

export function hostScope(
  host: ContentHost | null,
  kinds: readonly ContentKind[],
): string | null {
  const game = host?.target.gameVersion;
  if (!game) return null;
  return `${(kinds.some(needsLoader) && host.platform) || 'Minecraft'} ${game}`;
}
