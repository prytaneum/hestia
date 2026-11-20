import type { EntryKind, PluginInfo } from '@/api';

export type Owner = 'servers' | 'instances' | 'content';

/**
 * The plugin each piece of the shell needs enabled: a navigation item or route
 * by its path, a slot by its name. The one table navigation, routes and slots
 * read, so a feature is hidden everywhere or nowhere.
 */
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

/** The owners among `owners` that are not enabled; none while the list is unknown. */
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

/** The first disabled owner of the route a path belongs to. */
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

/** The entry kinds whose plugin is off; the library shows each as one row. */
export function disabledKinds(
  plugins: readonly Listed[] | undefined,
): EntryKind[] {
  const owners = disabledOwners(['servers', 'instances'], plugins);
  return owners.map((owner) => (owner === 'servers' ? 'server' : 'instance'));
}
