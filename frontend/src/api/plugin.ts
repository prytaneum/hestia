/** The `plugin.*` channels. */
import { call } from './core/ipc';
import type { PluginInfo } from './types';

/** Every plugin and its state. */
export function list(): Promise<PluginInfo[]> {
  return call('plugin.list');
}

/** Turns a plugin on, with everything it requires. */
export function enable(id: string): Promise<PluginInfo> {
  return call('plugin.enable', { id });
}

/** Answers the question `request` that `plugin` asked (`plugin.question`). */
export async function answer(
  request: string,
  plugin: string,
  accepted: boolean,
): Promise<void> {
  await call('plugin.answer', { request, plugin, accepted });
}
