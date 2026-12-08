import { getLocale } from '@/paraglide/runtime.js';
import { call, request } from './core/ipc';
import { type JobRun, runJob } from './core/jobs';
import type {
  Catalogue,
  Choice,
  ConsoleLevel,
  EntryScope,
  Inspection,
  InstalledGrant,
  PluginBadge,
  PluginIcon,
  PluginInfo,
  PluginReadme,
  PluginReleaseParams,
  PluginRunDone,
  PluginUiBundleResult,
  PluginUiFetchParams,
  PluginUiReply,
  PluginUiState,
  PluginUiStateParams,
  PluginUpdatesResult,
  RepositoryInfo,
  RepositoryPreview,
  UpdateInspection,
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

export function readme(id: string): Promise<PluginReadme> {
  return call('plugin.readme', { id });
}

export function badges(): Promise<PluginBadge[]> {
  return call('plugin.badges');
}

export function uiState(id: string): Promise<PluginUiState> {
  return call('plugin.ui.state', { id });
}

export function setUiState(
  id: string,
  change: Omit<PluginUiStateParams, 'id'>,
): Promise<PluginUiState> {
  return call('plugin.ui.set-state', { id, ...change });
}

export function uiBundle(
  plugin: string,
  locale: string,
): Promise<PluginUiBundleResult> {
  return call('plugin.ui.bundle', { plugin, locale });
}

export function uiPackages(): Promise<Record<string, string>> {
  return call('plugin.ui.packages').then(({ packages }) => packages ?? {});
}

export function uiCall(
  plugin: string,
  interfaceName: string,
  name: string,
  args: unknown[],
  timeoutMs?: number,
): Promise<PluginUiReply> {
  return request(
    'plugin.ui.call',
    { plugin, interface: interfaceName, function: name, args },
    timeoutMs,
  );
}

export function uiSubscribe(
  plugin: string,
  interfaceName: string,
): Promise<PluginUiReply> {
  return call('plugin.ui.subscribe', { plugin, interface: interfaceName });
}

export function uiUnsubscribe(id: string): Promise<unknown> {
  return call('plugin.ui.unsubscribe', { id });
}

export function uiFetch(params: PluginUiFetchParams): Promise<PluginUiReply> {
  return call('plugin.ui.fetch', params);
}

export function uiConsole(
  plugin: string,
  level: ConsoleLevel,
  text: string,
): Promise<unknown> {
  return call('plugin.ui.console', { plugin, level, text });
}

export function uiRequest(
  plugin: string,
  entry: string | null,
  name: string,
  args: string,
): Promise<PluginUiReply> {
  return call('plugin.ui.request', {
    plugin,
    name,
    args,
    locale: getLocale(),
    ...(entry === null ? {} : { entry }),
  });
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

export async function setSecret(
  id: string,
  key: string,
  value: string,
): Promise<void> {
  await call('plugin.secret.set', { id, key, value });
}

export function run(
  plugin: string,
  command: string,
  args: string,
  job: JobRun,
): Promise<PluginRunDone> {
  return runJob(
    'plugin.run',
    { plugin, command, args, locale: getLocale() },
    job,
  );
}

export function repositories(): Promise<RepositoryInfo[]> {
  return call('plugin.repo.list');
}

export function browse(): Promise<Catalogue> {
  return call('plugin.repo.browse');
}

export function inspectRepository(link: string): Promise<RepositoryPreview> {
  return call('plugin.repo.inspect', { link });
}

export function addRepository(
  link: string,
  signer: string,
): Promise<RepositoryInfo> {
  return call('plugin.repo.add', { link, signer });
}

export function listingReadme(
  repository: string,
  id: string,
): Promise<PluginReadme> {
  return call('plugin.listing.readme', { repository, id });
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

export function checkUpdates(): Promise<PluginUpdatesResult> {
  return call('plugin.updates');
}

export function inspectUpdate(id: string): Promise<UpdateInspection> {
  return call('plugin.update.inspect', { id });
}

export function applyUpdate(
  id: string,
  approvalDigest: string,
  entries?: EntryScope,
): Promise<PluginInfo> {
  return call('plugin.update', {
    id,
    approvalDigest,
    ...(entries && { entries }),
  });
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
