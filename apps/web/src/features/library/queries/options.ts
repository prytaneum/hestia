import { queryOptions } from '@tanstack/react-query';

import { artworkApi } from '@/api/artwork';
import { instanceApi } from '@/api/instance';

const RECENT_LIMIT = 5;
const HERO_STALE_MS = 6 * 60 * 60_000;

const libraryKey = ['library'] as const;

export const recentKey = [...libraryKey, 'recent'] as const;

export const recentQuery = (instanceId?: string) =>
  queryOptions({
    queryKey: [...recentKey, instanceId ?? null],
    queryFn: () => instanceApi.recentPlays(RECENT_LIMIT, instanceId),
    staleTime: 0,
  });

export const heroQuery = (game?: string) =>
  queryOptions({
    queryKey: [...libraryKey, 'hero', game ?? null],
    queryFn: () => artworkApi.hero(game),
    staleTime: HERO_STALE_MS,
  });
