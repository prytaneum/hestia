import type { Server } from '@/api/server';
import { m } from '@/paraglide/messages.js';

export const SERVER_SORTS = ['created', 'name'] as const;

export type ServerSort = (typeof SERVER_SORTS)[number];

export const DEFAULT_SERVER_SORT: ServerSort = 'created';

export const sortLabel: Record<ServerSort, () => string> = {
  created: m['app.servers.sort.created'],
  name: m['app.servers.sort.name'],
};

const byName = (a: Server, b: Server) => a.name.localeCompare(b.name);

const compare: Record<ServerSort, (a: Server, b: Server) => number> = {
  created: (a, b) =>
    Date.parse(b.createdAt) - Date.parse(a.createdAt) || byName(a, b),
  name: byName,
};

export function sortServers(list: Server[], sort: ServerSort): Server[] {
  return [...list].sort(compare[sort]);
}
