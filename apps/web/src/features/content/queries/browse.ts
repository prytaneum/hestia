import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useEffect, useMemo } from 'react';

import type {
  ContentFile,
  ContentKind,
  ContentTarget,
  Project,
  ProviderId,
  SearchQuery,
} from '@/api/content';

import type { ContentStore } from '../model/host';
import { useInstalled } from './files';
import { projectKey, usePendingInstalls } from './installs';
import {
  categoriesQuery,
  detailsQuery,
  searchQuery,
  versionsQuery,
} from './options';

const MAX_SKIPPED_PAGES = 10;

export function useSearch(
  catalog: string | null,
  query: Omit<SearchQuery, 'page'>,
  enabled: boolean,
  shown: (project: Project) => boolean,
) {
  const search = useInfiniteQuery({ ...searchQuery(catalog, query), enabled });
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = search;
  const projects = search.data?.items.filter(shown);
  const failed = search.isFetchNextPageError;
  const skipping =
    projects?.length === 0 &&
    hasNextPage &&
    !failed &&
    (search.data?.pages ?? 0) < MAX_SKIPPED_PAGES;

  const hiddenPages = skipping ? search.data : undefined;

  useEffect(() => {
    if (hiddenPages && !isFetchingNextPage) fetchNextPage();
  }, [hiddenPages, isFetchingNextPage, fetchNextPage]);

  return {
    isPending: search.isPending || skipping,
    error: search.error,
    data: failed && projects?.length === 0 ? undefined : projects,
    isLoadingMore: isFetchingNextPage,
    moreError: failed ? search.error : null,
    retryMore: () => fetchNextPage(),
    loadMore: () => {
      if (hasNextPage && !isFetchingNextPage && !failed) fetchNextPage();
    },
  };
}

export type InstallState = 'idle' | 'installing' | 'installed';

export function useInstallStates(
  store: ContentStore,
  kinds: readonly ContentKind[],
  world: string | undefined,
) {
  const files = useInstalled(
    store,
    kinds.map((kind) => ({ kind, world })),
  );
  const installed = useMemo(() => {
    const map = new Map<string, ContentFile>();
    for (const file of files.data ?? []) {
      if (file.source) {
        map.set(projectKey(file.source.provider, file.source.projectId), file);
      }
    }
    return map;
  }, [files.data]);
  const pending = usePendingInstalls(store.id);
  const keyOf = (project: Project) => projectKey(project.provider, project.id);

  return {
    installedVersion: (project: Project) =>
      installed.get(keyOf(project))?.source?.versionId,
    isInstalled: (project: Project) => installed.has(keyOf(project)),
    pendingOf: (project: Project) =>
      pending.find((item) => item.key === keyOf(project)),
    stateOf: (project: Project): InstallState =>
      pending.some((item) => item.key === keyOf(project))
        ? 'installing'
        : installed.has(keyOf(project))
          ? 'installed'
          : 'idle',
  };
}

export function useVersions(
  catalog: string | null,
  project: Project,
  target: ContentTarget,
) {
  return useQuery(versionsQuery(catalog, project, target));
}

export function useCategories(
  catalog: string | null,
  provider: ProviderId,
  kind: ContentKind,
  enabled: boolean,
) {
  return useQuery({ ...categoriesQuery(catalog, provider, kind), enabled });
}

export function useProjectDetails(catalog: string | null, project: Project) {
  return useQuery(detailsQuery(catalog, project.provider, project.id));
}
