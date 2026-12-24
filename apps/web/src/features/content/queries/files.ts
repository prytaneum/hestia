import {
  type QueryClient,
  useMutation,
  useQueries,
  useQuery,
  useQueryClient,
} from '@tanstack/react-query';

import type {
  ContentFile,
  Folder,
  Imported,
  InstallReport,
  InstallRequest,
  Planned,
  ProviderId,
} from '@/api/content';
import { errorMessage } from '@/lib/errors';
import { setEntry } from '@/lib/keyed-query';
import { notify } from '@/lib/notify';
import { m } from '@/paraglide/messages.js';

import { fileNameOf } from '../model/file-name';
import {
  type AvailableUpdate,
  type ContentStore,
  instanceStore,
  type SavedWorld,
  type StoredFile,
} from '../model/host';
import { fileKey, fileKinds } from '../model/kinds';
import {
  filesQuery,
  hostKey,
  importKey,
  installKey,
  kindsQuery,
  plansQuery,
  type Transfer,
  transferId,
  transfersQuery,
  UPDATE_ALL,
  updateAllKey,
  updatesQuery,
  worldsQuery,
} from './options';
import { useProviderName } from './providers';

const INSTALL_GC_MS = 30 * 60_000;

export interface InstalledFile extends StoredFile {
  folder: Folder;
}

export interface ContentInstall {
  folder: Folder;
  request: InstallRequest;
  title: string;
  iconUrl?: string | null;
  update?: boolean;
}

export interface ImportFailure {
  path: string;
  error: unknown;
}

export interface ImportResult {
  imported: Imported[];
  failed: ImportFailure[];
}

export interface PendingUpdate {
  folder: Folder;
  request: InstallRequest;
}

export function useContentKinds(instanceId: string) {
  return useQuery(kindsQuery(instanceId));
}

export function useInstalled(store: ContentStore, folders: Folder[]) {
  return useQueries({
    queries: folders.map((folder) => filesQuery(store, folder)),
    combine: (results) => ({
      isPending: results.some((result) => result.isPending),
      error: results.find((result) => result.error)?.error ?? null,
      data: results.every((result) => result.data)
        ? results
            .flatMap((result, index) =>
              (result.data ?? []).map((file) => ({
                ...file,
                folder: folders[index],
              })),
            )
            .sort((a, b) => a.name.localeCompare(b.name))
        : undefined,
    }),
  });
}

export function useInstalledUpdates(
  store: ContentStore,
  folders: Folder[],
  enabled: boolean,
) {
  return useQueries({
    queries: folders.map((folder) => ({
      ...updatesQuery(store, folder),
      enabled,
    })),
    combine: (results) => {
      const updates = new Map<string, AvailableUpdate>();
      results.forEach((result, index) => {
        for (const update of result.data ?? []) {
          updates.set(fileKey(folders[index], update.fileName), update);
        }
      });
      return updates;
    },
  });
}

export function useContentFiles(
  store: ContentStore,
  folder: Folder,
  enabled = true,
) {
  return useQuery({ ...filesQuery(store, folder), enabled });
}

export function useContentUpdates(
  store: ContentStore,
  folder: Folder,
  enabled: boolean,
) {
  return useQuery({ ...updatesQuery(store, folder), enabled });
}

function refreshFolder(
  queryClient: QueryClient,
  store: ContentStore,
  folder: Folder,
) {
  queryClient.invalidateQueries(filesQuery(store, folder));
  queryClient.invalidateQueries(updatesQuery(store, folder));
  if (folder.kind === 'world') {
    queryClient.invalidateQueries(worldsQuery(store.id));
  }
}

function useRefresh(store: ContentStore, folder: Folder) {
  const queryClient = useQueryClient();
  return () => refreshFolder(queryClient, store, folder);
}

export function useToggleContent(store: ContentStore, folder: Folder) {
  const queryClient = useQueryClient();
  const refresh = useRefresh(store, folder);
  const { queryKey } = filesQuery(store, folder);
  return useMutation({
    mutationFn: ({ file, enabled }: { file: ContentFile; enabled: boolean }) =>
      store.toggle(folder, file.fileName, enabled),
    onMutate: ({ file, enabled }) =>
      queryClient.setQueryData(queryKey, (prev) =>
        prev?.map((item) =>
          item.fileName === file.fileName ? { ...item, enabled } : item,
        ),
      ),
    onSettled: refresh,
  });
}

export function useTrackContent(store: ContentStore, folder: Folder) {
  const queryClient = useQueryClient();
  const refresh = useRefresh(store, folder);
  const { queryKey } = filesQuery(store, folder);
  return useMutation({
    mutationFn: ({
      file,
      provider,
    }: {
      file: ContentFile;
      provider: ProviderId;
    }) => store.track(folder, file.fileName, provider),
    onMutate: ({ file, provider }) =>
      queryClient.setQueryData(queryKey, (prev) =>
        prev?.map((item) =>
          item.fileName === file.fileName
            ? { ...item, source: sourceFrom(item, provider) }
            : item,
        ),
      ),
    onSettled: refresh,
  });
}

const sourceFrom = ({ source, sources }: ContentFile, provider: ProviderId) =>
  sources.find((item) => item.provider === provider) ?? source;

export function useImportFiles(store: ContentStore, world?: string) {
  const queryClient = useQueryClient();
  const providerName = useProviderName(store.catalog);
  return useMutation({
    meta: { inlineError: true },
    mutationKey: importKey(store.id),
    mutationFn: async (paths: string[]): Promise<ImportResult> => {
      const result: ImportResult = { imported: [], failed: [] };
      for (const path of paths) {
        try {
          result.imported.push(await store.importFile(path, world));
        } catch (error) {
          result.failed.push({ path, error });
        }
      }
      return result;
    },
    onSuccess: (result) => notifyImported(result, providerName),
    onSettled: () => {
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) });
    },
  });
}

function notifyImported(
  { imported, failed }: ImportResult,
  providerName: (id: ProviderId) => string,
) {
  const [first] = imported;
  if (first) {
    const linked = imported.filter((item) => item.source !== null).length;
    notify({
      level: 'success',
      title:
        imported.length === 1
          ? m['app.content.notice.added']({ name: first.name })
          : m['app.content.notice.added_many']({
              count: String(imported.length),
            }),
      body:
        imported.length > 1
          ? m['app.content.notice.import_summary']({
              linked: String(linked),
              local: String(imported.length - linked),
            })
          : first.source
            ? m['app.content.notice.import_linked']({
                provider: providerName(first.source.provider),
              })
            : m['app.content.notice.import_local'](),
    });
  }
  const [failure] = failed;
  if (failure) {
    notify({
      level: 'error',
      title:
        failed.length === 1
          ? m['app.content.notice.import_failed']({
              name: fileNameOf(failure.path),
            })
          : m['app.content.notice.import_failed_many']({
              count: String(failed.length),
            }),
      body:
        failed.length === 1
          ? errorMessage(failure.error)
          : failed
              .map(
                ({ path, error }) =>
                  `${fileNameOf(path)}: ${errorMessage(error)}`,
              )
              .join('\n'),
    });
  }
}

function useClearTransfer() {
  const queryClient = useQueryClient();
  return (id: string) => {
    setEntry<Transfer>(queryClient, transfersQuery.queryKey, id, null);
    setEntry<Planned[]>(queryClient, plansQuery.queryKey, id, null);
  };
}

export function useInstallContent(store: ContentStore) {
  const queryClient = useQueryClient();
  const clearTransfer = useClearTransfer();
  return useMutation({
    meta: { inlineError: true, page: store.page },
    mutationKey: installKey(store.id),
    gcTime: INSTALL_GC_MS,
    mutationFn: ({ folder, request }: ContentInstall) =>
      store.install(folder, request),
    onSuccess: (report, { title }) => notifyInstalled(report, title),
    onError: (error, { title }) =>
      notify({
        level: 'error',
        title: m['app.content.notice.install_failed']({ name: title }),
        body: errorMessage(error),
      }),
    onSettled: (_report, _error, { folder, request }) => {
      clearTransfer(transferId(store.id, request.projectId));
      refreshFolder(queryClient, store, folder);
    },
  });
}

function notifyInstalled({ installed, missing }: InstallReport, title: string) {
  const also = installed.filter((name) => name !== title);
  notify({
    level: missing.length > 0 ? 'warning' : 'success',
    title: m['app.content.notice.installed']({ name: title }),
    body:
      missing.length > 0
        ? m['app.content.missing']({ names: missing.join(', ') })
        : also.length > 0
          ? m['app.content.notice.installed_with']({ names: also.join(', ') })
          : undefined,
  });
}

export function useUpdateInstalled(store: ContentStore) {
  const queryClient = useQueryClient();
  const clearTransfer = useClearTransfer();
  return useMutation({
    meta: { inlineError: true, page: store.page },
    mutationKey: updateAllKey(store.id),
    mutationFn: async (updates: PendingUpdate[]) => {
      for (const [index, { folder, request }] of updates.entries()) {
        setEntry<Transfer>(
          queryClient,
          transfersQuery.queryKey,
          transferId(store.id, UPDATE_ALL),
          { done: index, total: updates.length },
        );
        try {
          await store.install(folder, request);
        } finally {
          clearTransfer(transferId(store.id, request.projectId));
        }
      }
    },
    onSuccess: (_, updates) =>
      notify({
        level: 'success',
        title: m['app.content.notice.updated']({
          count: String(updates.length),
        }),
      }),
    onSettled: () => {
      clearTransfer(transferId(store.id, UPDATE_ALL));
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) });
    },
  });
}

export function useToggleMany(store: ContentStore) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({
      files,
      enabled,
    }: {
      files: InstalledFile[];
      enabled: boolean;
    }) => {
      for (const file of files) {
        await store.toggle(file.folder, file.fileName, enabled);
      }
    },
    onSuccess: (_, { files, enabled }) => {
      const count = String(files.length);
      notify({
        level: 'success',
        title: enabled
          ? m['app.content.notice.enabled_many']({ count })
          : m['app.content.notice.disabled_many']({ count }),
      });
    },
    onSettled: () => {
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) });
    },
  });
}

export interface Removal {
  files: InstalledFile[];
  worlds: SavedWorld[];
}

export function useRemoveItems(store: ContentStore) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async ({ files, worlds }: Removal) => {
      for (const file of files) {
        await store.remove(file.folder, file.fileName);
      }
      for (const world of worlds) {
        await store.worlds?.remove(world.name);
      }
    },
    onSuccess: (_, { files, worlds }) => {
      const names = [...files, ...worlds].map(({ name }) => name);
      notify({
        level: 'success',
        title:
          names.length === 1
            ? m['app.content.notice.removed']({ name: names[0] })
            : m['app.content.notice.removed_many']({
                count: String(names.length),
              }),
      });
    },
    onSettled: () => {
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) });
    },
  });
}

export function useOpenContentFolder(store: ContentStore) {
  return useMutation({
    mutationFn: async (folder: Folder) => store.openFolder?.(folder),
  });
}

export function useContentCount(instanceId: string) {
  const supported = useContentKinds(instanceId).data;
  const installed = useInstalled(
    instanceStore(instanceId),
    supported ? fileKinds(supported).map((kind) => ({ kind })) : [],
  );
  return supported ? installed.data?.length : undefined;
}
