import { call } from './core/ipc';
import type { CacheInfoResult, CacheUsage } from './types/daemon';

export function info(): Promise<CacheInfoResult> {
  return call('cache.info');
}

export function clear(): Promise<CacheUsage> {
  return call('cache.clear');
}
