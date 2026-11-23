/** The `plugin.*` channels. */
import { call } from './core/ipc';
import type {
  Choice,
  EntryScope,
  Inspection,
  InstalledGrant,
  PluginIcon,
  PluginInfo,
  PluginReleaseParams,
  RepositoryInfo,
} from './types';

export function list(): Promise<PluginInfo[]> {
  return call('plugin.list');
}

export function grant(id: string): Promise<InstalledGrant> {
  return call('plugin.grant', { id });
}

export function icon(id: string): Promise<PluginIcon> {
  return call('plugin.icon', { id });
}

export function setPermission(
  id: string,
  permission: string,
  granted: boolean,
): Promise<PluginInfo> {
  return call('plugin.permission', { id, permission, granted });
}

export function setEntries(
  id: string,
  entries: EntryScope,
): Promise<PluginInfo> {
  return call('plugin.entries', { id, entries });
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

export function inspectRelease(
  release: PluginReleaseParams,
): Promise<Inspection> {
  return call('plugin.release.inspect', release);
}

export function installRelease(
  release: PluginReleaseParams,
  approvalDigest: string,
  choice: Choice,
): Promise<PluginInfo> {
  return call('plugin.release.install', { release, approvalDigest, choice });
}

export function inspectDirectory(path: string): Promise<Inspection> {
  return call('plugin.inspect', { path });
}

export function installDirectory(
  path: string,
  approvalDigest: string,
  choice: Choice,
): Promise<PluginInfo> {
  return call('plugin.install', { path, approvalDigest, choice });
}
