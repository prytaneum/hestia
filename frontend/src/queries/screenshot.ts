import { queryOptions } from '@tanstack/react-query';

import type { Screenshot } from '../api';
import * as api from '../api/screenshot';
import { keys } from './core/keys';
import { mutation } from './core/mutation';

export const screenshotQueries = {
  list: (instance = '') =>
    queryOptions({
      queryKey: keys.screenshots.list(instance),
      queryFn: () => api.list(instance),
    }),
};

export const screenshotMutations = {
  remove: () =>
    mutation<Screenshot[], { instance: string; file: string }>({
      mutationKey: [...keys.screenshots.all, 'remove'],
      mutationFn: ({ instance, file }) => api.remove(instance, file),
      invalidates: () => [keys.screenshots.all],
    }),
};
