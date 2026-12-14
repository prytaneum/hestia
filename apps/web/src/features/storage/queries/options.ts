import { queryOptions } from '@tanstack/react-query';

import { storageApi } from '@/api/storage';

const storageKey = ['storage'] as const;

export const infoQuery = queryOptions({
  queryKey: [...storageKey, 'info'],
  queryFn: storageApi.info,
  staleTime: Number.POSITIVE_INFINITY,
});

export const sizeQuery = queryOptions({
  queryKey: [...storageKey, 'size'],
  queryFn: storageApi.size,
});

export const moveStatusQuery = queryOptions({
  queryKey: [...storageKey, 'move'],
  queryFn: storageApi.moveStatus,
  staleTime: Number.POSITIVE_INFINITY,
});
