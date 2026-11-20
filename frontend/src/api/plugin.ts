/** The `plugin.*` channels. */
import { call } from './core/ipc';
import type { PluginInfo } from './types';

export function list(): Promise<PluginInfo[]> {
  return call('plugin.list');
}

export function enable(id: string): Promise<PluginInfo> {
  return call('plugin.enable', { id });
}

export async function answer(
  request: string,
  plugin: string,
  accepted: boolean,
): Promise<void> {
  await call('plugin.answer', { request, plugin, accepted });
}
