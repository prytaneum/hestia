import {
  infiniteQueryOptions,
  queryOptions,
  skipToken,
} from '@tanstack/react-query';

import {
  type ContentKind,
  type ContentTarget,
  catalogOf,
  contentApi,
  type Folder,
  type Planned,
  type Project,
  type ProviderId,
  type SearchQuery,
  worldsApi,
} from '@/api/content';
import { allItems, nextPage } from '@/api/core/pagination';
import type { ById } from '@/lib/by-id';

import type { ContentStore } from '../model/host';
import { folderKey } from '../model/kinds';

const contentKey = ['content'] as const;
const PAGE_SIZE = 20;
const REMOTE_STALE_MS = 5 * 60_000;
const UPDATES_STALE_MS = 10 * 60_000;
const CATALOG_STALE_MS = 60 * 60_000;

export const hostKey = (hostId: string) =>
  [...contentKey, 'host', hostId] as const;

export interface Transfer {
  done: number;
  total: number;
}

export const installRootKey = [...contentKey, 'install'] as const;

export const installKey = (hostId: string) =>
  [...installRootKey, hostId] as const;

export const importKey = (hostId: string) =>
  [...contentKey, 'import', hostId] as const;

export const updateAllRootKey = [...contentKey, 'update-all'] as const;

export const updateAllKey = (hostId: string) =>
  [...updateAllRootKey, hostId] as const;

export const UPDATE_ALL = 'update-all';

export const transferId = (hostId: string, projectId: string) =>
  `${hostId}:${projectId}`;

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

export const providersKey = [...contentKey, 'providers'] as const;

export const providersQuery = (catalog: string | null) =>
  queryOptions({
    queryKey: [...providersKey, catalog],
    queryFn: catalogOf(catalog).providers,
  });

export const searchKey = [...contentKey, 'search'] as const;

export const searchQuery = (
  catalog: string | null,
  query: Omit<SearchQuery, 'page'>,
) =>
  infiniteQueryOptions({
    queryKey: [...searchKey, catalog, query],
    queryFn: ({ pageParam }) =>
      catalogOf(catalog).search({
        ...query,
        page: { page: pageParam, pageSize: PAGE_SIZE },
      }),
    initialPageParam: 1,
    getNextPageParam: nextPage,
    select: (data) => ({ items: allItems(data), pages: data.pages.length }),
    staleTime: REMOTE_STALE_MS,
  });

export const categoriesQuery = (
  catalog: string | null,
  provider: ProviderId,
  kind: ContentKind,
) =>
  queryOptions({
    queryKey: [...contentKey, 'categories', catalog, provider, kind],
    queryFn: () => catalogOf(catalog).categories(provider, kind),
    staleTime: CATALOG_STALE_MS,
  });

export const detailsQuery = (
  catalog: string | null,
  provider: ProviderId,
  projectId: string,
) =>
  queryOptions({
    queryKey: [...contentKey, 'details', catalog, provider, projectId],
    queryFn: () => catalogOf(catalog).details(provider, projectId),
    staleTime: REMOTE_STALE_MS,
  });

export const versionsQuery = (
  catalog: string | null,
  project: Pick<Project, 'provider' | 'id' | 'kind'>,
  target: ContentTarget,
) =>
  queryOptions({
    queryKey: [
      ...contentKey,
      'versions',
      catalog,
      project.provider,
      project.id,
      project.kind,
      target,
    ],
    queryFn: () =>
      catalogOf(catalog).versions(
        project.provider,
        project.id,
        project.kind,
        target,
      ),
    staleTime: REMOTE_STALE_MS,
  });

export const kindsQuery = (instanceId: string) =>
  queryOptions({
    queryKey: [...hostKey(instanceId), 'kinds'],
    queryFn: () => contentApi.kinds(instanceId),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const filesQuery = (store: ContentStore, folder: Folder) =>
  queryOptions({
    queryKey: [...hostKey(store.id), 'files', ...folderKey(folder)],
    queryFn: () => store.list(folder),
  });

export const updatesQuery = (store: ContentStore, folder: Folder) =>
  queryOptions({
    queryKey: [...hostKey(store.id), 'updates', ...folderKey(folder)],
    queryFn: () => store.updates(folder),
    staleTime: UPDATES_STALE_MS,
  });

export const savedWorldsQuery = (store: ContentStore) =>
  queryOptions({
    queryKey: [...hostKey(store.id), 'saved-worlds'],
    queryFn: store.worlds ? store.worlds.list : skipToken,
  });

export const worldsQuery = (instanceId: string) =>
  queryOptions({
    queryKey: [...hostKey(instanceId), 'worlds'],
    queryFn: () => worldsApi.list(instanceId),
  });
