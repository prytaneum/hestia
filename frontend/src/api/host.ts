import { call } from './core/ipc';
import type { HostInfoResult } from './types/host';

export function info(): Promise<HostInfoResult> {
  return call('host.info');
}
