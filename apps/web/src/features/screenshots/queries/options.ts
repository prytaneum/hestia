import { queryOptions } from '@tanstack/react-query';

import { screenshotsApi } from '@/api/screenshots';

export const screenshotsKey = ['screenshots'] as const;

export const screenshotsQuery = (instanceId?: string) =>
  queryOptions({
    queryKey: [...screenshotsKey, instanceId ?? null],
    queryFn: () => screenshotsApi.list(instanceId),
    staleTime: 0,
    refetchOnWindowFocus: true,
  });
