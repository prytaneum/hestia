import { useQuery } from '@tanstack/react-query';

import type { QuickPlaySupport } from '@/api/instance';

import { latestPlaysQuery, recentQuery } from './options';

export function useRecentPlays(instanceId?: string) {
  return useQuery(recentQuery(instanceId));
}

export function useLatestPlays(instanceCount: number) {
  return useQuery(latestPlaysQuery(instanceCount));
}

export function usePlayableRecents(
  instanceId: string,
  support: QuickPlaySupport | undefined,
) {
  return (useRecentPlays(instanceId).data ?? []).filter(
    ({ target }) => support?.[target.kind],
  );
}
