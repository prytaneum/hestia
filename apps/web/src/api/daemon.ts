import { client } from './core/transport';

export interface DaemonVersion {
  version: string;
}

export type LocalDaemonStatus =
  | { state: 'not_installed' }
  | { state: 'stopped' }
  | { state: 'running'; version: DaemonVersion };

export const daemonApi = {
  status: () => client.call<LocalDaemonStatus>('daemon', 'daemon_status'),
  start: () => client.call<LocalDaemonStatus>('daemon', 'start_daemon'),
  autostart: () => client.call<boolean>('daemon', 'daemon_autostart'),
  setAutostart: (on: boolean) =>
    client.call<void>('daemon', 'set_daemon_autostart', { on }),
};
