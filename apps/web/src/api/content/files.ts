import { client, type Unlisten } from '../core/transport';
import type {
  ContentFile,
  ContentKind,
  ContentUpdate,
  Folder,
  Imported,
  InstallPlannedEvent,
  InstallProgressEvent,
  InstallReport,
  InstallRequest,
  ProviderId,
} from '../generated/desktop';

export type {
  ContentFile,
  ContentSource,
  ContentUpdate,
  Folder,
  Imported,
  InstallPlannedEvent,
  InstallProgressEvent,
  InstallReport,
  InstallRequest,
  Planned,
} from '../generated/desktop';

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
  track: (
    instanceId: string,
    folder: Folder,
    fileName: string,
    provider: ProviderId,
  ) =>
    client.call<void>('content', 'track_content', {
      instanceId,
      folder,
      fileName,
      provider,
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
