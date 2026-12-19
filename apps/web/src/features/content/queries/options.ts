import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query';

import {
  type ContentKind,
  contentApi,
  type Folder,
  type ProviderId,
  type SearchQuery,
  type Target,
} from '@/api/content';

import { folderKey } from '../model/kinds';

const contentKey = ['content'] as const;
const PAGE_SIZE = 20;
const REMOTE_STALE_MS = 5 * 60_000;
const UPDATES_STALE_MS = 10 * 60_000;
const CATALOG_STALE_MS = 60 * 60_000;

export const instanceKey = (instanceId: string) =>
  [...contentKey, 'instance', instanceId] as const;

export const providersQuery = queryOptions({
  queryKey: [...contentKey, 'providers'],
  queryFn: contentApi.providers,
  staleTime: Number.POSITIVE_INFINITY,
});

export const keyQuery = queryOptions({
  queryKey: [...contentKey, 'curseforge-key'],
  queryFn: contentApi.curseforgeKey,
  staleTime: Number.POSITIVE_INFINITY,
});

export const searchKey = [...contentKey, 'search'] as const;

export const searchQuery = (query: Omit<SearchQuery, 'page'>) =>
  infiniteQueryOptions({
    queryKey: [...searchKey, query],
    queryFn: ({ pageParam }) =>
      contentApi.search({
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
    queryFn: () => contentApi.categories(provider, kind),
    staleTime: CATALOG_STALE_MS,
  });

export const detailsQuery = (provider: ProviderId, projectId: string) =>
  queryOptions({
    queryKey: [...contentKey, 'details', provider, projectId],
    queryFn: () => contentApi.details(provider, projectId),
    staleTime: REMOTE_STALE_MS,
  });

export const versionsQuery = (
  provider: ProviderId,
  projectId: string,
  kind: ContentKind,
  target: Target,
) =>
  queryOptions({
    queryKey: [...contentKey, 'versions', provider, projectId, kind, target],
    queryFn: () => contentApi.versions(provider, projectId, kind, target),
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
    queryFn: () => contentApi.worlds(instanceId),
  });
