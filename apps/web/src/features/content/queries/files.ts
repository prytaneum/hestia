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
} from '../model/host';
import { fileKey, fileKinds, providerLabel } from '../model/kinds';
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

const INSTALL_GC_MS = 30 * 60_000;

export interface InstalledFile extends ContentFile {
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
    meta: { inlineError: true },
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

export function useRemoveContent(store: ContentStore, folder: Folder) {
  return useMutation({
    meta: { inlineError: true },
    mutationFn: (file: ContentFile) => store.remove(folder, file.fileName),
    onSuccess: (_, file) =>
      notify({
        level: 'success',
        title: m['app.content.notice.removed']({ name: file.name }),
      }),
    onSettled: useRefresh(store, folder),
  });
}

export function useImportFiles(store: ContentStore, world?: string) {
  const queryClient = useQueryClient();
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
    onSuccess: notifyImported,
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) }),
  });
}

function notifyImported({ imported, failed }: ImportResult) {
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
                provider: providerLabel[first.source.provider](),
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

export type BulkAction = 'enable' | 'disable' | 'remove';

const BULK_NOTICE: Record<BulkAction, (params: { count: string }) => string> = {
  enable: m['app.content.notice.enabled_many'],
  disable: m['app.content.notice.disabled_many'],
  remove: m['app.content.notice.removed_many'],
};

export function useBulkContent(store: ContentStore) {
  const queryClient = useQueryClient();
  return useMutation({
    meta: { inlineError: true },
    mutationFn: async ({
      action,
      files,
    }: {
      action: BulkAction;
      files: InstalledFile[];
    }) => {
      for (const file of files) {
        if (action === 'remove') {
          await store.remove(file.folder, file.fileName);
        } else if (file.enabled !== (action === 'enable')) {
          await store.toggle(file.folder, file.fileName, action === 'enable');
        }
      }
    },
    onSuccess: (_, { action, files }) =>
      notify({
        level: 'success',
        title: BULK_NOTICE[action]({ count: String(files.length) }),
      }),
    onSettled: () =>
      queryClient.invalidateQueries({ queryKey: hostKey(store.id) }),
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
