import { keepPreviousData, useQuery } from '@tanstack/react-query';

import { heroQuery, recentQuery } from './options';

export function useRecentPlays(instanceId?: string) {
  return useQuery(recentQuery(instanceId));
}

export function useLauncherArt(enabled: boolean, game?: string) {
  return useQuery({
    ...heroQuery(game),
    enabled,
    placeholderData: keepPreviousData,
  });
}
