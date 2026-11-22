/** `plugin.*` — queries, and `usePluginNamer` and `usePlugins` over them. */
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import { isShown } from '@/features/plugins/owners';
import type { PluginInfo } from '../api';
import * as api from '../api/plugin';
import { queryClient } from './client';
import { mutation } from './core';
import { keys } from './keys';

export const pluginQueries = {
  list: () =>
    queryOptions({
      queryKey: keys.plugins.list(),
      queryFn: () => api.list(),
    }),
};

export function usePluginNamer(): (id: string) => string {
  const { data } = useQuery(pluginQueries.list());
  return (id) => data?.find((plugin) => plugin.id === id)?.name || id;
}

// The answer replaces the row before the mutation settles, so a switch never shows the old state between the answer and the refetch.
function seedPlugin(info: PluginInfo) {
  queryClient.setQueryData<PluginInfo[]>(keys.plugins.list(), (list) =>
    list?.map((plugin) => (plugin.id === info.id ? info : plugin)),
  );
}

export const pluginMutations = {
  enable: (id: string) =>
    mutation<PluginInfo, void>({
      mutationKey: [...keys.plugins.all, id, 'enable'],
      mutationFn: () => api.enable(id),
      onSuccess: seedPlugin,
      invalidates: () => [keys.plugins.all],
    }),
  disable: (id: string) =>
    mutation<PluginInfo, { cascade: boolean }>({
      mutationKey: [...keys.plugins.all, id, 'disable'],
      mutationFn: ({ cascade }) => api.disable(id, cascade),
      onSuccess: seedPlugin,
      invalidates: () => [keys.plugins.all],
    }),
  remove: (id: string) =>
    mutation<void, void>({
      mutationKey: [...keys.plugins.all, id, 'remove'],
      mutationFn: () => api.remove(id),
      invalidates: () => [keys.plugins.all],
    }),
};

// Until the list arrives everything is shown, so a slow daemon never flashes a page away.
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
