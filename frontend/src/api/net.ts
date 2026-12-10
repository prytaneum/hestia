import { call } from './core/ipc';
import type { NetworkStatus } from './types/daemon';

export function status(): Promise<NetworkStatus> {
  return call('net.status');
}
