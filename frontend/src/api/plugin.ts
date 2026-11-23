/** The `plugin.*` channels. */
import { call } from './core/ipc';
import type { PluginInfo, RepositoryInfo } from './types';

export function list(): Promise<PluginInfo[]> {
  return call('plugin.list');
}

export function enable(id: string): Promise<PluginInfo> {
  return call('plugin.enable', { id });
}

export function disable(id: string, cascade: boolean): Promise<PluginInfo> {
  return call('plugin.disable', { id, cascade });
}

export async function remove(id: string): Promise<void> {
  await call('plugin.remove', { id });
}

export function repositories(): Promise<RepositoryInfo[]> {
  return call('plugin.repo.list');
}

export function addRepository(
  id: string,
  url: string,
  key: string,
): Promise<RepositoryInfo> {
  return call('plugin.repo.add', { id, url, key });
}

export async function removeRepository(id: string): Promise<void> {
  await call('plugin.repo.remove', { id });
}

export async function answer(
  request: string,
  plugin: string,
  accepted: boolean,
): Promise<void> {
  await call('plugin.answer', { request, plugin, accepted });
}
