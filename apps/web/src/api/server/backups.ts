import { client, type Unlisten } from '../core/transport';
import { request, type Sourced } from '../daemon';
import type { ServerChangedEvent } from '../generated/daemon';
import type { ServerRef } from './server';

export type { Backup, Backups } from '../generated/daemon';

export type ServerBackupsEvent = Sourced<ServerChangedEvent>;

const BACKUPS_EVENT = 'server:backups';

export const serverBackupApi = {
  list: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/backups', { server: id }),
  orphaned: (remote: string) => request(remote, 'GET /v1/backups', {}),
  create: ({ remote, id }: ServerRef) =>
    request(remote, 'POST /v1/servers/{server}/backups', { server: id }),
  restore: (remote: string, backup: string) =>
    request(remote, 'POST /v1/backups/{backup}/restore', { backup }),
  createServer: (remote: string, backup: string, name: string) =>
    request(remote, 'POST /v1/backups/{backup}/server', { backup }, { name }),
  remove: (remote: string, backup: string) =>
    request(remote, 'DELETE /v1/backups/{backup}', { backup }),
  download: (remote: string, backup: string, target: string) =>
    client.call<void>('server', 'download_server_backup', {
      remote,
      backup,
      target,
    }),
  onChanged: (
    handler: (event: ServerBackupsEvent) => void,
  ): Promise<Unlisten> =>
    client.listen<ServerBackupsEvent>(BACKUPS_EVENT, handler),
};
