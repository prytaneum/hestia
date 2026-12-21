import { useInfiniteQuery, useQuery } from '@tanstack/react-query';

import type {
  ContentKind,
  ContentTarget,
  ProviderId,
  SearchQuery,
} from '@/api/content';

import {
  categoriesQuery,
  detailsQuery,
  searchQuery,
  versionsQuery,
} from './options';

export function useSearch(query: Omit<SearchQuery, 'page'>, enabled: boolean) {
  return useInfiniteQuery({ ...searchQuery(query), enabled });
}

export function useVersions(
  provider: ProviderId,
  projectId: string,
  kind: ContentKind,
  target: ContentTarget,
  enabled: boolean,
) {
  return useQuery({
    ...versionsQuery(provider, projectId, kind, target),
    enabled,
  });
}

export function useCategories(
  provider: ProviderId,
  kind: ContentKind,
  enabled: boolean,
) {
  return useQuery({ ...categoriesQuery(provider, kind), enabled });
}

export function useProjectDetails(
  provider: ProviderId,
  projectId: string,
  enabled: boolean,
) {
  return useQuery({ ...detailsQuery(provider, projectId), enabled });
}
