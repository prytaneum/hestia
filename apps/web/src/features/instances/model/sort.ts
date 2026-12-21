import type { Instance } from '@/api/instance';
import { m } from '@/paraglide/messages.js';

export const INSTANCE_SORTS = ['played', 'name', 'created'] as const;

export type InstanceSort = (typeof INSTANCE_SORTS)[number];

export const DEFAULT_SORT: InstanceSort = 'played';

export const sortLabel: Record<InstanceSort, () => string> = {
  played: m['app.instances.sort.played'],
  name: m['app.instances.sort.name'],
  created: m['app.instances.sort.created'],
};

const byName = (a: Instance, b: Instance) => a.name.localeCompare(b.name);

const time = (value: string | null) => (value ? Date.parse(value) : 0);

const newest = (a: string | null, b: string | null) => time(b) - time(a);

const compare: Record<InstanceSort, (a: Instance, b: Instance) => number> = {
  played: (a, b) => newest(a.lastPlayedAt, b.lastPlayedAt) || byName(a, b),
  name: byName,
  created: (a, b) => newest(a.createdAt, b.createdAt) || byName(a, b),
};

export function sortInstances(list: Instance[], sort: InstanceSort) {
  return [...list].sort(compare[sort]);
}
