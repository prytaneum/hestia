import type {
  ContentFile,
  ContentKind,
  Imported,
  InstallReport,
  InstallRequest,
  KeyStatus,
  Planned,
  ProviderId,
} from '../content';
import { client, type Unlisten } from '../core/transport';
import type { ServerRef } from './server';

export interface ServerContentUpdate {
  fileName: string;
  provider: ProviderId;
  projectId: string;
  versionId: string;
  version: string;
}

export interface ServerInstallProgressEvent extends ServerRef {
  projectId: string;
  done: number;
  total: number;
}

export interface ServerInstallPlannedEvent extends ServerRef {
  projectId: string;
  items: Planned[];
}

const INSTALL_PROGRESS_EVENT = 'server:install-progress';
const INSTALL_PLANNED_EVENT = 'server:install-planned';

const target = ({ remote, id }: ServerRef) => ({ remote, server: id });

export const serverContentApi = {
  list: (server: ServerRef, kind: ContentKind) =>
    client.call<ContentFile[]>('server', 'server_content', {
      ...target(server),
      kind,
    }),
  updates: (server: ServerRef, kind: ContentKind) =>
    client.call<ServerContentUpdate[]>('server', 'server_content_updates', {
      ...target(server),
      kind,
    }),
  curseforgeKey: (remote: string) =>
    client.call<KeyStatus>('server', 'server_curseforge_key', { remote }),
  install: (
    server: ServerRef,
    request: InstallRequest & { kind?: ContentKind },
  ) =>
    client.call<InstallReport>('server', 'install_server_content', {
      ...target(server),
      request,
    }),
  importFile: (server: ServerRef, path: string) =>
    client.call<Imported>('server', 'import_server_content', {
      ...target(server),
      path,
    }),
  toggle: (server: ServerRef, file: string, enabled: boolean) =>
    client.call<{ fileName: string }>('server', 'toggle_server_content', {
      ...target(server),
      file,
      enabled,
    }),
  remove: (server: ServerRef, file: string) =>
    client.call<void>('server', 'remove_server_content', {
      ...target(server),
      file,
    }),
  onInstallProgress: (
    handler: (event: ServerInstallProgressEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<ServerInstallProgressEvent>(INSTALL_PROGRESS_EVENT, handler),
  onInstallPlanned: (
    handler: (event: ServerInstallPlannedEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<ServerInstallPlannedEvent>(INSTALL_PLANNED_EVENT, handler),
};
