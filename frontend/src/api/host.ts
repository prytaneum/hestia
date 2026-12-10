import { call } from './core/ipc';
import type { HostInfoResult } from './types/daemon';

export function info(): Promise<HostInfoResult> {
  return call('host.info');
}
