import { client, type Unlisten } from '../core/transport';
import { request, type Sourced } from '../daemon';
import type {
  ContentKind,
  ContentRequest,
  ImportedContent,
  InstallPlannedEvent,
  InstallProgressEvent,
} from '../generated/daemon';
import type { ServerRef } from './server';

export type { CheckedContent } from '../generated/daemon';

export type ServerInstallProgressEvent = Sourced<InstallProgressEvent>;

export type ServerInstallPlannedEvent = Sourced<InstallPlannedEvent>;

const INSTALL_PROGRESS_EVENT = 'server:install-progress';
const INSTALL_PLANNED_EVENT = 'server:install-planned';

export const serverContentApi = {
  list: ({ remote, id }: ServerRef, kind: ContentKind) =>
    request(remote, 'GET /v1/servers/{server}/content', { server: id, kind }),
  updates: ({ remote, id }: ServerRef, kind: ContentKind) =>
    request(remote, 'GET /v1/servers/{server}/content/updates', {
      server: id,
      kind,
    }),
  check: ({ remote, id }: ServerRef, software: string, gameVersion: string) =>
    request(remote, 'GET /v1/servers/{server}/content/compatibility', {
      server: id,
      software,
      gameVersion,
    }),
  install: ({ remote, id }: ServerRef, content: ContentRequest) =>
    request(
      remote,
      'POST /v1/servers/{server}/content',
      { server: id },
      content,
    ),
  importFile: ({ remote, id }: ServerRef, path: string) =>
    client.call<ImportedContent>('server', 'import_server_content', {
      remote,
      server: id,
      path,
    }),
  toggle: ({ remote, id }: ServerRef, file: string, enabled: boolean) =>
    request(
      remote,
      'PATCH /v1/servers/{server}/content/{file}',
      { server: id, file },
      { enabled },
    ),
  track: ({ remote, id }: ServerRef, file: string, provider: string) =>
    request(
      remote,
      'PUT /v1/servers/{server}/content/{file}/source',
      { server: id, file },
      { provider },
    ),
  remove: ({ remote, id }: ServerRef, file: string) =>
    request(remote, 'DELETE /v1/servers/{server}/content/{file}', {
      server: id,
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
