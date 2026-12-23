import { client, type Unlisten } from './core/transport';
import type {
  DaemonBinary,
  LocalDaemonStatus,
  Remote,
  Routes,
} from './generated/daemon';

export type {
  DaemonBinary,
  LocalDaemonStatus,
  Remote,
  RemoteLink,
  Sourced,
} from './generated/daemon';

export interface NewRemote {
  name: string;
  address: string;
  token: string;
}

type Body<R extends keyof Routes> = Routes[R]['body'] extends null
  ? []
  : [body: Routes[R]['body']];

const REMOTE_EVENT = 'daemon:remote';

export const request = <R extends keyof Routes>(
  remote: string,
  route: R,
  params: Routes[R]['params'],
  ...[body]: Body<R>
) =>
  client.call<Routes[R]['response']>('daemon', 'request', {
    remote,
    route,
    params,
    body: body ?? null,
  });

export const daemonApi = {
  status: () => client.call<LocalDaemonStatus>('daemon', 'daemon_status'),
  start: () => client.call<LocalDaemonStatus>('daemon', 'start_daemon'),
  restart: () => client.call<LocalDaemonStatus>('daemon', 'restart_daemon'),
  binary: () => client.call<DaemonBinary | null>('daemon', 'daemon_binary'),
  setBinary: (path: string | null) =>
    client.call<DaemonBinary | null>('daemon', 'set_daemon_binary', { path }),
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
