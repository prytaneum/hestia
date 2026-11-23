/** `plugin.*` — queries, and `usePluginNamer` and `usePlugins` over them. */
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import { isShown } from '@/features/plugins/owners';
import type { EntryScope, PluginInfo, RepositoryInfo } from '../api';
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
  grant: (id: string) =>
    queryOptions({
      queryKey: keys.plugins.grant(id),
      queryFn: () => api.grant(id),
    }),
  repositories: () =>
    queryOptions({
      queryKey: keys.plugins.repositories(),
      queryFn: () => api.repositories(),
    }),
};

export function usePluginNamer(): (id: string) => string {
  const { data } = useQuery(pluginQueries.list());
  return (id) => data?.find((plugin) => plugin.id === id)?.name || id;
}

const awaitPluginsRefetch = () =>
  queryClient.invalidateQueries({ queryKey: keys.plugins.all });

export const pluginMutations = {
  enable: (id: string) =>
    mutation<PluginInfo, void>({
      mutationKey: [...keys.plugins.detail(id), 'enable'],
      mutationFn: () => api.enable(id),
      onSuccess: awaitPluginsRefetch,
    }),
  disable: (id: string) =>
    mutation<PluginInfo, { cascade: boolean }>({
      mutationKey: [...keys.plugins.detail(id), 'disable'],
      mutationFn: ({ cascade }) => api.disable(id, cascade),
      onSuccess: awaitPluginsRefetch,
    }),
  setPermission: (id: string) =>
    mutation<PluginInfo, { permission: string; granted: boolean }>({
      mutationKey: [...keys.plugins.detail(id), 'permission'],
      mutationFn: ({ permission, granted }) =>
        api.setPermission(id, permission, granted),
      onSuccess: awaitPluginsRefetch,
    }),
  setEntries: (id: string) =>
    mutation<PluginInfo, EntryScope>({
      mutationKey: [...keys.plugins.detail(id), 'entries'],
      mutationFn: (entries) => api.setEntries(id, entries),
      onSuccess: awaitPluginsRefetch,
    }),
  remove: (id: string) =>
    mutation<void, void>({
      mutationKey: [...keys.plugins.detail(id), 'remove'],
      mutationFn: () => api.remove(id),
      invalidates: () => [keys.plugins.all],
    }),
  addRepository: () =>
    mutation<RepositoryInfo, { id: string; url: string; key: string }>({
      mutationKey: [...keys.plugins.repositoryMutations, 'add'],
      mutationFn: ({ id, url, key }) => api.addRepository(id, url, key),
      invalidates: () => [keys.plugins.all],
    }),
  removeRepository: (id: string) =>
    mutation<void, void>({
      mutationKey: [...keys.plugins.repositoryMutations, id, 'remove'],
      mutationFn: () => api.removeRepository(id),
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
