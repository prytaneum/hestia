import type { Paginated } from '../core/pagination';
import { client, type Unlisten } from '../core/transport';
import { request, type Sourced } from '../daemon';
import type {
  CreateFromPackFile,
  IconDesign,
  ImportServer,
  InspectedServer,
  NewPackServer,
  NewServer,
  ServerCopy,
  ServerUpdate,
  StatusEvent,
  Server as WireServer,
} from '../generated/daemon';

export type {
  CreateFromPackFile,
  DiskUsage,
  FoundServer,
  IconDesign,
  ImportServer,
  InspectedServer,
  JavaVersions,
  NewPackServer,
  NewServer,
  Property,
  ServerCopy,
  ServerDiskUsage,
  ServerStatus,
  ServerUpdate,
  Software,
  SoftwareVersion,
} from '../generated/daemon';

export type Server = Sourced<WireServer>;

export type ServerRef = Pick<Server, 'remote' | 'id'>;

export type ServerIcon = NonNullable<Server['icon']>;

export type Ports = Server['ports'];

export type ServerStatusEvent = Sourced<StatusEvent>;

type ServerAction = 'install' | 'start' | 'stop' | 'restart' | 'kill';

const STATUS_EVENT = 'server:status';
const PAGE_SIZE = 100;

const at =
  (remote: string) =>
  (server: WireServer): Server => ({ ...server, remote });

const act =
  (action: ServerAction) =>
  ({ remote, id }: ServerRef) =>
    request(remote, `POST /v1/servers/{server}/${action}`, {
      server: id,
    }).then(at(remote));

async function list(remote: string): Promise<Server[]> {
  const servers: WireServer[] = [];
  let found: Paginated<WireServer>;
  let page = 0;
  do {
    page += 1;
    found = await request(remote, 'GET /v1/servers', {
      page,
      pageSize: PAGE_SIZE,
    });
    servers.push(...found.data);
  } while (page < found.pagination.totalPages);
  return servers.map(at(remote));
}

export const serverApi = {
  software: (remote: string) => request(remote, 'GET /v1/server-software', {}),
  softwareGameVersions: (remote: string, software: string) =>
    request(remote, 'GET /v1/server-software/{software}/game-versions', {
      software,
    }),
  softwareVersions: (remote: string, software: string, gameVersion: string) =>
    request(remote, 'GET /v1/server-software/{software}/versions', {
      software,
      gameVersion,
    }),
  softwareUpdate: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/software/update', { server: id }),
  list,
  create: (remote: string, server: NewServer) =>
    request(remote, 'POST /v1/servers', {}, server).then(at(remote)),
  createFromPack: (remote: string, server: NewPackServer) =>
    request(remote, 'POST /v1/packs/server', {}, server).then(at(remote)),
  createFromPackFile: (
    remote: string,
    path: string,
    server: CreateFromPackFile,
  ) =>
    client
      .call<WireServer>('server', 'create_server_from_pack', {
        remote,
        path,
        server,
      })
      .then(at(remote)),
  inspect: (remote: string, path: string) =>
    client.call<InspectedServer>('server', 'inspect_server', { remote, path }),
  import: (remote: string, path: string, server: ImportServer) =>
    client
      .call<WireServer>('server', 'import_server', { remote, path, server })
      .then(at(remote)),
  duplicate: ({ remote, id }: ServerRef, copy: ServerCopy) =>
    request(
      remote,
      'POST /v1/servers/{server}/duplicate',
      { server: id },
      copy,
    ).then(at(remote)),
  update: ({ remote, id }: ServerRef, update: ServerUpdate) =>
    request(remote, 'PATCH /v1/servers/{server}', { server: id }, update).then(
      at(remote),
    ),
  remove: ({ remote, id }: ServerRef, backups: boolean) =>
    request(remote, 'DELETE /v1/servers/{server}', { server: id, backups }),
  install: act('install'),
  start: act('start'),
  stop: act('stop'),
  restart: act('restart'),
  kill: act('kill'),
  properties: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/properties', { server: id }),
  setProperties: (
    { remote, id }: ServerRef,
    changes: Record<string, string | null>,
  ) =>
    request(
      remote,
      'PATCH /v1/servers/{server}/properties',
      { server: id },
      changes,
    ),
  icon: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/icon', { server: id }),
  setIcon: (
    { remote, id }: ServerRef,
    image: string,
    design: IconDesign | null,
  ) =>
    client
      .call<WireServer>('server', 'set_server_icon', {
        remote,
        server: id,
        image,
        design,
      })
      .then(at(remote)),
  removeIcon: ({ remote, id }: ServerRef) =>
    request(remote, 'DELETE /v1/servers/{server}/icon', { server: id }).then(
      at(remote),
    ),
  javaVersions: ({ remote, id }: ServerRef) =>
    request(remote, 'GET /v1/servers/{server}/java', { server: id }),
  diskUsage: (remote: string) => request(remote, 'GET /v1/disk-usage', {}),
  openFolder: ({ id }: ServerRef) =>
    client.call<void>('server', 'open_server_folder', { server: id }),
  onStatus: (handler: (event: ServerStatusEvent) => void): Promise<Unlisten> =>
    client.listen<ServerStatusEvent>(STATUS_EVENT, handler),
};
