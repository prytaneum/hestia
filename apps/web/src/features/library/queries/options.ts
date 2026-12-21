import { queryOptions } from '@tanstack/react-query';

import { artworkApi } from '@/api/artwork';

const HERO_STALE_MS = 6 * 60 * 60_000;

const libraryKey = ['library'] as const;

export const heroQuery = (game?: string) =>
  queryOptions({
    queryKey: [...libraryKey, 'hero', game ?? null],
    queryFn: () => artworkApi.hero(game),
    staleTime: HERO_STALE_MS,
  });
