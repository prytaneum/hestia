import { hostHello } from '@hestia/ui/host';
import { queryOptions, useQuery } from '@tanstack/react-query';
import { useMemo } from 'react';
import { isShown } from '@/lib/plugin-owners';
import type {
  Choice,
  EntryScope,
  Inspection,
  PluginInfo,
  PluginReleaseParams,
  PluginRunDone,
  PluginRunProgress,
  PluginUiState,
  PluginUiStateParams,
  PluginUpdatesResult,
  RepositoryInfo,
  RepositoryPreview,
  UpdateInspection,
} from '../api';
import * as api from '../api/plugin';
import { invalidate, queryClient } from './core/client';
import { keys } from './core/keys';
import { CATALOG_STALE_MS, mutation } from './core/mutation';
import { jobMutation } from './jobs';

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
  readme: (id: string) =>
    queryOptions({
      queryKey: keys.plugins.readme(id),
      queryFn: () => api.readme(id),
      staleTime: Number.POSITIVE_INFINITY,
    }),
  ui: (id: string) =>
    queryOptions({
      queryKey: keys.plugins.ui(id),
      queryFn: () => api.uiState(id),
    }),
  badges: () =>
    queryOptions({
      queryKey: keys.plugins.badges(),
      queryFn: () => api.badges(),
    }),
  hello: () =>
    queryOptions({
      queryKey: keys.plugins.hello(),
      queryFn: async () => hostHello(await api.uiPackages()),
      staleTime: Number.POSITIVE_INFINITY,
    }),
  repositories: () =>
    queryOptions({
      queryKey: keys.plugins.repositories(),
      queryFn: () => api.repositories(),
    }),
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
  readme: (repository: string, id: string) =>
    queryOptions({
      queryKey: keys.pluginCatalogue.readme(repository, id),
      queryFn: () => api.listingReadme(repository, id),
      staleTime: CATALOG_STALE_MS,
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
  setUi: (id: string) =>
    mutation<PluginUiState, Omit<PluginUiStateParams, 'id'>>({
      mutationKey: [...keys.plugins.ui(id), 'set'],
      mutationFn: (change) => api.setUiState(id, change),
      invalidates: () => [keys.plugins.ui(id)],
    }),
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
  inspectRepository: () =>
    mutation<RepositoryPreview, string>({
      mutationKey: [...keys.plugins.repositoryMutations, 'inspect'],
      mutationFn: (link) => api.inspectRepository(link),
    }),
  addRepository: () =>
    mutation<RepositoryInfo, { link: string; signer: string }>({
      mutationKey: [...keys.plugins.repositoryMutations, 'add'],
      mutationFn: ({ link, signer }) => api.addRepository(link, signer),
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
