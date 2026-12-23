import { client } from '../core/transport';
import { request } from '../daemon';
import type { ServerRef } from './server';

export type { World as ServerWorld } from '../generated/daemon';

export const serverWorldApi = {
  list: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/worlds', { server: id }),
  use: ({ remote, id }: ServerRef, world: string) =>
    request(remote, 'POST /v1/servers/{server}/worlds/{world}/use', {
      server: id,
      world,
    }),
  remove: ({ remote, id }: ServerRef, world: string) =>
    request(remote, 'DELETE /v1/servers/{server}/worlds/{world}', {
      server: id,
      world,
    }),
  download: ({ remote, id }: ServerRef, world: string, target: string) =>
    client.call<void>('server', 'download_server_world', {
      remote,
      server: id,
      world,
      target,
    }),
};
