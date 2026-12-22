import type { AppError } from './core/error';
import { client, type Unlisten } from './core/transport';

export interface DaemonVersion {
  version: string;
}

export type LocalDaemonStatus =
  | { state: 'not_installed' }
  | { state: 'stopped' }
  | { state: 'running'; version: DaemonVersion };

export type RemoteLink =
  | { state: 'connecting' }
  | { state: 'connected'; version: DaemonVersion }
  | { state: 'unreachable'; error: AppError };

export type Remote = {
  name: string;
  local: boolean;
  endpoint: string;
} & RemoteLink;

export interface NewRemote {
  name: string;
  address: string;
  token: string;
}

const REMOTE_EVENT = 'daemon:remote';

export const daemonApi = {
  status: () => client.call<LocalDaemonStatus>('daemon', 'daemon_status'),
  start: () => client.call<LocalDaemonStatus>('daemon', 'start_daemon'),
  autostart: () => client.call<boolean>('daemon', 'daemon_autostart'),
  setAutostart: (on: boolean) =>
    client.call<void>('daemon', 'set_daemon_autostart', { on }),
  remotes: () => client.call<Remote[]>('daemon', 'remotes'),
  connect: ({ name, address, token }: NewRemote) =>
    client.call<void>('daemon', 'connect_remote', { name, address, token }),
  disconnect: (name: string) =>
    client.call<void>('daemon', 'disconnect_remote', { name }),
  retry: (name: string) =>
    client.call<void>('daemon', 'retry_remote', { name }),
  onRemote: (handler: (remote: Remote) => void): Promise<Unlisten> =>
    client.listen<Remote>(REMOTE_EVENT, handler),
};
