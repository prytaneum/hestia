import type { EntryKind, PluginInfo } from '@/api';

export type Owner = 'servers' | 'instances' | 'content';

export const OWNERS: Record<string, readonly Owner[]> = {
  '/browse': ['content'],
  '/instances': ['instances'],
  '/servers': ['servers'],
  '/screenshots': ['instances'],
  'settings.content': ['content'],
  'settings.instances': ['instances'],
  'entry.content': ['content'],
  'entry.modpack': ['content'],
};

type Listed = Pick<PluginInfo, 'id' | 'state'>;

export function disabledOwners(
  owners: readonly Owner[],
  plugins: readonly Listed[] | undefined,
): Owner[] {
  if (!plugins) return [];
  return owners.filter(
    (owner) => plugins.find((p) => p.id === owner)?.state !== 'enabled',
  );
}

export function isShown(
  key: string,
  plugins: readonly Listed[] | undefined,
): boolean {
  return disabledOwners(OWNERS[key] ?? [], plugins).length === 0;
}

export function blockedBy(
  pathname: string,
  plugins: readonly Listed[] | undefined,
): Owner | undefined {
  const route = Object.keys(OWNERS).find(
    (key) =>
      key.startsWith('/') &&
      (pathname === key || pathname.startsWith(`${key}/`)),
  );
  return route ? disabledOwners(OWNERS[route], plugins)[0] : undefined;
}

export function disabledKinds(
  plugins: readonly Listed[] | undefined,
): EntryKind[] {
  const owners = disabledOwners(['servers', 'instances'], plugins);
  return owners.map((owner) => (owner === 'servers' ? 'server' : 'instance'));
}
