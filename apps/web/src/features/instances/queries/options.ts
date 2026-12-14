import { queryOptions } from '@tanstack/react-query';

import { type InstanceStatus, instanceApi } from '@/api/instance';
import { byId } from '@/lib/by-id';

import type { Statuses } from '../model/status';

const instanceKey = ['instances'] as const;
const VERSIONS_STALE_MS = 10 * 60_000;

export const listQuery = queryOptions({
  queryKey: [...instanceKey, 'list'],
  queryFn: instanceApi.list,
});

export const detailQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'detail', id],
    queryFn: () => instanceApi.get(id),
    retry: false,
  });

export const gameVersionsQuery = queryOptions({
  queryKey: [...instanceKey, 'game-versions'],
  queryFn: instanceApi.gameVersions,
  staleTime: VERSIONS_STALE_MS,
});

export const loadersQuery = queryOptions({
  queryKey: [...instanceKey, 'loaders'],
  queryFn: instanceApi.loaders,
  staleTime: Number.POSITIVE_INFINITY,
});

export const statusesQuery = queryOptions({
  queryKey: [...instanceKey, 'statuses'],
  queryFn: async (): Promise<Statuses> =>
    byId<InstanceStatus>(await instanceApi.status()),
  staleTime: 0,
});

export const logsQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'logs', id],
    queryFn: () => instanceApi.logs(id),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const usageQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'usage', id],
    queryFn: () => instanceApi.usage(id),
    staleTime: Number.POSITIVE_INFINITY,
  });
