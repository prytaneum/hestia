import { queryOptions } from '@tanstack/react-query';

import {
  type InstanceStatus,
  instanceApi,
  type LoaderKind,
  packApi,
  type SyncKind,
  sessionApi,
  syncApi,
  transferApi,
} from '@/api/instance';
import { byId } from '@/lib/by-id';

import type { Statuses } from '../model/status';

const instanceKey = ['instances'] as const;
const VERSIONS_STALE_MS = 10 * 60_000;
const RECENT_LIMIT = 5;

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

export const recentKey = [...instanceKey, 'recent'] as const;

export const recentQuery = (id?: string) =>
  queryOptions({
    queryKey: [...recentKey, id ?? null],
    queryFn: () => sessionApi.recentPlays(RECENT_LIMIT, id),
    staleTime: 0,
  });

export const latestPlaysQuery = (limit: number) =>
  queryOptions({
    queryKey: [...recentKey, 'latest', limit],
    queryFn: () => sessionApi.recentPlays(limit, undefined, true),
    staleTime: 0,
  });

export const iconImageQuery = (id: string, key: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'icon', id, key],
    queryFn: () => instanceApi.iconImage(id),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const gameVersionsQuery = (loader: LoaderKind) =>
  queryOptions({
    queryKey: [...instanceKey, 'game-versions', loader],
    queryFn: () => instanceApi.gameVersions(loader),
    staleTime: VERSIONS_STALE_MS,
  });

export const loaderVersionsQuery = (loader: LoaderKind, game: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'loader-versions', loader, game],
    queryFn: () => instanceApi.loaderVersions(loader, game),
    staleTime: VERSIONS_STALE_MS,
  });

export const loadersQuery = queryOptions({
  queryKey: [...instanceKey, 'loaders'],
  queryFn: instanceApi.loaders,
  staleTime: Number.POSITIVE_INFINITY,
});

export const importSourcesQuery = queryOptions({
  queryKey: [...instanceKey, 'import', 'sources'],
  queryFn: transferApi.importSources,
  staleTime: 0,
});

export const importCandidatesQuery = (source: string, root: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'import', 'candidates', source, root],
    queryFn: () => transferApi.importCandidates(source, root),
    staleTime: 0,
    retry: false,
  });

export const exportFormatsQuery = queryOptions({
  queryKey: [...instanceKey, 'export', 'formats'],
  queryFn: transferApi.exportFormats,
  staleTime: Number.POSITIVE_INFINITY,
});

export const exportTreeQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'export', 'tree', id],
    queryFn: () => transferApi.exportTree(id),
    staleTime: 0,
    gcTime: 0,
  });

export const statusesQuery = queryOptions({
  queryKey: [...instanceKey, 'statuses'],
  queryFn: async (): Promise<Statuses> =>
    byId<InstanceStatus>(await sessionApi.status()),
  staleTime: 0,
});

export const logsQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'logs', id],
    queryFn: () => sessionApi.logs(id),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const usageQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'usage', id],
    queryFn: () => sessionApi.usage(id),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const quickPlaySupportQuery = (id: string, gameVersion: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'quick-play', id, gameVersion],
    queryFn: () => sessionApi.quickPlaySupport(id),
    staleTime: Number.POSITIVE_INFINITY,
  });

export const packQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'pack', id],
    queryFn: () => packApi.get(id),
  });

export const packUpdateQuery = (id: string) =>
  queryOptions({
    queryKey: [...instanceKey, 'pack-update', id],
    queryFn: () => packApi.available(id),
    staleTime: VERSIONS_STALE_MS,
  });

export const syncKey = [...instanceKey, 'sync'] as const;

export const syncStatusQuery = queryOptions({
  queryKey: [...syncKey, 'status'],
  queryFn: syncApi.status,
});

export const syncSourcesQuery = (kind: SyncKind) =>
  queryOptions({
    queryKey: [...syncKey, 'sources', kind],
    queryFn: () => syncApi.sources(kind),
    staleTime: 0,
  });

export const instanceSyncQuery = (id: string) =>
  queryOptions({
    queryKey: [...syncKey, 'instance', id],
    queryFn: () => syncApi.instance(id),
  });

export const sharedOptionsQuery = queryOptions({
  queryKey: [...syncKey, 'options'],
  queryFn: syncApi.options,
});
