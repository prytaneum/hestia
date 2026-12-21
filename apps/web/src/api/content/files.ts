import { client, type Unlisten } from '../core/transport';
import type { ContentKind, ProjectVersion, ProviderId } from './catalog';

export interface Folder {
  kind: ContentKind;
  world?: string;
}

export interface ContentSource {
  provider: ProviderId;
  projectId: string;
  versionId: string;
  title: string;
  version: string;
  iconUrl: string | null;
  url: string;
}

export interface ContentFile {
  fileName: string;
  name: string;
  enabled: boolean;
  size: number;
  source: ContentSource | null;
}

export interface InstallRequest {
  provider: ProviderId;
  projectId: string;
  versionId?: string;
}

export interface InstallReport {
  installed: string[];
  missing: string[];
}

export interface Planned {
  projectId: string;
  title: string;
  iconUrl: string | null;
  version: string;
}

export interface Imported {
  name: string;
  kind: ContentKind;
  source: ContentSource | null;
}

export interface ContentUpdate {
  fileName: string;
  version: ProjectVersion;
}

export interface InstallProgressEvent {
  instanceId: string;
  projectId: string;
  done: number;
  total: number;
}

export interface InstallPlannedEvent {
  instanceId: string;
  projectId: string;
  items: Planned[];
}

const INSTALL_PROGRESS_EVENT = 'content:install-progress';
const INSTALL_PLANNED_EVENT = 'content:install-planned';

export const contentApi = {
  kinds: (instanceId: string) =>
    client.call<ContentKind[]>('content', 'content_kinds', { instanceId }),
  list: (instanceId: string, folder: Folder) =>
    client.call<ContentFile[]>('content', 'list_content', {
      instanceId,
      folder,
    }),
  install: (instanceId: string, folder: Folder, request: InstallRequest) =>
    client.call<InstallReport>('content', 'install_content', {
      instanceId,
      folder,
      request,
    }),
  importFile: (instanceId: string, path: string, world?: string) =>
    client.call<Imported>('content', 'import_file', {
      instanceId,
      path,
      world: world ?? null,
    }),
  toggle: (
    instanceId: string,
    folder: Folder,
    fileName: string,
    enabled: boolean,
  ) =>
    client.call<string>('content', 'toggle', {
      instanceId,
      folder,
      fileName,
      enabled,
    }),
  remove: (instanceId: string, folder: Folder, fileName: string) =>
    client.call<void>('content', 'remove_file', {
      instanceId,
      folder,
      fileName,
    }),
  updates: (instanceId: string, folder: Folder) =>
    client.call<ContentUpdate[]>('content', 'content_updates', {
      instanceId,
      folder,
    }),
  openFolder: (instanceId: string, folder: Folder) =>
    client.call<void>('content', 'open_content_folder', {
      instanceId,
      folder,
    }),
  onInstallProgress: (
    handler: (event: InstallProgressEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<InstallProgressEvent>(INSTALL_PROGRESS_EVENT, handler),
  onInstallPlanned: (
    handler: (event: InstallPlannedEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<InstallPlannedEvent>(INSTALL_PLANNED_EVENT, handler),
};
