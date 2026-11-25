/** `plugin.*` — queries, and `usePluginNamer` and `usePlugins` over them. */
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import { isShown } from '@/features/plugins/owners';
import type {
  Choice,
  EntryScope,
  Inspection,
  PluginInfo,
  PluginReleaseParams,
  PluginRunDone,
  PluginRunProgress,
  PluginUpdatesResult,
  RepositoryInfo,
  UpdateInspection,
} from '../api';
import * as api from '../api/plugin';
import { invalidate, queryClient } from './client';
import { CATALOG_STALE_MS, mutation } from './core';
import { jobMutation } from './jobs';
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
  icon: (id: string) =>
    queryOptions({
      queryKey: keys.plugins.icon(id),
      queryFn: () => api.icon(id),
      staleTime: Number.POSITIVE_INFINITY,
      meta: { silent: true },
    }),
  repositories: () =>
    queryOptions({
      queryKey: keys.plugins.repositories(),
      queryFn: () => api.repositories(),
    }),
  // Fetches only when the user checks: `plugin.updates` reaches every repository and
  // publishes `changed{plugins}` itself, so nothing may refetch it on that event.
  updates: () =>
    queryOptions({
      queryKey: keys.plugins.updates(),
      queryFn: () => api.checkUpdates(),
      enabled: false,
      staleTime: Number.POSITIVE_INFINITY,
      gcTime: Number.POSITIVE_INFINITY,
      meta: { silent: true },
    }),
};

export const pluginCatalogueQueries = {
  browse: () =>
    queryOptions({
      queryKey: keys.pluginCatalogue.browse(),
      queryFn: () => api.browse(),
      staleTime: CATALOG_STALE_MS,
      meta: { silent: true },
    }),
};

export function usePluginNamer(): (id: string) => string {
  const { data } = useQuery(pluginQueries.list());
  return (id) => data?.find((plugin) => plugin.id === id)?.name || id;
}

interface Approval {
  approvalDigest: string;
  choice: Choice;
}

type InstallRelease = Approval & { release: PluginReleaseParams };
type InstallDirectory = Approval & { path: string };

type ApplyUpdate = Pick<Approval, 'approvalDigest'> & {
  id: string;
  entries?: EntryScope;
};

// The check is not repeated: an applied update only leaves the list it was found in.
function dropUpdate(id: string): void {
  queryClient.setQueryData<PluginUpdatesResult>(
    keys.plugins.updates(),
    (found) =>
      found && {
        ...found,
        updates: found.updates.filter((update) => update.id !== id),
      },
  );
}

const awaitPluginsRefetch = () =>
  queryClient.invalidateQueries({ queryKey: keys.plugins.all });

const staleCatalogue = () => invalidate(keys.pluginCatalogue.all);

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
  // The value is write-only: it lives in the cache only while the call is in flight, and the
  // call site resets the mutation on settle.
  setSecret: (id: string) =>
    mutation<void, { key: string; value: string }>({
      mutationKey: [...keys.plugins.detail(id), 'secret'],
      mutationFn: ({ key, value }) => api.setSecret(id, key, value),
      gcTime: 0,
    }),
  run: (id: string) =>
    jobMutation<
      PluginRunDone,
      { command: string; args: string },
      PluginRunProgress
    >({
      mutationKey: [...keys.plugins.detail(id), 'run'],
      meta: () => ({ channel: 'plugin.run' }),
      run: ({ command, args }, job) => api.run(id, command, args, job),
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
      onSuccess: staleCatalogue,
      invalidates: () => [keys.plugins.all],
    }),
  inspectRelease: () =>
    mutation<Inspection, PluginReleaseParams>({
      mutationKey: [...keys.plugins.installMutations, 'inspect-release'],
      mutationFn: (release) => api.inspectRelease(release),
    }),
  installRelease: () =>
    mutation<PluginInfo, InstallRelease>({
      mutationKey: [...keys.plugins.installMutations, 'release'],
      mutationFn: ({ release, approvalDigest, choice }) =>
        api.installRelease(release, approvalDigest, choice),
      invalidates: () => [keys.plugins.all],
    }),
  inspectDirectory: () =>
    mutation<Inspection, string>({
      mutationKey: [...keys.plugins.installMutations, 'inspect-directory'],
      mutationFn: (path) => api.inspectDirectory(path),
    }),
  installDirectory: () =>
    mutation<PluginInfo, InstallDirectory>({
      mutationKey: [...keys.plugins.installMutations, 'directory'],
      mutationFn: ({ path, approvalDigest, choice }) =>
        api.installDirectory(path, approvalDigest, choice),
      invalidates: () => [keys.plugins.all],
    }),
  inspectUpdate: () =>
    mutation<UpdateInspection, string>({
      mutationKey: [...keys.plugins.installMutations, 'inspect-update'],
      mutationFn: (id) => api.inspectUpdate(id),
    }),
  applyUpdate: () =>
    mutation<PluginInfo, ApplyUpdate>({
      mutationKey: [...keys.plugins.installMutations, 'update'],
      mutationFn: ({ id, approvalDigest, entries }) =>
        api.applyUpdate(id, approvalDigest, entries),
      onSuccess: (_info, { id }) => dropUpdate(id),
      invalidates: () => [keys.plugins.all],
    }),
  removeRepository: (id: string) =>
    mutation<void, void>({
      mutationKey: [...keys.plugins.repositoryMutations, id, 'remove'],
      mutationFn: () => api.removeRepository(id),
      onSuccess: staleCatalogue,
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
