import { keepPreviousData, useQuery } from '@tanstack/react-query';

import { heroQuery } from './options';

export function useLauncherArt(enabled: boolean, game?: string) {
  return useQuery({
    ...heroQuery(game),
    enabled,
    placeholderData: keepPreviousData,
  });
}
