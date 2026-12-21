import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query';

import {
  type ContentKind,
  type ContentTarget,
  catalogApi,
  contentApi,
  type Folder,
  type Planned,
  type ProviderId,
  type SearchQuery,
  worldsApi,
} from '@/api/content';
import type { ById } from '@/lib/by-id';

import { folderKey } from '../model/kinds';

const contentKey = ['content'] as const;
const PAGE_SIZE = 20;
const REMOTE_STALE_MS = 5 * 60_000;
const UPDATES_STALE_MS = 10 * 60_000;
const CATALOG_STALE_MS = 60 * 60_000;

export const instanceKey = (instanceId: string) =>
  [...contentKey, 'instance', instanceId] as const;

export interface Transfer {
  done: number;
  total: number;
}

export const installRootKey = [...contentKey, 'install'] as const;

export const installKey = (instanceId: string) =>
  [...installRootKey, instanceId] as const;

export const importKey = (instanceId: string) =>
  [...contentKey, 'import', instanceId] as const;

export const updateAllRootKey = [...contentKey, 'update-all'] as const;

export const updateAllKey = (instanceId: string) =>
  [...updateAllRootKey, instanceId] as const;

export const UPDATE_ALL = 'update-all';

export const transferId = (instanceId: string, projectId: string) =>
  `${instanceId}:${projectId}`;

export const transfersQuery = queryOptions({
  queryKey: [...contentKey, 'transfers'],
  queryFn: (): ById<Transfer> => ({}),
  staleTime: Number.POSITIVE_INFINITY,
});

export const plansQuery = queryOptions({
  queryKey: [...contentKey, 'plans'],
  queryFn: (): ById<Planned[]> => ({}),
  staleTime: Number.POSITIVE_INFINITY,
});

export const providersQuery = queryOptions({
  queryKey: [...contentKey, 'providers'],
  queryFn: catalogApi.providers,
  staleTime: Number.POSITIVE_INFINITY,
});

export const keyQuery = queryOptions({
  queryKey: [...contentKey, 'curseforge-key'],
  queryFn: catalogApi.curseforgeKey,
  staleTime: Number.POSITIVE_INFINITY,
});

export const searchKey = [...contentKey, 'search'] as const;

export const searchQuery = (query: Omit<SearchQuery, 'page'>) =>
  infiniteQueryOptions({
    queryKey: [...searchKey, query],
    queryFn: ({ pageParam }) =>
      catalogApi.search({
        ...query,
        page: { offset: pageParam, limit: PAGE_SIZE },
      }),
    initialPageParam: 0,
    getNextPageParam: (last) => {
      const next = last.offset + last.limit;
      return last.limit > 0 && next < last.total ? next : undefined;
    },
    staleTime: REMOTE_STALE_MS,
  });

export const categoriesQuery = (provider: ProviderId, kind: ContentKind) =>
  queryOptions({
    queryKey: [...contentKey, 'categories', provider, kind],
    queryFn: () => catalogApi.categories(provider, kind),
    staleTime: CATALOG_STALE_MS,
  });

export const detailsQuery = (provider: ProviderId, projectId: string) =>
  queryOptions({
    queryKey: [...contentKey, 'details', provider, projectId],
    queryFn: () => catalogApi.details(provider, projectId),
    staleTime: REMOTE_STALE_MS,
  });

export const versionsQuery = (
  provider: ProviderId,
  projectId: string,
  kind: ContentKind,
  target: ContentTarget,
) =>
  queryOptions({
    queryKey: [...contentKey, 'versions', provider, projectId, kind, target],
    queryFn: () => catalogApi.versions(provider, projectId, kind, target),
    staleTime: REMOTE_STALE_MS,
  });

export const kindsQuery = (instanceId: string) =>
  queryOptions({
    queryKey: [...instanceKey(instanceId), 'kinds'],
    queryFn: () => contentApi.kinds(instanceId),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const filesQuery = (instanceId: string, folder: Folder) =>
  queryOptions({
    queryKey: [...instanceKey(instanceId), 'files', ...folderKey(folder)],
    queryFn: () => contentApi.list(instanceId, folder),
  });

export const updatesQuery = (instanceId: string, folder: Folder) =>
  queryOptions({
    queryKey: [...instanceKey(instanceId), 'updates', ...folderKey(folder)],
    queryFn: () => contentApi.updates(instanceId, folder),
    staleTime: UPDATES_STALE_MS,
  });

export const worldsQuery = (instanceId: string) =>
  queryOptions({
    queryKey: [...instanceKey(instanceId), 'worlds'],
    queryFn: () => worldsApi.list(instanceId),
  });
