/** `plugin.*` — queries, and `usePluginNamer` and `usePlugins` over them. */
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import { isShown } from '@/features/plugins/owners';
import type { PluginInfo } from '../api';
import * as api from '../api/plugin';
import { mutation } from './core';
import { keys } from './keys';

export const pluginQueries = {
  list: () =>
    queryOptions({
      queryKey: keys.plugins.list(),
      queryFn: () => api.list(),
    }),
};

/** The name the user approved for a plugin id, or the id until it is known. */
export function usePluginNamer(): (id: string) => string {
  const { data } = useQuery(pluginQueries.list());
  return (id) => data?.find((plugin) => plugin.id === id)?.name || id;
}

export const pluginMutations = {
  enable: (id: string) =>
    mutation<PluginInfo, void>({
      mutationKey: [...keys.plugins.all, id, 'enable'],
      mutationFn: () => api.enable(id),
      invalidates: () => [keys.plugins.all],
    }),
};

/**
 * What the built-in plugins allow the shell to show. Until the list arrives
 * everything is shown, so a slow daemon never flashes a page away.
 */
export function usePlugins() {
  const { data } = useQuery(pluginQueries.list());
  return useMemo(
    () => ({
      shown: (key: string) => isShown(key, data),
      list: data,
    }),
    [data],
  );
}
