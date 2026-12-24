import type { InstallRequest } from '../content';
import { client } from '../core/transport';
import { request } from '../daemon';
import type { PackInfo, Server } from '../generated/daemon';
import type { ServerRef } from './server';

export type { Pack, PackInfo, PackLink, PackUpdate } from '../generated/daemon';

export const serverPackApi = {
  get: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/pack', { server: id }),
  available: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/pack/update', { server: id }),
  install: ({ remote, id }: ServerRef, pack: InstallRequest, clean: boolean) =>
    request(
      remote,
      'POST /v1/servers/{server}/pack',
      { server: id, clean },
      pack,
    ),
  unlink: ({ remote, id }: ServerRef) =>
    request(remote, 'DELETE /v1/servers/{server}/pack', { server: id }),
  inspect: (path: string) =>
    client.call<PackInfo>('server', 'inspect_server_pack', { path }),
  import: ({ remote, id }: ServerRef, path: string, clean: boolean) =>
    client.call<Server>('server', 'import_server_pack', {
      remote,
      server: id,
      path,
      clean,
    }),
};
