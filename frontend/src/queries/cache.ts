import { queryOptions } from '@tanstack/react-query';
import type { CacheUsage } from '../api';
import * as api from '../api/cache';
import { keys } from './core/keys';
import { mutation } from './core/mutation';

export const cacheQueries = {
  info: () =>
    queryOptions({
      queryKey: keys.cache.info(),
      queryFn: () => api.info(),
    }),
};

export const cacheMutations = {
  clear: () =>
    mutation<CacheUsage>({
      mutationKey: [...keys.cache.all, 'clear'],
      mutationFn: () => api.clear(),
      invalidates: () => [keys.cache.all],
    }),
};
