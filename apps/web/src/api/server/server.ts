import type { ContentKind } from '../content';
import type { AppError } from '../core/error';
import { client, type Unlisten } from '../core/transport';
import type { GameVersion } from '../instance';

export type ServerStatus =
  | { state: 'stopped' }
  | { state: 'resolving' }
  | { state: 'java'; done: number; total: number }
  | { state: 'downloading'; done: number; total: number }
  | { state: 'processing' }
  | { state: 'starting' }
  | { state: 'running' }
  | { state: 'stopping' }
  | { state: 'failed'; error: AppError };

export interface ServerRef {
  remote: string;
  id: string;
}

export type Ports = Record<string, number>;

export interface Server extends ServerRef {
  name: string;
  software: string;
  softwareVersion: string | null;
  gameVersion: string;
  ports: Ports;
  memoryMax: number;
  jvmArgs: string[];
  createdAt: string;
  status: ServerStatus;
}

export interface NewServer {
  name: string;
  software: string;
  softwareVersion?: string;
  gameVersion: string;
  ports?: Ports;
  memoryMax?: number;
  jvmArgs: string[];
  eula: boolean;
}

export interface ServerUpdate {
  name?: string;
  gameVersion?: string;
  softwareVersion?: string;
  ports?: Ports;
  memoryMax?: number;
  jvmArgs?: string[];
}

export interface Software {
  id: string;
  name: string;
  content: ContentKind[];
  loaders: string[];
}

export interface SoftwareVersion {
  id: string;
  stable: boolean;
}

export interface Property {
  key: string;
  value: string;
  managed: boolean;
}

export interface ServerDiskUsage {
  id: string;
  name: string;
  size: number;
}

export interface DiskUsage {
  servers: ServerDiskUsage[];
  gameFiles: number;
  java: number;
  cache: number;
}

export type ServerStatusEvent = ServerRef & ServerStatus;

type WireServer = Omit<Server, 'remote'>;

const STATUS_EVENT = 'server:status';

const at =
  (remote: string) =>
  (server: WireServer): Server => ({ ...server, remote });

const callServer = (
  command: string,
  { remote, id }: ServerRef,
  args?: Record<string, unknown>,
) =>
  client
    .call<WireServer>('server', command, { remote, server: id, ...args })
    .then(at(remote));

export const serverApi = {
  software: (remote: string) =>
    client.call<Software[]>('server', 'software', { remote }),
  softwareGameVersions: (remote: string, software: string) =>
    client.call<GameVersion[]>('server', 'software_game_versions', {
      remote,
      software,
    }),
  softwareVersions: (remote: string, software: string, gameVersion: string) =>
    client.call<SoftwareVersion[]>('server', 'software_versions', {
      remote,
      software,
      gameVersion,
    }),
  list: (remote: string) =>
    client
      .call<WireServer[]>('server', 'servers', { remote })
      .then((servers) => servers.map(at(remote))),
  create: (remote: string, server: NewServer) =>
    client
      .call<WireServer>('server', 'create_server', { remote, server })
      .then(at(remote)),
  update: (server: ServerRef, update: ServerUpdate) =>
    callServer('update_server_settings', server, { update }),
  remove: ({ remote, id }: ServerRef) =>
    client.call<void>('server', 'delete_server', { remote, server: id }),
  install: (server: ServerRef) => callServer('install_server', server),
  start: (server: ServerRef) => callServer('start_server', server),
  stop: (server: ServerRef) => callServer('stop_server', server),
  restart: (server: ServerRef) => callServer('restart_server', server),
  kill: (server: ServerRef) => callServer('kill_server', server),
  properties: ({ remote, id }: ServerRef) =>
    client.call<Property[]>('server', 'server_properties', {
      remote,
      server: id,
    }),
  setProperties: (
    { remote, id }: ServerRef,
    changes: Record<string, string | null>,
  ) =>
    client.call<Property[]>('server', 'set_server_properties', {
      remote,
      server: id,
      changes,
    }),
  diskUsage: (remote: string) =>
    client.call<DiskUsage>('server', 'disk_usage', { remote }),
  openFolder: ({ id }: ServerRef) =>
    client.call<void>('server', 'open_server_folder', { server: id }),
  onStatus: (handler: (event: ServerStatusEvent) => void): Promise<Unlisten> =>
    client.listen<ServerStatusEvent>(STATUS_EVENT, handler),
};
